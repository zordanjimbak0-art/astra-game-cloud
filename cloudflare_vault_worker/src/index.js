// ASTRA GAME CLOUD VAULT — CLOUDFLARE EDGE GATEWAY & AUTO-SYNC PORTAL v2.1
// Komandan: MUHAMAD DAFFA CAHYA | Zero-AI Autonomous Cloud System

const IA_IDENTIFIER = "astra-game-vault-daffa";
const SYNC_KEY = "astra-daffa-sync-2026";

const BASE_QUEUE = [
  {
    "index": 1,
    "name": "Plants vs Zombies GOTY",
    "size_gb": 0.1,
    "exe": "PlantsVsZombies.exe"
  },
  {
    "index": 2,
    "name": "High.Sea.Saga.DX",
    "size_gb": 0.12,
    "exe": "KairoGames.exe"
  },
  {
    "index": 3,
    "name": "The.Farmer.Was.Replaced.v2026.04.21",
    "size_gb": 0.29,
    "exe": "TheFarmerWasReplaced.exe"
  },
  {
    "index": 4,
    "name": "MyVoiceZoo-SteamRIP.com",
    "size_gb": 0.29,
    "exe": "MyVoiceZoo.exe"
  },
  {
    "index": 5,
    "name": "Bloons TD 5",
    "size_gb": 0.38,
    "exe": "BTD5-Win.exe"
  },
  {
    "index": 6,
    "name": "Serious Sam The First Encounter",
    "size_gb": 0.4,
    "exe": "SeriousSam.exe"
  },
  {
    "index": 7,
    "name": "KingdomRushFrontiers",
    "size_gb": 0.41,
    "exe": ""
  },
  {
    "index": 8,
    "name": "KingdomRush",
    "size_gb": 0.45,
    "exe": ""
  },
  {
    "index": 9,
    "name": "kingdomrushorigins",
    "size_gb": 0.46,
    "exe": ""
  },
  {
    "index": 10,
    "name": "Thats-Not-My-Neighbor-SteamRIP.com",
    "size_gb": 0.49,
    "exe": "That's not my neighbor.exe"
  },
  {
    "index": 11,
    "name": "Stardew Valley",
    "size_gb": 0.65,
    "exe": "Stardew Valley.exe"
  },
  {
    "index": 12,
    "name": "Midnight.Mazesoba",
    "size_gb": 0.7,
    "exe": "oalinst.exe"
  },
  {
    "index": 13,
    "name": "Stacklands.v1.5.0.25.ALL.DLC",
    "size_gb": 0.73,
    "exe": "Stacklands.exe"
  },
  {
    "index": 14,
    "name": "Terraria",
    "size_gb": 0.76,
    "exe": "Terraria.exe"
  },
  {
    "index": 15,
    "name": "Blasphemous-SteamRIP.com",
    "size_gb": 0.86,
    "exe": "Blasphemous.exe"
  },
  {
    "index": 16,
    "name": "DREDGE-SteamRIP.com",
    "size_gb": 1.24,
    "exe": "DREDGE.exe"
  },
  {
    "index": 17,
    "name": "How-to-Fish-SteamRIP.com",
    "size_gb": 1.32,
    "exe": "How to Fish.exe"
  },
  {
    "index": 18,
    "name": "Kingdom Rush Vengeance",
    "size_gb": 1.33,
    "exe": "Kingdom Rush Vengeance.exe"
  },
  {
    "index": 19,
    "name": "Snowed.Under",
    "size_gb": 1.36,
    "exe": "SnowProject-Win64-Shipping.exe"
  },
  {
    "index": 20,
    "name": "Graveyard Keeper 2",
    "size_gb": 1.38,
    "exe": "GraveyardKeeper2.exe"
  },
  {
    "index": 21,
    "name": "The.Binding.of.Isaac-Repentance-SteamRIP.com",
    "size_gb": 1.56,
    "exe": "ModUploader.exe"
  },
  {
    "index": 22,
    "name": "Quake",
    "size_gb": 1.78,
    "exe": "glquake.exe"
  },
  {
    "index": 23,
    "name": "Metal Slug Attack Reloaded",
    "size_gb": 2.51,
    "exe": "MSAR-Win64-Shipping.exe"
  },
  {
    "index": 24,
    "name": "Probably Stolen – Cyberpunk Shopkeeper Sim",
    "size_gb": 3.15,
    "exe": "Probably Stolen.exe"
  },
  {
    "index": 25,
    "name": "Kingdom Rush Genesis",
    "size_gb": 3.36,
    "exe": "Kingdom Rush Genesis.exe"
  },
  {
    "index": 26,
    "name": "Upin Ipin",
    "size_gb": 5.27,
    "exe": "UIUniverse.exe"
  },
  {
    "index": 27,
    "name": "Journey to the Savage Planet",
    "size_gb": 5.44,
    "exe": "Towers.exe"
  },
  {
    "index": 28,
    "name": "Minecraft Dungeons",
    "size_gb": 5.47,
    "exe": "Dungeons.exe"
  },
  {
    "index": 29,
    "name": "Subnautica",
    "size_gb": 6.59,
    "exe": "Subnautica.exe"
  },
  {
    "index": 30,
    "name": "AlbionOnline",
    "size_gb": 7.13,
    "exe": "Albion-Online_BE.exe"
  },
  {
    "index": 31,
    "name": "Raft",
    "size_gb": 7.26,
    "exe": "Raft.exe"
  },
  {
    "index": 32,
    "name": "Postal 2",
    "size_gb": 7.31,
    "exe": "Postal2.exe"
  },
  {
    "index": 33,
    "name": "Blasphemous-2-SteamRIP.com",
    "size_gb": 7.36,
    "exe": "Blasphemous 2.exe"
  },
  {
    "index": 34,
    "name": "Naruto Shippuden UNS Revolution",
    "size_gb": 7.55,
    "exe": "NSUNSR.exe"
  },
  {
    "index": 35,
    "name": "Subnautica-Below-Zero-SteamRIP.com",
    "size_gb": 8.24,
    "exe": "SubnauticaZero.exe"
  },
  {
    "index": 36,
    "name": "Serious Sam 2",
    "size_gb": 8.46,
    "exe": "Sam2.exe"
  },
  {
    "index": 37,
    "name": "Project Zomboid",
    "size_gb": 9.65,
    "exe": "ProjectZomboid64.exe"
  },
  {
    "index": 38,
    "name": "SpongeBob",
    "size_gb": 9.97,
    "exe": "Ghost.exe"
  },
  {
    "index": 39,
    "name": "Subnautica 2",
    "size_gb": 14.34,
    "exe": "Subnautica2.exe"
  },
  {
    "index": 40,
    "name": "Soulmask",
    "size_gb": 23.34,
    "exe": "WS.exe"
  },
  {
    "index": 41,
    "name": "Naruto Shippuden UNS4",
    "size_gb": 38.9,
    "exe": "NSUNS4.exe"
  }
];

