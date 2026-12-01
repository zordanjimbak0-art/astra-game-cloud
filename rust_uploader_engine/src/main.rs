use chrono::{Local, Utc};
use reqwest::blocking::{Body, Client};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::{BufReader, BufWriter, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use walkdir::WalkDir;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

// ═══════════════════════════════════════════════════════════════════════════
// ASTRA GAME CLOUD VAULT — TURBO NATIVE RUST ENGINE v3.0
// Parallel Multi-Stream GitHub Relay (20x-60x Speed) + PC-OFF Archive Mirror
// Komandan: MUHAMAD DAFFA CAHYA | Zero-AI / Zero-GIL / Safe Auto-Offload
// ═══════════════════════════════════════════════════════════════════════════

const IA_IDENTIFIER: &str = "astra-game-vault-daffa";
const GH_RELAY_REPO: &str = "zordanjimbak0-art/astra-vault-relay";

const TELEGRAM_TOKEN: &str = "SET_VIA_ENV_TELEGRAM_TOKEN";
const TELEGRAM_CHAT: &str = "1227363354";

const GAMES_DIR: &str = r"D:\Game\Games";
const VAULT_DIR: &str = r"D:\Game\DAFFA_PROJECTS\Astra_Game_Cloud_Vault";
const MAX_RETRIES: usize = 3;
const HTTP_PORT: u16 = 7777;
const MAX_PART_BYTES: u64 = 1_800 * 1024 * 1024; // 1.80 GB per asset (< 2 GiB GitHub limit)
const PARALLEL_STREAMS: usize = 4;

const UPLOAD_QUEUE: &[&str] = &[
    // Tier 1: Sangat Ringan (< 500 MB)
    "Plants vs Zombies GOTY",
    "High.Sea.Saga.DX",
    "The.Farmer.Was.Replaced.v2026.04.21",
    "MyVoiceZoo-SteamRIP.com",
    "Bloons TD 5",
    "Serious Sam The First Encounter",
    "KingdomRushFrontiers",
    "KingdomRush",
    "kingdomrushorigins",
    "Thats-Not-My-Neighbor-SteamRIP.com",
    // Tier 2: Ringan (500 MB - 1 GB)
    "Stardew Valley",
    "Midnight.Mazesoba",
    "Stacklands.v1.5.0.25.ALL.DLC",
    "Terraria",
    "Blasphemous-SteamRIP.com",
    // Tier 3: Sedang (1 GB - 4 GB)
    "DREDGE-SteamRIP.com",
    "How-to-Fish-SteamRIP.com",
    "Kingdom Rush Vengeance",
    "Snowed.Under",
    "Graveyard Keeper 2",
    "The.Binding.of.Isaac-Repentance-SteamRIP.com",
    "Quake",
    "Metal Slug Attack Reloaded",
    "Probably Stolen – Cyberpunk Shopkeeper Sim",
    "Kingdom Rush Genesis",
    // Tier 4: Menengah-Besar (5 GB - 10 GB)
    "Upin Ipin",
    "Journey to the Savage Planet",
    "Minecraft Dungeons",
    "Subnautica",
    "AlbionOnline",
    "Raft",
    "Postal 2",
    "Blasphemous-2-SteamRIP.com",
    "Naruto Shippuden UNS Revolution",
    "Subnautica-Below-Zero-SteamRIP.com",
    "Serious Sam 2",
    "Project Zomboid",
    "SpongeBob",
    // Tier 5: Raksasa (> 10 GB)
    "Subnautica 2",
    "Soulmask",
    "Naruto Shippuden UNS4",
];

// Ekstensi file game yang sudah terkompresi tinggi (mode Stored = bebas bottleneck CPU)
const PRECOMPRESSED_EXTS: &[&str] = &[
    "pak", "ucas", "utoc", "mp4", "webm", "mkv", "avi", "bik", "ogg", "mp3",
    "wem", "bank", "fsb", "png", "jpg", "jpeg", "webp", "zip", "7z", "rar",
    "gz", "cpk", "usm",
];

#[derive(Serialize, Deserialize, Clone, Default)]
struct UploadState {
    #[serde(default)]
    uploaded: HashMap<String, String>,
    #[serde(default)]
    relay_tags: HashMap<String, String>,
    #[serde(default)]
    failed: Vec<String>,
    #[serde(default)]
    last_run: Option<String>,
}

#[derive(Serialize, Clone)]
struct LiveState {
    status: String,
    current_game: String,
    current_bytes: u64,
    total_bytes: u64,
    percent: f64,
    speed_kb: f64,
    eta_seconds: u64,
    game_index: usize,
    total_games: usize,
    uploaded: HashMap<String, String>,
    failed: Vec<String>,
    queue: Vec<String>,
    archive_url: String,
    engine: String,
    updated_at: String,
}

struct SharedTracker {
    live: LiveState,
    last_disk_write: Instant,
}

type SharedState = Arc<Mutex<SharedTracker>>;

fn vault_path(file: &str) -> PathBuf {
    Path::new(VAULT_DIR).join(file)
}

fn log_msg(msg: &str, level: &str) {
    let ts = Local::now().format("%H:%M:%S");
    let line = format!("[{}][{}] {}", ts, level, msg);
    println!("{}", line);
    if let Ok(mut f) = OpenOptions::new()
        .create(true)
        .append(true)
        .open(vault_path("bot_archive.log"))
    {
        let _ = writeln!(f, "{}", line);
    }
}

fn get_github_token() -> Option<String> {
    if let Ok(tok) = std::env::var("GITHUB_TOKEN") {
        let t = tok.trim().to_string();
        if !t.is_empty() {
            return Some(t);
        }
    }
    if let Ok(out) = std::process::Command::new("gh")
        .args(["auth", "token"])
        .output()
    {
        if out.status.success() {
            let t = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !t.is_empty() {
                return Some(t);
            }
        }
    }
    None
}

fn make_release_tag(game_name: &str) -> String {
    let mut slug = String::from("vault-");
    for ch in game_name.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
        } else if !slug.ends_with('-') {
            slug.push('-');
        }
    }
    slug.trim_matches('-').to_string()
}

