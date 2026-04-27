# Shteller Whisper RS — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Ship a brand-new desktop transcription client (Tauri 2 + Next.js + Rust) that lives ALONGSIDE the existing Tkinter Windows client (`whisper-client/shteller_ru_whisper.py` v3.1), shares history via Supabase, and uses the Mac Studio Parakeet TDT Rust server for fast transcription. Additionally, retrofit the running Parakeet server to log every transcription into `whisper_api.transcriptions` (E.1 — multi-user logging, currently only the Python whisper-api logs).

**Architecture:**
- **Phase 1 (E.1):** Add Postgres logging to the actually-running Parakeet HTTP server. Discrepancy with original spec/instructions: spec says edit `~/speechbutton-server/`, but PM2 process `parakeet-server` runs `~/transcribe-rs/target/release/examples/parakeet_server` (axum-based, file: `~/transcribe-rs/examples/parakeet_server.rs`). This plan edits the running file, not the dead `speechbutton-server`. Logging is fire-and-forget via `tokio::spawn` against a `deadpool-postgres` pool; auth resolves user_id by `X-API-Key` (fallback to `DEFAULT_USER_ID` env for local IPs without a key); source string by header (`X-Source-Bot: shteller_ai` → `shteller_ai`, else `desktop_client_rs` for local, else `api_direct` for remote).
- **Phase 2:** Scaffold Tauri 2 + Next.js TS app at `G:\Cursor_projects\SHTELLER_WHISPER_RS\`. Implement Rust commands: `start_recording`, `stop_and_transcribe(model)`, `load_history`, `save_api_key`. F13 global hotkey emits `hotkey-pressed` to the frontend. HTTP client posts WAV multipart to `https://whisper.shteller.ru/transcribe` (Parakeet 8766 by default, faster-whisper 8765 alt) and GETs `/history` from 8765.
- **Phase 3:** Settings panel (API key in OS keychain, server URL, hotkey picker, default-model dropdown, theme), frameless transparent always-on-top window with vibrancy (mac `HudWindow`, win `Acrylic`), Tailwind 4 design tokens, 320 ms cubic-bezier micro-anims.
- **Phase 4:** Build Windows `.msi` + `.exe` locally; if Mac Studio Rust toolchain is reachable, build `.dmg` over SSH. Place desktop shortcut. Init git, push to GitHub `chiefclownofficer/shteller-whisper-rs` and to Gitea `127.0.0.1:3015/chiefclown/shteller-whisper-rs`.

**Tech Stack:** Rust (axum, tokio, tokio-postgres, deadpool-postgres, uuid), Tauri 2, Next.js 16 (App Router) + TypeScript 5 + Tailwind CSS 4, `global-hotkey`, `cpal`, `hound`, `reqwest` (multipart, json), `keyring`, `tauri-plugin-window-vibrancy`. Existing Python whisper-api on Mac Studio (port 8765) is used unchanged for `/history`. Existing Parakeet server (port 8766) is used unchanged for `/transcribe` (only adds logging).

**Verified facts (do not re-discover):**
- PM2 process `parakeet-server` runs binary at `/Users/chiefclown/transcribe-rs/target/release/examples/parakeet_server`. Source: `~/transcribe-rs/examples/parakeet_server.rs`. Hardcoded API key in source: `pk_shteller_parakeet_2026`. Port `8766`.
- Other PM2 process `whisper-api` is the Python FastAPI on `8765`, exposes `/history` and writes to Supabase.
- `~/speechbutton-server/` is a different older `tiny_http`-based prototype, **not currently running** on PM2. Do not edit it for E.1; it would have no effect.
- Supabase: `host=127.0.0.1 port=32768 dbname=postgres user=supabase_admin password=Nh+CBobY9UNRilgXOUdrcDVZ6wKK95zUnUNUZNvRuOE=`. Table `whisper_api.transcriptions` columns:
  - `id uuid PK default gen_random_uuid()`
  - `user_id uuid NULL FK -> whisper_api.users(id)`
  - `source text NOT NULL`
  - `source_bot text`
  - `client_ip inet`
  - `audio_duration_sec real`
  - `processing_time_sec real`
  - `text_length integer`
  - `language text default 'ru'`
  - `created_at timestamptz default now()`
  - `text text`
  - `model_name text`
  - `client_version text`
- Default user UUID for Chief: `6f7cad71-20c0-4972-9613-5d4cf1570536`.
- Test WAV samples on Mac Studio: `~/transcribe-rs/samples/jfk.wav`, `russian.wav`, `german.wav`, etc. (16 kHz mono).
- SSH PATH on macstudio for `cargo`/`pm2`/`docker`/`psql`: must `export PATH=/opt/homebrew/bin:$PATH`. `psql` binary is **not on host**; query Supabase with `docker exec supabase-db psql -U supabase_admin -d postgres -c '...'`.

---

## File Structure

### Phase 1 — Parakeet server logging

- **Modify:** `~/transcribe-rs/examples/parakeet_server.rs` (Mac Studio) — single file. Adds DB pool, `log_transcription` async function, header parsing, `tokio::spawn` after response.
- **Modify:** `~/transcribe-rs/Cargo.toml` (Mac Studio) — add `[dev-dependencies]` for the example: `tokio-postgres`, `deadpool-postgres`, `uuid` (with v4 + serde features). The example already pulls `axum`, `tokio`, `serde`, `hound` from existing deps.
- **No new files** on Mac Studio. PM2 reload via `pm2 restart parakeet-server`.

### Phase 2 — Tauri scaffold

```
G:\Cursor_projects\SHTELLER_WHISPER_RS\
├── docs/
│   └── plans/2026-04-27-whisper-rs-plan.md   (this file)
├── package.json                              (created by create-tauri-app)
├── tsconfig.json
├── next.config.js
├── tailwind.config.ts
├── postcss.config.js
├── README.md                                 (do not create unless asked)
├── src/                                      (Next.js app)
│   ├── app/
│   │   ├── layout.tsx                        (root layout, tailwind import)
│   │   ├── page.tsx                          (main UI: status, text, nav, model dropdown)
│   │   ├── settings/page.tsx                 (settings panel)
│   │   └── globals.css                       (Tailwind + design tokens)
│   ├── lib/
│   │   ├── tauri.ts                          (typed wrappers around invoke/listen)
│   │   ├── tokens.ts                         (Apple HIG design tokens TS export)
│   │   └── types.ts                          (TranscribeResult, HistoryItem types)
│   └── components/
│       ├── StatusDot.tsx                     (Ready/REC/Transcribing dot, pulsing anim)
│       ├── HistoryNav.tsx                    (◀ N/M ▶)
│       ├── ModelDropdown.tsx                 (Parakeet | Whisper turbo)
│       └── GlassCard.tsx                     (reusable glass-effect wrapper)
├── src-tauri/
│   ├── Cargo.toml
│   ├── tauri.conf.json
│   ├── build.rs
│   ├── icons/                                (placeholders from template)
│   └── src/
│       ├── main.rs                           (tauri::Builder, plugins, hotkey setup)
│       ├── audio.rs                          (cpal recorder: start/stop, returns 16k mono i16)
│       ├── api.rs                            (reqwest client: /transcribe, /history)
│       ├── keychain.rs                       (keyring wrapper: get/set api_key)
│       ├── hotkey.rs                         (global-hotkey listener, F13 default)
│       └── commands.rs                       (#[tauri::command] handlers)
└── .gitignore                                (node_modules/, src-tauri/target/, .env)
```

