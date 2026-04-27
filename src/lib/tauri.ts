import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { HistoryItem, ModelKey, TranscribeResult } from "./types";

export const startRecording = () => invoke<void>("start_recording");

export const stopAndTranscribe = (model: ModelKey) =>
  invoke<TranscribeResult>("stop_and_transcribe", { model });

export const loadHistory = (limit = 50) =>
  invoke<HistoryItem[]>("load_history", { limit });

export const saveApiKey = (value: string) =>
  invoke<void>("save_api_key", { value });

export const hasApiKey = () => invoke<boolean>("has_api_key");

export const onHotkey = (cb: () => void): Promise<UnlistenFn> =>
  listen("hotkey-pressed", cb);