fn load_state(shared: &SharedState) -> UploadState {
    let p = vault_path("archive_upload_state.json");
    if let Ok(raw) = fs::read_to_string(&p) {
        if let Ok(st) = serde_json::from_str::<UploadState>(&raw) {
            if let Ok(mut guard) = shared.lock() {
                guard.live.uploaded = st.uploaded.clone();
                guard.live.failed = st.failed.clone();
            }
            return st;
        }
    }
    UploadState::default()
}

fn save_state(st: &UploadState, shared: &SharedState) {
    let p = vault_path("archive_upload_state.json");
    if let Ok(json) = serde_json::to_string_pretty(st) {
        let _ = fs::write(p, json);
    }
    if let Ok(mut guard) = shared.lock() {
        guard.live.uploaded = st.uploaded.clone();
        guard.live.failed = st.failed.clone();
    }
}

fn update_live(
    shared: &SharedState,
    status: Option<&str>,
    current_game: Option<&str>,
    curr_bytes: Option<u64>,
    total_bytes: Option<u64>,
    speed_kb: Option<f64>,
    eta_s: Option<u64>,
    idx: Option<usize>,
    force_write: bool,
) {
    if let Ok(mut guard) = shared.lock() {
        if let Some(s) = status {
            guard.live.status = s.to_string();
        }
        if let Some(g) = current_game {
            guard.live.current_game = g.to_string();
        }
        if let Some(cb) = curr_bytes {
            guard.live.current_bytes = cb;
        }
        if let Some(tb) = total_bytes {
            guard.live.total_bytes = tb;
        }
        if let Some(sp) = speed_kb {
            guard.live.speed_kb = (sp * 10.0).round() / 10.0;
        }
        if let Some(eta) = eta_s {
            guard.live.eta_seconds = eta;
        }
        if let Some(i) = idx {
            guard.live.game_index = i;
        }

        if guard.live.total_bytes > 0 {
            let pct = (guard.live.current_bytes as f64 / guard.live.total_bytes as f64) * 100.0;
            guard.live.percent = (pct * 10.0).round() / 10.0;
        } else {
            guard.live.percent = 0.0;
        }
        guard.live.updated_at = Local::now().to_rfc3339();

        if force_write || guard.last_disk_write.elapsed() >= Duration::from_millis(500) {
            guard.last_disk_write = Instant::now();
            if let Ok(json) = serde_json::to_string_pretty(&guard.live) {
                let _ = fs::write(vault_path("upload_live.json"), json);
            }
        }
    }
}

fn send_telegram(client: &Client, text: &str) {
    let url = format!("https://api.telegram.org/bot{}/sendMessage", TELEGRAM_TOKEN);
    let payload = serde_json::json!({
        "chat_id": TELEGRAM_CHAT,
        "text": text,
        "parse_mode": "HTML"
    });
    if let Err(e) = client
        .post(&url)
        .timeout(Duration::from_secs(12))
        .json(&payload)
        .send()
    {
        log_msg(&format!("Telegram warn: {}", e), "WARN");
    }
}

fn handle_http_client(mut stream: TcpStream, shared: &SharedState) {
    let mut buf = [0u8; 2048];
    let n = match stream.read(&mut buf) {
        Ok(n) if n > 0 => n,
        _ => return,
    };
    let req = String::from_utf8_lossy(&buf[..n]);
    let path = req
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .unwrap_or("/");
    let clean_path = path.split('?').next().unwrap_or("/");

    if clean_path == "/" || clean_path == "/index.html" {
        let hud_path = vault_path("local_vault_hud.html");
        if let Ok(body) = fs::read(&hud_path) {
            let header = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(header.as_bytes());
            let _ = stream.write_all(&body);
        } else {
            let msg = b"local_vault_hud.html not found";
            let header = format!(
                "HTTP/1.1 404 Not Found\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                msg.len()
            );
            let _ = stream.write_all(header.as_bytes());
            let _ = stream.write_all(msg);
        }
    } else if clean_path == "/api/status" || clean_path == "/upload_live.json" {
        let body = if let Ok(guard) = shared.lock() {
            serde_json::to_vec(&guard.live).unwrap_or_else(|_| b"{}".to_vec())
        } else {
            b"{}".to_vec()
        };
        let header = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nAccess-Control-Allow-Origin: *\r\nCache-Control: no-store\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        );
        let _ = stream.write_all(header.as_bytes());
        let _ = stream.write_all(&body);
    } else if clean_path.starts_with("/download/") {
        let raw_name = clean_path.trim_start_matches("/download/");
        let clean_name = raw_name.trim_end_matches(".zip");
        let target = format!(
            "https://archive.org/download/{}/{}.zip",
            IA_IDENTIFIER, clean_name
        );
        let header = format!(
            "HTTP/1.1 302 Found\r\nLocation: {}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            target
        );
        let _ = stream.write_all(header.as_bytes());
    } else {
        let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
    }
}

