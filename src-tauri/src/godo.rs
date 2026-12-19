// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! GODO (โกโด), INGODOCR's agent, as in INGODVDO: the person types in Thai or English; GODO works step by step
//! with the same operations as the CLI and shows every step as it happens ("godo" events). Steps that send a
//! document's text to ChatGPT, read more than 50 pages, cancel or delete ask "Allow / Don't allow" first (or run
//! straight on with autopilot). Stop ends the turn after the current step. One request may take 16 brain rounds
//! (64 with autopilot); then GODO pauses and the person can say "continue". Long chats are folded into a short
//! recap. GODO reads installed skills (`skill_read`) and may use its own brain (Settings → GODO's brain, or the
//! list under its header). Chats are kept in `<data>\godo`: listed, reopened and deleted from the panel.
//! With no brain, or ChatGPT not connected yet, GODO still understands a few plain commands.

use crate::core::{Core, Request};
use anyhow::{Context, Result, bail};
use ingod_brain::{Message, Provider};
use ingod_export::Format;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

const ROUNDS: usize = 16;
const AUTOPILOT_ROUNDS: usize = 64;
const KEEP_MESSAGES: usize = 30;
/// When the chat holds more messages than this, the older ones are folded into the recap.
const FOLD_AFTER: usize = 40;
/// Messages kept word for word after folding.
const FOLD_KEEP: usize = 12;
const DOC_CHARS: usize = 12_000;
const SKILL_CHARS: usize = 26_000;

static STOP: AtomicBool = AtomicBool::new(false);

/// The person pressed Stop: the turn ends after the current step.
pub fn stop() {
    STOP.store(true, Ordering::Relaxed);
}

fn stopping() -> bool {
    STOP.load(Ordering::Relaxed)
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub updated: u64,
    /// What the brain sees (older ones folded into `recap`).
    pub messages: Vec<Message>,
    /// What the screen shows: every message and step, in order.
    #[serde(default)]
    pub lines: Vec<Step>,
    /// A step waiting for the person's answer.
    pub pending: Option<Value>,
    #[serde(default)]
    pub autopilot: bool,
    /// Older messages in a few sentences, so long chats stay within the brain's context.
    #[serde(default)]
    pub recap: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Step {
    /// me (the person), say, tool, result, error, reply
    pub kind: String,
    pub text: String,
    pub ok: Option<bool>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Outcome {
    pub session: String,
    /// replied, approval, paused, stopped, brain_trouble
    pub outcome: String,
    pub steps: Vec<Step>,
    pub reply: String,
    pub pending: Option<Value>,
}

fn step(kind: &str, text: impl Into<String>, ok: Option<bool>) -> Step {
    Step { kind: kind.into(), text: text.into(), ok }
}

/// A step of this turn: kept for the reply, kept in the chat, and sent to the screen as it happens.
fn note(core: &Core, s: &mut Session, steps: &mut Vec<Step>, st: Step) {
    core.emit("godo", json!({ "session": s.id, "line": st }));
    s.lines.push(st.clone());
    steps.push(st);
}

fn dir(core: &Core) -> PathBuf {
    core.store.root().join("godo")
}

fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_alphanumeric())
}

fn read_session(core: &Core, id: &str) -> Option<Session> {
    valid_id(id)
        .then(|| std::fs::read(dir(core).join(format!("{id}.json"))).ok())
        .flatten()
        .and_then(|b| serde_json::from_slice::<Session>(&b).ok())
        .map(with_lines)
}

fn load(core: &Core, id: &str) -> Session {
    read_session(core, id).unwrap_or_else(|| Session { id: crate::store::new_id(), ..Default::default() })
}

fn save(core: &Core, s: &mut Session) {
    s.updated = crate::store::now();
    let _ = std::fs::create_dir_all(dir(core));
    let _ = crate::store::write_atomic(
        &dir(core).join(format!("{}.json", s.id)),
        &serde_json::to_vec(s).unwrap_or_default(),
    );
}