// In-isolate live telemetry cache (updated by Rust daemon POST /api/sync)
let LIVE_TELEMETRY = {
  status: "STANDBY / CLOUD READY",
  current_game: "Auto-Sync Edge Active",
  current_bytes: 0,
  total_bytes: 0,
  percent: 0,
  speed_kb: 0,
  eta_seconds: 0,
  engine: "ASTRA Rust Native Daemon v2.1",
  updated_at: new Date().toISOString()
};

async function fetchArchiveFiles() {
  try {
    const res = await fetch(`https://archive.org/metadata/${IA_IDENTIFIER}/files`, {
      cf: { cacheTtl: 15, cacheEverything: true },
      headers: { "User-Agent": "AstraCloudVault-CloudflareWorker/2.1" }
    });
    if (!res.ok) return {};
    const data = await res.json();
    const map = {};
    for (const f of (data.result || [])) {
      if (f.name && f.name.endsWith(".zip")) {
        map[f.name] = {
          size_bytes: Number(f.size || 0),
          direct_url: `https://archive.org/download/${IA_IDENTIFIER}/${encodeURIComponent(f.name)}`
        };
      }
    }
    return map;
  } catch (_) {
    return {};
  }
}

async function buildCatalogPayload(origin) {
  const cloudFiles = await fetchArchiveFiles();
  let uploadedCount = 0;
  let uploadedBytes = 0;

  const games = BASE_QUEUE.map((g) => {
    const zipName = `${g.name}.zip`;
    const cfInfo = cloudFiles[zipName];
    const isUploaded = Boolean(cfInfo);
    if (isUploaded) {
      uploadedCount++;
      uploadedBytes += cfInfo.size_bytes;
    }
    return {
      ...g,
      uploaded: isUploaded,
      zip_size_gb: isUploaded ? +(cfInfo.size_bytes / (1024 ** 3)).toFixed(3) : null,
      cloudflare_download_url: isUploaded ? `${origin}/download/${encodeURIComponent(g.name)}` : null,
      direct_cdn_url: isUploaded ? cfInfo.direct_url : null,
      status: isUploaded
        ? "CLOUD_READY"
        : (LIVE_TELEMETRY.current_game === g.name && LIVE_TELEMETRY.status === "UPLOADING"
            ? "UPLOADING"
            : "AUTO_QUEUED")
    };
  });

  return {
    vault: "ASTRA GAME CLOUD VAULT (CLOUDFLARE EDGE)",
    commander: "MUHAMAD DAFFA CAHYA",
    total_games: BASE_QUEUE.length,
    uploaded_count: uploadedCount,
    remaining_count: BASE_QUEUE.length - uploadedCount,
    uploaded_gb: +(uploadedBytes / (1024 ** 3)).toFixed(2),
    live: LIVE_TELEMETRY,
    games
  };
}

