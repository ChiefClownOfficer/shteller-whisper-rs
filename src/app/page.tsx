"use client";
import { useEffect, useRef, useState } from "react";
import {
  loadHistory,
  onHotkey,
  startRecording,
  stopAndTranscribe,
} from "@/lib/tauri";
import type { HistoryItem, ModelKey, Status } from "@/lib/types";

export default function Home() {
  const [status, setStatus] = useState<Status>("ready");
  const [text, setText] = useState("");
  const [model, setModel] = useState<ModelKey>("parakeet");
  const [history, setHistory] = useState<HistoryItem[]>([]);
  const [idx, setIdx] = useState(-1); // -1 = current capture, 0..n = history index
  const recordingRef = useRef(false);

  useEffect(() => {
    loadHistory(50)
      .then((items) => setHistory(items))
      .catch(() => {});

    const unPromise = onHotkey(async () => {
      if (recordingRef.current) {
        recordingRef.current = false;
        setStatus("transcribing");
        try {
          const res = await stopAndTranscribe(model);
          setText(res.text);
          setIdx(-1);
          setStatus("ready");
          loadHistory(50).then(setHistory).catch(() => {});
        } catch (e) {
          setStatus("error");
          setText(String(e));
        }
      } else {
        recordingRef.current = true;
        setStatus("recording");
        try {
          await startRecording();
        } catch (e) {
          recordingRef.current = false;
          setStatus("error");
          setText(String(e));
        }
      }
    });
    return () => {
      unPromise.then((fn) => fn()).catch(() => {});
    };
  }, [model]);

  const showText = idx >= 0 && idx < history.length ? history[idx].text : text;

  const dotClass =
    status === "recording"
      ? "w-2.5 h-2.5 rounded-full bg-red-500 dot-rec"
      : status === "transcribing"
        ? "w-2.5 h-2.5 rounded-full bg-yellow-400 dot-rec"
        : status === "error"
          ? "w-2.5 h-2.5 rounded-full bg-orange-500"
          : "w-2.5 h-2.5 rounded-full bg-green-400";

  const statusLabel =
    status === "recording"
      ? "REC"
      : status === "transcribing"
        ? "Transcribing..."
        : status === "error"
          ? "Error"
          : "Ready";

  return (
    <main className="h-screen w-screen flex flex-col p-3 gap-2 bg-[var(--bg-floor)]">
      <header className="drag flex items-center justify-between text-xs opacity-90 px-1">
        <div className="flex items-center gap-2">
          <span className={dotClass} />
          <span>{statusLabel}</span>
        </div>
        <div className="flex items-center gap-2 no-drag">
          <a
            href="/settings"
            title="Settings"
            className="opacity-60 hover:opacity-100 transition-opacity duration-320 ease-apple"
          >
            ⚙
          </a>
          <span className="opacity-60">Shteller Whisper</span>
        </div>
      </header>

      <textarea
        readOnly
        value={showText}
        placeholder="Press F13 to record..."
        className="glass-card no-drag flex-1 resize-none p-3 text-sm outline-none placeholder:opacity-50"
      />

      <footer className="no-drag flex items-center justify-between text-xs px-1">
        <div className="flex items-center gap-2">
          <button
            disabled={history.length === 0 || idx >= history.length - 1}
            onClick={() => setIdx((i) => Math.min(history.length - 1, i + 1))}
            className="px-2 py-0.5 rounded bg-white/10 hover:bg-white/20 disabled:opacity-30 transition-colors duration-320 ease-apple"
            aria-label="Older"
          >
            ◀
          </button>
          <span className="opacity-80 tabular-nums">
            {history.length === 0 ? "0/0" : `${idx + 1}/${history.length}`}
          </span>
          <button
            disabled={idx <= -1}
            onClick={() => setIdx((i) => Math.max(-1, i - 1))}
            className="px-2 py-0.5 rounded bg-white/10 hover:bg-white/20 disabled:opacity-30 transition-colors duration-320 ease-apple"
            aria-label="Newer"
          >
            ▶
          </button>
        </div>
        <select
          value={model}
          onChange={(e) => setModel(e.target.value as ModelKey)}
          className="bg-white/10 rounded px-2 py-0.5 outline-none"
        >
          <option value="parakeet">Parakeet</option>
          <option value="whisper-turbo">Whisper turbo</option>
        </select>
      </footer>
    </main>
  );
}