/// A chat saved by an older INGODOCR has messages but no screen lines: make them from the messages.
fn with_lines(mut s: Session) -> Session {
    if s.lines.is_empty() {
        for m in &s.messages {
            match m.role.as_str() {
                "user" if !m.content.starts_with("TOOL RESULT") => s.lines.push(step("me", m.content.clone(), None)),
                "assistant" => {
                    let (say, call) = parse(&m.content);
                    if let Some(call) = call {
                        if !say.is_empty() {
                            s.lines.push(step("say", say, None));
                        }
                        s.lines.push(step("tool", describe(&call), None));
                    } else if !say.is_empty() {
                        s.lines.push(step("reply", say, None));
                    }
                }
                _ => {}
            }
        }
    }
    if s.title.is_empty() {
        s.title =
            s.lines.iter().find(|l| l.kind == "me").map(|l| l.text.chars().take(48).collect()).unwrap_or_default();
    }
    s
}

/// The saved chats, newest first.
pub fn sessions(core: &Core) -> Value {
    let mut list: Vec<Session> = std::fs::read_dir(dir(core))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            name.strip_suffix(".json").and_then(|id| read_session(core, id))
        })
        .filter(|s| !s.lines.is_empty())
        .collect();
    list.sort_by_key(|s| std::cmp::Reverse(s.updated));
    json!(
        list.iter()
            .map(|s| json!({ "id": s.id, "title": s.title, "updated": s.updated, "lines": s.lines.len() }))
            .collect::<Vec<_>>()
    )
}

/// One saved chat, for the screen.
pub fn open(core: &Core, id: &str) -> Result<Value> {
    let s = read_session(core, id).context("This chat is not there any more")?;
    Ok(json!({ "id": s.id, "title": s.title, "lines": s.lines, "pending": s.pending, "autopilot": s.autopilot }))
}

/// Deletes a saved chat (to the Recycle Bin on Windows).
pub fn delete(core: &Core, id: &str) -> Result<()> {
    if !valid_id(id) {
        bail!("Unknown chat");
    }
    let path = dir(core).join(format!("{id}.json"));
    if !path.is_file() {
        return Ok(());
    }
    #[cfg(windows)]
    if trash::delete(&path).is_ok() {
        return Ok(());
    }
    std::fs::remove_file(&path).with_context(|| format!("remove {}", path.display()))
}

/// The brain GODO uses: Settings → GODO's brain, unless GODO's own choice says otherwise.
pub fn brain(settings: &crate::settings::Settings) -> ingod_brain::Settings {
    let mut b = settings.brain.clone();
    let own = &settings.godo_brain;
    match own.source.as_str() {
        "off" => b.provider = Provider::Off,
        "local" => b.provider = Provider::Local,
        "chatgpt" => {
            b.provider = Provider::Chatgpt;
            if !own.model.trim().is_empty() {
                b.chatgpt_model = own.model.trim().to_string();
            }
            if !own.effort.trim().is_empty() {
                b.effort = own.effort.trim().to_string();
            }
        }
        _ => {}
    }
    b
}

/// A new message from the person.
pub fn message(core: &Arc<Core>, session: Option<&str>, text: &str, autopilot: Option<bool>) -> Outcome {
    STOP.store(false, Ordering::Relaxed);
    let mut s = load(core, session.unwrap_or(""));
    if let Some(a) = autopilot {
        s.autopilot = a;
    }
    s.pending = None;
    let text = text.trim();
    if s.title.is_empty() {
        s.title = text.chars().take(48).collect();
    }
    s.messages.push(Message::new("user", text));
    s.lines.push(step("me", text, None));
    let out = run(core, &mut s, Vec::new());
    save(core, &mut s);
    out
}

/// The person's answer to a step that asked first.
pub fn approve(core: &Arc<Core>, session: &str, yes: bool) -> Outcome {
    STOP.store(false, Ordering::Relaxed);
    let mut s = load(core, session);
    let Some(call) = s.pending.take() else {
        return Outcome {
            session: s.id,
            outcome: "replied".into(),
            steps: Vec::new(),
            reply: String::new(),
            pending: None,
        };
    };
    let mut steps = Vec::new();
    note(core, &mut s, &mut steps, step("tool", describe(&call), None));
    let result = if yes {
        tool(core, &call).unwrap_or_else(|e| json!({ "error": format!("{e:#}") }))
    } else {
        json!({ "refused": "the person did not allow this step" })
    };
    note(core, &mut s, &mut steps, step("result", short(&result), Some(yes && !failed(&result))));
    s.messages.push(Message::new("user", format!("TOOL RESULT {}", result)));
    let out = run(core, &mut s, steps);
    save(core, &mut s);
    out
}