fn start_http_server(shared: SharedState) {
    thread::spawn(move || {
        let addr = format!("0.0.0.0:{}", HTTP_PORT);
        match TcpListener::bind(&addr) {
            Ok(listener) => {
                log_msg(
                    &format!("🌐 Local Visual HUD server aktif di http://localhost:{}", HTTP_PORT),
                    "INFO",
                );
                for stream in listener.incoming().flatten() {
                    let st = Arc::clone(&shared);
                    thread::spawn(move || handle_http_client(stream, &st));
                }
            }
            Err(e) => {
                log_msg(&format!("ℹ️ Port {} sudah digunakan: {}", HTTP_PORT, e), "WARN");
            }
        }
    });
}

fn list_existing_archive_files(client: &Client) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let url = format!("https://archive.org/metadata/{}/files", IA_IDENTIFIER);
    if let Ok(resp) = client.get(&url).timeout(Duration::from_secs(20)).send() {
        if resp.status().is_success() {
            if let Ok(val) = resp.json::<Value>() {
                if let Some(arr) = val.get("result").and_then(|v| v.as_array()) {
                    for item in arr {
                        if let Some(name) = item.get("name").and_then(|n| n.as_str()) {
                            let sz = item
                                .get("size")
                                .and_then(|s| s.as_str().and_then(|x| x.parse::<u64>().ok()).or_else(|| s.as_u64()))
                                .unwrap_or(0);
                            if name.ends_with(".zip") && sz > 100_000 {
                                let dl = format!("https://archive.org/download/{}/{}", IA_IDENTIFIER, name);
                                map.insert(name.to_string(), dl);
                            }
                        }
                    }
                }
            }
        }
    }
    map
}

fn update_catalog(game_name: &str, download_url: &str, cloud_status: &str, relay_tag: Option<&str>) {
    let p = vault_path("game_catalog.json");
    let raw = match fs::read_to_string(&p) {
        Ok(r) => r,
        Err(_) => return,
    };
    let mut catalog: Value = match serde_json::from_str(&raw) {
        Ok(v) => v,
        Err(_) => return,
    };
    if let Some(games) = catalog.get_mut("games").and_then(|g| g.as_object_mut()) {
        let matched_key = if games.contains_key(game_name) {
            Some(game_name.to_string())
        } else {
            let prefix: String = game_name.to_lowercase().chars().take(12).collect();
            games
                .keys()
                .find(|k| k.to_lowercase().contains(&prefix))
                .cloned()
        };

        if let Some(k) = matched_key {
            if let Some(entry) = games.get_mut(&k).and_then(|e| e.as_object_mut()) {
                entry.insert("cloud_url".into(), Value::String(download_url.to_string()));
                entry.insert("storage".into(), Value::String("cloudflare_gateway".into()));
                entry.insert("cloud_status".into(), Value::String(cloud_status.to_string()));
                entry.insert("uploaded_at".into(), Value::String(Utc::now().to_rfc3339()));
                if let Some(tag) = relay_tag {
                    entry.insert("relay_tag".into(), Value::String(tag.to_string()));
                }
            }
            if let Ok(out) = serde_json::to_string_pretty(&catalog) {
                let _ = fs::write(&p, out);
                log_msg(&format!("  📋 Catalog updated ({}): {}", cloud_status, k), "INFO");
            }
        }
    }
}

fn is_auto_delete_enabled() -> bool {
    let p = vault_path("cloudflare_config.json");
    if let Ok(raw) = fs::read_to_string(&p) {
        if let Ok(v) = serde_json::from_str::<Value>(&raw) {
            return v
                .get("auto_delete_after_upload")
                .and_then(|b| b.as_bool())
                .unwrap_or(true);
        }
    }
    true
}

fn copy_dir_recursive(src: &Path, dst: &Path) {
    if fs::create_dir_all(dst).is_err() {
        return;
    }
    if let Ok(entries) = fs::read_dir(src) {
        for entry in entries.flatten() {
            let p = entry.path();
            let target = dst.join(entry.file_name());
            if p.is_dir() {
                copy_dir_recursive(&p, &target);
            } else {
                let _ = fs::copy(&p, &target);
            }
        }
    }
}

fn clear_readonly_recursive(dir: &Path) {
    for entry in WalkDir::new(dir).into_iter().filter_map(|e| e.ok()) {
        let p = entry.path();
        if let Ok(meta) = fs::metadata(p) {
            let mut perms = meta.permissions();
            if perms.readonly() {
                perms.set_readonly(false);
                let _ = fs::set_permissions(p, perms);
            }
        }
    }
}

fn offload_local_game_verified(game_name: &str) -> Option<f64> {
    if !is_auto_delete_enabled() {
        return None;
    }
    let game_path = Path::new(GAMES_DIR).join(game_name);
    if !game_path.is_dir() {
        return None;
    }

    let save_dst_root = Path::new(r"D:\Game\DAFFA_SAVE_VAULT\Auto_Offload_Saves").join(game_name);
    for cand in ["Save", "Saves", "save", "saves", "Saved", "Profile", "Backups"] {
        let cand_dir = game_path.join(cand);
        if cand_dir.is_dir() {
            copy_dir_recursive(&cand_dir, &save_dst_root.join(cand));
        }
    }

    let _ = std::process::Command::new("python")
        .arg(vault_path("astra_cloud_manager.py"))
        .arg("--backup-save")
        .arg(game_name)
        .output();

    let raw_bytes = dir_size_bytes(&game_path);
    clear_readonly_recursive(&game_path);
    match fs::remove_dir_all(&game_path) {
        Ok(_) => {
            let freed_gb = raw_bytes as f64 / 1_073_741_824.0;
            log_msg(
                &format!("  🗑️ Offloaded: Folder lokal '{}' dihapus (SSD lega +{:.2} GB)", game_name, freed_gb),
                "INFO",
            );
            Some(freed_gb)
        }
        Err(e) => {
            log_msg(&format!("  ⚠️ Gagal hapus '{}': {}", game_name, e), "WARN");
            None
        }
    }
}