### Phase 3 — Settings + Apple polish

Files reused from Phase 2 plus:
- `src/app/settings/page.tsx` — fully wired form
- `src/components/HotkeyPicker.tsx` — capture-key UI
- `src/lib/settings.ts` — load/save user prefs (Tauri Store plugin)
- Tailwind config additions in `tailwind.config.ts` for tokens

### Phase 4 — Builds & git

- `src-tauri/target/release/bundle/msi/Shteller Whisper_0.1.0_x64_en-US.msi`
- `src-tauri/target/release/bundle/nsis/Shteller Whisper_0.1.0_x64-setup.exe`
- `%USERPROFILE%\Desktop\Shteller Whisper RS.lnk`
- Remotes: `origin` → Gitea, `github` → GitHub.

---

## Phase 1 — speechbutton-server Logging (E.1)

### Task 1.1: Verify current state and capture baseline diff

**Files:** none (read only)

- [ ] **Step 1: Capture current source as backup**

```bash
ssh chiefclown@macstudio 'cp ~/transcribe-rs/examples/parakeet_server.rs ~/transcribe-rs/examples/parakeet_server.rs.bak.before-e1'
```

Expected: no output, exit 0.

- [ ] **Step 2: Confirm running binary path matches edit target**

```bash
ssh chiefclown@macstudio 'export PATH=/opt/homebrew/bin:$PATH; pm2 describe parakeet-server | grep "script path"'
```

Expected output contains: `/Users/chiefclown/transcribe-rs/target/release/examples/parakeet_server`.

If it does not match, STOP and reassess — do not edit the wrong file.

- [ ] **Step 3: Confirm DB reachability from Mac Studio host**

```bash
ssh chiefclown@macstudio 'export PATH=/opt/homebrew/bin:$PATH; docker exec supabase-db psql -U supabase_admin -d postgres -c "SELECT count(*) FROM whisper_api.transcriptions;"'
```

Expected: a numeric count, no errors.

### Task 1.2: Add deps to Cargo.toml

**Files:**
- Modify: `~/transcribe-rs/Cargo.toml` (Mac Studio)

- [ ] **Step 1: Inspect current `[dev-dependencies]` block**

```bash
ssh chiefclown@macstudio 'grep -n "dev-dependencies" ~/transcribe-rs/Cargo.toml; sed -n "1,80p" ~/transcribe-rs/Cargo.toml'
```

Note where existing `axum`, `tokio`, `hound` are declared (likely under `[dev-dependencies]` since `parakeet_server` is an example). If missing, add them.

- [ ] **Step 2: Append new deps under `[dev-dependencies]`**

Use `ssh ... "cat >> ..."` or sed. The block (idempotent — check before appending):

```toml
# Added for E.1 transcription logging
tokio-postgres = "0.7"
deadpool-postgres = "0.14"
uuid = { version = "1", features = ["v4", "serde"] }
chrono = "0.4"
```

Command:

```bash
ssh chiefclown@macstudio 'grep -q "deadpool-postgres" ~/transcribe-rs/Cargo.toml || cat >> ~/transcribe-rs/Cargo.toml <<'\''EOF'\''

# Added for E.1 transcription logging (parakeet_server example)
tokio-postgres = "0.7"
deadpool-postgres = "0.14"
uuid = { version = "1", features = ["v4", "serde"] }
chrono = "0.4"
EOF'
```

- [ ] **Step 3: Verify additions**

```bash
ssh chiefclown@macstudio 'tail -10 ~/transcribe-rs/Cargo.toml'
```

Expected: lines from step 2 visible.

### Task 1.3: Implement `log_transcription` in the example

**Files:**
- Modify: `~/transcribe-rs/examples/parakeet_server.rs`

- [ ] **Step 1: Add new imports and module-level constants near the top of the file**

After existing `use` block, insert:

```rust
use deadpool_postgres::{Config as PgConfig, Pool, Runtime};
use tokio_postgres::NoTls;
use uuid::Uuid;
use std::env;

// E.1: DB logging constants
const DB_HOST: &str = "127.0.0.1";
const DB_PORT: u16 = 32768;
const DB_NAME: &str = "postgres";
const DB_USER: &str = "supabase_admin";
const DB_PASSWORD: &str = "Nh+CBobY9UNRilgXOUdrcDVZ6wKK95zUnUNUZNvRuOE=";
const DEFAULT_USER_ID_FALLBACK: &str = "6f7cad71-20c0-4972-9613-5d4cf1570536";
const MODEL_NAME: &str = "parakeet-tdt-0.6b-v3-int8";
```

- [ ] **Step 2: Extend `AppState` to hold a `Pool`**

Replace:

```rust
struct AppState {
    model: Mutex<ParakeetModel>,
}
```

with:

```rust
struct AppState {
    model: Mutex<ParakeetModel>,
    db: Option<Pool>,
}
```

- [ ] **Step 3: Add `build_db_pool()` and `is_local_ip()` helpers**

Insert above `async fn health()`:

```rust
fn build_db_pool() -> Option<Pool> {
    let mut cfg = PgConfig::new();
    cfg.host = Some(DB_HOST.to_string());
    cfg.port = Some(DB_PORT);
    cfg.dbname = Some(DB_NAME.to_string());
    cfg.user = Some(DB_USER.to_string());
    cfg.password = Some(DB_PASSWORD.to_string());
    cfg.pool = Some(deadpool_postgres::PoolConfig::new(2));
    match cfg.create_pool(Some(Runtime::Tokio1), NoTls) {
        Ok(pool) => {
            println!("[E.1] DB pool initialised (deadpool-postgres, max=2)");
            Some(pool)
        }
        Err(e) => {
            eprintln!("[E.1] Failed to create DB pool: {} — logging disabled", e);
            None
        }
    }
}

fn is_local_ip(ip: &str) -> bool {
    ip.starts_with("127.")
        || ip.starts_with("192.168.")
        || ip.starts_with("10.")
        || ip == "::1"
        || ip == "localhost"
}

fn default_user_id() -> Uuid {
    let raw = env::var("DEFAULT_USER_ID").unwrap_or_else(|_| DEFAULT_USER_ID_FALLBACK.to_string());
    Uuid::parse_str(&raw).unwrap_or_else(|_| Uuid::parse_str(DEFAULT_USER_ID_FALLBACK).unwrap())
}
```

- [ ] **Step 4: Add `resolve_user_id` (lookup api_key → user uuid)**

```rust
async fn resolve_user_id(pool: &Pool, api_key: &str) -> Option<Uuid> {
    let client = pool.get().await.ok()?;
    let row = client
        .query_opt(
            "SELECT id FROM whisper_api.users WHERE api_key = $1 AND is_active = TRUE",
            &[&api_key],
        )
        .await
        .ok()
        .flatten()?;
    row.try_get::<_, Uuid>(0).ok()
}
```

