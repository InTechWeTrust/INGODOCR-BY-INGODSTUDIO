// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! GODO (โกโด), INGODOCR's agent, as in INGODVDO: the person types in Thai or English; GODO works step by step
//! with the same operations as the CLI and shows every step. Steps that send a document's text to ChatGPT, read
//! more than 50 pages, cancel or delete ask "Allow / Don't allow" first (or run straight on with autopilot).
//! With no brain chosen GODO still understands a few plain commands (help, queue, read <file>, export <format>).

use crate::core::{Core, Request};
use anyhow::{Context, Result, bail};
use ingod_brain::{Message, Provider};
use ingod_export::Format;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

const MAX_STEPS: usize = 8;
const KEEP_MESSAGES: usize = 30;
const DOC_CHARS: usize = 12_000;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    pub messages: Vec<Message>,
    /// A step waiting for the person's answer.
    pub pending: Option<Value>,
    #[serde(default)]
    pub autopilot: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct Step {
    /// say, tool, result, error
    pub kind: String,
    pub text: String,
    pub ok: Option<bool>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Outcome {
    pub session: String,
    /// replied, approval, brain_trouble, stopped
    pub outcome: String,
    pub steps: Vec<Step>,
    pub reply: String,
    pub pending: Option<Value>,
}

fn step(kind: &str, text: impl Into<String>, ok: Option<bool>) -> Step {
    Step { kind: kind.into(), text: text.into(), ok }
}

fn load(core: &Core, id: &str) -> Session {
    let ok = !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric());
    ok.then(|| std::fs::read(core.store.root().join("godo").join(format!("{id}.json"))).ok())
        .flatten()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_else(|| Session { id: crate::store::new_id(), ..Default::default() })
}

fn save(core: &Core, s: &Session) {
    let _ = crate::store::write_atomic(
        &core.store.root().join("godo").join(format!("{}.json", s.id)),
        &serde_json::to_vec(s).unwrap_or_default(),
    );
}

/// A new message from the person.
pub fn message(core: &Arc<Core>, session: Option<&str>, text: &str, autopilot: Option<bool>) -> Outcome {
    let mut s = load(core, session.unwrap_or(""));
    if let Some(a) = autopilot {
        s.autopilot = a;
    }
    s.pending = None;
    s.messages.push(Message::new("user", text.trim()));
    let out = run(core, &mut s, Vec::new());
    save(core, &s);
    out
}

/// The person's answer to a step that asked first.
pub fn approve(core: &Arc<Core>, session: &str, yes: bool) -> Outcome {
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
    let mut steps = vec![step("tool", describe(&call), None)];
    let result = if yes {
        tool(core, &call).unwrap_or_else(|e| json!({ "error": format!("{e:#}") }))
    } else {
        json!({ "refused": "the person did not allow this step" })
    };
    steps.push(step("result", short(&result), Some(yes && result.get("error").is_none())));
    s.messages.push(Message::new("user", format!("TOOL RESULT {}", result)));
    let out = run(core, &mut s, steps);
    save(core, &s);
    out
}

fn run(core: &Arc<Core>, s: &mut Session, mut steps: Vec<Step>) -> Outcome {
    let settings = core.settings();
    if settings.brain.provider == Provider::Off {
        let reply = plain(core, s.messages.last().map(|m| m.content.as_str()).unwrap_or(""), &mut steps);
        s.messages.push(Message::new("assistant", reply.clone()));
        return Outcome { session: s.id.clone(), outcome: "replied".into(), steps, reply, pending: None };
    }
    for _ in 0..MAX_STEPS {
        let mut convo = vec![Message::new("system", system_prompt(&settings))];
        let skip = s.messages.len().saturating_sub(KEEP_MESSAGES);
        convo.extend(s.messages.iter().skip(skip).cloned());
        let answer = match ingod_brain::chat(&settings.brain, &convo) {
            Ok(a) => a,
            Err(e) => {
                let reply = format!("{e:#}");
                steps.push(step("error", reply.clone(), Some(false)));
                return Outcome { session: s.id.clone(), outcome: "brain_trouble".into(), steps, reply, pending: None };
            }
        };
        s.messages.push(Message::new("assistant", answer.clone()));
        let (say, call) = parse(&answer);
        if !say.is_empty() && call.is_some() {
            steps.push(step("say", say.clone(), None));
        }
        let Some(call) = call else {
            return Outcome { session: s.id.clone(), outcome: "replied".into(), steps, reply: say, pending: None };
        };
        if needs_approval(core, &call) && !s.autopilot {
            s.pending = Some(call.clone());
            let reply = format!("{}\n{}", say, describe(&call)).trim().to_string();
            return Outcome { session: s.id.clone(), outcome: "approval".into(), steps, reply, pending: Some(call) };
        }
        steps.push(step("tool", describe(&call), None));
        let result = tool(core, &call).unwrap_or_else(|e| json!({ "error": format!("{e:#}") }));
        steps.push(step("result", short(&result), Some(result.get("error").is_none())));
        s.messages.push(Message::new("user", format!("TOOL RESULT {}", result)));
    }
    let reply = "หยุดไว้ก่อน: ทำครบ 8 ขั้นแล้ว พิมพ์ \"ทำต่อ\" ถ้าต้องการ · Paused after 8 steps; say \"continue\".".to_string();
    Outcome { session: s.id.clone(), outcome: "stopped".into(), steps, reply, pending: None }
}