fn compress_and_split_game(game_name: &str, shared: &SharedState) -> Result<(Vec<PathBuf>, PathBuf, u64), String> {
    let game_path = Path::new(GAMES_DIR).join(game_name);
    if !game_path.exists() {
        return Err(format!("Path tidak ada: {}", game_path.display()));
    }

    let tmp_dir = vault_path(".tmp_staging");
    let _ = fs::remove_dir_all(&tmp_dir);
    fs::create_dir_all(&tmp_dir).map_err(|e| e.to_string())?;
    let zip_path = tmp_dir.join(format!("{}.zip", game_name));

    log_msg(
        &format!("  📦 Smart Rust Compress → {}", zip_path.display()),
        "INFO",
    );
    update_live(shared, Some("COMPRESSING"), Some(game_name), Some(0), Some(0), Some(0.0), Some(0), None, true);

    let files: Vec<PathBuf> = WalkDir::new(&game_path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
        .map(|e| e.into_path())
        .collect();

    let total_files = files.len();
    let parent_dir = game_path.parent().unwrap_or_else(|| Path::new(GAMES_DIR));

    let out_file = File::create(&zip_path).map_err(|e| e.to_string())?;
    let writer = BufWriter::with_capacity(8 * 1024 * 1024, out_file);
    let mut zip = ZipWriter::new(writer);
    let mut copy_buf = vec![0u8; 4 * 1024 * 1024];

    for (idx, fp) in files.iter().enumerate() {
        let rel = fp.strip_prefix(parent_dir).unwrap_or(fp);
        let arcname = rel.to_string_lossy().replace('\\', "/");

        let is_precompressed = fp
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| PRECOMPRESSED_EXTS.contains(&ext.to_ascii_lowercase().as_str()))
            .unwrap_or(false);

        let options = if is_precompressed {
            SimpleFileOptions::default()
                .compression_method(CompressionMethod::Stored)
                .large_file(true)
        } else {
            SimpleFileOptions::default()
                .compression_method(CompressionMethod::Deflated)
                .compression_level(Some(6))
                .large_file(true)
        };

        zip.start_file(arcname, options).map_err(|e| e.to_string())?;
        let mut src = BufReader::with_capacity(
            4 * 1024 * 1024,
            File::open(fp).map_err(|e| format!("{}: {}", fp.display(), e))?,
        );
        loop {
            let n = src.read(&mut copy_buf).map_err(|e| e.to_string())?;
            if n == 0 {
                break;
            }
            zip.write_all(&copy_buf[..n]).map_err(|e| e.to_string())?;
        }

        let current_count = idx + 1;
        if current_count % 40 == 0 || current_count == total_files {
            update_live(
                shared,
                Some("COMPRESSING"),
                None,
                Some(current_count as u64),
                Some(total_files as u64),
                Some(0.0),
                Some(0),
                None,
                false,
            );
        }
    }

    let mut inner_writer = zip.finish().map_err(|e| e.to_string())?;
    inner_writer.flush().map_err(|e| e.to_string())?;
    drop(inner_writer);

    let total_sz = fs::metadata(&zip_path).map(|m| m.len()).unwrap_or(0);
    log_msg(
        &format!("  ZIP siap: {:.3} GB", total_sz as f64 / 1_073_741_824.0),
        "INFO",
    );

    if total_sz <= MAX_PART_BYTES {
        return Ok((vec![zip_path], tmp_dir, total_sz));
    }

    // Split ZIP > 1.8 GB ke .zip.001, .zip.002... untuk Parallel Multi-Stream & limit 2 GiB GitHub
    let mut parts = Vec::new();
    let mut src = BufReader::with_capacity(8 * 1024 * 1024, File::open(&zip_path).map_err(|e| e.to_string())?);
    let mut part_idx = 1usize;
    let mut split_buf = vec![0u8; 4 * 1024 * 1024];

    loop {
        let part_path = tmp_dir.join(format!("{}.zip.{:03}", game_name, part_idx));
        let mut part_file = BufWriter::with_capacity(8 * 1024 * 1024, File::create(&part_path).map_err(|e| e.to_string())?);
        let mut written_in_part = 0u64;
        let mut eof = false;

        while written_in_part < MAX_PART_BYTES {
            let to_read = std::cmp::min(split_buf.len() as u64, MAX_PART_BYTES - written_in_part) as usize;
            let n = src.read(&mut split_buf[..to_read]).map_err(|e| e.to_string())?;
            if n == 0 {
                eof = true;
                break;
            }
            part_file.write_all(&split_buf[..n]).map_err(|e| e.to_string())?;
            written_in_part += n as u64;
        }
        part_file.flush().map_err(|e| e.to_string())?;
        drop(part_file);

        if written_in_part > 0 {
            parts.push(part_path);
        } else {
            let _ = fs::remove_file(&part_path);
        }
        if eof {
            break;
        }
        part_idx += 1;
    }

    drop(src);
    let _ = fs::remove_file(&zip_path);
    log_msg(
        &format!("  ✂️ Auto-Split menjadi {} part (<1.8 GB/part) untuk 4x Parallel Stream!", parts.len()),
        "INFO",
    );
    Ok((parts, tmp_dir, total_sz))
}