function renderHtml() {
  return `<!DOCTYPE html>
<html lang="id">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>ASTRA CLOUD VAULT — CLOUDFLARE EDGE</title>
<style>
  :root { --bg:#070a12; --card:#0f1626; --border:#1e2d4a; --cyan:#00f0ff; --green:#10b981; --amber:#f59e0b; --text:#f1f5f9; --muted:#94a3b8; }
  * { box-sizing:border-box; margin:0; padding:0; }
  body { background:var(--bg); color:var(--text); font-family:'Segoe UI',system-ui,sans-serif; padding:20px; }
  .wrap { max-width:1240px; margin:0 auto; }
  .hdr { display:flex; flex-wrap:wrap; justify-content:space-between; align-items:center; gap:14px; padding:20px; background:var(--card); border:1px solid var(--border); border-radius:14px; margin-bottom:20px; }
  .hdr h1 { font-size:22px; color:#fff; display:flex; align-items:center; gap:10px; }
  .pill { font-size:11px; padding:3px 10px; border-radius:99px; background:rgba(245,158,11,0.15); border:1px solid var(--amber); color:var(--amber); font-weight:700; }
  .pill-cf { background:rgba(0,240,255,0.12); border-color:var(--cyan); color:var(--cyan); }
  .stats { display:grid; grid-template-columns:repeat(auto-fit,minmax(200px,1fr)); gap:14px; margin-bottom:20px; }
  .scard { background:var(--card); border:1px solid var(--border); border-radius:12px; padding:16px; }
  .slbl { font-size:11px; color:var(--muted); text-transform:uppercase; letter-spacing:1px; }
  .sval { font-size:24px; font-weight:800; color:var(--cyan); margin-top:4px; font-family:Consolas,monospace; }
  .live-box { background:var(--card); border:1px solid var(--border); border-radius:14px; padding:20px; margin-bottom:20px; }
  .bar-bg { height:14px; background:#162036; border-radius:8px; overflow:hidden; margin:12px 0; border:1px solid var(--border); }
  .bar-fill { height:100%; width:0%; background:linear-gradient(90deg,var(--cyan),var(--green)); transition:width .4s; }
  .grid { display:grid; grid-template-columns:repeat(auto-fill,minmax(290px,1fr)); gap:14px; }
  .gcard { background:var(--card); border:1px solid var(--border); border-radius:12px; padding:16px; display:flex; flex-direction:column; justify-content:space-between; gap:12px; }
  .gcard.ready { border-color:rgba(16,185,129,0.45); }
  .gtitle { font-weight:700; font-size:15px; color:#fff; }
  .gmeta { font-size:12px; color:var(--muted); font-family:Consolas,monospace; }
  .btn { display:inline-block; text-align:center; padding:9px 12px; border-radius:8px; font-weight:700; font-size:12px; text-decoration:none; }
  .btn-dl { background:linear-gradient(135deg,#059669,#10b981); color:#fff; }
  .btn-q { background:#17223b; color:var(--muted); border:1px solid var(--border); }
  .search { width:100%; padding:12px 16px; border-radius:10px; background:var(--card); border:1px solid var(--border); color:#fff; margin-bottom:16px; font-size:14px; }
</style>
</head>
<body>
<div class="wrap">
  <div class="hdr">
    <div>
      <h1>⚡ ASTRA GAME CLOUD VAULT <span class="pill pill-cf">CLOUDFLARE EDGE</span> <span class="pill">ZERO AI TOKEN</span></h1>
      <p style="color:var(--muted);font-size:13px;margin-top:4px;">Komandan MUHAMAD DAFFA CAHYA • Terintegrasi Langsung dengan DAFFA MASTER GAME</p>
    </div>
    <div id="sync-badge" style="font-family:Consolas,monospace;font-size:12px;color:var(--green);">● EDGE LIVE</div>
  </div>

  <div class="stats">
    <div class="scard"><div class="slbl">Game Masuk Cloud</div><div class="sval" id="st-done">-- / 38</div></div>
    <div class="scard"><div class="slbl">Total Cloud ZIP</div><div class="sval" style="color:var(--green);" id="st-gb">-- GB</div></div>
    <div class="scard"><div class="slbl">Kecepatan Upload</div><div class="sval" id="st-spd">0 KB/s</div></div>
    <div class="scard"><div class="slbl">Sisa Antrean Auto</div><div class="sval" style="color:var(--amber);" id="st-rem">-- Game</div></div>
  </div>

  <div class="live-box">
    <div style="display:flex;justify-content:space-between;align-items:center;">
      <div>
        <div class="slbl">BACKGROUND AUTO-UPLOAD STREAM (RUST NATIVE DAEMON)</div>
        <div style="font-size:18px;font-weight:700;margin-top:4px;" id="lv-game">Memuat status live...</div>
      </div>
      <div style="font-size:26px;font-weight:800;font-family:Consolas,monospace;color:var(--cyan);" id="lv-pct">0%</div>
    </div>
    <div class="bar-bg"><div class="bar-fill" id="lv-bar"></div></div>
    <div class="gmeta" id="lv-sub">Menghubungkan ke Cloudflare Edge Telemetry...</div>
  </div>

  <input class="search" id="q" placeholder="🔍 Cari dari 38 koleksi game Komandan (contoh: Stardew, Terraria, Subnautica, Naruto)..." oninput="renderGrid()">
  <div class="grid" id="grid"></div>
</div>
<script>
let CATALOG = null;
async function load() {
  try {
    const r = await fetch('/api/catalog', { cache: 'no-store' });
    CATALOG = await r.json();
    document.getElementById('st-done').textContent = CATALOG.uploaded_count + ' / ' + CATALOG.total_games;
    document.getElementById('st-gb').textContent = CATALOG.uploaded_gb + ' GB';
    document.getElementById('st-rem').textContent = CATALOG.remaining_count + ' Game';
    const lv = CATALOG.live || {};
    document.getElementById('st-spd').textContent = lv.speed_kb > 1024 ? (lv.speed_kb/1024).toFixed(2)+' MB/s' : (lv.speed_kb||0).toFixed(0)+' KB/s';
    document.getElementById('lv-game').textContent = (lv.current_game || 'Standby') + ' [' + (lv.status || 'READY') + ']';
    document.getElementById('lv-pct').textContent = (lv.percent || 0).toFixed(1) + '%';
    document.getElementById('lv-bar').style.width = (lv.percent || 0) + '%';
    document.getElementById('lv-sub').textContent = 'Engine: ' + (lv.engine || 'Rust Native') + ' • Update: ' + (lv.updated_at || '-');
    renderGrid();
  } catch (e) {}
}
function renderGrid() {
  if (!CATALOG) return;
  const q = (document.getElementById('q').value || '').toLowerCase();
  const items = CATALOG.games.filter(g => g.name.toLowerCase().includes(q));
  document.getElementById('grid').innerHTML = items.map(g => `
    <div class="gcard ${g.uploaded ? 'ready' : ''}">
      <div>
        <div style="display:flex;justify-content:space-between;gap:8px;">
          <span class="gmeta">#${g.index}</span>
          <span class="gmeta" style="color:${g.uploaded ? '#10b981' : '#f59e0b'}">${g.uploaded ? '✅ CLOUD READY' : '⏳ ' + g.status}</span>
        </div>
        <div class="gtitle" style="margin-top:6px;">${g.name}</div>
        <div class="gmeta" style="margin-top:4px;">Folder: ${g.size_gb} GB ${g.zip_size_gb ? '• Cloud ZIP: ' + g.zip_size_gb + ' GB' : ''}</div>
      </div>
      ${g.uploaded
        ? `<a class="btn btn-dl" href="${g.cloudflare_download_url}">☁️ Download via Cloudflare Gateway</a>`
        : `<div class="btn btn-q">Menunggu Giliran Auto-Upload</div>`}
    </div>
  `).join('');
}
load();
setInterval(load, 5000);
</script>
</body>
</html>`;
}

