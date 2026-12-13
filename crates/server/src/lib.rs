//! Armor Horizon Faz 2 — Yetkili Rust HTTP + WebSocket Oyun Sunucusu.
//! Her istemciye yalnızca `Viewer::Team(team)` görünümü gönderilir (Anayasa §5.2).
#![deny(unsafe_code)]

use std::collections::BTreeMap;
use std::fs;
use std::io::{ErrorKind, Read, Write};
use std::net::{IpAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use ballistics::geometry::Vec3;
use ballistics::rules::Era;
use content::{Catalog, Team};
use net::handshake::{extract_websocket_key, format_upgrade_response, MAX_UPGRADE_HEADER_BYTES};
use net::{encode_text, Event as NetEvent, FrameDecoder, Limits};
use serde::{Deserialize, Serialize};
use sim::matchmaker::{EnqueueError, Matchmaker};
use sim::{Control, MatchSim, SimConfig, SpawnOptions, Viewer, WeatherPreset};

/// IP başına azami eşzamanlı bağlantı.
pub const MAX_CONNECTIONS_PER_IP: usize = 8;
/// `/api/client-error` azami gövde boyutu (bayt).
pub const MAX_CLIENT_ERROR_BYTES: usize = 1024;
/// `/api/client-error` IP başına dakikalık azami istek sayısı.
pub const CLIENT_ERROR_RATE_LIMIT_PER_MIN: usize = 10;
/// `/api/moderation/report` IP başına dakikalık azami rapor sayısı (B-117).
pub const REPORT_RATE_LIMIT_PER_MIN: usize = 5;
/// Moderasyon denetim günlüğü azami kayıt sayısı.
pub const MAX_MODERATION_AUDIT_ENTRIES: usize = 256;

/// Yapılandırılmış JSON log satırı yazar (B-118).
pub fn log_structured(level: &str, event: &str, detail: &str) {
    let clean_detail = sanitize_client_error(detail);
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis());
    eprintln!(
        "{{\"tsMs\":{},\"level\":\"{}\",\"event\":\"{}\",\"detail\":\"{}\"}}",
        ts,
        level,
        event,
        clean_detail.replace('"', "'")
    );
}

/// Bağlanılan port ve `ALLOWED_ORIGINS` ortam değişkeninden izinli origin listesini üretir.
pub fn allowed_origins_for_port(port: u16) -> Vec<String> {
    if let Ok(raw) = std::env::var("ALLOWED_ORIGINS") {
        let parsed: Vec<String> = raw
            .split(',')
            .map(|s| s.trim().trim_end_matches('/').to_ascii_lowercase())
            .filter(|s| !s.is_empty())
            .collect();
        if !parsed.is_empty() {
            return parsed;
        }
    }
    vec![
        format!("http://127.0.0.1:{port}"),
        format!("http://localhost:{port}"),
    ]
}

/// Ham HTTP başlıklarından belirtilen başlık değerini (büyük/küçük harf duyarsız) okur.
pub fn extract_header<'a>(raw_http: &'a str, name: &str) -> Option<&'a str> {
    for line in raw_http.lines().skip(1) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            break;
        }
        if let Some((k, v)) = trimmed.split_once(':') {
            if k.trim().eq_ignore_ascii_case(name) {
                return Some(v.trim());
            }
        }
    }
    None
}

/// Origin başlığının izinli listede olup olmadığını denetler (`None` başlığı olmayan araçlar için `true`).
pub fn is_origin_allowed(origin: Option<&str>, allowed: &[String]) -> bool {
    match origin {
        None => true,
        Some(o) => {
            let norm = o.trim().trim_end_matches('/').to_ascii_lowercase();
            !norm.is_empty() && allowed.iter().any(|a| a == &norm)
        }
    }
}

/// İstemci hata metnindeki satır sonu ve kontrol karakterlerini temizler.
pub fn sanitize_client_error(raw: &str) -> String {
    raw.chars()
        .map(|c| if c == '\r' || c == '\n' || c.is_control() { ' ' } else { c })
        .take(256)
        .collect()
}

/// Liderlik tablosunu diske JSON olarak kaydeder (B-119).
pub fn save_leaderboard_snapshot(path: &Path, entries: &[sim::LeaderboardEntry]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_vec_pretty(entries).map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| e.to_string())
}

/// Diskten liderlik tablosunu geri yükler (B-119).
pub fn load_leaderboard_snapshot(path: &Path) -> Result<Vec<sim::LeaderboardEntry>, String> {
    let raw = fs::read_to_string(path).map_err(|e| e.to_string())?;
    serde_json::from_str(&raw).map_err(|e| e.to_string())
}

/// Liderlik dosyasını yedek dosyaya kopyalar.
pub fn backup_leaderboard_snapshot(src: &Path, backup: &Path) -> Result<u64, String> {
    fs::copy(src, backup).map_err(|e| e.to_string())
}

/// İstemciden gelen WebSocket JSON mesajları (legacy `src/server.js` protokolüyle uyumlu).
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMessage {
    Join {
        #[serde(rename = "vehicleId")]
        vehicle_id: Option<String>,
        team: Option<Team>,
        #[serde(rename = "playerName")]
        player_name: Option<String>,
        #[serde(rename = "squadId")]
        squad_id: Option<String>,
        #[serde(rename = "camoHex")]
        camo_hex: Option<String>,
        #[serde(rename = "protocolVersion")]
        protocol_version: Option<u8>,
    },
    Control {
        throttle: Option<f64>,
        steer: Option<f64>,
        #[serde(rename = "aimYaw")]
        aim_yaw: Option<f64>,
        #[serde(rename = "aimPitch")]
        aim_pitch: Option<f64>,
        fire: Option<bool>,
        #[serde(rename = "ammoIndex")]
        ammo_index: Option<usize>,
        repair: Option<bool>,
        recover: Option<bool>,
        smoke: Option<bool>,
        extinguish: Option<bool>,
        #[serde(rename = "coaxFire")]
        coax_fire: Option<bool>,
        #[serde(rename = "launchDrone")]
        launch_drone: Option<bool>,
        seq: Option<u64>,
    },
    Ping {
        position: Option<PingPos>,
        kind: Option<String>,
        #[serde(rename = "targetId")]
        target_id: Option<String>,
    },
    SelectRespawn {
        #[serde(rename = "vehicleTemplateId")]
        vehicle_template_id: String,
    },
    Radio {
        text: Option<String>,
    },
    SetWeather {
        preset: String,
    },
    Reset,
}