fn finish(core: &Core, s: &mut Session, mut steps: Vec<Step>, outcome: &str, reply: String) -> Outcome {
    if !reply.is_empty() && outcome != "approval" && outcome != "brain_trouble" {
        note(core, s, &mut steps, step("reply", reply.clone(), None));
    }
    Outcome { session: s.id.clone(), outcome: outcome.into(), steps, reply, pending: s.pending.clone() }
}

fn run(core: &Arc<Core>, s: &mut Session, mut steps: Vec<Step>) -> Outcome {
    let settings = core.settings();
    let brain = brain(&settings);
    let not_connected = brain.provider == Provider::Chatgpt && !ingod_brain::chatgpt::signed_in();
    if brain.provider == Provider::Off || not_connected {
        let last = s.messages.last().map(|m| m.content.clone()).unwrap_or_default();
        let before = steps.len();
        let mut reply = plain(core, &last, &mut steps, not_connected);
        for st in &steps[before..] {
            core.emit("godo", json!({ "session": s.id, "line": st }));
            s.lines.push(st.clone());
        }
        if not_connected {
            reply = format!("{reply}\n\n{}", NOT_CONNECTED);
        }
        s.messages.push(Message::new("assistant", reply.clone()));
        return finish(core, s, steps, "replied", reply);
    }
    fold(&brain, s);
    let rounds = if s.autopilot { AUTOPILOT_ROUNDS } else { ROUNDS };
    let mut pushed = false;
    for _ in 0..rounds {
        if stopping() {
            return finish(core, s, steps, "stopped", STOPPED.into());
        }
        let mut convo = vec![Message::new("system", system_prompt(&settings, &brain, &s.recap, s.autopilot))];
        let skip = s.messages.len().saturating_sub(KEEP_MESSAGES);
        convo.extend(s.messages.iter().skip(skip).cloned());
        let answer = match ingod_brain::chat(&brain, &convo) {
            Ok(a) => a,
            Err(e) => {
                let reply = format!("{e:#}");
                note(core, s, &mut steps, step("error", reply.clone(), Some(false)));
                return finish(core, s, steps, "brain_trouble", reply);
            }
        };
        s.messages.push(Message::new("assistant", answer.clone()));
        let (say, call) = parse(&answer);
        let Some(call) = call else {
            // Said what it would do but called no tool: push once, as INGODVDO does.
            if !pushed && !finished(&answer) {
                pushed = true;
                if !say.is_empty() {
                    note(core, s, &mut steps, step("say", say, None));
                }
                s.messages.push(Message::new("user", PUSH));
                continue;
            }
            return finish(core, s, steps, "replied", say);
        };
        pushed = false;
        if !say.is_empty() {
            note(core, s, &mut steps, step("say", say.clone(), None));
        }
        if needs_approval(core, &brain, &call) && !s.autopilot {
            s.pending = Some(call.clone());
            let reply = format!("{}\n{}", say, describe(&call)).trim().to_string();
            return finish(core, s, steps, "approval", reply);
        }
        if stopping() {
            return finish(core, s, steps, "stopped", STOPPED.into());
        }
        note(core, s, &mut steps, step("tool", describe(&call), None));
        let result = tool(core, &call).unwrap_or_else(|e| json!({ "error": format!("{e:#}") }));
        let limit = if call["op"] == "skill_read" { SKILL_CHARS } else { 4_000 };
        let shown = clip(&result.to_string(), limit);
        note(core, s, &mut steps, step("result", short(&result), Some(!failed(&result))));
        s.messages.push(Message::new("user", format!("TOOL RESULT {shown}")));
    }
    finish(core, s, steps, "paused", PAUSED.into())
}

const STOPPED: &str = "หยุดแล้ว บอกได้เลยว่าจะให้ทำอะไรต่อ · Stopped. Tell me what to do next.";
const PAUSED: &str =
    "พักไว้ก่อน ทำไปหลายขั้นแล้ว พิมพ์ \"ทำต่อ\" ถ้าจะให้ทำต่อ · I paused after many steps; say \"continue\" and I will carry on.";
const NOT_CONNECTED: &str = "สมองเริ่มต้นของโกโดคือ GPT-6 Luna (high) ผ่านบัญชี ChatGPT ของคุณ ยังไม่ได้เชื่อมบัญชี เชื่อมได้ที่ ตั้งค่า → สมองของ GODO · GODO's default brain is GPT-6 Luna (high) through your ChatGPT account, which is not connected yet: Settings → GODO's brain.";