export default {
  async fetch(request, env, ctx) {
    const url = new URL(request.url);
    const cors = {
      "Access-Control-Allow-Origin": "*",
      "Access-Control-Allow-Methods": "GET, POST, OPTIONS",
      "Access-Control-Allow-Headers": "Content-Type, Authorization"
    };

    if (request.method === "OPTIONS") {
      return new Response(null, { headers: cors });
    }

    if (url.pathname === "/api/sync" && request.method === "POST") {
      const auth = request.headers.get("Authorization") || "";
      if (auth !== `Bearer ${SYNC_KEY}`) {
        return Response.json({ ok: false, error: "Unauthorized" }, { status: 401, headers: cors });
      }
      try {
        const body = await request.json();
        LIVE_TELEMETRY = {
          ...LIVE_TELEMETRY,
          ...body,
          updated_at: new Date().toISOString()
        };
        return Response.json({ ok: true, live: LIVE_TELEMETRY }, { headers: cors });
      } catch (e) {
        return Response.json({ ok: false, error: String(e) }, { status: 400, headers: cors });
      }
    }

    if (url.pathname === "/api/catalog" || url.pathname === "/api/status") {
      const payload = await buildCatalogPayload(url.origin);
      return Response.json(payload, { headers: { ...cors, "Cache-Control": "no-store" } });
    }

    if (url.pathname.startsWith("/download/")) {
      const rawGame = decodeURIComponent(url.pathname.slice("/download/".length)).replace(/\.zip$/i, "");
      const targetZip = `https://archive.org/download/${IA_IDENTIFIER}/${encodeURIComponent(rawGame + ".zip")}`;
      return Response.redirect(targetZip, 302);
    }

    return new Response(renderHtml(), {
      headers: { "Content-Type": "text/html; charset=utf-8", ...cors }
    });
  }
};