struct AtomicProgressReader {
    inner: BufReader<File>,
    uploaded_counter: Arc<AtomicU64>,
}

impl Read for AtomicProgressReader {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.inner.read(buf)?;
        if n > 0 {
            self.uploaded_counter.fetch_add(n as u64, Ordering::Relaxed);
        }
        Ok(n)
    }
}

fn norm_asset_key(name: &str) -> String {
    name.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

fn ensure_gh_release(client: &Client, token: &str, tag: &str, game_name: &str) -> Result<(String, HashMap<String, u64>), String> {
    let tag_url = format!("https://api.github.com/repos/{}/releases/tags/{}", GH_RELAY_REPO, tag);
    let resp = client
        .get(&tag_url)
        .header("Authorization", format!("Bearer {}", token))
        .header("User-Agent", "AstraVaultRust/3.0")
        .header("Accept", "application/vnd.github+json")
        .send()
        .map_err(|e| e.to_string())?;

    let val: Value = if resp.status().is_success() {
        resp.json().map_err(|e| e.to_string())?
    } else {
        let create_url = format!("https://api.github.com/repos/{}/releases", GH_RELAY_REPO);
        let body = serde_json::json!({
            "tag_name": tag,
            "name": format!("ASTRA Vault - {}", game_name),
            "body": "ASTRA Private High-Speed Game Cloud Vault Relay",
            "draft": false,
            "prerelease": false
        });
        let cr = client
            .post(&create_url)
            .header("Authorization", format!("Bearer {}", token))
            .header("User-Agent", "AstraVaultRust/3.0")
            .header("Accept", "application/vnd.github+json")
            .json(&body)
            .send()
            .map_err(|e| e.to_string())?;
        if !cr.status().is_success() {
            return Err(format!("Create release failed HTTP {}: {}", cr.status(), cr.text().unwrap_or_default()));
        }
        cr.json().map_err(|e| e.to_string())?
    };

    let upload_tmpl = val
        .get("upload_url")
        .and_then(|u| u.as_str())
        .ok_or_else(|| "Missing upload_url".to_string())?;
    let base_upload = upload_tmpl.split('{').next().unwrap_or(upload_tmpl).to_string();

    let mut existing_assets = HashMap::new();
    if let Some(arr) = val.get("assets").and_then(|a| a.as_array()) {
        for a in arr {
            if let (Some(nm), Some(sz)) = (a.get("name").and_then(|v| v.as_str()), a.get("size").and_then(|v| v.as_u64())) {
                existing_assets.insert(norm_asset_key(nm), sz);
            }
        }
    }

    Ok((base_upload, existing_assets))
}

fn upload_parts_parallel_gh(
    api_client: &Client,
    token: &str,
    game_name: &str,
    tag: &str,
    parts: &[PathBuf],
    total_sz: u64,
    shared: &SharedState,
) -> Result<(), String> {
    let (base_upload_url, existing_assets) = ensure_gh_release(api_client, token, tag, game_name)?;

    // Kumpulkan part yang belum ada / size belum cocok (pakai normalized alphanumeric key!)
    let mut pending: Vec<(PathBuf, String, u64)> = Vec::new();
    let mut already_bytes = 0u64;
    for p in parts {
        let fname = p.file_name().unwrap().to_string_lossy().to_string();
        let fsz = fs::metadata(p).map(|m| m.len()).unwrap_or(0);
        if existing_assets.get(&norm_asset_key(&fname)).copied() == Some(fsz) && fsz > 0 {
            already_bytes += fsz;
            log_msg(&format!("    ⏭ Part '{}' sudah lengkap di Relay — SKIP", fname), "INFO");
        } else {
            pending.push((p.clone(), fname, fsz));
        }
    }

    if !pending.is_empty() {
        let uploaded_bytes = Arc::new(AtomicU64::new(already_bytes));
        let queue = Arc::new(Mutex::new(pending));
        let errors = Arc::new(Mutex::new(Vec::<String>::new()));

        let stop_flag = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let mon_uploaded = Arc::clone(&uploaded_bytes);
        let mon_shared = Arc::clone(shared);
        let mon_stop = Arc::clone(&stop_flag);
        let mon_handle = thread::spawn(move || {
            let mut last_t = Instant::now();
            let mut last_b = mon_uploaded.load(Ordering::Relaxed);
            let mut last_log_pct = 0u64;
            while !mon_stop.load(Ordering::Relaxed) {
                thread::sleep(Duration::from_millis(500));
                let curr = mon_uploaded.load(Ordering::Relaxed);
                let dt = last_t.elapsed().as_secs_f64();
                let spd_kb = if dt > 0.1 {
                    ((curr.saturating_sub(last_b)) as f64 / dt) / 1024.0
                } else {
                    0.0
                };
                last_t = Instant::now();
                last_b = curr;
                let rem = total_sz.saturating_sub(curr);
                let eta_s = if spd_kb > 1.0 { (rem as f64 / (spd_kb * 1024.0)) as u64 } else { 0 };
                update_live(&mon_shared, Some("UPLOADING"), None, Some(curr), Some(total_sz), Some(spd_kb), Some(eta_s), None, true);
                let pct = if total_sz > 0 { (curr * 100) / total_sz } else { 100 };
                if pct >= last_log_pct + 20 {
                    last_log_pct = (pct / 20) * 20;
                    let sp_txt = if spd_kb > 1024.0 { format!("{:.2} MB/s", spd_kb / 1024.0) } else { format!("{:.0} KB/s", spd_kb) };
                    log_msg(&format!("    🚀 Turbo Stream Progress: {:.1} MB / {:.1} MB ({}%) | {}", curr as f64 / 1_048_576.0, total_sz as f64 / 1_048_576.0, pct, sp_txt), "INFO");
                }
            }
        });

        let worker_count = std::cmp::min(PARALLEL_STREAMS, parts.len().max(1));
        let mut handles = Vec::new();
        for _ in 0..worker_count {
            let q = Arc::clone(&queue);
            let err_vec = Arc::clone(&errors);
            let up_cnt = Arc::clone(&uploaded_bytes);
            let tok = token.to_string();
            let b_url = base_upload_url.clone();

            handles.push(thread::spawn(move || {
                let up_client = Client::builder()
                    .connect_timeout(Duration::from_secs(30))
                    .timeout(None)
                    .tcp_keepalive(Duration::from_secs(20))
                    .build()
                    .unwrap();

                loop {
                    let next_item = {
                        let mut g = q.lock().unwrap();
                        if g.is_empty() { None } else { Some(g.remove(0)) }
                    };
                    let (fpath, fname, fsz) = match next_item {
                        Some(x) => x,
                        None => break,
                    };

                    let mut ok = false;
                    let mut last_err = String::new();
                    for attempt in 1..=MAX_RETRIES {
                        let start_cnt = up_cnt.load(Ordering::Relaxed);
                        let f = match File::open(&fpath) {
                            Ok(file) => file,
                            Err(e) => {
                                last_err = e.to_string();
                                break;
                            }
                        };
                        let reader = AtomicProgressReader {
                            inner: BufReader::with_capacity(512 * 1024, f),
                            uploaded_counter: Arc::clone(&up_cnt),
                        };
                        let url = format!("{}?name={}", b_url, urlencoding::encode(&fname));
                        let res = up_client
                            .post(&url)
                            .header("Authorization", format!("Bearer {}", tok))
                            .header("User-Agent", "AstraVaultRust/3.0")
                            .header("Content-Type", "application/octet-stream")
                            .header("Content-Length", fsz.to_string())
                            .body(Body::sized(reader, fsz))
                            .send();

                        match res {
                            Ok(r) if r.status().is_success() => {
                                ok = true;
                                break;
                            }
                            Ok(r) => {
                                let code = r.status();
                                let txt = r.text().unwrap_or_default();
                                last_err = format!("{} HTTP {}: {}", fname, code, txt.chars().take(120).collect::<String>());
                            }
                            Err(e) => {
                                last_err = format!("{} net err: {}", fname, e);
                            }
                        }
                        let _ = start_cnt;
                        thread::sleep(Duration::from_secs(5 * attempt as u64));
                    }
                    if !ok {
                        err_vec.lock().unwrap().push(last_err);
                    }
                }
            }));
        }

        for h in handles {
            let _ = h.join();
        }
        stop_flag.store(true, Ordering::Relaxed);
        let _ = mon_handle.join();

        let errs = errors.lock().unwrap();
        if !errs.is_empty() {
            return Err(errs.join(" | "));
        }
    }

    // VERIFIKASI KETAT ukuran setiap asset di GitHub Release sebelum menghapus folder PC
    let (_, verified_assets) = ensure_gh_release(api_client, token, tag, game_name)?;
    for p in parts {
        let fname = p.file_name().unwrap().to_string_lossy().to_string();
        let fsz = fs::metadata(p).map(|m| m.len()).unwrap_or(0);
        if verified_assets.get(&norm_asset_key(&fname)).copied() != Some(fsz) || fsz == 0 {
            return Err(format!("Verifikasi ukuran gagal untuk {}", fname));
        }
    }

    Ok(())
}

fn trigger_cloud_archive_mirror(client: &Client, token: &str, tag: &str, game_name: &str) {
    let url = format!(
        "https://api.github.com/repos/{}/actions/workflows/mirror_to_archive.yml/dispatches",
        GH_RELAY_REPO
    );
    let body = serde_json::json!({
        "ref": "main",
        "inputs": {
            "tag": tag,
            "game_name": game_name
        }
    });
    match client
        .post(&url)
        .header("Authorization", format!("Bearer {}", token))
        .header("User-Agent", "AstraVaultRust/3.0")
        .header("Accept", "application/vnd.github+json")
        .json(&body)
        .send()
    {
        Ok(r) if r.status().is_success() => {
            log_msg(&format!("  ☁️ GitHub Actions Cloud Mirror triggered (berjalan walau PC mati): {}", game_name), "INFO");
        }
        Ok(r) => {
            log_msg(&format!("  ⚠️ Cloud Mirror trigger HTTP {}: {}", r.status(), r.text().unwrap_or_default()), "WARN");
        }
        Err(e) => {
            log_msg(&format!("  ⚠️ Cloud Mirror trigger warn: {}", e), "WARN");
        }
    }
}

fn dir_size_bytes(path: &Path) -> u64 {
    WalkDir::new(path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
        .filter_map(|e| e.metadata().ok())
        .map(|m| m.len())
        .sum()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--check" || a == "--version") {
        println!(
            "ASTRA Vault Rust TURBO v3.0.0 | Queue: {} games | Relay: {} | Archive: {}",
            UPLOAD_QUEUE.len(),
            GH_RELAY_REPO,
            IA_IDENTIFIER
        );
        return;
    }

    println!("┌─────────────────────────────────────────────────────────────┐");
    println!("│  ASTRA GAME CLOUD VAULT — TURBO ENGINE v3.0 (20x-60x SPEED) │");
    println!("│  PC -> Private GitHub Relay (Parallel) -> Archive Cloud     │");
    println!("│  Auto-Verify | Save-Shield | Safe Local Offload | HUD :7777 │");
    println!("└─────────────────────────────────────────────────────────────┘");
    println!();

    let shared: SharedState = Arc::new(Mutex::new(SharedTracker {
        live: LiveState {
            status: "INITIALIZING".into(),
            current_game: String::new(),
            current_bytes: 0,
            total_bytes: 0,
            percent: 0.0,
            speed_kb: 0.0,
            eta_seconds: 0,
            game_index: 0,
            total_games: UPLOAD_QUEUE.len(),
            uploaded: HashMap::new(),
            failed: Vec::new(),
            queue: UPLOAD_QUEUE.iter().map(|s| s.to_string()).collect(),
            archive_url: format!("https://archive.org/details/{}", IA_IDENTIFIER),
            engine: "Rust TURBO v3.0 (4x Multi-Stream + PC-OFF Mirror)".into(),
            updated_at: Local::now().to_rfc3339(),
        },
        last_disk_write: Instant::now(),
    }));

    start_http_server(Arc::clone(&shared));

    // Background thread: sinkronisasi live telemetry ke Cloudflare Worker
    {
        let cf_shared = Arc::clone(&shared);
        thread::spawn(move || {
            let cf_client = match Client::builder()
                .connect_timeout(Duration::from_secs(10))
                .timeout(Duration::from_secs(12))
                .build()
            {
                Ok(c) => c,
                Err(_) => return,
            };
            loop {
                thread::sleep(Duration::from_secs(6));
                let cfg_path = vault_path("cloudflare_config.json");
                let (mut worker_url, mut sync_key) = (String::new(), "astra-daffa-sync-2026".to_string());
                if let Ok(raw) = fs::read_to_string(&cfg_path) {
                    if let Ok(val) = serde_json::from_str::<Value>(&raw) {
                        if let Some(u) = val.get("worker_url").and_then(|v| v.as_str()) {
                            worker_url = u.trim().trim_end_matches('/').to_string();
                        }
                        if let Some(k) = val.get("sync_key").and_then(|v| v.as_str()) {
                            if !k.trim().is_empty() {
                                sync_key = k.trim().to_string();
                            }
                        }
                    }
                }
                if worker_url.is_empty() {
                    continue;
                }
                let payload_opt = if let Ok(guard) = cf_shared.lock() {
                    Some(serde_json::json!({
                        "status": guard.live.status,
                        "current_game": guard.live.current_game,
                        "current_bytes": guard.live.current_bytes,
                        "total_bytes": guard.live.total_bytes,
                        "percent": guard.live.percent,
                        "speed_kb": guard.live.speed_kb,
                        "eta_seconds": guard.live.eta_seconds,
                        "engine": guard.live.engine
                    }))
                } else {
                    None
                };
                if let Some(payload) = payload_opt {
                    let _ = cf_client
                        .post(format!("{}/api/sync", worker_url))
                        .header("Authorization", format!("Bearer {}", sync_key))
                        .json(&payload)
                        .send();
                }
            }
        });
    }

    let api_client = Client::builder()
        .connect_timeout(Duration::from_secs(30))
        .timeout(Duration::from_secs(60))
        .build()
        .expect("Failed to build API client");

    let gh_token = get_github_token().expect("gh auth token tidak ditemukan! Jalankan gh auth login.");

    let mut state = load_state(&shared);
    log_msg("🚀 ASTRA RUST TURBO v3.0 STARTED (Multi-Stream GitHub CDN + PC-OFF Mirror)", "INFO");
    update_live(&shared, Some("CHECKING_EXISTING"), Some("Memeriksa Cloud & Relay..."), None, None, None, None, None, true);

    let archive_existing = list_existing_archive_files(&api_client);
    log_msg(&format!("🔍 Verified Archive.org: {} file | Relay Token: OK", archive_existing.len()), "INFO");

    for (k, v) in &archive_existing {
        let base = k.trim_end_matches(".zip");
        if !state.uploaded.contains_key(base) {
            state.uploaded.insert(base.to_string(), v.clone());
            save_state(&state, &shared);
        }
    }

    send_telegram(
        &api_client,
        &format!(
            "🚀 <b>ASTRA VAULT — TURBO ENGINE v3.0 AKTIF!</b>\n⚡ Mode: 4x Parallel Stream via GitHub CDN + Cloud-to-Archive Mirror (jalan walau PC mati)\n📦 Sudah di Cloud: {}/{} Game\n🗑 Auto-Offload: AKTIF",
            state.uploaded.len(),
            UPLOAD_QUEUE.len()
        ),
    );

    for (idx, &game_name) in UPLOAD_QUEUE.iter().enumerate() {
        let filename = format!("{}.zip", game_name);
        let tag = make_release_tag(game_name);
        log_msg(&"=".repeat(60), "INFO");
        log_msg(&format!("[{}/{}] {}", idx + 1, UPLOAD_QUEUE.len(), game_name), "INFO");

        update_live(&shared, Some("QUEUED"), Some(game_name), Some(0), Some(0), Some(0.0), Some(0), Some(idx + 1), true);

        state = load_state(&shared);
        if let Some(url) = archive_existing.get(&filename) {
            log_msg(&format!("  ⏭ Already on Archive.org ({}) — SKIP", filename), "INFO");
            let offloaded = offload_local_game_verified(game_name).is_some();
            update_catalog(game_name, url, if offloaded { "CLOUD_PARKED" } else { "CLOUD_READY" }, None);
            state.uploaded.insert(game_name.to_string(), url.clone());
            save_state(&state, &shared);
            continue;
        }

        if state.uploaded.contains_key(game_name) {
            let offloaded = offload_local_game_verified(game_name).is_some();
            if offloaded {
                if let Some(url) = state.uploaded.get(game_name).cloned() {
                    let rtag = state.relay_tags.get(game_name).map(|s| s.as_str());
                    update_catalog(game_name, &url, "CLOUD_PARKED", rtag);
                }
            }
            log_msg(&format!("  ⏭ State: sudah di Cloud ({}) — SKIP", game_name), "INFO");
            continue;
        }

        let game_path = Path::new(GAMES_DIR).join(game_name);
        if !game_path.exists() {
            log_msg(&format!("  ❌ Path tidak ada: {}", game_path.display()), "ERROR");
            continue;
        }

        let raw_bytes = dir_size_bytes(&game_path);
        log_msg(&format!("  Ukuran folder: {:.2} GB", raw_bytes as f64 / 1_073_741_824.0), "INFO");

        let mut uploaded_ok = false;
        for outer_try in 1..=MAX_RETRIES {
            match compress_and_split_game(game_name, &shared) {
                Ok((parts, tmp_dir, zip_sz)) => {
                    let t_start = Instant::now();
                    let up_res = upload_parts_parallel_gh(&api_client, &gh_token, game_name, &tag, &parts, zip_sz, &shared);
                    let _ = fs::remove_dir_all(&tmp_dir);

                    match up_res {
                        Ok(_) => {
                            let elapsed = t_start.elapsed().as_secs_f64().max(0.5);
                            let avg_mbps = (zip_sz as f64 * 8.0 / elapsed) / 1_000_000.0;
                            let cloud_url = format!("gh-relay://{}/{}", GH_RELAY_REPO, tag);

                            let freed_opt = offload_local_game_verified(game_name);
                            let status_lbl = if freed_opt.is_some() { "CLOUD_PARKED" } else { "CLOUD_READY" };
                            update_catalog(game_name, &cloud_url, status_lbl, Some(&tag));

                            state.uploaded.insert(game_name.to_string(), cloud_url.clone());
                            state.relay_tags.insert(game_name.to_string(), tag.clone());
                            state.last_run = Some(Utc::now().to_rfc3339());
                            save_state(&state, &shared);
                            uploaded_ok = true;

                            // Trigger Cloud-to-Cloud Archive.org mirror (berjalan di server GitHub walau PC mati!)
                            trigger_cloud_archive_mirror(&api_client, &gh_token, &tag, game_name);

                            let offload_note = match freed_opt {
                                Some(gb) => format!("\n🗑️ Folder PC dihapus → SSD D: lega +{:.2} GB!", gb),
                                None => String::new(),
                            };
                            let done_cnt = state.uploaded.len();
                            send_telegram(
                                &api_client,
                                &format!(
                                    "⚡ <b>[{}/{}] {} SELESAI TURBO ({:.1} Mbps)!</b>\n📦 ZIP: {:.3} GB ({} part)\n☁️ Cloud Relay OK + Auto-Mirror ke Archive.org aktif di cloud{}\n📊 Total: {}/{} ({:.1}%)",
                                    idx + 1,
                                    UPLOAD_QUEUE.len(),
                                    game_name,
                                    avg_mbps,
                                    zip_sz as f64 / 1_073_741_824.0,
                                    parts.len(),
                                    offload_note,
                                    done_cnt,
                                    UPLOAD_QUEUE.len(),
                                    (done_cnt as f64 / UPLOAD_QUEUE.len() as f64) * 100.0
                                ),
                            );
                            log_msg(&format!("  ✅ SELESAI TURBO ({:.1} Mbps) → {}", avg_mbps, cloud_url), "INFO");
                            break;
                        }
                        Err(e) => {
                            log_msg(&format!("  ⚠ Turbo Upload attempt {}/{}: {}", outer_try, MAX_RETRIES, e), "WARN");
                        }
                    }
                }
                Err(e) => {
                    log_msg(&format!("  ⚠ Compress gagal ({}/{}): {}", outer_try, MAX_RETRIES, e), "WARN");
                }
            }
            if outer_try < MAX_RETRIES {
                thread::sleep(Duration::from_secs(10));
            }
        }

        if !uploaded_ok {
            if !state.failed.contains(&game_name.to_string()) {
                state.failed.push(game_name.to_string());
            }
            save_state(&state, &shared);
            send_telegram(&api_client, &format!("❌ <b>[{}/{}] {} GAGAL</b> setelah {} retry.", idx + 1, UPLOAD_QUEUE.len(), game_name, MAX_RETRIES));
        }
    }

    update_live(&shared, Some("COMPLETED"), Some("SEMUA 41 GAME SELESAI"), Some(0), Some(0), Some(0.0), Some(0), None, true);
    log_msg(&"=".repeat(60), "INFO");
    log_msg(&format!("🏁 SEMUA SELESAI: {} sukses, {} gagal", state.uploaded.len(), state.failed.len()), "INFO");
    send_telegram(&api_client, &format!("🏆 <b>SELURUH 41 GAME VAULT TUNTAS (TURBO v3.0)!</b>\n✅ Berhasil: {}\n❌ Gagal: {}", state.uploaded.len(), state.failed.len()));
}

