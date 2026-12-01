use chrono::{Local, Utc};
use reqwest::blocking::{Body, Client};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::{BufReader, BufWriter, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use walkdir::WalkDir;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

// ═══════════════════════════════════════════════════════════════════════════
// ASTRA GAME CLOUD VAULT — NATIVE RUST ENGINE v2.0 (ZERO-AI / ZERO-GIL)
// Komandan: MUHAMAD DAFFA CAHYA | Ryzen 5 5600 Optimized
// ═══════════════════════════════════════════════════════════════════════════

const IA_ACCESS_KEY: &str = "SET_VIA_ENV_IA_ACCESS_KEY";
const IA_SECRET_KEY: &str = "SET_VIA_ENV_IA_SECRET_KEY";
const IA_ENDPOINT: &str = "https://s3.us.archive.org";
const IA_IDENTIFIER: &str = "astra-game-vault-daffa";

const TELEGRAM_TOKEN: &str = "SET_VIA_ENV_TELEGRAM_TOKEN";
const TELEGRAM_CHAT: &str = "1227363354";

const GAMES_DIR: &str = r"D:\Game\Games";
const VAULT_DIR: &str = r"D:\Game\DAFFA_PROJECTS\Astra_Game_Cloud_Vault";
const MAX_RETRIES: usize = 3;
const HTTP_PORT: u16 = 7777;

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

// Ekstensi file game yang sudah terkompresi tinggi (gunakan Stored/Fast agar tidak buang waktu CPU)
const PRECOMPRESSED_EXTS: &[&str] = &[
    "pak", "ucas", "utoc", "mp4", "webm", "mkv", "avi", "bik", "ogg", "mp3",
    "wem", "bank", "fsb", "png", "jpg", "jpeg", "webp", "zip", "7z", "rar", "gz",
];

#[derive(Serialize, Deserialize, Clone, Default)]
struct UploadState {
    #[serde(default)]
    uploaded: HashMap<String, String>,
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
        let zip_name = format!("{}.zip", clean_name);
        let target = format!(
            "https://archive.org/download/{}/{}",
            IA_IDENTIFIER, zip_name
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
                    &format!("🌐 Local Visual HUD server (Rust Native) aktif di http://localhost:{}", HTTP_PORT),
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

fn list_existing_files(client: &Client) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let url = format!("https://archive.org/metadata/{}/files", IA_IDENTIFIER);
    if let Ok(resp) = client.get(&url).timeout(Duration::from_secs(25)).send() {
        if resp.status().is_success() {
            if let Ok(val) = resp.json::<Value>() {
                if let Some(arr) = val.get("result").and_then(|v| v.as_array()) {
                    for item in arr {
                        if let Some(name) = item.get("name").and_then(|n| n.as_str()) {
                            if name.ends_with(".zip") {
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

fn update_catalog(game_name: &str, download_url: &str, cloud_status: &str) {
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
        // Prioritaskan exact match dulu agar tidak salah match (misal Serious Sam 1 vs 2)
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

fn verify_uploaded_on_archive(client: &Client, filename: &str) -> bool {
    let url = format!("https://archive.org/metadata/{}/files", IA_IDENTIFIER);
    for _ in 0..3 {
        if let Ok(resp) = client.get(&url).timeout(Duration::from_secs(20)).send() {
            if resp.status().is_success() {
                if let Ok(val) = resp.json::<Value>() {
                    if let Some(arr) = val.get("result").and_then(|v| v.as_array()) {
                        for item in arr {
                            let name = item.get("name").and_then(|n| n.as_str()).unwrap_or("");
                            let sz = item
                                .get("size")
                                .and_then(|s| s.as_str().and_then(|x| x.parse::<u64>().ok()).or_else(|| s.as_u64()))
                                .unwrap_or(0);
                            if name == filename && sz > 100_000 {
                                return true;
                            }
                        }
                    }
                }
            }
        }
        thread::sleep(Duration::from_secs(3));
    }
    false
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

fn safe_offload_local_game(client: &Client, game_name: &str, filename: &str) -> Option<f64> {
    if !is_auto_delete_enabled() {
        return None;
    }
    let game_path = Path::new(GAMES_DIR).join(game_name);
    if !game_path.is_dir() {
        return None;
    }
    if !verify_uploaded_on_archive(client, filename) {
        log_msg(
            &format!("  ⚠️ Verifikasi Archive.org belum terkonfirmasi untuk {}, tunda hapus lokal!", filename),
            "WARN",
        );
        return None;
    }

    // 1. Backup folder Save internal sebelum penghapusan
    let save_dst_root = Path::new(r"D:\Game\DAFFA_SAVE_VAULT\Auto_Offload_Saves").join(game_name);
    for cand in ["Save", "Saves", "save", "saves", "Saved", "Profile", "Backups"] {
        let cand_dir = game_path.join(cand);
        if cand_dir.is_dir() {
            copy_dir_recursive(&cand_dir, &save_dst_root.join(cand));
        }
    }

    // Backup external save di AppData/Documents (non-fatal)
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

fn compress_game(game_name: &str, shared: &SharedState) -> Result<(PathBuf, PathBuf), String> {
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
    update_live(
        shared,
        Some("COMPRESSING"),
        Some(game_name),
        Some(0),
        Some(0),
        Some(0.0),
        Some(0),
        None,
        true,
    );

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

    let mut copy_buf = vec![0u8; 4 * 1024 * 1024]; // 4 MB native buffer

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
        if current_count % 25 == 0 || current_count == total_files {
            let pct = (current_count as f64 / total_files.max(1) as f64) * 100.0;
            print!(
                "\r    Compressing [{}/{}] {:.0}%   ",
                current_count, total_files, pct
            );
            let _ = std::io::stdout().flush();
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
    println!();

    let mut inner_writer = zip.finish().map_err(|e| e.to_string())?;
    inner_writer.flush().map_err(|e| e.to_string())?;
    drop(inner_writer);

    let sz = fs::metadata(&zip_path).map(|m| m.len()).unwrap_or(0);
    log_msg(
        &format!("  ZIP siap: {:.3} GB", sz as f64 / 1_073_741_824.0),
        "INFO",
    );
    Ok((zip_path, tmp_dir))
}

struct ProgressReader {
    inner: BufReader<File>,
    filename: String,
    total: u64,
    read_bytes: u64,
    last_calc_time: Instant,
    last_calc_bytes: u64,
    last_print_time: Instant,
    speed_kb: f64,
    last_log_pct: u64,
    shared: SharedState,
}

impl ProgressReader {
    fn new(file: File, filename: String, total: u64, shared: SharedState) -> Self {
        let now = Instant::now();
        Self {
            inner: BufReader::with_capacity(256 * 1024, file),
            filename,
            total,
            read_bytes: 0,
            last_calc_time: now,
            last_calc_bytes: 0,
            last_print_time: now,
            speed_kb: 0.0,
            last_log_pct: 0,
            shared,
        }
    }
}

impl Read for ProgressReader {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.inner.read(buf)?;
        if n == 0 {
            return Ok(0);
        }
        self.read_bytes += n as u64;

        let elapsed = self.last_calc_time.elapsed().as_secs_f64();
        if elapsed >= 0.5 {
            let delta = self.read_bytes.saturating_sub(self.last_calc_bytes);
            self.speed_kb = (delta as f64 / elapsed) / 1024.0;
            self.last_calc_time = Instant::now();
            self.last_calc_bytes = self.read_bytes;
        }

        let rem = self.total.saturating_sub(self.read_bytes);
        let eta_s = if self.speed_kb > 0.1 {
            (rem as f64 / (self.speed_kb * 1024.0)) as u64
        } else {
            0
        };

        update_live(
            &self.shared,
            Some("UPLOADING"),
            None,
            Some(self.read_bytes),
            Some(self.total),
            Some(self.speed_kb),
            Some(eta_s),
            None,
            false,
        );

        if self.last_print_time.elapsed() >= Duration::from_millis(250) || self.read_bytes == self.total {
            self.last_print_time = Instant::now();
            let pct = if self.total > 0 {
                (self.read_bytes as f64 / self.total as f64) * 100.0
            } else {
                100.0
            };
            let mb = self.read_bytes as f64 / 1_048_576.0;
            let tot_mb = self.total as f64 / 1_048_576.0;
            let sp_txt = if self.speed_kb > 1024.0 {
                format!("{:.2} MB/s", self.speed_kb / 1024.0)
            } else {
                format!("{:.0} KB/s", self.speed_kb)
            };
            print!(
                "\r    {:.1} MB / {:.1} MB ({:.1}%) | {} | ETA: {}s   ",
                mb, tot_mb, pct, sp_txt, eta_s
            );
            let _ = std::io::stdout().flush();
        }

        let int_pct = if self.total > 0 {
            (self.read_bytes * 100) / self.total
        } else {
            100
        };
        if int_pct >= self.last_log_pct + 20 {
            self.last_log_pct = (int_pct / 20) * 20;
            let sp_txt = if self.speed_kb > 1024.0 {
                format!("{:.2} MB/s", self.speed_kb / 1024.0)
            } else {
                format!("{:.0} KB/s", self.speed_kb)
            };
            log_msg(
                &format!(
                    "    Progress {}: {:.1} MB / {:.1} MB ({}%) | {} | ETA: {}s",
                    self.filename,
                    self.read_bytes as f64 / 1_048_576.0,
                    self.total as f64 / 1_048_576.0,
                    int_pct,
                    sp_txt,
                    eta_s
                ),
                "INFO",
            );
        }

        Ok(n)
    }
}

fn upload_to_archive(
    upload_client: &Client,
    tg_client: &Client,
    zip_path: &Path,
    filename: &str,
    file_size: u64,
    shared: &SharedState,
) -> Result<String, String> {
    log_msg(
        &format!(
            "  ⬆ Archive.org Rust S3 PUT: {} ({:.3} GB)",
            filename,
            file_size as f64 / 1_073_741_824.0
        ),
        "INFO",
    );

    let encoded_name = urlencoding::encode(filename);
    let url = format!("{}/{}/{}", IA_ENDPOINT, IA_IDENTIFIER, encoded_name);
    let auth_val = format!("LOW {}:{}", IA_ACCESS_KEY, IA_SECRET_KEY);

    for attempt in 1..=MAX_RETRIES {
        let f = File::open(zip_path).map_err(|e| e.to_string())?;
        let reader = ProgressReader::new(f, filename.to_string(), file_size, Arc::clone(shared));
        let body = Body::sized(reader, file_size);

        let resp_res = upload_client
            .put(&url)
            .header("Authorization", &auth_val)
            .header("Content-Type", "application/zip")
            .header("Content-Length", file_size.to_string())
            .header("x-archive-auto-make-bucket", "1")
            .header("x-archive-meta-mediatype", "software")
            .header("x-archive-meta-title", format!("ASTRA Game Vault - {}", filename))
            .header("x-archive-meta-subject", "games;astra-vault")
            .header("x-archive-size-hint", file_size.to_string())
            .body(body)
            .send();

        println!();

        match resp_res {
            Ok(resp) if resp.status().is_success() => {
                let dl_url = format!("https://archive.org/download/{}/{}", IA_IDENTIFIER, filename);
                log_msg(&format!("  ✅ Upload selesai → {}", dl_url), "INFO");
                return Ok(dl_url);
            }
            Ok(resp) => {
                let code = resp.status();
                let txt = resp.text().unwrap_or_default();
                let err_msg = format!("HTTP {}: {}", code, txt.chars().take(180).collect::<String>());
                log_msg(
                    &format!("  Upload attempt {}/{}: {}", attempt, MAX_RETRIES, err_msg),
                    "WARN",
                );
                send_telegram(
                    tg_client,
                    &format!(
                        "⚠️ <b>{}</b> Attempt {}/{} gagal: {}. Retry...",
                        filename, attempt, MAX_RETRIES, code
                    ),
                );
            }
            Err(e) => {
                log_msg(
                    &format!("  Upload attempt {}/{}: {}", attempt, MAX_RETRIES, e),
                    "WARN",
                );
                send_telegram(
                    tg_client,
                    &format!(
                        "⚠️ <b>{}</b> Attempt {}/{} koneksi putus: {}. Retry...",
                        filename, attempt, MAX_RETRIES, e
                    ),
                );
            }
        }

        if attempt < MAX_RETRIES {
            let wait = 15 * attempt as u64;
            log_msg(&format!("  Retry dalam {}s...", wait), "INFO");
            thread::sleep(Duration::from_secs(wait));
        }
    }

    Err(format!("Upload gagal setelah {} attempt", MAX_RETRIES))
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
            "ASTRA Vault Rust Engine v2.0.0 | Queue: {} games | Target: {}",
            UPLOAD_QUEUE.len(),
            IA_IDENTIFIER
        );
        return;
    }

    println!("┌─────────────────────────────────────────────────────────────┐");
    println!("│  ASTRA GAME CLOUD VAULT — NATIVE RUST ENGINE v2.0           │");
    println!("│  Zero-AI | Zero-GIL | Smart Adaptive ZIP | 24h S3 Stream    │");
    println!("│  Item   : astra-game-vault-daffa                            │");
    println!("│  HUD    : http://localhost:7777                             │");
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
            engine: "Rust Native v2.1 (Cloudflare Edge Sync)".into(),
            updated_at: Local::now().to_rfc3339(),
        },
        last_disk_write: Instant::now(),
    }));

    start_http_server(Arc::clone(&shared));

    // Background thread: sinkronisasi live telemetry ke Cloudflare Edge Worker (0 Token AI)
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
                thread::sleep(Duration::from_secs(8));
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
        .expect("Failed to build API HTTP client");

    // Client khusus streaming file raksasa (>10 GB) tanpa batas read timeout 2 jam!
    let upload_client = Client::builder()
        .http1_only()
        .connect_timeout(Duration::from_secs(60))
        .timeout(None)
        .tcp_keepalive(Duration::from_secs(30))
        .build()
        .expect("Failed to build S3 Upload HTTP client");

    let mut state = load_state(&shared);
    log_msg("🦀 ASTRA RUST ARCHIVE UPLOADER STARTED (ZERO-AI NATIVE)", "INFO");
    log_msg(
        &format!("   Item  : https://archive.org/details/{}", IA_IDENTIFIER),
        "INFO",
    );
    log_msg(&format!("   Queue : {} games", UPLOAD_QUEUE.len()), "INFO");

    update_live(
        &shared,
        Some("CHECKING_EXISTING"),
        Some("Memeriksa File Cloud..."),
        None,
        None,
        None,
        None,
        None,
        true,
    );

    log_msg("🔍 Cek file yang sudah ada di archive.org...", "INFO");
    let existing = list_existing_files(&api_client);
    log_msg(&format!("   Existing di cloud: {} file", existing.len()), "INFO");
    for (k, v) in &existing {
        let base = k.trim_end_matches(".zip");
        if !state.uploaded.contains_key(base) {
            state.uploaded.insert(base.to_string(), v.clone());
            save_state(&state, &shared);
        }
        log_msg(&format!("   ✅ {}", k), "INFO");
    }

    send_telegram(
        &api_client,
        &format!(
            "🦀 <b>ASTRA VAULT — RUST NATIVE ENGINE v2.0 AKTIF</b>\n🌐 Target: <a href='https://archive.org/details/{0}'>archive.org/details/{0}</a>\n📦 Sudah di Cloud: {1}/{2} Game\n🖥 HUD: <code>http://localhost:{3}</code>",
            IA_IDENTIFIER,
            state.uploaded.len(),
            UPLOAD_QUEUE.len(),
            HTTP_PORT
        ),
    );

    for (idx, &game_name) in UPLOAD_QUEUE.iter().enumerate() {
        let filename = format!("{}.zip", game_name);
        log_msg(&"=".repeat(60), "INFO");
        log_msg(&format!("[{}/{}] {}", idx + 1, UPLOAD_QUEUE.len(), game_name), "INFO");

        update_live(
            &shared,
            Some("QUEUED"),
            Some(game_name),
            Some(0),
            Some(0),
            Some(0.0),
            Some(0),
            Some(idx + 1),
            true,
        );

        state = load_state(&shared);
        let live_existing = list_existing_files(&api_client);

        if let Some(url) = live_existing.get(&filename) {
            log_msg(&format!("  ⏭ Already on archive.org ({}) — SKIP", filename), "INFO");
            let offloaded = safe_offload_local_game(&api_client, game_name, &filename).is_some();
            update_catalog(game_name, url, if offloaded { "CLOUD_PARKED" } else { "CLOUD_READY" });
            state.uploaded.insert(game_name.to_string(), url.clone());
            save_state(&state, &shared);
            continue;
        }

        if state.uploaded.contains_key(game_name) {
            let offloaded = safe_offload_local_game(&api_client, game_name, &filename).is_some();
            if offloaded {
                if let Some(url) = state.uploaded.get(game_name).cloned() {
                    update_catalog(game_name, &url, "CLOUD_PARKED");
                }
            }
            log_msg(&format!("  ⏭ State: sudah uploaded ({}) — SKIP", game_name), "INFO");
            continue;
        }

        let game_path = Path::new(GAMES_DIR).join(game_name);
        if !game_path.exists() {
            log_msg(&format!("  ❌ Path tidak ada: {}", game_path.display()), "ERROR");
            if !state.failed.contains(&game_name.to_string()) {
                state.failed.push(game_name.to_string());
            }
            save_state(&state, &shared);
            continue;
        }

        let raw_bytes = dir_size_bytes(&game_path);
        log_msg(
            &format!("  Ukuran folder: {:.2} GB", raw_bytes as f64 / 1_073_741_824.0),
            "INFO",
        );

        send_telegram(
            &api_client,
            &format!(
                "⚡ <b>[{}/{}] MEMPROSES {} (Rust Engine)</b>\n📦 Ukuran folder: {:.2} GB\n🦀 Memulai Smart Adaptive ZIP & S3 Stream...",
                idx + 1,
                UPLOAD_QUEUE.len(),
                game_name,
                raw_bytes as f64 / 1_073_741_824.0
            ),
        );

        let mut uploaded_ok = false;
        for outer_try in 1..=MAX_RETRIES {
            match compress_game(game_name, &shared) {
                Ok((zip_path, tmp_dir)) => {
                    let zip_size = fs::metadata(&zip_path).map(|m| m.len()).unwrap_or(0);
                    let res = upload_to_archive(
                        &upload_client,
                        &api_client,
                        &zip_path,
                        &filename,
                        zip_size,
                        &shared,
                    );
                    let _ = fs::remove_dir_all(&tmp_dir);

                    match res {
                        Ok(url) => {
                            let freed_opt = safe_offload_local_game(&api_client, game_name, &filename);
                            let status_lbl = if freed_opt.is_some() { "CLOUD_PARKED" } else { "CLOUD_READY" };
                            update_catalog(game_name, &url, status_lbl);
                            state.uploaded.insert(game_name.to_string(), url.clone());
                            state.last_run = Some(Utc::now().to_rfc3339());
                            save_state(&state, &shared);
                            uploaded_ok = true;

                            let offload_note = match freed_opt {
                                Some(gb) => format!("\n🗑️ Folder lokal dihapus → SSD D: lega +{:.2} GB (Main via Daffa Master Game)", gb),
                                None => String::new(),
                            };
                            let done_cnt = state.uploaded.len();
                            send_telegram(
                                &api_client,
                                &format!(
                                    "✅ <b>[{}/{}] {} SELESAI!</b>\n📦 Ukuran ZIP: {:.3} GB\n🔗 <a href='{}'>Download ZIP</a>\n📊 Total Selesai: {}/{} ({:.1}%){}",
                                    idx + 1,
                                    UPLOAD_QUEUE.len(),
                                    game_name,
                                    zip_size as f64 / 1_073_741_824.0,
                                    url,
                                    done_cnt,
                                    UPLOAD_QUEUE.len(),
                                    (done_cnt as f64 / UPLOAD_QUEUE.len() as f64) * 100.0,
                                    offload_note
                                ),
                            );
                            log_msg(&format!("  ✅ SELESAI → {}", url), "INFO");
                            break;
                        }
                        Err(e) => {
                            log_msg(
                                &format!("  ⚠ Siklus {}/{} gagal: {}", outer_try, MAX_RETRIES, e),
                                "WARN",
                            );
                        }
                    }
                }
                Err(e) => {
                    log_msg(
                        &format!("  ⚠ Compress gagal ({}/{}): {}", outer_try, MAX_RETRIES, e),
                        "WARN",
                    );
                }
            }

            if outer_try < MAX_RETRIES {
                thread::sleep(Duration::from_secs(20));
            }
        }

        if !uploaded_ok {
            if !state.failed.contains(&game_name.to_string()) {
                state.failed.push(game_name.to_string());
            }
            save_state(&state, &shared);
            send_telegram(
                &api_client,
                &format!(
                    "❌ <b>[{}/{}] {} GAGAL!</b> Melanjutkan ke game berikutnya.",
                    idx + 1,
                    UPLOAD_QUEUE.len(),
                    game_name
                ),
            );
        }
    }

    update_live(
        &shared,
        Some("COMPLETED"),
        Some("SEMUA SELESAI"),
        Some(0),
        Some(0),
        Some(0.0),
        Some(0),
        None,
        true,
    );
    log_msg(&"=".repeat(60), "INFO");
    log_msg(
        &format!(
            "🏁 SELURUH PROSES SELESAI: {} sukses, {} gagal",
            state.uploaded.len(),
            state.failed.len()
        ),
        "INFO",
    );
    send_telegram(
        &api_client,
        &format!(
            "🏆 <b>ASTRA GAME CLOUD VAULT (RUST ENGINE) TUNTAS!</b>\n✅ Berhasil: {0} Game\n❌ Gagal: {1} Game\n🌐 <a href='https://archive.org/details/{2}'>https://archive.org/details/{2}</a>",
            state.uploaded.len(),
            state.failed.len(),
            IA_IDENTIFIER
        ),
    );
}