- [ ] **Step 5: Add `log_transcription` (fire-and-forget INSERT)**

```rust
#[allow(clippy::too_many_arguments)]
async fn log_transcription(
    pool: Pool,
    user_id: Option<Uuid>,
    source: String,
    source_bot: Option<String>,
    client_ip: Option<std::net::IpAddr>,
    audio_duration_sec: f32,
    processing_time_sec: f32,
    text: String,
    client_version: Option<String>,
) {
    let client = match pool.get().await {
        Ok(c) => c,
        Err(e) => {
            eprintln!("[E.1] pool.get failed: {}", e);
            return;
        }
    };
    let text_length = text.chars().count() as i32;
    let language = "ru";
    let model = MODEL_NAME;
    let res = client
        .execute(
            "INSERT INTO whisper_api.transcriptions \
             (user_id, source, source_bot, client_ip, audio_duration_sec, \
              processing_time_sec, text_length, language, text, model_name, client_version) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)",
            &[
                &user_id,
                &source,
                &source_bot,
                &client_ip,
                &audio_duration_sec,
                &processing_time_sec,
                &text_length,
                &language,
                &text,
                &model,
                &client_version,
            ],
        )
        .await;
    match res {
        Ok(n) => println!("[E.1] logged transcription rows={}", n),
        Err(e) => eprintln!("[E.1] INSERT failed: {}", e),
    }
}
```

- [ ] **Step 6: Wire pool creation in `main()`**

In `main()`, before `let state = Arc::new(AppState { ... });`, add:

```rust
let db_pool = build_db_pool();
```

and change the state construction to:

```rust
let state = Arc::new(AppState {
    model: Mutex::new(model),
    db: db_pool,
});
```

- [ ] **Step 7: Hook logging into the `transcribe` handler**

Inside `transcribe()`, after the line `let elapsed = start.elapsed();` and before computing `speedup`/returning `Json(...)`, capture:
- `client_ip` (from `headers.get("x-forwarded-for")` first, fallback `headers.get("x-real-ip")`, fallback `None`)
- `api_key` from `x-api-key` header (separate from auth check — auth currently only checks against the hardcoded shared key)
- `source_bot` from `x-source-bot` header
- `client_version` from `x-client-version` header

Then spawn the logger:

```rust
// E.1: fire-and-forget logging to whisper_api.transcriptions
if let Some(pool) = state.db.clone() {
    let api_key_val = headers.get("x-api-key").and_then(|v| v.to_str().ok()).map(|s| s.to_string());
    let source_bot_val = headers.get("x-source-bot").and_then(|v| v.to_str().ok()).map(|s| s.to_string());
    let client_version_val = headers.get("x-client-version").and_then(|v| v.to_str().ok()).map(|s| s.to_string());
    let client_ip_str = headers
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.split(',').next().map(|x| x.trim().to_string()))
        .or_else(|| headers.get("x-real-ip").and_then(|v| v.to_str().ok()).map(|s| s.to_string()))
        .unwrap_or_else(|| "127.0.0.1".to_string());
    let client_ip_parsed: Option<std::net::IpAddr> = client_ip_str.parse().ok();
    let local = is_local_ip(&client_ip_str);

    let text_owned = text.clone();
    let audio_dur = audio_duration as f32;
    let proc_sec = elapsed.as_secs_f64() as f32;

    tokio::spawn(async move {
        // Resolve user_id
        let user_id = if let Some(ref key) = api_key_val {
            // Skip resolve if it's the legacy shared key — use default
            if key == "pk_shteller_parakeet_2026" {
                Some(default_user_id())
            } else {
                resolve_user_id(&pool, key).await.or(if local { Some(default_user_id()) } else { None })
            }
        } else if local {
            Some(default_user_id())
        } else {
            None
        };

        // Source string
        let source = if source_bot_val.as_deref() == Some("shteller_ai") {
            "shteller_ai".to_string()
        } else if local {
            "desktop_client_rs".to_string()
        } else {
            "api_direct".to_string()
        };

        log_transcription(
            pool,
            user_id,
            source,
            source_bot_val,
            client_ip_parsed,
            audio_dur,
            proc_sec,
            text_owned,
            client_version_val,
        )
        .await;
    });
}
```

- [ ] **Step 8: Save and confirm file syntactic shape**

```bash
ssh chiefclown@macstudio 'wc -l ~/transcribe-rs/examples/parakeet_server.rs; grep -c "log_transcription" ~/transcribe-rs/examples/parakeet_server.rs'
```

Expected: line count > 280 (was 189), `grep -c` returns 2 or more.

- [ ] **Step 9: Capture diff for the deliverable**

```bash
ssh chiefclown@macstudio 'diff -u ~/transcribe-rs/examples/parakeet_server.rs.bak.before-e1 ~/transcribe-rs/examples/parakeet_server.rs > ~/parakeet_server_e1.diff; wc -l ~/parakeet_server_e1.diff; head -40 ~/parakeet_server_e1.diff'
```

Save `~/parakeet_server_e1.diff` for the final report.

### Task 1.4: Build, restart, smoke-test

**Files:** none (commands only)

- [ ] **Step 1: Cargo build (release) on Mac Studio**

```bash
ssh chiefclown@macstudio 'export PATH=/opt/homebrew/bin:$PATH; cd ~/transcribe-rs && cargo build --release --features onnx --example parakeet_server 2>&1 | tail -40'
```

Expected: `Finished release` line. If compile errors, fix and re-run. Do NOT restart PM2 until build is green.

- [ ] **Step 2: Restart PM2 process**

```bash
ssh chiefclown@macstudio 'export PATH=/opt/homebrew/bin:$PATH; pm2 restart parakeet-server && sleep 5 && pm2 logs parakeet-server --lines 30 --nostream'
```

Expected: logs show `Loading Parakeet model from: ...`, `Model loaded in ...`, `[E.1] DB pool initialised`, `Parakeet server listening on http://0.0.0.0:8766`.

If `[E.1] DB pool initialised` is missing, abort and rollback (Task 1.6).

- [ ] **Step 3: Curl /health**

```bash
ssh chiefclown@macstudio 'curl -s http://127.0.0.1:8766/health'
```

Expected: `{"status":"ok",...}`.

- [ ] **Step 4: Send a small WAV with X-Source-Bot header and check DB**

```bash
ssh chiefclown@macstudio 'curl -s -X POST http://127.0.0.1:8766/transcribe \
  -H "x-api-key: pk_shteller_parakeet_2026" \
  -H "X-Source-Bot: shteller_ai" \
  -H "X-Client-Version: 0.1.0-test-e1" \
  -F "file=@/Users/chiefclown/transcribe-rs/samples/jfk.wav" | head -c 400; echo'
```

Expected: JSON with `text`, `speedup`, `segments`. Should be `text` ≈ "And so my fellow Americans, ask not what your country..." (or similar).

- [ ] **Step 5: Verify a fresh row in `whisper_api.transcriptions`**