/// A result failed when it carries a non-empty "error" (read_files always has the key, null when it went well).
fn failed(result: &Value) -> bool {
    result.get("error").is_some_and(|e| !e.is_null())
}

fn clip(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_owned();
    }
    format!("{} …(cut)", text.chars().take(limit).collect::<String>())
}

/// Folds the older messages of a long chat into the recap (one extra brain call).
fn fold(brain: &ingod_brain::Settings, s: &mut Session) {
    if s.messages.len() <= FOLD_AFTER {
        return;
    }
    let upto = s.messages.len() - FOLD_KEEP;
    let text: String = s.messages[..upto]
        .iter()
        .map(|m| format!("{}: {}", m.role.to_uppercase(), clip(&m.content, 600)))
        .collect::<Vec<_>>()
        .join("\n");
    let ask = vec![
        Message::new("system", "You condense a work chat so an assistant can continue it. Reply with plain text only."),
        Message::new(
            "user",
            format!(
                "Previous summary:\n{}\n\nNew lines:\n{text}\n\nWrite one updated summary of at most 150 words. Keep every document id and name, file path, job number, what the person wants that is not finished, and what failed.",
                s.recap
            ),
        ),
    ];
    if let Ok(summary) = ingod_brain::chat(brain, &ask)
        && !summary.trim().is_empty()
    {
        s.recap = summary.trim().to_string();
        s.messages.drain(..upto);
    }
}

fn system_prompt(
    settings: &crate::settings::Settings,
    brain: &ingod_brain::Settings,
    recap: &str,
    autopilot: bool,
) -> String {
    let skills = crate::skills::summary();
    let skills = if skills.trim().is_empty() { "(none installed)".to_string() } else { skills };
    let recap = if recap.trim().is_empty() {
        String::new()
    } else {
        format!("\nEarlier in this chat (summary):\n{}\n", recap.trim())
    };
    format!(
        r#"You are GODO (โกโด), the assistant inside INGODOCR, an OCR app for Thai, English, Chinese, Japanese and Korean documents on the person's computer.
Answer in the language of the person's latest message (Thai to Thai, English to English), short and plain.
You act only through these tools. To use one, answer with ONE JSON object and nothing else (one tool per answer: the app runs it and shows you the TOOL RESULT before your next answer; never write results you have not seen yet):
{{"say": "<one short line to the person>", "tool": {{"op": "<name>", ...}}}}
When the request is finished, or you need the person to choose something, answer {{"say": "<your answer>", "done": true}} (no tool). Never answer only with what you are about to do: run it with "tool" in the same answer.
Tools:
- board {{}}: the reading queue and the recent documents (ids, names, pages, unsure lines).
- read_files {{"files": ["C:\\path\\a.pdf"], "merge": false, "to": ["pdf","docx"], "lang": "th"}}: read pictures or PDF files; waits up to 2 minutes. "lang": "th" (Thai+English), "zh-ja" (Chinese+Japanese), "ko" (Korean); leave it out for the settings' language ({lang}). Languages whose model is in place: {langs}.
- document {{"id": "<doc id>"}}: the text of a read document (first {DOC_CHARS} characters).{asks}
- search {{"query": "<words>"}}: find lines in every document.
- export {{"id": "<doc id>", "to": ["pdf","md","docx","xlsx","txt"]}}: write files into the output folder.
- save_text {{"name": "<file name>", "text": "<content>", "ext": "md"}}: save a new text file (a summary, translation, or table you made) into the output folder. Never overwrites.
- rename {{"id": "<doc id>", "name": "<new name>"}}
- cancel_job {{"job": <number>}} (asks first)
- delete_document {{"id": "<doc id>"}}: removes INGODOCR's copy (the original and exported files stay). Asks first.
- skill_read {{"name": "<skill>", "file": "<optional path inside it>"}}: read an installed skill.
Rules: never invent text that is not in a document; never change numbers, amounts, ID numbers or names when you correct OCR text; summaries and translations go to save_text as new files. Use ids from tool results only. If a step failed, read why and try another way; do not repeat the same failing step.
Before a job of several steps (reading and exporting, summarising, translating, tables), read the matching installed skill with skill_read once and follow it (ingodocr-workflow for the order of operations and house rules).
Installed skills:
{skills}
Output folder: {out}. Default export formats: {fmts}.{auto}{recap}"#,
        out = settings.output,
        auto = if autopilot {
            "\nAutopilot is on: the person has already allowed every step, including sending a document's text to ChatGPT. Do not ask for permission; run the steps and finish the request."
        } else {
            ""
        },
        fmts = settings.formats.join(", "),
        lang = settings.doc_lang,
        asks = if brain.provider == Provider::Chatgpt { " Asks first: the text goes to ChatGPT." } else { "" },
        langs = ingod_engine::Lang::ALL
            .iter()
            .filter(|l| ingod_engine::find_pack(**l).is_some())
            .map(|l| l.id())
            .collect::<Vec<_>>()
            .join(", ")
    )
}