fn system_prompt(settings: &crate::settings::Settings) -> String {
    format!(
        r#"You are GODO (โกโด), the assistant inside INGODOCR, an OCR app for Thai, English, Chinese, Japanese and Korean documents on the person's computer.
Answer in the person's language (Thai or English), short and plain.
You act only through these tools. To use one, answer with ONE JSON object and nothing else:
{{"say": "<one short line to the person>", "tool": {{"op": "<name>", ...}}}}
When you are done, answer {{"say": "<your answer>"}} (no tool).
Tools:
- board {{}}: the reading queue and the recent documents (ids, names, pages, unsure lines).
- read_files {{"files": ["C:\\path\\a.pdf"], "merge": false, "to": ["pdf","docx"], "lang": "th"}}: read pictures or PDF files; waits up to 2 minutes. "lang": "th" (Thai+English), "zh-ja" (Chinese+Japanese), "ko" (Korean); leave it out for the settings' language ({lang}). Installed languages: {langs}.
- document {{"id": "<doc id>"}}: the text of a read document (first {DOC_CHARS} characters).
- search {{"query": "<words>"}}: find lines in every document.
- export {{"id": "<doc id>", "to": ["pdf","md","docx","xlsx","txt"]}}: write files into the output folder.
- save_text {{"name": "<file name>", "text": "<content>", "ext": "md"}}: save a new text file (a summary, translation, or table you made) into the output folder. Never overwrites.
- rename {{"id": "<doc id>", "name": "<new name>"}}
- cancel_job {{"job": <number>}}
- delete_document {{"id": "<doc id>"}}: removes INGODOCR's copy (the original and exported files stay).
Rules: never invent text that is not in a document; never change numbers, amounts, ID numbers or names when you correct OCR text; summaries and translations go to save_text as new files.
Output folder: {out}. Default export formats: {fmts}."#,
        out = settings.output,
        fmts = settings.formats.join(", "),
        lang = settings.doc_lang,
        langs = ingod_engine::Lang::ALL
            .iter()
            .filter(|l| ingod_engine::find_pack(**l).is_some())
            .map(|l| l.id())
            .collect::<Vec<_>>()
            .join(", ")
    )
}

/// The "say" text and the tool call of an answer; a reply that is not JSON is plain text.
fn parse(answer: &str) -> (String, Option<Value>) {
    let t = answer.trim();
    let json =
        t.find('{').and_then(|a| t.rfind('}').map(|b| &t[a..=b])).and_then(|s| serde_json::from_str::<Value>(s).ok());
    match json {
        Some(v) if v.is_object() && (v.get("say").is_some() || v.get("tool").is_some()) => {
            let say = v["say"].as_str().unwrap_or("").trim().to_string();
            let call = v.get("tool").filter(|c| c["op"].is_string()).cloned();
            (say, call)
        }
        _ => (t.to_string(), None),
    }
}

fn needs_approval(core: &Core, call: &Value) -> bool {
    match call["op"].as_str().unwrap_or("") {
        "cancel_job" | "delete_document" => true,
        "document" => core.settings().brain.provider == Provider::Chatgpt,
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
fn plain(core: &Arc<Core>, text: &str, steps: &mut Vec<Step>) -> String {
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
    }
}
