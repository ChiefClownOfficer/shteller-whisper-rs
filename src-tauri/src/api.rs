//! Thin reqwest client for Mac Studio whisper backends.
//!
//! - Parakeet (port 8766) accepts X-API-Key: pk_shteller_parakeet_2026 (shared)
//!   plus our user-level X-API-Key forwarding via X-User-API-Key. The hardcoded
//!   server-side check in `parakeet_server.rs` validates ONE shared key; we
//!   send that shared key as auth and our user key separately so E.1 logging
//!   can resolve user_id.
//! - Whisper turbo (port 8765) validates the user's wsk_... key directly.
//! - History (port 8765) uses the user's wsk_... key (or local IP fallback).
use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};

pub const PARAKEET_SHARED_KEY: &str = "pk_shteller_parakeet_2026";

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct TranscribeResult {
    pub text: String,
    pub duration: f64,
    pub processing_time: f64,
    pub model: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct HistoryItem {
    pub text: String,
    pub ts: String,
    pub duration_sec: f64,
    pub language: String,
}

#[derive(Deserialize)]
struct HistoryResp {
    items: Vec<HistoryItem>,
}

#[derive(Deserialize)]
struct ParakeetResp {
    text: String,
    duration_audio_sec: f64,
    duration_processing_ms: u64,
}

#[derive(Deserialize)]
struct WhisperResp {
    text: String,
    duration: f64,
    processing_time: f64,
    model: Option<String>,
}

fn make_client() -> Result<reqwest::Client> {
    reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(120))
        .user_agent(concat!(
            "shteller-whisper-rs/",
            env!("CARGO_PKG_VERSION")
        ))
        .build()
        .map_err(|e| anyhow!("client build: {}", e))
}

pub async fn transcribe(
    base_url: &str,
    user_api_key: &str,
    model: &str, // "parakeet" | "whisper-turbo"
    wav_bytes: Vec<u8>,
) -> Result<TranscribeResult> {
    let url = format!("{}/transcribe", base_url.trim_end_matches('/'));
    let part = reqwest::multipart::Part::bytes(wav_bytes)
        .file_name("audio.wav")
        .mime_str("audio/wav")?;
    let form = reqwest::multipart::Form::new().part("file", part);

    let client = make_client()?;
    let mut req = client
        .post(&url)
        .header("X-Client-Version", env!("CARGO_PKG_VERSION"))
        .header("X-Source-Bot", "desktop_client_rs");

    if model == "parakeet" {
        // Parakeet server validates only the shared key. Send shared as
        // X-API-Key (auth), forward user key as X-User-API-Key for logging.
        req = req.header("X-API-Key", PARAKEET_SHARED_KEY);
        if !user_api_key.is_empty() {
            req = req.header("X-User-API-Key", user_api_key);
        }
    } else {
        // faster-whisper validates the user key directly.
        if !user_api_key.is_empty() {
            req = req.header("X-API-Key", user_api_key);
        }
    }

    let resp = req
        .multipart(form)
        .send()
        .await
        .map_err(|e| anyhow!("send: {}", e))?;

    let status = resp.status();
    if !status.is_success() {
        let body = resp.text().await.unwrap_or_default();
        return Err(anyhow!("HTTP {}: {}", status, body));
    }

    if model == "parakeet" {
        let r: ParakeetResp = resp.json().await.map_err(|e| anyhow!("json: {}", e))?;
        Ok(TranscribeResult {
            text: r.text,
            duration: r.duration_audio_sec,
            processing_time: r.duration_processing_ms as f64 / 1000.0,
            model: "parakeet-tdt-0.6b-v3-int8".to_string(),
        })
    } else {
        let r: WhisperResp = resp.json().await.map_err(|e| anyhow!("json: {}", e))?;
        Ok(TranscribeResult {
            text: r.text,
            duration: r.duration,
            processing_time: r.processing_time,
            model: r.model.unwrap_or_else(|| "fw-large-v3-turbo".to_string()),
        })
    }
}

pub async fn history(
    base_url: &str,
    user_api_key: &str,
    limit: u32,
) -> Result<Vec<HistoryItem>> {
    let url = format!(
        "{}/history?limit={}",
        base_url.trim_end_matches('/'),
        limit
    );
    let client = make_client()?;
    let mut req = client.get(&url);
    if !user_api_key.is_empty() {
        req = req.header("X-API-Key", user_api_key);
    }
    let resp = req.send().await.map_err(|e| anyhow!("send: {}", e))?;
    let status = resp.status();
    if !status.is_success() {
        let body = resp.text().await.unwrap_or_default();
        return Err(anyhow!("HTTP {}: {}", status, body));
    }
    let h: HistoryResp = resp.json().await.map_err(|e| anyhow!("json: {}", e))?;
    Ok(h.items)
}
