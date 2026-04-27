export type TranscribeResult = {
  text: string;
  duration: number;
  processing_time: number;
  model: string;
};

export type HistoryItem = {
  text: string;
  ts: string;
  duration_sec: number;
  language: string;
};

export type Status = "ready" | "recording" | "transcribing" | "error";
export type ModelKey = "parakeet" | "whisper-turbo";