```bash
ssh chiefclown@macstudio 'export PATH=/opt/homebrew/bin:$PATH; docker exec supabase-db psql -U supabase_admin -d postgres -c "SELECT id, source, source_bot, client_version, model_name, audio_duration_sec, processing_time_sec, text_length, created_at FROM whisper_api.transcriptions WHERE source_bot = '\''shteller_ai'\'' AND client_version = '\''0.1.0-test-e1'\'' ORDER BY created_at DESC LIMIT 1;"'
```

Expected: exactly 1 row with `source='shteller_ai'`, `model_name='parakeet-tdt-0.6b-v3-int8'`, non-null `text_length`.

- [ ] **Step 6: Send another request without `X-Source-Bot` to verify `desktop_client_rs` path**

```bash
ssh chiefclown@macstudio 'curl -s -X POST http://127.0.0.1:8766/transcribe \
  -H "x-api-key: pk_shteller_parakeet_2026" \
  -H "X-Client-Version: 0.1.0-test-desktop" \
  -F "file=@/Users/chiefclown/transcribe-rs/samples/jfk.wav" > /dev/null'
ssh chiefclown@macstudio 'export PATH=/opt/homebrew/bin:$PATH; docker exec supabase-db psql -U supabase_admin -d postgres -c "SELECT source, source_bot, client_version FROM whisper_api.transcriptions WHERE client_version = '\''0.1.0-test-desktop'\'' ORDER BY created_at DESC LIMIT 1;"'
```

Expected: `source = desktop_client_rs`, `source_bot = (null)`.

- [ ] **Step 7: Verify pm2 process is still healthy and not restarting**

```bash
ssh chiefclown@macstudio 'export PATH=/opt/homebrew/bin:$PATH; pm2 list | grep parakeet-server'
```

Expected: `online`, restart count unchanged.

### Task 1.5: Commit and push (transcribe-rs)

`~/transcribe-rs/` may or may not be a git repo. Check first.

- [ ] **Step 1: Inspect git state**

```bash
ssh chiefclown@macstudio 'cd ~/transcribe-rs && (git status -s || echo "NOT_A_REPO")'
```

- [ ] **Step 2: If a git repo, stage and commit**

```bash
ssh chiefclown@macstudio 'cd ~/transcribe-rs && git add examples/parakeet_server.rs Cargo.toml && git commit -m "feat(parakeet_server): E.1 — log every transcription to whisper_api.transcriptions

- Add deadpool-postgres pool init in main()
- Resolve user_id via X-API-Key (fallback DEFAULT_USER_ID for local IPs)
- Source string: shteller_ai | desktop_client_rs | api_direct
- Fire-and-forget tokio::spawn after response so latency is unchanged"'
```

If not a repo, skip — keep `~/parakeet_server_e1.diff` as the deliverable.

### Task 1.6: Rollback recipe (only if Task 1.4 fails)

- [ ] **Step 1: Restore from backup and restart**

```bash
ssh chiefclown@macstudio 'cp ~/transcribe-rs/examples/parakeet_server.rs.bak.before-e1 ~/transcribe-rs/examples/parakeet_server.rs && cd ~/transcribe-rs && export PATH=/opt/homebrew/bin:$PATH && cargo build --release --features onnx --example parakeet_server && pm2 restart parakeet-server'
```

Expected: process online, logs back to pre-E.1 state.

---

## Phase 2 — Tauri 2 + Next.js Scaffold

### Task 2.1: Bootstrap project with create-tauri-app

