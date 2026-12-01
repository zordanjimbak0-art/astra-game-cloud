# ASTRA SYSTEM — MASTER AGENT CONTEXT & SESSION HANDOFF (2026-12-02)

> **Purpose:** Complete, zero-hallucination architectural reference for **any AI agent** (Antigravity/Gemini, Claude Code, Codex, Cursor, OpenCode, DeepSeek, Ollama) operating in `D:\Game` or `zordanjimbak0-art/astra-game-cloud`.
> **Security Notice:** All API keys, S3 credentials, GitHub tokens, and Telegram bot tokens are stored exclusively in local files or GitHub Actions Encrypted Secrets and are intentionally omitted here.

---

## 1. Environment & Operator Profile
- **Commander / Owner:** Muhamad Daffa Cahya (`Komandan DAFFA`)
- **Hardware:** AMD Ryzen 5 5600 (6C/12T), Radeon RX 580 2048SP (4 GB VRAM), 16 GB RAM, 60% mechanical keyboard (no `F1–F12`, `~`, or Numpad), Windows 11 (`D:\` BitLocker).
- **Primary Workspace:** `D:\Game` (projects in `D:\Game\DAFFA_PROJECTS`, launcher GUI in `D:\Game\DAFFA_SYSTEM\Daffa_Master_GUI.py`, local games in `D:\Game\Games`, save backups in `D:\Game\DAFFA_SAVE_VAULT`).
- **Resolved System Issue (Drive D Red 'X'):** Root cause was NTFS Junction `D:\Game\THE_FARMER_SCRIPTS` confusing Google Drive sync. Replaced with `.lnk` shortcut; mod scripts point directly to `%USERPROFILE%\AppData\LocalLow\TheFarmerWasReplaced`.

---

## 2. Native Rust Toolchain & ON/OFF Switch (`D:\Rust`)
Rust `1.100.1` (`x86_64-pc-windows-gnu`) is installed on Drive `D:` to preserve Drive `C:` space, using `C:\msys64\mingw64\bin\gcc.exe` as linker (no 6 GB Visual Studio Build Tools needed).

- **Toolchain Paths:** `RUSTUP_HOME=D:\Rust\.rustup`, `CARGO_HOME=D:\Rust\.cargo`
- **IDE Extension:** `rust-lang.rust-analyzer` (`v0.3.3138`)
- **Instant ON/OFF Governor (RAM + AI Token Saver):**
  - Desktop UI: `C:\Users\USER\Desktop\ASTRA_RUST_ON_OFF.bat`
  - Engine: `D:\Game\DAFFA_PROJECTS\astra_rust_switch.py`
  - Skill Activator Hooks:
    - `python D:\Game\DAFFA_PROJECTS\astra_skill_activator.py --rust-on`
    - `python D:\Game\DAFFA_PROJECTS\astra_skill_activator.py --rust-off`
    - `python D:\Game\DAFFA_PROJECTS\astra_skill_activator.py --rust-status`
  - Turning **OFF** stops `rust-analyzer.exe`, archives the VS Code extension (`~/.vscode/_extensions_disabled_archive`), removes Cargo from User `PATH`, and unstages Rust AI skills (**0 AI token cost, 0 MB IDE RAM**), while compiled `.exe` binaries continue running normally.
- **GitHub Skills Added (`zordanjimbak0-art/astra-skills-vault`, 410 total skills):**
  - `rust-systems-programming` (v2.0), `rust-windows-game-hacking-dll`, `rust-offensive-security-cli`, `rust-python-pyo3-accelerator`, `rust-cloud-s3-stream-uploader` + updated `core/game-modder-trainer`.

---

## 3. ASTRA Game Cloud Vault v3.0 — Zero-AI Turbo Architecture

### Why Two-Stage Cloud Relay Was Built
Empirical benchmarks on Commander's line showed:
- Real ISP uplink to edge CDN (`speed.cloudflare.com`): **~88 Mbps (10.7 MB/s)**.
- Direct upload to `s3.us.archive.org` (California): severely throttled (**~56–400 KB/s** with frequent timeouts).
- Upload to GitHub Releases CDN (`uploads.github.com`): **~15–42 MB/s** across 4 parallel Rust HTTP/2 streams (**20x–60x faster**).

### How the Pipeline Operates (0 AI Tokens)
```
D:\Game\Games\<Game>
   │
   ▼ [1] astra_vault_uploader.exe (Rust Native v3.0, below-normal CPU, Drive D staging)
   │     • Smart Adaptive ZIP (Stored for .pak/.mp4/.ogg/.wem/.cpk, Deflate L6 otherwise)
   │     • Auto-splits archives > 1.80 GB into <game>.zip.001, .002...
   │     • 4x parallel HTTP/2 stream upload via authenticated `gh auth token`
   ▼
Private GitHub Relay (zordanjimbak0-art/astra-vault-relay)
   │
   ├──► [2] Strict size verification -> Backup saves (`Save-Shield`) -> Auto-delete local folder in D:\Game\Games
   │
   └──► [3] GitHub Actions (`mirror_to_archive.yml`) — RUNS EVEN WHEN PC IS POWERED OFF
         • Downloads single/split assets onto cloud runner (`/mnt/vault_parts`)
         • Streams reassembled ZIP directly into Archive.org (`astra-game-vault-daffa`)
         • Polls Archive.org metadata API, deletes temporary relay release, sends Telegram alert
```

### Cloudflare Edge Gateway & Local Telemetry HUD
- **Local Rust HTTP HUD:** `http://localhost:7777` (serves `local_vault_hud.html`, `/api/status`, `/download/<game>`).
- **Cloudflare Edge Tunnel (`cloudflared.exe`):** Automatically managed by `astra_cloud_manager.py`, exposing `http://localhost:7777` via `https://*.trycloudflare.com` (stored in `cloudflare_config.json` -> `tunnel_url`).
- **Cloudflare Worker Project:** `D:\Game\DAFFA_PROJECTS\Astra_Game_Cloud_Vault\cloudflare_vault_worker\src\index.js` (`wrangler.jsonc`) for optional permanent `*.workers.dev` deployment via Menu `[3]` (`wrangler login && wrangler deploy`).

### 1-Click Play & Auto-Restore from DAFFA MASTER GAME
- Integrated into `D:\Game\DAFFA_SYSTEM\Daffa_Master_GUI.py` and `D:\Game\DAFFA_PROJECTS\Astra_Game_Cloud_Vault\astra_game_launcher.py`.
- Total indexed queue: **41 real games** (`_CommonRedist` and `FUSION_KR_PVZ` excluded).
- Offloaded games display `☁️ [CLOUDFLARE]` / `☁️ CLOUD READY`.
- Clicking **`▶ PLAY`** triggers `astra_cloud_manager.py --restore-gui`:
  1. Checks live Cloudflare Worker/Tunnel gateway (automatically falls back to Archive.org CDN if tunnel is offline).
  2. If the game is currently in the Private GitHub Relay (`gh-relay://...`), streams & stitches `.zip.001..N` using `gh auth token`.
  3. Extracts cleanly into `D:\Game\Games` and launches `MAIN_DENGAN_CHEAT.bat` / `.exe`.

---

## 4. Key Files & Control Commands

| Component | Path | Purpose |
|---|---|---|
| Desktop Auto-Upload Switch | `C:\Users\USER\Desktop\ASTRA_CLOUDFLARE_AUTO_UPLOAD.bat` | Menu ON/OFF silent daemon, Cloudflare login/deploy, live portal |
| Desktop Rust Switch | `C:\Users\USER\Desktop\ASTRA_RUST_ON_OFF.bat` | Toggle Rust toolchain, `rust-analyzer`, and AI skills |
| Cloud Manager (Python) | `D:\Game\DAFFA_PROJECTS\Astra_Game_Cloud_Vault\astra_cloud_manager.py` | Daemon supervisor, `cloudflared`, Cloudflare deploy, Save backup, GUI Restore |
| Rust Turbo Source | `D:\Game\DAFFA_PROJECTS\Astra_Game_Cloud_Vault\astra_vault_rust\src\main.rs` | v3.0 Multi-Stream Engine + Auto-Split + Verified Auto-Offload |
| State & Config | `archive_upload_state.json`, `upload_live.json`, `cloudflare_config.json`, `game_catalog.json` | Live progress, uploaded URLs, `auto_delete_after_upload` toggle |
| Windows Boot Persistence | `%APPDATA%\Microsoft\Windows\Start Menu\Programs\Startup\ASTRA_CloudVault_AutoUpload.vbs` | Resumes silent Rust daemon & `cloudflared` on reboot |
| Save Backups | `D:\Game\DAFFA_SAVE_VAULT\Cloud_Ready_Saves\` & `Auto_Offload_Saves\` | Pre-deletion save game protection |

### Quick Agent Diagnostics (No AI Token Bloat)
```powershell
# Check Rust daemon + Cloudflare tunnel + upload count
python D:\Game\DAFFA_PROJECTS\Astra_Game_Cloud_Vault\astra_cloud_manager.py --status

# View recent uploader logs
Get-Content D:\Game\DAFFA_PROJECTS\Astra_Game_Cloud_Vault\bot_archive.log -Tail 25

# Check PC-OFF Cloud-to-Archive mirror workflows
gh run list --repo zordanjimbak0-art/astra-vault-relay --limit 5

# Toggle Auto-Upload ON / OFF
python D:\Game\DAFFA_PROJECTS\Astra_Game_Cloud_Vault\astra_cloud_manager.py --auto-on
python D:\Game\DAFFA_PROJECTS\Astra_Game_Cloud_Vault\astra_cloud_manager.py --auto-off
```

---

## 5. GitHub Repositories Map
1. **`zordanjimbak0-art/astra-game-cloud`** *(Public)* — Sanitized Rust Turbo Engine v3.0 (`rust_uploader_engine/`), Cloudflare Worker (`cloudflare_vault_worker/`), Railway portal, and this Handoff Doc.
2. **`zordanjimbak0-art/astra-vault-relay`** *(Private)* — High-speed multi-part release staging + `.github/workflows/mirror_to_archive.yml` for autonomous PC-OFF mirroring to Archive.org.
3. **`zordanjimbak0-art/astra-skills-vault`** *(Public)* — 410 on-demand AI agent skills (including the 5 Rust skills + Handoff Doc).

---

## 6. Rules for Future Agents Resuming This Workspace
1. **Never commit secrets** (`IA_ACCESS_KEY`, `IA_SECRET_KEY`, `TELEGRAM_TOKEN`, GitHub PATs) to `astra-game-cloud` or any public repo.
2. **Never use `%TEMP%` on `C:\` for multi-GB staging**; always keep staging on `D:\` (`.tmp_staging`).
3. **Never delete local games without Archive/Relay byte verification + Save backup**.
4. **Always report realistic hardware/network limits honestly** (no fake claims like PC-off local SSD reads).
5. **Follow `D:\Game\AGENTS.md`**: fetch GitHub skills on demand (`--use`) and clean up immediately (`--done`).