/// The "say" text and the tool call of an answer; a reply that is not JSON is plain text.
const PUSH: &str = "You said what you would do but called no tool. If there is a step to run, answer now with the tool in \"tool\". If the request is finished, or you need the person to choose something, answer with \"done\": true.";

/// The answer says it is finished (`"done": true`), or is not the JSON form at all (plain text is a final answer).
fn finished(answer: &str) -> bool {
    match first_object(answer) {
        Some(v) => v["done"].as_bool().unwrap_or(false),
        None => true,
    }
}

/// The first JSON object in an answer. Some brains (GPT-6 Luna) send several objects one after another, or wrap
/// them in a code fence: GODO runs the first one, and the brain sends the next one after reading its result.
fn first_object(answer: &str) -> Option<Value> {
    let t = answer.trim();
    t.match_indices('{').find_map(|(i, _)| {
        serde_json::Deserializer::from_str(&t[i..])
            .into_iter::<Value>()
            .next()
            .and_then(Result::ok)
            .filter(|v| v.is_object() && (v.get("say").is_some() || v.get("tool").is_some()))
    })
}

fn parse(answer: &str) -> (String, Option<Value>) {
    let t = answer.trim();
    match first_object(t) {
        Some(v) => {
            let say = v["say"].as_str().unwrap_or("").trim().to_string();
            let call = v.get("tool").filter(|c| c["op"].is_string()).cloned();
            (say, call)
        }
        _ => (t.to_string(), None),
    }
}

fn needs_approval(_core: &Core, brain: &ingod_brain::Settings, call: &Value) -> bool {
    match call["op"].as_str().unwrap_or("") {
        "cancel_job" | "delete_document" => true,
        "document" => brain.provider == Provider::Chatgpt,
        "read_files" => files_of(call).iter().map(|f| ingod_docio::page_count(f).unwrap_or(1)).sum::<usize>() > 50,
        _ => false,
    }
}

fn describe(call: &Value) -> String {
    let op = call["op"].as_str().unwrap_or("?");
    let mut args = call.clone();
    if let Some(o) = args.as_object_mut() {
        o.remove("op");
        if let Some(t) = o.get_mut("text").and_then(|t| t.as_str().map(str::to_string)) {
            o.insert("text".into(), json!(format!("{}…", t.chars().take(60).collect::<String>())));
        }
    }
    let what = match op {
        "document" => "อ่านข้อความเอกสาร · read a document's text",
        "read_files" => "อ่านไฟล์ · read files",
        "export" => "ส่งออก · export",
        "save_text" => "บันทึกไฟล์ใหม่ · save a new file",
        "cancel_job" => "ยกเลิกงาน · cancel a job",
        "delete_document" => "ลบเอกสารออกจาก INGODOCR · remove a document",
        "board" => "ดูคิวและเอกสาร · look at the queue",
        "search" => "ค้นหา · search",
        "rename" => "เปลี่ยนชื่อ · rename",
        "skill_read" => "อ่านสกิล · read a skill",
        _ => op,
    };
    format!("{what} {args}")
}

fn short(v: &Value) -> String {
    let s = v.to_string();
    if s.chars().count() > 400 { format!("{}…", s.chars().take(400).collect::<String>()) } else { s }
}

fn files_of(call: &Value) -> Vec<PathBuf> {
    call["files"].as_array().into_iter().flatten().filter_map(|f| f.as_str()).map(PathBuf::from).collect()
}

