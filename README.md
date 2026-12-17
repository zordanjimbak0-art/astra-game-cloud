# ☁️ ASTRA Game Cloud Vault

Cloud game storage hub & portal powered by **Python**, **Rust Uploader Engine**, and **Cloudflare Workers Edge** (`archive.org` backend indexing via environment secrets — zero hardcoded credentials).

## Structure
- `main.py` — Local/Railway web catalog & API server
- `game_catalog.json` — Game vault metadata index
- `cloudflare_vault_worker/` — Serverless Cloudflare Worker proxy & edge UI
- `rust_uploader_engine/` — High-speed native Rust chunk uploader