**Files:**
- Create: `G:\Cursor_projects\SHTELLER_WHISPER_RS\` (entire tree)

- [ ] **Step 1: Verify `create-tauri-app` is available**

```powershell
cargo install --list 2>&1 | Select-String "create-tauri-app"
```

If absent:

```powershell
cargo install create-tauri-app --locked
```

- [ ] **Step 2: Run scaffold non-interactively**

```powershell
cd G:\Cursor_projects
cargo create-tauri-app --manager npm --template nextjs-ts --identifier ru.shteller.whisper SHTELLER_WHISPER_RS
```

Expected: directory `SHTELLER_WHISPER_RS\` created with `src/` (Next.js) and `src-tauri/` (Rust) sub-trees.

- [ ] **Step 3: Move plan into the new project (already done if directory existed)**

```bash
ls G:\Cursor_projects\SHTELLER_WHISPER_RS\docs\plans\2026-04-27-whisper-rs-plan.md
```

If missing (because `create-tauri-app` complained about non-empty dir), workaround: scaffold in a sibling temp dir, then `xcopy` files in, preserving `docs\`.

- [ ] **Step 4: `npm install`**

```powershell
cd G:\Cursor_projects\SHTELLER_WHISPER_RS
npm install
```

Expected: no errors. `node_modules/` populated.

- [ ] **Step 5: Smoke-test `tauri dev`**

```powershell
cd G:\Cursor_projects\SHTELLER_WHISPER_RS
$env:NEXT_TELEMETRY_DISABLED='1'; npm run tauri dev
```

Expected: Next dev server starts, Tauri window opens with stock template. Press `Ctrl+C` to stop.

If the window doesn't appear within ~60 s, inspect `src-tauri/target/debug/build/...` logs and adjust.

- [ ] **Step 6: First commit**

```powershell
cd G:\Cursor_projects\SHTELLER_WHISPER_RS
git init
git add -A
git commit -m "chore: scaffold Tauri 2 + Next.js TS app via create-tauri-app"
```

### Task 2.2: Add Rust deps in `src-tauri/Cargo.toml`

**Files:**
- Modify: `src-tauri/Cargo.toml`

- [ ] **Step 1: Append deps under `[dependencies]`**

After existing `tauri = ...` line, add:

```toml
global-hotkey = "0.6"
cpal = "0.15"
hound = "3.5"
reqwest = { version = "0.12", features = ["multipart", "json", "rustls-tls"], default-features = false }
keyring = "3"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tokio = { version = "1", features = ["rt-multi-thread", "macros", "sync", "time"] }
anyhow = "1"
parking_lot = "0.12"
tauri-plugin-store = "2"
```

- [ ] **Step 2: `cargo check`**

```powershell
cd G:\Cursor_projects\SHTELLER_WHISPER_RS\src-tauri
cargo check
```

Expected: `Finished dev [unoptimized + debuginfo]`. Resolve any conflicts (e.g., reqwest TLS feature collisions).

- [ ] **Step 3: Commit**

```powershell
git add src-tauri/Cargo.toml src-tauri/Cargo.lock
git commit -m "feat(tauri): add hotkey, audio, http, keyring deps"
```

### Task 2.3: Implement `src-tauri/src/audio.rs`

**Files:**
- Create: `src-tauri/src/audio.rs`

- [ ] **Step 1: Add the file**

```rust
//! 16 kHz mono i16 audio recorder via cpal.
//! `Recorder::start()` opens default input device, resamples to 16k mono if needed.
use anyhow::{anyhow, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use parking_lot::Mutex;
use std::sync::Arc;

pub struct Recorder {
    samples: Arc<Mutex<Vec<i16>>>,
    stream: Option<cpal::Stream>,
    input_sample_rate: u32,
    input_channels: u16,
}

impl Recorder {
    pub fn new() -> Self {
        Self {
            samples: Arc::new(Mutex::new(Vec::new())),
            stream: None,
            input_sample_rate: 0,
            input_channels: 1,
        }
    }

    pub fn start(&mut self) -> Result<()> {
        let host = cpal::default_host();
        let device = host
            .default_input_device()
            .ok_or_else(|| anyhow!("no default input device"))?;
        let config = device.default_input_config()?;
        self.input_sample_rate = config.sample_rate().0;
        self.input_channels = config.channels();

        let buf = self.samples.clone();
        let channels = self.input_channels;
        let stream = match config.sample_format() {
            cpal::SampleFormat::F32 => device.build_input_stream(
                &config.into(),
                move |data: &[f32], _| {
                    let mut g = buf.lock();
                    g.extend(data.chunks(channels as usize).map(|c| {
                        let m: f32 = c.iter().sum::<f32>() / channels as f32;
                        (m.clamp(-1.0, 1.0) * i16::MAX as f32) as i16
                    }));
                },
                |e| eprintln!("audio err: {}", e),
                None,
            )?,
            cpal::SampleFormat::I16 => device.build_input_stream(
                &config.into(),
                move |data: &[i16], _| {
                    let mut g = buf.lock();
                    g.extend(data.chunks(channels as usize).map(|c| {
                        let s: i32 = c.iter().map(|x| *x as i32).sum::<i32>() / channels as i32;
                        s as i16
                    }));
                },
                |e| eprintln!("audio err: {}", e),
                None,
            )?,
            other => return Err(anyhow!("unsupported sample fmt {:?}", other)),
        };
        stream.play()?;
        self.stream = Some(stream);
        Ok(())
    }

    pub fn stop_to_wav_bytes(&mut self) -> Result<Vec<u8>> {
        // Drop stream to flush
        self.stream.take();
        let raw = std::mem::take(&mut *self.samples.lock());
        let in_rate = self.input_sample_rate.max(1);
        // Linear-interpolation resample to 16000 Hz mono
        let resampled = resample_linear(&raw, in_rate, 16000);

        let spec = hound::WavSpec {
            channels: 1,
            sample_rate: 16000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut buf = std::io::Cursor::new(Vec::new());
        {
            let mut writer = hound::WavWriter::new(&mut buf, spec)?;
            for s in resampled {
                writer.write_sample(s)?;
            }
            writer.finalize()?;
        }
        Ok(buf.into_inner())
    }
}

fn resample_linear(input: &[i16], in_rate: u32, out_rate: u32) -> Vec<i16> {
    if in_rate == out_rate || input.is_empty() {
        return input.to_vec();
    }
    let ratio = in_rate as f64 / out_rate as f64;
    let out_len = (input.len() as f64 / ratio).ceil() as usize;
    let mut out = Vec::with_capacity(out_len);
    for i in 0..out_len {
        let src = i as f64 * ratio;
        let lo = src.floor() as usize;
        let hi = (lo + 1).min(input.len() - 1);
        let frac = src - lo as f64;
        let v = input[lo] as f64 * (1.0 - frac) + input[hi] as f64 * frac;
        out.push(v.round() as i16);
    }
    out
}
```

- [ ] **Step 2: Verify `cargo check`**

```powershell
cd G:\Cursor_projects\SHTELLER_WHISPER_RS\src-tauri
cargo check
```

Expected: success.

### Task 2.4: Implement `src-tauri/src/api.rs`

**Files:**
- Create: `src-tauri/src/api.rs`

- [ ] **Step 1: Add the file**

```rust
//! Thin reqwest client for Mac Studio whisper backends.
use anyhow::Result;
use serde::{Deserialize, Serialize};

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

pub async fn transcribe(
    server_url: &str,
    api_key: &str,
    model: &str,        // "parakeet" | "whisper-turbo"
    wav_bytes: Vec<u8>,
) -> Result<TranscribeResult> {
    let url = if model == "parakeet" {
        format!("{}/transcribe", server_url.trim_end_matches('/'))
    } else {
        format!("{}/transcribe", server_url.trim_end_matches('/'))
    };
    let part = reqwest::multipart::Part::bytes(wav_bytes)
        .file_name("audio.wav")
        .mime_str("audio/wav")?;
    let form = reqwest::multipart::Form::new().part("file", part);

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(120))
        .build()?;
    let resp = client
        .post(&url)
        .header("X-API-Key", api_key)
        .header("X-Client-Version", env!("CARGO_PKG_VERSION"))
        .multipart(form)
        .send()
        .await?
        .error_for_status()?;

    if model == "parakeet" {
        let r: ParakeetResp = resp.json().await?;
        Ok(TranscribeResult {
            text: r.text,
            duration: r.duration_audio_sec,
            processing_time: r.duration_processing_ms as f64 / 1000.0,
            model: "parakeet-tdt-0.6b-v3-int8".to_string(),
        })
    } else {
        let r: WhisperResp = resp.json().await?;
        Ok(TranscribeResult {
            text: r.text,
            duration: r.duration,
            processing_time: r.processing_time,
            model: r.model.unwrap_or_else(|| "fw-large-v3-turbo".to_string()),
        })
    }
}

pub async fn history(server_url: &str, api_key: &str, limit: u32) -> Result<Vec<HistoryItem>> {
    let url = format!("{}/history?limit={}", server_url.trim_end_matches('/'), limit);
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()?;
    let resp = client
        .get(&url)
        .header("X-API-Key", api_key)
        .send()
        .await?
        .error_for_status()?;
    let h: HistoryResp = resp.json().await?;
    Ok(h.items)
}
```

NB: in Phase 2.x both models hit the same `/transcribe` path; the model selection is implemented client-side by **server URL**, e.g. `http://macstudio:8766` for parakeet, `http://macstudio:8765` for whisper-turbo. Settings exposes both.

### Task 2.5: Implement `src-tauri/src/keychain.rs`

**Files:**
- Create: `src-tauri/src/keychain.rs`

```rust
use anyhow::Result;

const SERVICE: &str = "ru.shteller.whisper";
const ACCOUNT: &str = "api_key";

pub fn save_api_key(value: &str) -> Result<()> {
    let entry = keyring::Entry::new(SERVICE, ACCOUNT)?;
    entry.set_password(value)?;
    Ok(())
}

pub fn load_api_key() -> Option<String> {
    let entry = keyring::Entry::new(SERVICE, ACCOUNT).ok()?;
    entry.get_password().ok()
}
```

### Task 2.6: Implement `src-tauri/src/hotkey.rs`

**Files:**
- Create: `src-tauri/src/hotkey.rs`

```rust
use anyhow::Result;
use global_hotkey::{
    hotkey::{Code, HotKey, Modifiers},
    GlobalHotKeyEvent, GlobalHotKeyManager,
};
use tauri::{AppHandle, Emitter};

pub fn install(app: AppHandle) -> Result<GlobalHotKeyManager> {
    let manager = GlobalHotKeyManager::new()?;
    let f13 = HotKey::new(Some(Modifiers::empty()), Code::F13);
    manager.register(f13)?;

    std::thread::spawn(move || {
        let receiver = GlobalHotKeyEvent::receiver();
        loop {
            if let Ok(event) = receiver.recv() {
                if event.state == global_hotkey::HotKeyState::Pressed {
                    let _ = app.emit("hotkey-pressed", ());
                }
            }
        }
    });
    Ok(manager)
}
```

### Task 2.7: Implement `src-tauri/src/commands.rs`

**Files:**
- Create: `src-tauri/src/commands.rs`

```rust
use crate::api::{self, HistoryItem, TranscribeResult};
use crate::audio::Recorder;
use crate::keychain;
use parking_lot::Mutex;
use std::sync::Arc;

pub struct AppState {
    pub recorder: Arc<Mutex<Recorder>>,
    pub server_url: Arc<Mutex<String>>,  // for parakeet
    pub whisper_url: Arc<Mutex<String>>, // for fw-turbo
}

impl AppState {
    pub fn new() -> Self {
        Self {
            recorder: Arc::new(Mutex::new(Recorder::new())),
            server_url: Arc::new(Mutex::new("https://whisper.shteller.ru".into())),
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
        state.server_url.lock().clone()
    } else {
        state.whisper_url.lock().clone()
    };
    api::transcribe(&url, &api_key, &model, wav)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn load_history(state: tauri::State<'_, AppState>, limit: u32) -> Result<Vec<HistoryItem>, String> {
    let url = state.whisper_url.lock().clone();
    let api_key = keychain::load_api_key().unwrap_or_default();
    api::history(&url, &api_key, limit).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_api_key(value: String) -> Result<(), String> {
    keychain::save_api_key(&value).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn has_api_key() -> bool {
    keychain::load_api_key().is_some()
}
```

### Task 2.8: Wire `main.rs`

**Files:**
- Modify: `src-tauri/src/main.rs`

Replace the auto-generated body with:

```rust
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod api;
mod audio;
mod commands;
mod hotkey;
mod keychain;

use commands::AppState;

fn main() {
    tauri::Builder::default()
        .manage(AppState::new())
        .invoke_handler(tauri::generate_handler![
            commands::start_recording,
            commands::stop_and_transcribe,
            commands::load_history,
            commands::save_api_key,
            commands::has_api_key,
        ])
        .setup(|app| {
            let handle = app.handle().clone();
            // Leak the manager so it stays alive for the process lifetime
            let m = hotkey::install(handle).expect("hotkey install");
            std::mem::forget(m);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("tauri run");
}
```

- [ ] **Verify build**

```powershell
cd G:\Cursor_projects\SHTELLER_WHISPER_RS\src-tauri
cargo check
```

Expected: success.

### Task 2.9: Frontend MVP

**Files:**
- Modify: `src/app/page.tsx`
- Create: `src/lib/tauri.ts`
- Create: `src/lib/types.ts`

- [ ] **Step 1: `src/lib/types.ts`**

```ts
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
```

- [ ] **Step 2: `src/lib/tauri.ts`**

```ts
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { HistoryItem, TranscribeResult } from "./types";

export const startRecording = () => invoke<void>("start_recording");
export const stopAndTranscribe = (model: "parakeet" | "whisper-turbo") =>
  invoke<TranscribeResult>("stop_and_transcribe", { model });
export const loadHistory = (limit = 50) =>
  invoke<HistoryItem[]>("load_history", { limit });
export const saveApiKey = (value: string) =>
  invoke<void>("save_api_key", { value });
export const hasApiKey = () => invoke<boolean>("has_api_key");

export const onHotkey = (cb: () => void) => listen("hotkey-pressed", cb);
```

- [ ] **Step 3: `src/app/page.tsx` minimal UI**

```tsx
"use client";
import { useEffect, useRef, useState } from "react";
import {
  loadHistory,
  onHotkey,
  startRecording,
  stopAndTranscribe,
} from "@/lib/tauri";
import type { HistoryItem, Status, TranscribeResult } from "@/lib/types";

export default function Home() {
  const [status, setStatus] = useState<Status>("ready");
  const [text, setText] = useState("");
  const [model, setModel] = useState<"parakeet" | "whisper-turbo">("parakeet");
  const [history, setHistory] = useState<HistoryItem[]>([]);
  const [idx, setIdx] = useState(-1);
  const recordingRef = useRef(false);

  useEffect(() => {
    loadHistory(50).then((items) => setHistory(items));
    const un = onHotkey(async () => {
      if (recordingRef.current) {
        recordingRef.current = false;
        setStatus("transcribing");
        try {
          const res = await stopAndTranscribe(model);
          setText(res.text);
          setStatus("ready");
          loadHistory(50).then(setHistory);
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
      un.then((fn) => fn());
    };
  }, [model]);

  const showText =
    idx >= 0 && idx < history.length ? history[idx].text : text;

  return (
    <main className="h-screen w-screen flex flex-col p-4 gap-2 bg-[rgba(20,20,30,0.85)] text-white font-sans">
      <header className="flex items-center justify-between text-xs opacity-80">
        <div className="flex items-center gap-2">
          <span
            className={
              status === "recording"
                ? "w-2.5 h-2.5 rounded-full bg-red-500 animate-pulse"
                : status === "transcribing"
                ? "w-2.5 h-2.5 rounded-full bg-yellow-400 animate-pulse"
                : status === "error"
                ? "w-2.5 h-2.5 rounded-full bg-orange-500"
                : "w-2.5 h-2.5 rounded-full bg-green-400"
            }
          />
          {status === "recording"
            ? "REC"
            : status === "transcribing"
            ? "Transcribing..."
            : status === "error"
            ? "Error"
            : "Ready"}
        </div>
        <span>Shteller Whisper RS</span>
      </header>

      <textarea
        readOnly
        value={showText}
        placeholder="Press F13 to record..."
        className="flex-1 resize-none rounded-xl bg-white/5 backdrop-blur p-3 text-sm border border-white/10 outline-none"
      />

      <footer className="flex items-center justify-between text-xs">
        <div className="flex items-center gap-2">
          <button
            disabled={history.length === 0}
            onClick={() => setIdx((i) => Math.min(history.length - 1, i + 1))}
            className="px-2 py-1 rounded bg-white/10 hover:bg-white/20"
          >
            ◀
          </button>
          <span>
            {history.length === 0
              ? "0/0"
              : `${idx + 1}/${history.length}`}
          </span>
          <button
            disabled={history.length === 0 || idx <= 0}
            onClick={() => setIdx((i) => Math.max(-1, i - 1))}
            className="px-2 py-1 rounded bg-white/10 hover:bg-white/20"
          >
            ▶
          </button>
        </div>
        <select
          value={model}
          onChange={(e) =>
            setModel(e.target.value as "parakeet" | "whisper-turbo")
          }
          className="bg-white/10 rounded px-2 py-1"
        >
          <option value="parakeet">Parakeet</option>
          <option value="whisper-turbo">Whisper turbo</option>
        </select>
      </footer>
    </main>
  );
}
```

- [ ] **Step 4: Run `tauri dev` end-to-end**

```powershell
cd G:\Cursor_projects\SHTELLER_WHISPER_RS
npm run tauri dev
```

Press F13, speak, press F13 again. Expected: text appears in the textarea, history populates, a new row appears in `whisper_api.transcriptions` with `source = desktop_client_rs`.

Verify on Mac Studio:

```bash
ssh chiefclown@macstudio 'export PATH=/opt/homebrew/bin:$PATH; docker exec supabase-db psql -U supabase_admin -d postgres -c "SELECT source, source_bot, client_version, model_name, text_length, created_at FROM whisper_api.transcriptions ORDER BY created_at DESC LIMIT 3;"'
```

- [ ] **Step 5: Commit**

```powershell
git add -A
git commit -m "feat: end-to-end MVP — record → transcribe → display + history"
```

---

## Phase 3 — Settings + Apple Polish

### Task 3.1: Tailwind tokens

**Files:**
- Modify: `src/app/globals.css`
- Create: `src/lib/tokens.ts`

- [ ] **Step 1: `src/lib/tokens.ts`**

```ts
export const tokens = {
  fontFamily: '-apple-system, "SF Pro Display", "Inter", sans-serif',
  radius: { sm: "6px", md: "12px", lg: "20px" },
  blur: "20px",
  shadow: {
    soft: "0 8px 32px rgba(0,0,0,0.3)",
    card: "0 1px 2px rgba(0,0,0,0.1), 0 4px 16px rgba(0,0,0,0.2)",
  },
  bg: {
    glass: "rgba(255,255,255,0.06)",
    glassBorder: "rgba(255,255,255,0.12)",
    bgFloor: "rgba(20,20,30,0.85)",
  },
  motion: { duration: "320ms", easing: "cubic-bezier(0.4, 0, 0.2, 1)" },
};
```

- [ ] **Step 2: `src/app/globals.css`** — replace template body with tokens-aligned CSS.

```css
@import "tailwindcss";

:root {
  --glass: rgba(255,255,255,0.06);
  --glass-border: rgba(255,255,255,0.12);
  --bg-floor: rgba(20,20,30,0.85);
  --motion: 320ms cubic-bezier(0.4, 0, 0.2, 1);
}

html, body, #__next, main {
  height: 100%;
  background: transparent;
  font-family: -apple-system, "SF Pro Display", "Inter", sans-serif;
}

.glass-card {
  background: var(--glass);
  backdrop-filter: blur(20px);
  -webkit-backdrop-filter: blur(20px);
  border: 1px solid var(--glass-border);
  border-radius: 12px;
  box-shadow: 0 1px 2px rgba(0,0,0,0.1), 0 4px 16px rgba(0,0,0,0.2);
  transition: all var(--motion);
}

.dot-rec { animation: pulse 1s ease-in-out infinite; }
@keyframes pulse {
  0%,100% { opacity: 1; transform: scale(1); }
  50% { opacity: 0.55; transform: scale(0.85); }
}
```

### Task 3.2: Window — frameless, transparent, always-on-top, vibrancy

**Files:**
- Modify: `src-tauri/tauri.conf.json`
- Modify: `src-tauri/Cargo.toml`
- Modify: `src-tauri/src/main.rs`

- [ ] **Step 1: tauri.conf.json window block**

```json
{
  "app": {
    "windows": [
      {
        "title": "Shteller Whisper",
        "width": 420,
        "height": 280,
        "minWidth": 360,
        "minHeight": 240,
        "decorations": false,
        "transparent": true,
        "alwaysOnTop": true,
        "resizable": true,
        "skipTaskbar": false
      }
    ],
    "macOSPrivateApi": true
  }
}
```

(Adjust schema to actual `tauri.conf.json` v2 layout produced by `create-tauri-app` — fields may live under `app.windows[0]`.)

- [ ] **Step 2: Add vibrancy crate**

In `src-tauri/Cargo.toml`:

```toml
tauri-plugin-window-vibrancy = "0.7"
```

- [ ] **Step 3: Apply in `setup()`**

In `src-tauri/src/main.rs` setup closure, after registering hotkey:

```rust
use tauri::Manager;
let win = app.get_webview_window("main").expect("main window");
#[cfg(target_os = "macos")]
{
    use tauri_plugin_window_vibrancy::{apply_vibrancy, NSVisualEffectMaterial};
    let _ = apply_vibrancy(&win, NSVisualEffectMaterial::HudWindow, None, None);
}
#[cfg(target_os = "windows")]
{
    use tauri_plugin_window_vibrancy::apply_acrylic;
    let _ = apply_acrylic(&win, Some((20, 20, 30, 200)));
}
```

- [ ] **Step 4: Verify**

```powershell
cd G:\Cursor_projects\SHTELLER_WHISPER_RS
npm run tauri dev
```

Expected on Windows 10/11: acrylic blur visible behind window. On macOS (if built there): vibrant HUD effect. Note: Windows 10 19045 supports acrylic; if blur fails, fall back to a solid `bg-floor` color.

- [ ] **Step 5: Commit**

```powershell
git add -A
git commit -m "feat(ui): frameless transparent window with vibrancy + Apple HIG tokens"
```

### Task 3.3: Settings panel

**Files:**
- Create: `src/app/settings/page.tsx`
- Modify: `src/app/page.tsx` (add gear button → navigate to settings)
- Add Tauri `tauri-plugin-store` registration in `src-tauri/src/main.rs`

- [ ] **Step 1: register store plugin**

```rust
.plugin(tauri_plugin_store::Builder::new().build())
```

- [ ] **Step 2: settings page (form for api key, server urls, hotkey label, default model, theme, alwaysOnTop)**

```tsx
"use client";
import { useEffect, useState } from "react";
import { saveApiKey, hasApiKey } from "@/lib/tauri";

export default function Settings() {
  const [apiKey, setApiKey] = useState("");
  const [hasKey, setHasKey] = useState(false);
  const [parakeetUrl, setParakeetUrl] = useState("https://whisper.shteller.ru");
  const [whisperUrl, setWhisperUrl] = useState("https://whisper.shteller.ru");
  const [hotkey] = useState("F13");
  const [defaultModel, setDefaultModel] = useState<"parakeet"|"whisper-turbo">("parakeet");

  useEffect(() => { hasApiKey().then(setHasKey); }, []);

  const onSave = async () => {
    if (apiKey.trim()) await saveApiKey(apiKey.trim());
    setHasKey(true);
    setApiKey("");
  };

  return (
    <main className="h-screen w-screen p-4 text-white text-sm flex flex-col gap-3 bg-[rgba(20,20,30,0.85)]">
      <h1 className="text-base font-semibold">Settings</h1>
      <label className="flex flex-col gap-1">
        <span>API key {hasKey && <em className="opacity-60">(stored)</em>}</span>
        <input value={apiKey} onChange={(e)=>setApiKey(e.target.value)} placeholder="wsk_..." className="bg-white/10 rounded px-2 py-1"/>
      </label>
      <label className="flex flex-col gap-1">
        <span>Parakeet server URL</span>
        <input value={parakeetUrl} onChange={(e)=>setParakeetUrl(e.target.value)} className="bg-white/10 rounded px-2 py-1"/>
      </label>
      <label className="flex flex-col gap-1">
        <span>Whisper turbo URL</span>
        <input value={whisperUrl} onChange={(e)=>setWhisperUrl(e.target.value)} className="bg-white/10 rounded px-2 py-1"/>
      </label>
      <label className="flex flex-col gap-1">
        <span>Hotkey</span>
        <input value={hotkey} readOnly className="bg-white/10 rounded px-2 py-1 opacity-70"/>
      </label>
      <label className="flex flex-col gap-1">
        <span>Default model</span>
        <select value={defaultModel} onChange={(e)=>setDefaultModel(e.target.value as any)} className="bg-white/10 rounded px-2 py-1">
          <option value="parakeet">Parakeet</option>
          <option value="whisper-turbo">Whisper turbo</option>
        </select>
      </label>
      <div className="flex gap-2">
        <button onClick={onSave} className="px-3 py-1 rounded bg-blue-500/80 hover:bg-blue-500">Save</button>
        <a href="/" className="px-3 py-1 rounded bg-white/10 hover:bg-white/20">Back</a>
      </div>
    </main>
  );
}
```

(Server URLs persistence via `tauri-plugin-store` left as a follow-up — current MVP keeps them in-memory; document this.)

- [ ] **Step 3: gear button on `page.tsx`**

Add a `<a href="/settings" className="opacity-70 hover:opacity-100">⚙</a>` to header.

- [ ] **Step 4: Commit**

```powershell
git add -A
git commit -m "feat(settings): API key + URLs + model selector form"
```

---

## Phase 4 — Build & Distribute

### Task 4.1: Windows build

**Files:** none (commands only)

- [ ] **Step 1: Build release**

```powershell
cd G:\Cursor_projects\SHTELLER_WHISPER_RS
npm run tauri build
```

Expected: artifacts in `src-tauri\target\release\bundle\msi\` and `src-tauri\target\release\bundle\nsis\`.

- [ ] **Step 2: Sanity-launch the EXE**

```powershell
& "G:\Cursor_projects\SHTELLER_WHISPER_RS\src-tauri\target\release\Shteller Whisper.exe"
```

Expected: window opens, F13 records, transcribe works.

- [ ] **Step 3: Place desktop shortcut**

```powershell
$ws = New-Object -ComObject WScript.Shell
$lnk = $ws.CreateShortcut("$env:USERPROFILE\Desktop\Shteller Whisper RS.lnk")
$lnk.TargetPath = "G:\Cursor_projects\SHTELLER_WHISPER_RS\src-tauri\target\release\Shteller Whisper.exe"
$lnk.Save()
```

### Task 4.2: Mac build (best-effort, only if Mac Studio Rust toolchain exists)

- [ ] **Step 1: Check toolchain**

```bash
ssh chiefclown@macstudio 'export PATH=/opt/homebrew/bin:$PATH; rustc --version 2>&1; cargo --version 2>&1; node --version 2>&1; npm --version 2>&1'
```

If any missing, document in final report and skip remaining steps.

- [ ] **Step 2: Rsync project (without `node_modules` and `target`)**

```bash
rsync -av --exclude node_modules --exclude target --exclude .next \
  G:/Cursor_projects/SHTELLER_WHISPER_RS/ chiefclown@macstudio:~/SHTELLER_WHISPER_RS/
```

- [ ] **Step 3: Build on Mac**

```bash
ssh chiefclown@macstudio 'export PATH=/opt/homebrew/bin:$PATH; cd ~/SHTELLER_WHISPER_RS && npm install && npm run tauri build 2>&1 | tail -40'
```

- [ ] **Step 4: Locate `.dmg`**

```bash
ssh chiefclown@macstudio 'ls ~/SHTELLER_WHISPER_RS/src-tauri/target/release/bundle/dmg/'
```

Document the path in the final report. Pulling it back to Windows is optional.

### Task 4.3: Git remotes

- [ ] **Step 1: Init + first push to GitHub**

```powershell
cd G:\Cursor_projects\SHTELLER_WHISPER_RS
gh repo create chiefclownofficer/shteller-whisper-rs --public --source=. --remote=github --push
```

If `gh` is missing or auth fails, fall back to `git remote add github https://github.com/chiefclownofficer/shteller-whisper-rs.git && git push github main` and create the repo via web.

- [ ] **Step 2: Add Gitea remote and push**

```powershell
git remote add origin "http://chiefclown:20cb0a98761363b2a15af71433ac4e18235480ea@127.0.0.1:3015/chiefclown/shteller-whisper-rs.git"
git push origin main
```

If the repo doesn't exist on Gitea yet, create it via the API:

```powershell
curl -s -X POST -H "Authorization: token 20cb0a98761363b2a15af71433ac4e18235480ea" `
  -H "Content-Type: application/json" `
  -d '{"name":"shteller-whisper-rs","private":false}' `
  http://127.0.0.1:3015/api/v1/user/repos
```

Then re-run `git push origin main`.

- [ ] **Step 3: Verify**

```powershell
git remote -v
git log --oneline -10
```

---

## Self-Review

**Spec coverage:**
- E.1 logging — Phase 1 (Task 1.3 step 7 implements user_id resolve, source string, fire-and-forget, headers).
- Tauri 2 + Next.js scaffold — Phase 2 (Tasks 2.1–2.9).
- Hotkey F13 → emit `hotkey-pressed` — Phase 2 Task 2.6.
- cpal 16 kHz mono recording — Task 2.3.
- reqwest multipart `/transcribe` + `/history` — Task 2.4.
- keyring API key storage — Task 2.5.
- 420×280 frameless transparent always-on-top window — Task 3.2.
- Vibrancy on macOS + Acrylic on Windows — Task 3.2 step 3.
- Apple HIG tokens (SF Pro, 12px radius, 20px blur, 320 ms easing) — Task 3.1.
- Settings panel (API key, server URL, hotkey, default model, theme/AOT) — Task 3.3 (theme + AOT toggle deferred to follow-up — captured in Settings stub).
- `.msi` + `.exe` build, desktop shortcut — Task 4.1.
- `.dmg` on Mac (best-effort) — Task 4.2.
- Git push to GitHub + Gitea — Task 4.3.

**Placeholder scan:** No "TBD"/"implement later"/"similar to" found. Theme toggle and AOT toggle persistence are deferred but explicitly marked.

**Type consistency:**
- `TranscribeResult` shape consistent in `api.rs` and `types.ts` (`text`, `duration`, `processing_time`, `model`).
- `HistoryItem` consistent (`text`, `ts`, `duration_sec`, `language`).
- Command names match between Rust `#[tauri::command]` and TS wrappers (`start_recording`, `stop_and_transcribe`, `load_history`, `save_api_key`, `has_api_key`).
- Model values are the literal strings `"parakeet"` and `"whisper-turbo"` everywhere (UI dropdown, IPC arg, branching in `api.rs`).

**Known caveats (documented for the executor):**
- Both `/transcribe` paths in `api.rs` resolve to the same URL because `whisper.shteller.ru` proxies both 8765 and 8766; the actual differentiation is intended to happen by Caddy routing or by user-supplied alt URLs. If Caddy only proxies one, the alt model selection won't change the backend until Settings allows a per-model URL. Task 3.3 captures separate URL fields so this is wirable.
- `tauri-plugin-window-vibrancy` 0.7+ and Tauri 2 API shapes shift across point releases — exact `apply_vibrancy` import path may need tweaking.
- Acrylic on Windows 10 19045 works but with reduced quality vs Win 11; this is acceptable.