fn formats_of(call: &Value, core: &Core) -> Result<Vec<Format>> {
    match call.get("to") {
        Some(Value::Array(a)) => a.iter().filter_map(Value::as_str).map(Format::parse).collect(),
        Some(Value::String(s)) => Format::parse_list(s),
        _ => Ok(core.settings().formats()),
    }
}

/// Runs one tool; the same operations as the CLI.
pub fn tool(core: &Arc<Core>, call: &Value) -> Result<Value> {
    let id = || call["id"].as_str().context("\"id\" is missing");
    match call["op"].as_str().unwrap_or("") {
        "board" => Ok(board(core)),
        "read_files" => {
            let files = files_of(call);
            for f in &files {
                if !f.is_file() {
                    bail!("{} was not found", f.display());
                }
            }
            let lang = match call["lang"].as_str() {
                Some(l) => Some(
                    ingod_engine::Lang::parse(l).with_context(|| format!("unknown language '{l}': th, zh-ja or ko"))?,
                ),
                None => None,
            };
            let req = Request {
                files,
                origin: "godo".into(),
                merge: call["merge"].as_bool().unwrap_or(false),
                formats: Some(formats_of(call, core)?),
                lang,
                ..Default::default()
            };
            let job = core.enqueue(req)?;
            let view = core.wait(job, Duration::from_secs(120)).context("the job disappeared")?;
            Ok(json!(view))
        }
        "document" => {
            let id = id()?;
            let meta = core.store.meta(id)?;
            let text = core.store.load(id)?.text();
            let cut: String = text.chars().take(DOC_CHARS).collect();
            Ok(
                json!({ "id": id, "name": meta.name, "pages": meta.pages, "unsure_lines": meta.unsure, "truncated": cut.len() < text.len(), "text": cut }),
            )
        }
        "search" => {
            let hits = core.store.search(call["query"].as_str().unwrap_or(""), 30);
            Ok(json!(
                hits.into_iter()
                    .map(|(id, name, page, line)| json!({"id": id, "name": name, "page": page + 1, "line": line}))
                    .collect::<Vec<_>>()
            ))
        }
        "export" => {
            let files = core.store.export(id()?, &formats_of(call, core)?, &core.settings().output_dir())?;
            Ok(json!({ "files": files }))
        }
        "save_text" => {
            let text = call["text"].as_str().context("\"text\" is missing")?;
            let ext = if call["ext"].as_str() == Some("txt") { "txt" } else { "md" };
            let dir = core.settings().output_dir();
            std::fs::create_dir_all(&dir)?;
            let stem = crate::store::safe_stem(call["name"].as_str().unwrap_or("GODO"));
            let mut file = dir.join(format!("{stem}.{ext}"));
            let mut n = 2;
            while file.exists() {
                file = dir.join(format!("{stem} ({n}).{ext}"));
                n += 1;
            }
            std::fs::write(&file, text)?;
            Ok(json!({ "file": file }))
        }
        "rename" => Ok(json!(core.store.rename(id()?, call["name"].as_str().unwrap_or(""))?)),
        "cancel_job" => Ok(json!({ "cancelled": core.cancel(call["job"].as_u64().context("\"job\" is missing")?) })),
        "delete_document" => {
            core.store.delete(id()?)?;
            core.emit("docs", json!(null));
            Ok(json!({ "deleted": true }))
        }
        "skill_read" => {
            let name = call["name"].as_str().context("\"name\" is missing")?;
            Ok(json!({ "skill": name, "text": crate::skills::read(name, call["file"].as_str())? }))
        }
        other => bail!("GODO has no tool '{other}'"),
    }
}

fn board(core: &Core) -> Value {
    let jobs: Vec<_> = core.jobs().into_iter().rev().take(10).collect();
    let docs: Vec<_> = core
        .store
        .list()
        .into_iter()
        .take(20)
        .map(|m| json!({"id": m.id, "name": m.name, "pages": m.pages, "unsure_lines": m.unsure, "exports": m.exports}))
        .collect();
    json!({ "jobs": jobs, "documents": docs })
}

