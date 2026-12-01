# ASTRA Game Cloud Vault — Native Rust Uploader Engine v2.0

High-performance Zero-AI / Zero-GIL Internet Archive S3 uploader written in Rust (`x86_64-pc-windows-gnu`).

## Features
- **Smart Adaptive ZIP:** Stores pre-compressed assets (`.pak`, `.ucas`, `.mp4`, `.bik`, `.ogg`, `.wem`) directly and deflates compressible files with 8 MB native I/O buffers.
- **Drive-D Safe Staging:** Stages temporary multi-GB archives on `D:\` instead of `%TEMP%` (`C:\`).
- **Fixed Content-Length S3 Stream:** Uses `reqwest::blocking::Body::sized` over HTTP/1.1 with unlimited stream duration for 20+ GB archives.
- **Built-in HUD Server:** Serves live upload telemetry on `http://localhost:7777`.

## Build
```powershell
cargo build --release
```
