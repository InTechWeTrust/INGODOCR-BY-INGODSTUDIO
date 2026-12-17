// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! A local OpenAI-compatible server: GET /models, POST /chat/completions. Only loopback addresses are accepted,
//! so documents' text never leaves the computer through this path.

use crate::{Message, Settings, text_of};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::time::Duration;

fn base(url: &str) -> Result<String> {
    let url = url.trim().trim_end_matches('/');
    let host = url.strip_prefix("http://").or_else(|| url.strip_prefix("https://")).unwrap_or("");
    let host = host.split(['/', ':']).next().unwrap_or("");
    ensure!(
        matches!(host, "127.0.0.1" | "localhost" | "[::1]"),
        "The local brain must be on this computer (127.0.0.1 or localhost)"
    );
    Ok(url.to_string())
}

fn client(seconds: u64) -> Result<reqwest::blocking::Client> {
    Ok(ingod_net::client().timeout(Duration::from_secs(seconds)).no_proxy().build()?)
}

pub fn models(url: &str) -> Result<Vec<String>> {
    let url = base(url)?;
    let r = client(4)?.get(format!("{url}/models")).send().context("No local brain answers at that address")?;
    ensure!(r.status().is_success(), "The local brain answered {}", r.status());
    let v: Value = r.json().context("Unreadable model list")?;
    Ok(v["data"].as_array().into_iter().flatten().map(|m| text_of(&m["id"])).filter(|s| !s.is_empty()).collect())
}

pub fn chat(settings: &Settings, messages: &[Message]) -> Result<String> {
    let url = base(&settings.local_url)?;
    let model = if settings.local_model.trim().is_empty() {
        models(&url)?
            .into_iter()
            .find(|m| chat_model(m))
            .context("The local brain lists no chat model; pick one in Settings")?
    } else {
        settings.local_model.trim().to_string()
    };
    let body = json!({ "model": model, "messages": messages, "temperature": 0.2, "stream": false });
    let r = client(300)?
        .post(format!("{url}/chat/completions"))
        .json(&body)
        .send()
        .context("The local brain did not answer")?;
    if !r.status().is_success() {
        let detail: String = r.text().unwrap_or_default().chars().take(300).collect();
        bail!("The local brain refused the request: {detail}");
    }
    let v: Value = r.json().context("Unreadable answer from the local brain")?;
    let text = text_of(&v["choices"][0]["message"]["content"]);
    ensure!(!text.is_empty(), "Empty answer from the local brain");
    Ok(text)
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_loopback() {
        assert!(super::base("http://127.0.0.1:1234/v1/").is_ok());
        assert!(super::base("http://localhost:11434/v1").is_ok());
        assert!(super::base("http://example.com/v1").is_err());
        assert!(super::base("http://127.0.0.1.evil.com/v1").is_err());
    }
}

/// Whether a listed id looks like a chat model (servers also list embedders, speech and picture engines).
pub fn chat_model(id: &str) -> bool {
    let id = id.to_ascii_lowercase();
    !["embed", "tts", "whisper", "asr", "tela", "comfy", "hold", "image", "video", "rerank"]
        .iter()
        .any(|w| id.contains(w))
}