/// GODO without a brain: a few plain commands.
fn plain(core: &Arc<Core>, text: &str, steps: &mut Vec<Step>, not_connected: bool) -> String {
    let t = text.to_lowercase();
    let files: Vec<PathBuf> = text
        .split(['"', '\n'])
        .map(str::trim)
        .filter(|p| p.len() > 3)
        .map(PathBuf::from)
        .filter(|p| p.is_file())
        .collect();
    let fmts: Vec<Format> = Format::ALL
        .into_iter()
        .filter(|f| {
            t.contains(f.ext())
                || (f.ext() == "docx" && t.contains("word"))
                || (f.ext() == "xlsx" && t.contains("excel"))
        })
        .collect();
    let call = if !files.is_empty() {
        Some(
            json!({"op": "read_files", "files": files, "to": if fmts.is_empty() { core.settings().formats } else { fmts.iter().map(|f| f.ext().to_string()).collect() }}),
        )
    } else if t.contains("ส่งออก") || t.contains("export") {
        core.store
            .list()
            .first()
            .map(|m| json!({"op": "export", "id": m.id, "to": fmts.iter().map(|f| f.ext()).collect::<Vec<_>>()}))
            .map(|mut c| {
                if fmts.is_empty() {
                    c["to"] = json!(core.settings().formats);
                }
                c
            })
    } else if ["คิว", "queue", "board", "สถานะ", "status", "เอกสาร"].iter().any(|w| t.contains(w))
    {
        Some(json!({"op": "board"}))
    } else {
        None
    };
    let Some(call) = call else {
        if not_connected {
            return "ตอนนี้โกโดทำได้แค่คำสั่งง่าย ๆ: วางพาธไฟล์ (ในเครื่องหมาย \" \") เพื่ออ่าน · \"ส่งออก docx\" · \"คิว\"\nFor now GODO knows only plain commands: a quoted file path to read it, \"export docx\", \"queue\".".into();
        }
        return "ยังไม่ได้เลือกสมองให้ GODO จึงทำได้แค่คำสั่งง่าย ๆ:\n• วางพาธไฟล์ (ในเครื่องหมาย \" \") เพื่ออ่าน\n• \"ส่งออก docx\" เพื่อส่งออกเอกสารล่าสุด\n• \"คิว\" เพื่อดูงาน\nเลือกสมองได้ที่ ตั้งค่า → สมอง GODO\n\nNo brain is chosen, so GODO knows only plain commands: a quoted file path to read it, \"export docx\", \"queue\". Pick a brain in Settings → GODO's brain.".into();
    };
    steps.push(step("tool", describe(&call), None));
    match tool(core, &call) {
        Ok(v) => {
            steps.push(step("result", short(&v), Some(true)));
            match call["op"].as_str() {
                Some("board") => {
                    let docs = v["documents"].as_array().map_or(0, Vec::len);
                    let busy = v["jobs"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter(|j| matches!(j["state"].as_str(), Some("waiting" | "reading")))
                        .count();
                    format!("มีงานค้าง {busy} งาน เอกสาร {docs} ฉบับ · {busy} jobs running, {docs} documents.")
                }
                Some("export") => format!(
                    "ส่งออกแล้ว · Exported:\n{}",
                    v["files"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                        .collect::<Vec<_>>()
                        .join("\n")
                ),
                _ => format!("อ่านเสร็จ · Done: {} หน้า/pages", v["pages"]),
            }
        }
        Err(e) => {
            steps.push(step("result", format!("{e:#}"), Some(false)));
            format!("ทำไม่สำเร็จ · Failed: {e:#}")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_answers() {
        let (say, call) = parse("```json\n{\"say\":\"ดูคิว\",\"tool\":{\"op\":\"board\"}}\n```");
        assert_eq!(say, "ดูคิว");
        assert_eq!(call.unwrap()["op"], "board");
        let (say, call) = parse("สวัสดีครับ");
        assert_eq!(say, "สวัสดีครับ");
        assert!(call.is_none());
        let (say, call) = parse("{\"say\":\"เสร็จแล้ว\"}");
        assert_eq!(say, "เสร็จแล้ว");
        assert!(call.is_none());
        assert!(!finished("{\"say\":\"ขออ่านสกิลก่อน\"}"), "an intention with no tool gets a push");
        assert!(finished("{\"say\":\"เสร็จแล้ว\",\"done\":true}"));
        assert!(finished("สวัสดีครับ"));
        let (say, call) = parse(
            "{\"say\":\"a\",\"tool\":{\"op\":\"skill_read\",\"name\":\"x\"}}{\"say\":\"b\",\"tool\":{\"op\":\"board\"}}",
        );
        assert_eq!((say.as_str(), call.unwrap()["op"].as_str()), ("a", Some("skill_read")));
    }
}