#[derive(Debug, Deserialize)]
pub struct PingPos {
    pub x: f64,
    pub y: Option<f64>,
    pub z: f64,
}

#[derive(Debug, Serialize)]
struct WelcomePayload<'a> {
    #[serde(rename = "type")]
    kind: &'static str,
    #[serde(rename = "playerId")]
    player_id: &'a str,
    team: Team,
    #[serde(rename = "tickRate")]
    tick_rate: u32,
}

#[derive(Debug, Serialize)]
struct StatePayload {
    #[serde(rename = "type")]
    kind: &'static str,
    snapshot: sim::Snapshot,
}

#[derive(Debug, Serialize)]
struct StateDeltaPayload {
    #[serde(rename = "type")]
    kind: &'static str,
    delta: sim::SnapshotDelta,
}

#[derive(Debug, Serialize)]
struct CompactStateDeltaPayload {
    #[serde(rename = "type")]
    kind: &'static str,
    delta: sim::CompactSnapshotDelta,
}

#[derive(Debug, Serialize)]
struct RadioPayload<'a> {
    #[serde(rename = "type")]
    kind: &'static str,
    #[serde(rename = "senderName")]
    sender_name: &'a str,
    team: Team,
    text: &'a str,
}

#[derive(Debug, Deserialize)]
struct MuteBody {
    #[serde(rename = "playerId")]
    player_id: String,
    #[serde(rename = "durationSec")]
    duration_sec: Option<u64>,
    reason: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ReportBody {
    #[serde(rename = "targetId")]
    target_id: String,
    reason: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct ModerationAuditEntry {
    #[serde(rename = "timestampMs")]
    pub timestamp_ms: u64,
    pub action: String,
    #[serde(rename = "targetId")]
    pub target_id: String,
    pub detail: String,
}

struct ClientHandle {
    player_id: Option<String>,
    team: Option<Team>,
    protocol_version: u8,
    last_snapshot: Option<sim::Snapshot>,
    stream: TcpStream,
}

/// Paylaşılan yetkili sunucu durumu.
pub struct ServerState {
    pub catalog: Catalog,
    pub map_id: String,
    pub sim: MatchSim,
    pub matchmaker: Matchmaker,
    pub last_tick_ms: f64,
    pub max_tick_ms: f64,
    next_player_num: u64,
    ip_counts: BTreeMap<IpAddr, usize>,
    clients: BTreeMap<u64, ClientHandle>,
    next_client_id: u64,
    client_errors: Vec<String>,
    client_error_rates: BTreeMap<IpAddr, (Instant, usize)>,
    muted_players: BTreeMap<String, u64>,
    moderation_audit: Vec<ModerationAuditEntry>,
    report_rates: BTreeMap<IpAddr, (Instant, usize)>,
    http_requests_total: u64,
    security_rejections_total: u64,
    moderation_reports_total: u64,
    pub telemetry_opt_in: bool,
}

impl ServerState {
    pub fn new(catalog: Catalog, map_id: &str, config: SimConfig) -> Result<Self, sim::SimError> {
        let mut sim = MatchSim::new(&catalog, map_id, config)?;
        spawn_default_bots(&catalog, &mut sim);
        Ok(ServerState {
            catalog,
            map_id: map_id.to_string(),
            sim,
            matchmaker: Matchmaker::new(),
            last_tick_ms: 0.0,
            max_tick_ms: 0.0,
            next_player_num: 1,
            ip_counts: BTreeMap::new(),
            clients: BTreeMap::new(),
            next_client_id: 1,
            client_errors: Vec::new(),
            client_error_rates: BTreeMap::new(),
            muted_players: BTreeMap::new(),
            moderation_audit: Vec::new(),
            report_rates: BTreeMap::new(),
            http_requests_total: 0,
            security_rejections_total: 0,
            moderation_reports_total: 0,
            telemetry_opt_in: false,
        })
    }

    pub fn is_player_muted(&mut self, player_id: &str, now_ms: u64) -> bool {
        if let Some(&until) = self.muted_players.get(player_id) {
            if now_ms < until {
                return true;
            }
            self.muted_players.remove(player_id);
        }
        false
    }

    fn push_audit(&mut self, now_ms: u64, action: &str, target_id: &str, detail: &str) {
        if self.moderation_audit.len() >= MAX_MODERATION_AUDIT_ENTRIES {
            self.moderation_audit.remove(0);
        }
        self.moderation_audit.push(ModerationAuditEntry {
            timestamp_ms: now_ms,
            action: action.to_string(),
            target_id: sanitize_client_error(target_id),
            detail: sanitize_client_error(detail),
        });
    }

    fn register_ip(&mut self, ip: IpAddr) -> bool {
        let count = self.ip_counts.get(&ip).copied().unwrap_or(0);
        if count >= MAX_CONNECTIONS_PER_IP {
            return false;
        }
        self.ip_counts.insert(ip, count + 1);
        true
    }

    fn release_ip(&mut self, ip: IpAddr) {
        if let Some(count) = self.ip_counts.get_mut(&ip) {
            if *count <= 1 {
                self.ip_counts.remove(&ip);
            } else {
                *count -= 1;
            }
        }
    }

    fn add_client(&mut self, stream: TcpStream) -> u64 {
        let id = self.next_client_id;
        self.next_client_id += 1;
        self.clients.insert(
            id,
            ClientHandle {
                player_id: None,
                team: None,
                protocol_version: 1,
                last_snapshot: None,
                stream,
            },
        );
        id
    }

    fn remove_client(&mut self, client_id: u64) {
        if let Some(handle) = self.clients.remove(&client_id) {
            if let Some(pid) = handle.player_id {
                if !self.sim.is_finished() && self.sim.tick() > 0 {
                    self.matchmaker.record_early_leave(&pid, now_epoch_ms());
                }
                self.sim.remove_vehicle(&pid);
            }
        }
    }
}

fn spawn_default_bots(catalog: &Catalog, sim: &mut MatchSim) {
    let roster = [
        ("bot-allies-1", "vehicle-medium-tank-m4", Team::Allies, "Sgt. Miller [M4A3]"),
        ("bot-axis-1", "vehicle-heavy-tank-tiger", Team::Axis, "Hptm. Richter [Tiger]"),
    ];
    for (id, tpl, team, name) in roster {
        if catalog.vehicles.contains_key(tpl) {
            let _ = sim.spawn_vehicle(
                id,
                tpl,
                team,
                SpawnOptions {
                    is_bot: true,
                    player_name: Some(name.to_string()),
                    ..Default::default()
                },
            );
        }
    }
}

fn content_type_for(path: &str) -> &'static str {
    if path.ends_with(".html") {
        "text/html; charset=utf-8"
    } else if path.ends_with(".js") {
        "application/javascript; charset=utf-8"
    } else if path.ends_with(".css") {
        "text/css; charset=utf-8"
    } else if path.ends_with(".wasm") {
        "application/wasm"
    } else if path.ends_with(".json") {
        "application/json"
    } else {
        "application/octet-stream"
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct EnqueueBody {
    player_id: String,
    br: f64,
    squad_id: Option<String>,
}

fn now_epoch_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

fn era_label(era: Era) -> &'static str {
    match era {
        Era::Wwii => "WWII",
        Era::ColdWar => "ColdWar",
        Era::Modern => "Modern",
    }
}

fn csrf_ok(origin: Option<&str>, x_armor_client: Option<&str>, allowed_origins: &[String]) -> bool {
    let has_header = x_armor_client.is_some_and(|v| !v.trim().is_empty());
    has_header && is_origin_allowed(origin, allowed_origins)
}

#[allow(clippy::too_many_arguments)]
fn handle_http_request(
    method: &str,
    full_path: &str,
    req_body: &str,
    ip: IpAddr,
    origin: Option<&str>,
    x_armor_client: Option<&str>,
    allowed_origins: &[String],
    repo_root: &Path,
    state: &Arc<Mutex<ServerState>>,
) -> (u16, &'static str, Vec<u8>) {
    let (path, query) = full_path.split_once('?').unwrap_or((full_path, ""));
    if let Ok(mut guard) = state.lock() {
        guard.http_requests_total = guard.http_requests_total.saturating_add(1);
    }

    if method == "POST" && path == "/api/reset" {
        if !csrf_ok(origin, x_armor_client, allowed_origins) {
            if let Ok(mut guard) = state.lock() {
                guard.security_rejections_total = guard.security_rejections_total.saturating_add(1);
            }
            return (403, "application/json", b"{\"ok\":false,\"error\":\"CSRF check failed\"}".to_vec());
        }
        let requested_map = query
            .split('&')
            .find_map(|kv| kv.strip_prefix("map="))
            .filter(|m| !m.is_empty());
        if let Ok(mut guard) = state.lock() {
            if let Some(map_id) = requested_map {
                if !guard.catalog.maps.contains_key(map_id) {
                    return (404, "application/json", b"{\"ok\":false,\"error\":\"unknown_map\"}".to_vec());
                }
                match MatchSim::new(&guard.catalog, map_id, SimConfig::default()) {
                    Ok(mut new_sim) => {
                        spawn_default_bots(&guard.catalog, &mut new_sim);
                        guard.sim = new_sim;
                        guard.map_id = map_id.to_string();
                    }
                    Err(_) => {
                        return (500, "application/json", b"{\"ok\":false,\"error\":\"map_init_failed\"}".to_vec());
                    }
                }
            } else {
                guard.sim.reset_match();
            }
            let json = format!(
                "{{\"ok\":true,\"mapId\":\"{}\",\"tick\":{}}}",
                guard.map_id,
                guard.sim.tick()
            );
            return (200, "application/json", json.into_bytes());
        }
        return (500, "application/json", b"{\"ok\":false}".to_vec());
    }

    if method == "POST" && path == "/api/matchmaker/enqueue" {
        if !csrf_ok(origin, x_armor_client, allowed_origins) {
            return (403, "application/json", b"{\"ok\":false,\"error\":\"CSRF check failed\"}".to_vec());
        }
        let Ok(body) = serde_json::from_str::<EnqueueBody>(req_body.trim()) else {
            return (400, "application/json", b"{\"ok\":false,\"error\":\"invalid_json\"}".to_vec());
        };
        if let Ok(mut guard) = state.lock() {
            let now_ms = now_epoch_ms();
            match guard.matchmaker.enqueue(&body.player_id, body.br, body.squad_id, now_ms) {
                Ok(era) => {
                    let json = format!(
                        "{{\"ok\":true,\"era\":\"{}\",\"queued\":{}}}",
                        era_label(era),
                        guard.matchmaker.queued()
                    );
                    return (200, "application/json", json.into_bytes());
                }
                Err(EnqueueError::InvalidBr) => {
                    return (400, "application/json", b"{\"ok\":false,\"error\":\"invalid_br\"}".to_vec());
                }
                Err(EnqueueError::DuplicatePlayer) => {
                    return (409, "application/json", b"{\"ok\":false,\"error\":\"duplicate_player\"}".to_vec());
                }
                Err(EnqueueError::Locked { until_ms }) => {
                    let json = format!("{{\"ok\":false,\"error\":\"locked\",\"untilMs\":{until_ms}}}");
                    return (403, "application/json", json.into_bytes());
                }
            }
        }
        return (500, "application/json", b"{\"ok\":false}".to_vec());
    }

    if method == "POST" && path == "/api/matchmaker/form" {
        if !csrf_ok(origin, x_armor_client, allowed_origins) {
            return (403, "application/json", b"{\"ok\":false,\"error\":\"CSRF check failed\"}".to_vec());
        }
        if let Ok(mut guard) = state.lock() {
            let now_ms = now_epoch_ms();
            let plan = guard
                .matchmaker
                .form_match(Era::Modern, 1, now_ms)
                .or_else(|| guard.matchmaker.form_match(Era::ColdWar, 1, now_ms))
                .or_else(|| guard.matchmaker.form_match(Era::Wwii, 1, now_ms));
            if let Some(p) = plan {
                if let Ok(json) = serde_json::to_vec(&serde_json::json!({
                    "ok": true,
                    "plan": {
                        "era": era_label(p.era),
                        "maxBrTenths": p.max_br_tenths,
                        "spreadTenths": p.spread_tenths,
                        "allies": p.allies,
                        "axis": p.axis
                    }
                })) {
                    return (200, "application/json", json);
                }
            }
            return (200, "application/json", b"{\"ok\":true,\"plan\":null}".to_vec());
        }
        return (500, "application/json", b"{\"ok\":false}".to_vec());
    }

    if method == "POST" && path == "/api/client-error" {
        if req_body.len() > MAX_CLIENT_ERROR_BYTES {
            return (400, "application/json", b"{\"ok\":false,\"error\":\"payload too large\"}".to_vec());
        }
        if let Ok(mut guard) = state.lock() {
            let now = Instant::now();
            let entry_rate = guard.client_error_rates.entry(ip).or_insert((now, 0));
            if now.duration_since(entry_rate.0) >= Duration::from_secs(60) {
                *entry_rate = (now, 0);
            }
            if entry_rate.1 >= CLIENT_ERROR_RATE_LIMIT_PER_MIN {
                return (429, "application/json", b"{\"ok\":false,\"error\":\"rate limit exceeded\"}".to_vec());
            }
            entry_rate.1 += 1;

            let entry = sanitize_client_error(req_body);
            if guard.client_errors.len() >= 64 {
                guard.client_errors.remove(0);
            }
            guard.client_errors.push(entry);
            return (200, "application/json", b"{\"ok\":true}".to_vec());
        }
        return (500, "application/json", b"{\"ok\":false}".to_vec());
    }

    if method == "POST" && path == "/api/moderation/mute" {
        if !csrf_ok(origin, x_armor_client, allowed_origins) {
            return (403, "application/json", b"{\"ok\":false,\"error\":\"CSRF check failed\"}".to_vec());
        }
        let Ok(body) = serde_json::from_str::<MuteBody>(req_body.trim()) else {
            return (400, "application/json", b"{\"ok\":false,\"error\":\"invalid_json\"}".to_vec());
        };
        let target = sanitize_client_error(&body.player_id);
        if target.trim().is_empty() {
            return (400, "application/json", b"{\"ok\":false,\"error\":\"missing_player_id\"}".to_vec());
        }
        let duration_sec = body.duration_sec.unwrap_or(300).clamp(1, 86_400);
        let reason = sanitize_client_error(body.reason.as_deref().unwrap_or("muted"));
        if let Ok(mut guard) = state.lock() {
            let now_ms = now_epoch_ms();
            let until_ms = now_ms.saturating_add(duration_sec.saturating_mul(1000));
            guard.muted_players.insert(target.clone(), until_ms);
            guard.push_audit(now_ms, "mute", &target, &reason);
            log_structured("info", "moderation_mute", &format!("{target}:{duration_sec}s"));
            let json = format!("{{\"ok\":true,\"playerId\":\"{}\",\"untilMs\":{until_ms}}}", target.replace('"', "'"));
            return (200, "application/json", json.into_bytes());
        }
        return (500, "application/json", b"{\"ok\":false}".to_vec());
    }

    if method == "POST" && path == "/api/moderation/report" {
        if !csrf_ok(origin, x_armor_client, allowed_origins) {
            return (403, "application/json", b"{\"ok\":false,\"error\":\"CSRF check failed\"}".to_vec());
        }
        if req_body.len() > MAX_CLIENT_ERROR_BYTES {
            return (400, "application/json", b"{\"ok\":false,\"error\":\"payload too large\"}".to_vec());
        }
        let Ok(body) = serde_json::from_str::<ReportBody>(req_body.trim()) else {
            return (400, "application/json", b"{\"ok\":false,\"error\":\"invalid_json\"}".to_vec());
        };
        if let Ok(mut guard) = state.lock() {
            let now = Instant::now();
            let rate = guard.report_rates.entry(ip).or_insert((now, 0));
            if now.duration_since(rate.0) >= Duration::from_secs(60) {
                *rate = (now, 0);
            }
            if rate.1 >= REPORT_RATE_LIMIT_PER_MIN {
                return (429, "application/json", b"{\"ok\":false,\"error\":\"rate limit exceeded\"}".to_vec());
            }
            rate.1 += 1;
            let now_ms = now_epoch_ms();
            let target = sanitize_client_error(&body.target_id);
            let reason = sanitize_client_error(&body.reason);
            guard.moderation_reports_total = guard.moderation_reports_total.saturating_add(1);
            guard.push_audit(now_ms, "report", &target, &reason);
            log_structured("info", "moderation_report", &format!("{target}:{reason}"));
            return (200, "application/json", b"{\"ok\":true}".to_vec());
        }
        return (500, "application/json", b"{\"ok\":false}".to_vec());
    }

    if method != "GET" {
        return (405, "application/json", b"{\"ok\":false,\"error\":\"Method Not Allowed\"}".to_vec());
    }

    if path == "/metrics" {
        if let Ok(guard) = state.lock() {
            let body = format!(
                "# TYPE armor_sim_tick counter\narmor_sim_tick {}\n\
                 # TYPE armor_active_vehicles gauge\narmor_active_vehicles {}\n\
                 # TYPE armor_active_clients gauge\narmor_active_clients {}\n\
                 # TYPE armor_last_tick_duration_ms gauge\narmor_last_tick_duration_ms {:.3}\n\
                 # TYPE armor_max_tick_duration_ms gauge\narmor_max_tick_duration_ms {:.3}\n\
                 # TYPE armor_http_requests_total counter\narmor_http_requests_total {}\n\
                 # TYPE armor_security_rejections_total counter\narmor_security_rejections_total {}\n\
                 # TYPE armor_moderation_reports_total counter\narmor_moderation_reports_total {}\n\
                 # TYPE armor_muted_players gauge\narmor_muted_players {}\n",
                guard.sim.tick(),
                guard.sim.vehicle_count(),
                guard.clients.len(),
                guard.last_tick_ms,
                guard.max_tick_ms,
                guard.http_requests_total,
                guard.security_rejections_total,
                guard.moderation_reports_total,
                guard.muted_players.len()
            );
            return (200, "text/plain; version=0.0.4; charset=utf-8", body.into_bytes());
        }
        return (500, "text/plain; charset=utf-8", b"# error\n".to_vec());
    }

    if path == "/api/moderation/audit" {
        if let Ok(guard) = state.lock() {
            if let Ok(body) = serde_json::to_vec(&serde_json::json!({
                "ok": true,
                "mutedCount": guard.muted_players.len(),
                "entries": guard.moderation_audit
            })) {
                return (200, "application/json", body);
            }
        }
        return (500, "application/json", b"{\"ok\":false}".to_vec());
    }

    if path == "/health" {
        if let Ok(guard) = state.lock() {
            let json = format!(
                "{{\"status\":\"ok\",\"engine\":\"rust-server\",\"tick\":{},\"vehicles\":{},\"clients\":{}}}",
                guard.sim.tick(),
                guard.sim.vehicle_count(),
                guard.clients.len()
            );
            return (200, "application/json", json.into_bytes());
        }
        return (500, "application/json", b"{\"status\":\"error\"}".to_vec());
    }

    if path == "/readyz" {
        if let Ok(guard) = state.lock() {
            let ready = !guard.catalog.vehicles.is_empty() && guard.sim.vehicle_count() > 0;
            let status = if ready { 200 } else { 503 };
            let json = format!("{{\"ready\":{ready},\"vehicles\":{}}}", guard.sim.vehicle_count());
            return (status, "application/json", json.into_bytes());
        }
        return (503, "application/json", b"{\"ready\":false}".to_vec());
    }

    if path == "/api/telemetry" {
        if let Ok(guard) = state.lock() {
            let json = format!(
                "{{\"tick\":{},\"tickCpuMs\":{:.3},\"vehicles\":{},\"projectiles\":{},\"flaggedVehicles\":{},\"matchmakerQueued\":{},\"telemetryOptIn\":{},\"finished\":{}}}",
                guard.sim.tick(),
                guard.last_tick_ms,
                guard.sim.vehicle_count(),
                guard.sim.projectiles_len(),
                guard.sim.flagged_vehicle_count(),
                guard.matchmaker.queued(),
                guard.telemetry_opt_in,
                guard.sim.is_finished()
            );
            return (200, "application/json", json.into_bytes());
        }
        return (500, "application/json", b"{\"ok\":false}".to_vec());
    }

    if path == "/api/matchmaker/status" {
        if let Ok(guard) = state.lock() {
            let json = format!("{{\"ok\":true,\"queued\":{}}}", guard.matchmaker.queued());
            return (200, "application/json", json.into_bytes());
        }
        return (500, "application/json", b"{\"ok\":false}".to_vec());
    }

    if path == "/api/leaderboard" {
        if let Ok(guard) = state.lock() {
            if let Ok(body) = serde_json::to_vec(&serde_json::json!({
                "ok": true,
                "mapId": guard.map_id,
                "tick": guard.sim.tick(),
                "entries": guard.sim.leaderboard()
            })) {
                return (200, "application/json", body);
            }
        }
        return (500, "application/json", b"{\"ok\":false}".to_vec());
    }

    if path == "/api/replay" {
        if let Ok(guard) = state.lock() {
            let verified = guard.sim.verify_replay();
            let json = format!(
                "{{\"formatVersion\":{},\"tick\":{},\"ok\":{},\"verifiedEntries\":{}}}",
                sim::replay::REPLAY_FORMAT_VERSION,
                guard.sim.tick(),
                verified.is_ok(),
                verified.unwrap_or(0)
            );
            return (200, "application/json", json.into_bytes());
        }
        return (500, "application/json", b"{\"ok\":false}".to_vec());
    }

    if path == "/api/replay/export" {
        if let Ok(guard) = state.lock() {
            let archive = guard.sim.export_replay_archive();
            return (200, "text/plain; charset=utf-8", archive.encode_text().into_bytes());
        }
        return (500, "text/plain; charset=utf-8", b"error".to_vec());
    }

    if path == "/api/federation" {
        if let Ok(guard) = state.lock() {
            let json = format!(
                "{{\"ok\":true,\"mode\":\"authoritative-rust-shard\",\"shards\":[{{\"id\":\"shard-1\",\"map\":\"{}\",\"vehicles\":{},\"clients\":{},\"tick\":{}}}]}}",
                guard.map_id,
                guard.sim.vehicle_count(),
                guard.clients.len(),
                guard.sim.tick()
            );
            return (200, "application/json", json.into_bytes());
        }
        return (500, "application/json", b"{\"ok\":false}".to_vec());
    }

    if path == "/api/catalog" {
        if let Ok(guard) = state.lock() {
            let vehicles: Vec<_> = guard.catalog.vehicles.values().collect();
            let ammunition: Vec<_> = guard.catalog.ammunition.values().collect();
            let map = guard.catalog.maps.get(&guard.map_id);
            if let Ok(body) = serde_json::to_vec(&serde_json::json!({
                "vehicles": vehicles,
                "ammunition": ammunition,
                "map": map
            })) {
                return (200, "application/json", body);
            }
        }
        return (500, "application/json", b"{\"ok\":false}".to_vec());
    }

    if path == "/ballistics.wasm" {
        let public_wasm = repo_root.join("public").join("wasm").join("ballistics.wasm");
        let legacy_wasm = repo_root.join("src").join("core").join("ballistics.wasm");
        if let Ok(bytes) = fs::read(&public_wasm).or_else(|_| fs::read(&legacy_wasm)) {
            return (200, "application/wasm", bytes);
        }
        return (404, "text/plain", b"Wasm not found".to_vec());
    }

    if path.contains("..") {
        return (403, "text/plain", b"Forbidden".to_vec());
    }

    let rel = if path == "/" { "index.html" } else { path.trim_start_matches('/') };
    let public_dir = repo_root.join("public");
    let target = public_dir.join(rel);
    if !target.starts_with(&public_dir) {
        return (403, "text/plain", b"Forbidden".to_vec());
    }
    match fs::read(&target) {
        Ok(bytes) => (200, content_type_for(rel), bytes),
        Err(_) => (404, "text/plain", b"Not Found".to_vec()),
    }
}

fn send_ws_json<T: Serialize>(stream: &mut TcpStream, value: &T) {
    if let Ok(text) = serde_json::to_string(value) {
        let frame = encode_text(&text);
        let _ = stream.write_all(&frame);
    }
}

fn handle_ws_message(client_id: u64, text: &str, state: &Arc<Mutex<ServerState>>) {
    let Ok(msg) = serde_json::from_str::<ClientMessage>(text) else {
        return;
    };
    let Ok(mut guard) = state.lock() else {
        return;
    };

    match msg {
        ClientMessage::Join {
            vehicle_id,
            team,
            player_name,
            squad_id,
            camo_hex,
            protocol_version,
        } => {
            let team = team.unwrap_or(Team::Allies);
            let tpl_id = vehicle_id
                .filter(|id| guard.catalog.vehicles.contains_key(id))
                .or_else(|| guard.catalog.vehicles.keys().next().cloned());
            let Some(tpl_id) = tpl_id else { return };

            if let Some(old_pid) = guard.clients.get(&client_id).and_then(|c| c.player_id.clone()) {
                guard.sim.remove_vehicle(&old_pid);
            }

            let pid = format!("player-{}", guard.next_player_num);
            guard.next_player_num += 1;
            let opts = SpawnOptions {
                squad_id: squad_id.map(|s| s.chars().take(12).collect()),
                camo_hex: camo_hex.filter(|c| c.len() == 7 && c.starts_with('#')),
                player_name: Some(
                    player_name
                        .unwrap_or_else(|| format!("Komutan-{pid}"))
                        .chars()
                        .take(24)
                        .collect(),
                ),
                is_bot: false,
            };
            if guard.sim.spawn_vehicle(&pid, &tpl_id, team, opts).is_err() {
                return;
            }
            let snap = guard.sim.snapshot(Viewer::Team(team));
            if let Some(handle) = guard.clients.get_mut(&client_id) {
                handle.player_id = Some(pid.clone());
                handle.team = Some(team);
                handle.protocol_version = protocol_version.unwrap_or(1).clamp(1, 3);
                handle.last_snapshot = Some(snap.clone());
                send_ws_json(
                    &mut handle.stream,
                    &WelcomePayload {
                        kind: "welcome",
                        player_id: &pid,
                        team,
                        tick_rate: 30,
                    },
                );
                send_ws_json(
                    &mut handle.stream,
                    &StatePayload {
                        kind: "state",
                        snapshot: snap,
                    },
                );
            }
        }
        ClientMessage::Control {
            throttle,
            steer,
            aim_yaw,
            aim_pitch,
            fire,
            ammo_index,
            repair,
            recover,
            smoke,
            extinguish,
            coax_fire,
            launch_drone,
            seq,
        } => {
            if let Some(pid) = guard.clients.get(&client_id).and_then(|c| c.player_id.clone()) {
                let ctrl = Control {
                    throttle: throttle.unwrap_or(0.0),
                    steer: steer.unwrap_or(0.0),
                    aim_yaw,
                    aim_pitch,
                    fire: fire.unwrap_or(false),
                    ammo_index,
                    repair: repair.unwrap_or(false),
                    recover: recover.unwrap_or(false),
                    smoke: smoke.unwrap_or(false),
                    extinguish: extinguish.unwrap_or(false),
                    coax_fire: coax_fire.unwrap_or(false),
                    launch_drone: launch_drone.unwrap_or(false),
                    input_seq: seq,
                };
                let _ = guard.sim.set_control(&pid, ctrl);
            }
        }
        ClientMessage::Ping {
            position,
            kind,
            target_id: _,
        } => {
            if let Some(pid) = guard.clients.get(&client_id).and_then(|c| c.player_id.clone()) {
                if let Some(pos) = position {
                    let vec = Vec3::new(pos.x, pos.y.unwrap_or(0.0), pos.z);
                    let k = kind.unwrap_or_else(|| "waypoint".to_string());
                    guard.sim.add_ping(&pid, &k, vec);
                }
            }
        }
        ClientMessage::SelectRespawn { vehicle_template_id } => {
            if let Some(pid) = guard.clients.get(&client_id).and_then(|c| c.player_id.clone()) {
                let _ = guard.sim.set_respawn_template(&pid, &vehicle_template_id);
            }
        }
        ClientMessage::Radio { text } => {
            let Some((pid, team)) = guard
                .clients
                .get(&client_id)
                .and_then(|c| Some((c.player_id.clone()?, c.team?)))
            else {
                return;
            };
            let Some(sender_name) = guard.sim.vehicle(&pid).map(|v| v.display_name.clone()) else {
                return;
            };
            if guard.is_player_muted(&pid, now_epoch_ms()) {
                return;
            }
            let clean: String = text.unwrap_or_default().chars().take(64).collect();
            for handle in guard.clients.values_mut() {
                if handle.team == Some(team) {
                    send_ws_json(
                        &mut handle.stream,
                        &RadioPayload {
                            kind: "radio",
                            sender_name: &sender_name,
                            team,
                            text: &clean,
                        },
                    );
                }
            }
        }
        ClientMessage::SetWeather { preset } => {
            let w = match preset.as_str() {
                "windy_gusts" => WeatherPreset::WindyGusts,
                "heavy_fog" => WeatherPreset::HeavyFog,
                "sandstorm" => WeatherPreset::Sandstorm,
                "night_combat" => WeatherPreset::NightCombat,
                _ => WeatherPreset::Clear,
            };
            guard.sim.set_weather(w);
            let snap_allies = guard.sim.snapshot(Viewer::Team(Team::Allies));
            let snap_axis = guard.sim.snapshot(Viewer::Team(Team::Axis));
            for handle in guard.clients.values_mut() {
                let snap = match handle.team {
                    Some(Team::Axis) => snap_axis.clone(),
                    _ => snap_allies.clone(),
                };
                send_ws_json(
                    &mut handle.stream,
                    &StatePayload {
                        kind: "state",
                        snapshot: snap,
                    },
                );
            }
        }
        ClientMessage::Reset => {
            guard.sim.reset_match();
            let snap_allies = guard.sim.snapshot(Viewer::Team(Team::Allies));
            let snap_axis = guard.sim.snapshot(Viewer::Team(Team::Axis));
            for handle in guard.clients.values_mut() {
                let snap = match handle.team {
                    Some(Team::Axis) => snap_axis.clone(),
                    _ => snap_allies.clone(),
                };
                send_ws_json(
                    &mut handle.stream,
                    &StatePayload {
                        kind: "state",
                        snapshot: snap,
                    },
                );
            }
        }
    }
}

fn handle_connection(
    mut stream: TcpStream,
    ip: IpAddr,
    allowed_origins: Vec<String>,
    repo_root: PathBuf,
    state: Arc<Mutex<ServerState>>,
) {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let mut header_buf = Vec::with_capacity(1024);
    let mut tmp = [0u8; 2048];
    let mut initial_rest: Vec<u8>;

    loop {
        match stream.read(&mut tmp) {
            Ok(0) => {
                if let Ok(mut guard) = state.lock() {
                    guard.release_ip(ip);
                }
                return;
            }
            Ok(n) => {
                header_buf.extend_from_slice(&tmp[..n]);
                if let Some(pos) = header_buf.windows(4).position(|w| w == b"\r\n\r\n") {
                    initial_rest = header_buf.split_off(pos + 4);
                    break;
                }
                if header_buf.len() > MAX_UPGRADE_HEADER_BYTES {
                    if let Ok(mut guard) = state.lock() {
                        guard.release_ip(ip);
                    }
                    return;
                }
            }
            Err(_) => {
                if let Ok(mut guard) = state.lock() {
                    guard.release_ip(ip);
                }
                return;
            }
        }
    }

    let req_str = String::from_utf8_lossy(&header_buf);
    let origin = extract_header(&req_str, "Origin");
    let x_armor_client = extract_header(&req_str, "X-Armor-Client");
    if let Some(ws_key) = extract_websocket_key(&req_str) {
        if !is_origin_allowed(origin, &allowed_origins) {
            let _ = stream.write_all(b"HTTP/1.1 403 Forbidden\r\nConnection: close\r\n\r\n");
            let _ = stream.flush();
            let _ = stream.shutdown(std::net::Shutdown::Write);
            if let Ok(mut guard) = state.lock() {
                guard.release_ip(ip);
            }
            return;
        }
        let resp = format_upgrade_response(&ws_key);
        if stream.write_all(resp.as_bytes()).is_err() {
            if let Ok(mut guard) = state.lock() {
                guard.release_ip(ip);
            }
            return;
        }
        let _ = stream.set_read_timeout(Some(Duration::from_millis(200)));
        let Ok(stream_clone) = stream.try_clone() else {
            if let Ok(mut guard) = state.lock() {
                guard.release_ip(ip);
            }
            return;
        };
        let client_id = {
            let Ok(mut guard) = state.lock() else { return };
            guard.add_client(stream_clone)
        };

        let mut decoder = FrameDecoder::new(Limits::default());
        if !initial_rest.is_empty() {
            if let Ok(events) = decoder.push(&initial_rest) {
                for ev in events {
                    if let NetEvent::Text(txt) = ev {
                        handle_ws_message(client_id, &txt, &state);
                    }
                }
            }
        }

        loop {
            match stream.read(&mut tmp) {
                Ok(0) => break,
                Ok(n) => match decoder.push(&tmp[..n]) {
                    Ok(events) => {
                        let mut close = false;
                        for ev in events {
                            match ev {
                                NetEvent::Text(txt) => handle_ws_message(client_id, &txt, &state),
                                NetEvent::Ping(p) => {
                                    let pong = net::encode_frame(true, 0xA, &p, None);
                                    let _ = stream.write_all(&pong);
                                }
                                NetEvent::Close { .. } => {
                                    close = true;
                                    break;
                                }
                                _ => {}
                            }
                        }
                        if close {
                            break;
                        }
                    }
                    Err(_) => break,
                },
                Err(ref e) if e.kind() == ErrorKind::WouldBlock || e.kind() == ErrorKind::TimedOut => continue,
                Err(_) => break,
            }
        }

        if let Ok(mut guard) = state.lock() {
            guard.remove_client(client_id);
            guard.release_ip(ip);
        }
        return;
    }

    let first_line = req_str.lines().next().unwrap_or("");
    let mut parts = first_line.split_whitespace();
    let method = parts.next().unwrap_or("GET");
    let path = parts.next().unwrap_or("/");
    let content_len: usize = req_str
        .lines()
        .find_map(|line| {
            let (k, v) = line.split_once(':')?;
            if k.eq_ignore_ascii_case("Content-Length") {
                v.trim().parse::<usize>().ok()
            } else {
                None
            }
        })
        .unwrap_or(0)
        .min(64 * 1024);
    while initial_rest.len() < content_len {
        match stream.read(&mut tmp) {
            Ok(0) | Err(_) => break,
            Ok(n) => initial_rest.extend_from_slice(&tmp[..n]),
        }
    }
    let body_slice = if content_len > 0 && initial_rest.len() >= content_len {
        &initial_rest[..content_len]
    } else {
        &initial_rest[..]
    };
    let req_body = String::from_utf8_lossy(body_slice);
    let (status, ctype, body) = handle_http_request(
        method,
        path,
        &req_body,
        ip,
        origin,
        x_armor_client,
        &allowed_origins,
        &repo_root,
        &state,
    );
    let reason = match status {
        200 => "OK",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        409 => "Conflict",
        429 => "Too Many Requests",
        _ => "Error",
    };
    let header = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(&body);
    let _ = stream.flush();
    let _ = stream.shutdown(std::net::Shutdown::Write);
    if let Ok(mut guard) = state.lock() {
        guard.release_ip(ip);
    }
}

/// Sunucuyu bağlar ve 30 Hz simülasyon + bağlantı dinleme döngüsünü başlatır.
pub fn start_server(
    bind_addr: &str,
    repo_root: PathBuf,
    state: Arc<Mutex<ServerState>>,
    stop_flag: Arc<AtomicBool>,
) -> std::io::Result<std::net::SocketAddr> {
    let listener = TcpListener::bind(bind_addr)?;
    let local_addr = listener.local_addr()?;
    let _ = listener.set_nonblocking(true);

    let tick_state = Arc::clone(&state);
    let tick_stop = Arc::clone(&stop_flag);
    thread::spawn(move || {
        let interval = Duration::from_millis(33);
        while !tick_stop.load(Ordering::Relaxed) {
            let t0 = Instant::now();
            if let Ok(mut guard) = tick_state.lock() {
                guard.sim.step_bots();
                guard.sim.step();
                guard.last_tick_ms = t0.elapsed().as_secs_f64() * 1000.0;
                if guard.last_tick_ms > guard.max_tick_ms {
                    guard.max_tick_ms = guard.last_tick_ms;
                }
                if !guard.clients.is_empty() {
                    let allies_snap = guard.sim.snapshot(Viewer::Team(Team::Allies));
                    let axis_snap = guard.sim.snapshot(Viewer::Team(Team::Axis));
                    for handle in guard.clients.values_mut() {
                        if let Some(team) = handle.team {
                            let snap = match team {
                                Team::Allies => allies_snap.clone(),
                                Team::Axis => axis_snap.clone(),
                            };
                            if handle.protocol_version >= 3 {
                                if let Some(prev) = handle.last_snapshot.as_ref() {
                                    let delta = snap.compact_delta_from(prev);
                                    send_ws_json(
                                        &mut handle.stream,
                                        &CompactStateDeltaPayload {
                                            kind: "state_delta_compact",
                                            delta,
                                        },
                                    );
                                } else {
                                    send_ws_json(
                                        &mut handle.stream,
                                        &StatePayload {
                                            kind: "state",
                                            snapshot: snap.clone(),
                                        },
                                    );
                                }
                            } else if handle.protocol_version >= 2 {
                                if let Some(prev) = handle.last_snapshot.as_ref() {
                                    let delta = snap.delta_from(prev);
                                    send_ws_json(
                                        &mut handle.stream,
                                        &StateDeltaPayload {
                                            kind: "state_delta",
                                            delta,
                                        },
                                    );
                                } else {
                                    send_ws_json(
                                        &mut handle.stream,
                                        &StatePayload {
                                            kind: "state",
                                            snapshot: snap.clone(),
                                        },
                                    );
                                }
                            } else {
                                send_ws_json(
                                    &mut handle.stream,
                                    &StatePayload {
                                        kind: "state",
                                        snapshot: snap.clone(),
                                    },
                                );
                            }
                            handle.last_snapshot = Some(snap);
                        }
                    }
                }
            }
            let elapsed = t0.elapsed();
            if elapsed < interval {
                thread::sleep(interval - elapsed);
            }
        }
    });

    let allowed_origins = allowed_origins_for_port(local_addr.port());
    thread::spawn(move || {
        while !stop_flag.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok((stream, addr)) => {
                    let ip = addr.ip();
                    let allowed = state.lock().map(|mut g| g.register_ip(ip)).unwrap_or(false);
                    if !allowed {
                        continue;
                    }
                    let root = repo_root.clone();
                    let origins = allowed_origins.clone();
                    let st = Arc::clone(&state);
                    thread::spawn(move || handle_connection(stream, ip, origins, root, st));
                }
                Err(ref e) if e.kind() == ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(5));
                }
                Err(_) => break,
            }
        }
    });

    Ok(local_addr)
}
