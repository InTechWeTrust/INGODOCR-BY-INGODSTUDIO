// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! The person's ChatGPT plan as GODO's brain: OpenAI's device sign-in (a link and a one-time code), then text
//! requests to the Codex backend of their own plan. Ported from INGODVDO's `crates/director/src/chatgpt.rs`
//! (INGODVDO 1.7.0, commit 43e1f89): same sign-in and token handling; conversation input instead of a brief;
//! no picture generation. Tokens are kept in INGODOCR's data folder (Codex's auth.json shape), sent only to
//! auth.openai.com and chatgpt.com, never logged or shown.

use crate::{Message, Settings, text_of};
use anyhow::{Context, Result, bail, ensure};
use base64::Engine;
use serde_json::{Value, json};
use std::{
    path::PathBuf,
    sync::{Mutex, OnceLock},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const ISSUER: &str = "https://auth.openai.com";
const CLIENT_ID: &str = "app_EMoamEEZ73f0CkXaXp7hrann";
const TOKEN_URL: &str = "https://auth.openai.com/oauth/token";
const BACKEND: &str = "https://chatgpt.com/backend-api/codex";
const CATALOG_VERSIONS: [&str; 2] = ["99.0.0", "0.0.0"];
const REFRESH_SKEW: u64 = 120;
const LOGIN_SECONDS: u64 = 15 * 60;

/// One writer of auth.json at a time (refresh tokens are single use).
static AUTH: Mutex<()> = Mutex::new(());
static HOME: OnceLock<PathBuf> = OnceLock::new();

pub fn set_home(dir: PathBuf) {
    let _ = HOME.set(dir);
}

fn auth_file() -> Result<PathBuf> {
    let home = HOME.get().context("The app has not set the sign-in folder")?;
    std::fs::create_dir_all(home)?;
    Ok(home.join("auth.json"))
}

fn http(timeout: Duration) -> Result<reqwest::blocking::Client> {
    Ok(ingod_net::client().timeout(timeout).redirect(reqwest::redirect::Policy::none()).build()?)
}

/// A one-time sign-in code and where to enter it.
#[derive(Clone, Debug, serde::Serialize)]
pub struct DeviceCode {
    pub url: String,
    pub code: String,
}

#[derive(Clone, Debug, PartialEq)]
struct Tokens {
    id_token: String,
    access_token: String,
    refresh_token: String,
    account_id: String,
}

fn read_tokens() -> Result<Option<Tokens>> {
    let Ok(text) = std::fs::read_to_string(auth_file()?) else {
        return Ok(None);
    };
    let auth: Value = serde_json::from_str(&text).context("The saved ChatGPT sign-in is unreadable")?;
    let t = &auth["tokens"];
    let found = Tokens {
        id_token: text_of(&t["id_token"]),
        access_token: text_of(&t["access_token"]),
        refresh_token: text_of(&t["refresh_token"]),
        account_id: text_of(&t["account_id"]),
    };
    Ok((!found.access_token.is_empty() && !found.refresh_token.is_empty()).then_some(found))
}

fn write_tokens(tokens: &Tokens) -> Result<()> {
    let file = auth_file()?;
    let body = json!({
        "auth_mode": "chatgpt",
        "OPENAI_API_KEY": null,
        "tokens": {
            "id_token": tokens.id_token,
            "access_token": tokens.access_token,
            "refresh_token": tokens.refresh_token,
            "account_id": tokens.account_id,
        },
        "last_refresh_unix": now(),
    });
    let temporary = file.with_extension("json.tmp");
    std::fs::write(&temporary, serde_json::to_vec_pretty(&body)?)?;
    std::fs::rename(&temporary, &file).context("Cannot save the ChatGPT sign-in")?;
    Ok(())
}

/// Claims of a JWT, unverified: only the account id, the expiry and what to show.
fn claims(jwt: &str) -> Value {
    jwt.split('.')
        .nth(1)
        .and_then(|p| base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(p.trim_end_matches('=')).ok())
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or(Value::Null)
}

fn account_id(access_token: &str, id_token: &str) -> String {
    [access_token, id_token]
        .iter()
        .find_map(|jwt| claims(jwt)["https://api.openai.com/auth"]["chatgpt_account_id"].as_str().map(str::to_owned))
        .unwrap_or_default()
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn expiring(access_token: &str) -> bool {
    claims(access_token)["exp"].as_u64().is_none_or(|exp| exp <= now() + REFRESH_SKEW)
}

pub fn signed_in() -> bool {
    read_tokens().is_ok_and(|t| t.is_some())
}

/// E-mail and plan of the connected account, for the screen only.
pub fn identity() -> Option<(String, String)> {
    read_tokens().ok().flatten().map(|t| {
        let id = claims(&t.id_token);
        (text_of(&id["email"]), text_of(&id["https://api.openai.com/auth"]["chatgpt_plan_type"]))
    })
}

pub fn logout() -> Result<()> {
    let _lock = AUTH.lock().map_err(|_| anyhow::anyhow!("Sign-in store busy"))?;
    let file = auth_file()?;
    if file.exists() {
        std::fs::remove_file(&file).context("Cannot remove the saved ChatGPT sign-in")?;
    }
    Ok(())
}

/// Device sign-in: ask OpenAI for a one-time code, hand the link and code to `on_code`, wait while the person
/// signs in and enters it, then exchange the authorization code for tokens and save them.
pub fn device_login(mut on_code: impl FnMut(&DeviceCode), mut cancelled: impl FnMut() -> bool) -> Result<()> {
    let client = http(Duration::from_secs(20))?;
    let mut response = None;
    for attempt in 0..4u32 {
        let sent = client
            .post(format!("{ISSUER}/api/accounts/deviceauth/usercode"))
            .json(&json!({"client_id": CLIENT_ID}))
            .send()
            .context("Cannot reach auth.openai.com")?;
        if sent.status().as_u16() != 429 || attempt == 3 {
            response = Some(sent);
            break;
        }
        std::thread::sleep(Duration::from_secs(2u64 << attempt));
    }
    let response = response.context("No answer from auth.openai.com")?;
    ensure!(
        response.status().as_u16() != 429,
        "OpenAI is limiting sign-in requests right now. Wait a few minutes and connect again."
    );
    ensure!(response.status().is_success(), "OpenAI refused the sign-in request ({})", response.status());
    let device: Value = response.json().context("Unreadable answer from auth.openai.com")?;
    let user_code = device["user_code"].as_str().or(device["usercode"].as_str()).unwrap_or("").to_owned();
    let device_auth_id = text_of(&device["device_auth_id"]);
    ensure!(!user_code.is_empty() && !device_auth_id.is_empty(), "OpenAI gave no sign-in code");
    let interval = device["interval"]
        .as_u64()
        .or_else(|| device["interval"].as_str().and_then(|s| s.parse().ok()))
        .unwrap_or(5)
        .clamp(3, 30);
    on_code(&DeviceCode { url: format!("{ISSUER}/codex/device"), code: user_code.clone() });
    let started = Instant::now();
    let mut blips = 0;
    let code = loop {
        let wake = Instant::now() + Duration::from_secs(interval);
        while Instant::now() < wake {
            if cancelled() {
                bail!("Sign-in cancelled");
            }
            std::thread::sleep(Duration::from_millis(200));
        }
        ensure!(
            started.elapsed() < Duration::from_secs(LOGIN_SECONDS),
            "The code expired after 15 minutes. Connect again for a new code."
        );
        let poll = match client
            .post(format!("{ISSUER}/api/accounts/deviceauth/token"))
            .json(&json!({"device_auth_id": device_auth_id, "user_code": user_code}))
            .send()
        {
            Ok(p) => p,
            Err(_) if blips < 6 => {
                blips += 1;
                continue;
            }
            Err(e) => return Err(e).context("Lost the connection to auth.openai.com"),
        };
        blips = 0;
        match poll.status().as_u16() {
            200 => {
                break poll.json::<Value>().context("Unreadable answer from auth.openai.com")?;
            }
            403 | 404 => continue,
            status => bail!("OpenAI stopped the sign-in ({status}). Connect again."),
        }
    };
    let authorization = code["authorization_code"].as_str().unwrap_or("");
    let verifier = code["code_verifier"].as_str().unwrap_or("");
    ensure!(!authorization.is_empty() && !verifier.is_empty(), "OpenAI did not finish the sign-in");
    let redirect = format!("{ISSUER}/deviceauth/callback");
    let exchange = client
        .post(TOKEN_URL)
        .form(&[
            ("grant_type", "authorization_code"),
            ("code", authorization),
            ("redirect_uri", redirect.as_str()),
            ("client_id", CLIENT_ID),
            ("code_verifier", verifier),
        ])
        .send()
        .context("Cannot reach auth.openai.com")?;
    ensure!(exchange.status().is_success(), "OpenAI did not accept the sign-in ({})", exchange.status());
    let tokens: Value = exchange.json().context("Unreadable tokens from auth.openai.com")?;
    let access_token = text_of(&tokens["access_token"]);
    let refresh_token = text_of(&tokens["refresh_token"]);
    let id_token = text_of(&tokens["id_token"]);
    ensure!(!access_token.is_empty() && !refresh_token.is_empty(), "OpenAI gave no tokens");
    let _lock = AUTH.lock().map_err(|_| anyhow::anyhow!("Sign-in store busy"))?;
    write_tokens(&Tokens { account_id: account_id(&access_token, &id_token), id_token, access_token, refresh_token })
}

fn access(force: bool) -> Result<Tokens> {
    let _lock = AUTH.lock().map_err(|_| anyhow::anyhow!("Sign-in store busy"))?;
    let tokens = read_tokens()?.context("Connect a ChatGPT account in Settings → GODO's brain first")?;
    if !force && !expiring(&tokens.access_token) {
        return Ok(tokens);
    }
    let response = http(Duration::from_secs(20))?
        .post(TOKEN_URL)
        .form(&[
            ("grant_type", "refresh_token"),
            ("refresh_token", tokens.refresh_token.as_str()),
            ("client_id", CLIENT_ID),
        ])
        .send()
        .context("Cannot reach auth.openai.com")?;
    ensure!(response.status().as_u16() != 429, "OpenAI is limiting requests right now. Try again in a few minutes.");
    ensure!(
        response.status().is_success(),
        "The ChatGPT sign-in has expired. Connect the account again in Settings → GODO's brain."
    );
    let fresh: Value = response.json().context("Unreadable tokens from auth.openai.com")?;
    let access_token = text_of(&fresh["access_token"]);
    ensure!(!access_token.is_empty(), "OpenAI gave no access token");
    let mut next = tokens.clone();
    if let Some(id) = fresh["id_token"].as_str().filter(|s| !s.is_empty()) {
        next.id_token = id.to_owned();
    }
    if let Some(refresh) = fresh["refresh_token"].as_str().filter(|s| !s.is_empty()) {
        next.refresh_token = refresh.to_owned();
    }
    let id = account_id(&access_token, &next.id_token);
    if !id.is_empty() {
        next.account_id = id;
    }
    next.access_token = access_token;
    write_tokens(&next)?;
    Ok(next)
}

fn headers(request: reqwest::blocking::RequestBuilder, tokens: &Tokens) -> reqwest::blocking::RequestBuilder {
    let mut request = request.bearer_auth(&tokens.access_token).header("originator", "ingodocr");
    let account = if tokens.account_id.is_empty() {
        account_id(&tokens.access_token, &tokens.id_token)
    } else {
        tokens.account_id.clone()
    };
    if !account.is_empty() {
        request = request.header("ChatGPT-Account-ID", account);
    }
    let auth = claims(&tokens.access_token)["https://api.openai.com/auth"].clone();
    if let Some(r) = auth["chatgpt_data_residency"]
        .as_str()
        .or(auth["chatgpt_compute_residency"].as_str())
        .filter(|s| !s.trim().is_empty())
    {
        request = request.header("x-openai-internal-codex-residency", r.trim());
    }
    request
}

fn send(build: impl Fn() -> reqwest::blocking::RequestBuilder) -> Result<reqwest::blocking::Response> {
    let tokens = access(false)?;
    let response = headers(build(), &tokens).send().context("Cannot reach chatgpt.com")?;
    if response.status().as_u16() != 401 {
        return Ok(response);
    }
    let tokens = access(true)?;
    headers(build(), &tokens).send().context("Cannot reach chatgpt.com")
}

/// Model ids this account may use, the backend's preferred order.
pub fn models() -> Result<Vec<String>> {
    let client = http(Duration::from_secs(20))?;
    for version in CATALOG_VERSIONS {
        let response = send(|| client.get(format!("{BACKEND}/models?client_version={version}")))?;
        if !response.status().is_success() {
            continue;
        }
        let catalog: Value = serde_json::from_str(&response.text()?).context("Unreadable model list")?;
        let mut list: Vec<(i64, String)> = catalog["models"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|m| {
                m["visibility"]
                    .as_str()
                    .is_none_or(|v| !matches!(v.trim().to_ascii_lowercase().as_str(), "hide" | "hidden"))
            })
            .filter_map(|m| {
                let id = text_of(&m["slug"]);
                (!id.is_empty() && id.len() < 100).then(|| (m["priority"].as_i64().unwrap_or(10_000), id))
            })
            .collect();
        list.sort();
        if !list.is_empty() {
            return Ok(list.into_iter().map(|(_, id)| id).collect());
        }
    }
    bail!("chatgpt.com did not list this account's models. Connect the account again in Settings → GODO's brain.")
}

/// The Responses API body: the system message as instructions, the rest as the conversation.
fn request_body(settings: &Settings, model: &str, messages: &[Message]) -> Value {
    let mut instructions = String::from("You are GODO, the assistant inside INGODOCR.");
    let mut input = Vec::new();
    for m in messages {
        match m.role.as_str() {
            "system" => instructions = m.content.clone(),
            role => {
                let kind = if role == "assistant" { "output_text" } else { "input_text" };
                let role = if role == "assistant" { "assistant" } else { "user" };
                input.push(json!({"type": "message", "role": role, "content": [{"type": kind, "text": m.content}]}));
            }
        }
    }
    let effort =
        if matches!(settings.effort.as_str(), "low" | "medium" | "high") { settings.effort.as_str() } else { "low" };
    json!({
        "model": model,
        "instructions": instructions,
        "input": input,
        "reasoning": {"effort": effort},
        "store": false,
        "stream": true,
        "tools": [],
        "parallel_tool_calls": false,
    })
}

/// The reply text from the backend's event stream.
fn parse_stream(body: &str) -> Result<String> {
    let mut deltas = String::new();
    let mut done = None;
    for line in body.lines() {
        let Some(data) = line.strip_prefix("data:").map(str::trim) else {
            continue;
        };
        let Ok(event) = serde_json::from_str::<Value>(data) else {
            continue;
        };
        match event["type"].as_str().unwrap_or("") {
            "response.output_text.delta" => deltas.push_str(event["delta"].as_str().unwrap_or("")),
            "response.completed" | "response.done" => {
                let text: String = event["response"]["output"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|i| i["type"] == "message")
                    .flat_map(|i| i["content"].as_array().cloned().unwrap_or_default())
                    .filter(|p| p["type"] == "output_text")
                    .filter_map(|p| p["text"].as_str().map(str::to_owned))
                    .collect();
                done = Some(text);
            }
            "response.failed" | "error" | "response.error" => {
                let message = event["response"]["error"]["message"]
                    .as_str()
                    .or(event["error"]["message"].as_str())
                    .unwrap_or("the model stopped");
                bail!("ChatGPT could not answer: {}", message.chars().take(300).collect::<String>());
            }
            _ => {}
        }
    }
    let text = done.filter(|t| !t.trim().is_empty()).unwrap_or(deltas).trim().to_owned();
    ensure!(!text.is_empty(), "Empty answer from ChatGPT");
    Ok(text)
}

pub fn chat(settings: &Settings, messages: &[Message]) -> Result<String> {
    let model = if settings.chatgpt_model.trim().is_empty() {
        models()?.into_iter().next().context("This ChatGPT account lists no models")?
    } else {
        settings.chatgpt_model.trim().to_string()
    };
    let body = request_body(settings, &model, messages);
    let client = http(Duration::from_secs(600))?;
    let response =
        send(|| client.post(format!("{BACKEND}/responses")).header("Accept", "text/event-stream").json(&body))?;
    let status = response.status().as_u16();
    match status {
        200..=299 => {}
        429 => bail!("ChatGPT usage limit reached for now. Wait, or pick a lighter model."),
        401 | 403 => bail!("The ChatGPT sign-in was refused. Connect the account again in Settings → GODO's brain."),
        _ => {
            let detail: String = response.text().unwrap_or_default().chars().take(300).collect();
            bail!("chatgpt.com answered {status}: {detail}");
        }
    }
    use std::io::Read;
    let mut text = String::new();
    response.take(16 * 1024 * 1024).read_to_string(&mut text)?;
    parse_stream(&text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stream_and_body() {
        let s = "data: {\"type\":\"response.output_text.delta\",\"delta\":\"สวัส\"}\ndata: {\"type\":\"response.output_text.delta\",\"delta\":\"ดี\"}\n";
        assert_eq!(parse_stream(s).unwrap(), "สวัสดี");
        let msgs = [Message::new("system", "rules"), Message::new("user", "hi"), Message::new("assistant", "yo")];
        let b = request_body(&Settings::default(), "m", &msgs);
        assert_eq!(b["instructions"], "rules");
        assert_eq!(b["input"][1]["content"][0]["type"], "output_text");
    }
}
