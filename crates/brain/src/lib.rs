// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! GODO's brain, chosen by the person (never on by itself): a local OpenAI-compatible server (LM Studio,
//! llama-server, llama-swap, Ollama's /v1) or their own ChatGPT plan signed in on this computer.
//! INGODOCR's OCR never needs the brain; it only powers GODO's conversation.

pub mod chatgpt;
pub mod local;

use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Provider {
    /// No brain: GODO still answers simple commands (see the app's godo module).
    #[default]
    Off,
    Local,
    Chatgpt,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub provider: Provider,
    /// Base URL of a local OpenAI-compatible server, ending in /v1.
    pub local_url: String,
    /// Blank: the server's first model.
    pub local_model: String,
    /// Blank: the account's first model.
    pub chatgpt_model: String,
    /// low, medium or high.
    pub effort: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            provider: Provider::Off,
            local_url: "http://127.0.0.1:1234/v1".into(),
            local_model: String::new(),
            chatgpt_model: String::new(),
            effort: "low".into(),
        }
    }
}

/// One chat message: role "system", "user" or "assistant".
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Message {
    pub role: String,
    pub content: String,
}

impl Message {
    pub fn new(role: &str, content: impl Into<String>) -> Self {
        Self { role: role.into(), content: content.into() }
    }
}

/// The reply text to a conversation (first message may be the system prompt).
pub fn chat(settings: &Settings, messages: &[Message]) -> Result<String> {
    match settings.provider {
        Provider::Off => anyhow::bail!("No brain is chosen. Pick one in Settings → GODO's brain."),
        Provider::Local => local::chat(settings, messages),
        Provider::Chatgpt => chatgpt::chat(settings, messages),
    }
}

/// Models the chosen brain offers (ids).
pub fn models(settings: &Settings) -> Result<Vec<String>> {
    match settings.provider {
        Provider::Off => Ok(Vec::new()),
        Provider::Local => local::models(&settings.local_url),
        Provider::Chatgpt => chatgpt::models(),
    }
}

/// Is a local server answering at `url`? (Used for the one-time "a brain was found" notice.)
pub fn local_available(url: &str) -> bool {
    local::models(url).is_ok_and(|m| !m.is_empty())
}

/// Where the ChatGPT sign-in is kept (set once by the app: its own data folder).
pub fn set_home(dir: PathBuf) {
    chatgpt::set_home(dir);
}

pub(crate) fn text_of(v: &Value) -> String {
    v.as_str().unwrap_or("").trim().to_string()
}
