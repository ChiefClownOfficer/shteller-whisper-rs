//! Tauri command handlers — bridge between TS front-end and Rust core.
use crate::api::{self, HistoryItem, TranscribeResult};
use crate::audio::Recorder;
use crate::keychain;
use parking_lot::Mutex;
use std::sync::Arc;

pub struct AppState {
    pub recorder: Arc<Mutex<Recorder>>,
    pub parakeet_url: Arc<Mutex<String>>,
    pub whisper_url: Arc<Mutex<String>>,
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

impl AppState {
    pub fn new() -> Self {
        Self {
            recorder: Arc::new(Mutex::new(Recorder::new())),
            parakeet_url: Arc::new(Mutex::new("https://whisper.shteller.ru".into())),
            whisper_url: Arc::new(Mutex::new("https://whisper.shteller.ru".into())),
        }
    }
}

#[tauri::command]
pub fn start_recording(state: tauri::State<'_, AppState>) -> Result<(), String> {
    state.recorder.lock().start().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn stop_and_transcribe(
    state: tauri::State<'_, AppState>,
    model: String,
) -> Result<TranscribeResult, String> {
    let wav = state
        .recorder
        .lock()
        .stop_to_wav_bytes()
        .map_err(|e| e.to_string())?;
    let api_key = keychain::load_api_key().unwrap_or_default();
    let url = if model == "parakeet" {
        state.parakeet_url.lock().clone()
    } else {
        state.whisper_url.lock().clone()
    };
    api::transcribe(&url, &api_key, &model, wav)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn load_history(
    state: tauri::State<'_, AppState>,
    limit: u32,
) -> Result<Vec<HistoryItem>, String> {
    let url = state.whisper_url.lock().clone();
    let api_key = keychain::load_api_key().unwrap_or_default();
    api::history(&url, &api_key, limit)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_api_key(value: String) -> Result<(), String> {
    keychain::save_api_key(&value).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn has_api_key() -> bool {
    keychain::load_api_key().is_some()
}

#[tauri::command]
pub fn set_parakeet_url(state: tauri::State<'_, AppState>, url: String) {
    *state.parakeet_url.lock() = url;
}

#[tauri::command]
pub fn set_whisper_url(state: tauri::State<'_, AppState>, url: String) {
    *state.whisper_url.lock() = url;
}
