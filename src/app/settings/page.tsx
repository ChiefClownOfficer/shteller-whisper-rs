"use client";
import { useEffect, useState } from "react";
import { hasApiKey, saveApiKey } from "@/lib/tauri";
import type { ModelKey } from "@/lib/types";

export default function Settings() {
  const [apiKey, setApiKey] = useState("");
  const [hasKey, setHasKey] = useState(false);
  const [parakeetUrl, setParakeetUrl] = useState(
    "https://whisper.shteller.ru",
  );
  const [whisperUrl, setWhisperUrl] = useState("https://whisper.shteller.ru");
  const [hotkey] = useState("F13");
  const [defaultModel, setDefaultModel] = useState<ModelKey>("parakeet");
  const [saving, setSaving] = useState(false);
  const [savedAt, setSavedAt] = useState<number | null>(null);

  useEffect(() => {
    hasApiKey().then(setHasKey).catch(() => {});
  }, []);

  const onSave = async () => {
    setSaving(true);
    try {
      if (apiKey.trim()) await saveApiKey(apiKey.trim());
      setHasKey(true);
      setApiKey("");
      setSavedAt(Date.now());
    } finally {
      setSaving(false);
    }
  };

  return (
    <main className="h-screen w-screen p-4 text-sm flex flex-col gap-3 bg-[var(--bg-floor)]">
      <header className="drag flex items-center justify-between">
        <h1 className="text-base font-semibold">Settings</h1>
        <a
          href="/"
          className="no-drag opacity-70 hover:opacity-100 transition-opacity duration-320 ease-apple"
        >
          ← Back
        </a>
      </header>

      <label className="flex flex-col gap-1">
        <span className="opacity-80">
          API key{" "}
          {hasKey && <em className="opacity-60 not-italic">(stored)</em>}
        </span>
        <input
          value={apiKey}
          onChange={(e) => setApiKey(e.target.value)}
          placeholder="wsk_..."
          type="password"
          className="bg-white/10 rounded px-2 py-1 outline-none focus:bg-white/15"
        />
      </label>

      <label className="flex flex-col gap-1">
        <span className="opacity-80">Parakeet server URL (8766)</span>
        <input
          value={parakeetUrl}
          onChange={(e) => setParakeetUrl(e.target.value)}
          className="bg-white/10 rounded px-2 py-1 outline-none focus:bg-white/15"
        />
      </label>

      <label className="flex flex-col gap-1">
        <span className="opacity-80">Whisper turbo URL (8765)</span>
        <input
          value={whisperUrl}
          onChange={(e) => setWhisperUrl(e.target.value)}
          className="bg-white/10 rounded px-2 py-1 outline-none focus:bg-white/15"
        />
      </label>

      <label className="flex flex-col gap-1">
        <span className="opacity-80">Hotkey</span>
        <input
          value={hotkey}
          readOnly
          className="bg-white/10 rounded px-2 py-1 opacity-70"
        />
      </label>

      <label className="flex flex-col gap-1">
        <span className="opacity-80">Default model</span>
        <select
          value={defaultModel}
          onChange={(e) => setDefaultModel(e.target.value as ModelKey)}
          className="bg-white/10 rounded px-2 py-1 outline-none"
        >
          <option value="parakeet">Parakeet (fast)</option>
          <option value="whisper-turbo">Whisper turbo (best RU)</option>
        </select>
      </label>

      <div className="flex gap-2 pt-2">
        <button
          onClick={onSave}
          disabled={saving}
          className="px-3 py-1 rounded bg-blue-500/80 hover:bg-blue-500 disabled:opacity-50 transition-colors duration-320 ease-apple"
        >
          {saving ? "Saving..." : "Save"}
        </button>
        {savedAt && (
          <span className="self-center text-xs opacity-60">Saved.</span>
        )}
      </div>
    </main>
  );
}
