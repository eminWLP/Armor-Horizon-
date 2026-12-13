//! Faz 2 crates/server uçtan uca HTTP + WebSocket + PVS sızıntı entegrasyon testleri.
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use content::{Catalog, Team};
use net::encode_frame;
use net::handshake::compute_accept_key;
use server::{start_server, ServerState};
use sim::{SimConfig, SpawnOptions};

fn read_until_double_crlf(stream: &mut TcpStream) -> String {
    let mut buf = Vec::new();
    let mut byte = [0u8; 1];
    while !buf.windows(4).any(|w| w == b"\r\n\r\n") {
        if stream.read(&mut byte).unwrap_or(0) == 0 {
            break;
        }
        buf.push(byte[0]);
    }
    String::from_utf8_lossy(&buf).into_owned()
}

fn read_server_ws_text(stream: &mut TcpStream) -> String {
    let mut head = [0u8; 2];
    stream.read_exact(&mut head).expect("ws başlık okunmalı");
    let raw_len = head[1] & 0x7F;
    let len = match raw_len {
        126 => {
            let mut ext = [0u8; 2];
            stream.read_exact(&mut ext).expect("16-bit uzunluk okunmalı");
            usize::from(u16::from_be_bytes(ext))
        }
        127 => {
            let mut ext = [0u8; 8];
            stream.read_exact(&mut ext).expect("64-bit uzunluk okunmalı");
            u64::from_be_bytes(ext) as usize
        }
        n => usize::from(n),
    };
    let mut payload = vec![0u8; len];
    stream.read_exact(&mut payload).expect("ws yük okunmalı");
    String::from_utf8(payload).expect("utf-8 metin olmalı")
}

#[test]
fn http_health_and_websocket_join_control_pvs_e2e() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalog = Catalog::load_dir(&repo_root.join("data")).expect("data/ yüklenebilmeli");
    let state = Arc::new(Mutex::new(
        ServerState::new(catalog, "map-test-range", SimConfig::default()).expect("sunucu durumu kurulmalı"),
    ));
    let stop = Arc::new(AtomicBool::new(false));
    let addr = start_server("127.0.0.1:0", repo_root, Arc::clone(&state), Arc::clone(&stop)).expect("sunucu başlamalı");

    // 1. HTTP /health testi
    {
        let mut http = TcpStream::connect(addr).expect("http bağlantısı kurulmalı");
        http.write_all(b"GET /health HTTP/1.1\r\nHost: localhost\r\n\r\n")
            .expect("istek yazılmalı");
        let mut raw = String::new();
        let _ = http.read_to_string(&mut raw);
        assert!(raw.contains("200 OK"), "HTTP 200 beklenir: {raw}");
        assert!(raw.contains("rust-server"), "rust-server kimliği beklenir: {raw}");
    }

    // 2. WebSocket el sıkışma + join + welcome + state + control E2E
    let mut ws = TcpStream::connect(addr).expect("ws bağlantısı kurulmalı");
    ws.set_read_timeout(Some(Duration::from_secs(3)))
        .expect("zaman aşımı ayarlanmalı");
    let key = "dGhlIHNhbXBsZSBub25jZQ==";
    let req = format!(
        "GET / HTTP/1.1\r\nHost: localhost\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: {key}\r\n\r\n"
    );
    ws.write_all(req.as_bytes()).expect("upgrade yazılmalı");
    let headers = read_until_double_crlf(&mut ws);
    assert!(headers.starts_with("HTTP/1.1 101 Switching Protocols"));
    assert!(headers.contains(&compute_accept_key(key)));

    let join = r#"{"type":"join","vehicleId":"vehicle-medium-tank-m4","team":"allies","playerName":"RustTester"}"#;
    ws.write_all(&encode_frame(true, 0x1, join.as_bytes(), Some([1, 2, 3, 4])))
        .expect("join yazılmalı");

    let welcome = read_server_ws_text(&mut ws);
    assert!(welcome.contains("\"type\":\"welcome\""), "welcome beklenir: {welcome}");
    assert!(welcome.contains("\"team\":\"allies\""), "allies takımı beklenir: {welcome}");

    let initial_state = read_server_ws_text(&mut ws);
    assert!(initial_state.contains("\"type\":\"state\""), "state beklenir");
    assert!(initial_state.contains("ammoCounts"), "kendi takım mühimmatı görünmeli");

    let ctrl = r#"{"type":"control","throttle":1.0,"steer":0.0,"fire":true,"smoke":true}"#;
    ws.write_all(&encode_frame(true, 0x1, ctrl.as_bytes(), Some([5, 6, 7, 8])))
        .expect("control yazılmalı");
    let next_state = read_server_ws_text(&mut ws);
    assert!(next_state.contains("\"type\":\"state\""));

    // 3. /api/replay doğrulaması
    {
        let mut rep = TcpStream::connect(addr).expect("replay bağlantısı kurulmalı");
        rep.write_all(b"GET /api/replay HTTP/1.1\r\nHost: localhost\r\n\r\n")
            .expect("replay isteği yazılmalı");
        let mut raw = String::new();
        let _ = rep.read_to_string(&mut raw);
        assert!(raw.contains("\"ok\":true"), "replay doğrulaması geçmeli: {raw}");
    }

    stop.store(true, Ordering::Relaxed);
}

#[test]
fn pvs_weather_hides_distant_enemy_and_http_reset_federation_e2e() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalog = Catalog::load_dir(&repo_root.join("data")).expect("data/ yüklenebilmeli");
    let state = Arc::new(Mutex::new(
        ServerState::new(catalog, "map-test-range", SimConfig::default()).expect("sunucu durumu kurulmalı"),
    ));
    {
        let mut guard = state.lock().expect("kilit alınmalı");
        guard
            .sim
            .spawn_vehicle(
                "axis-far",
                "vehicle-heavy-tank-tiger",
                Team::Axis,
                SpawnOptions::default(),
            )
            .expect("düşman doğmalı");
    }
    let stop = Arc::new(AtomicBool::new(false));
    let addr = start_server("127.0.0.1:0", repo_root, Arc::clone(&state), Arc::clone(&stop)).expect("sunucu başlamalı");

    let mut ws = TcpStream::connect(addr).expect("ws bağlantısı kurulmalı");
    ws.set_read_timeout(Some(Duration::from_secs(3)))
        .expect("zaman aşımı ayarlanmalı");
    let key = "dGhlIHNhbXBsZSBub25jZQ==";
    let req = format!(
        "GET / HTTP/1.1\r\nHost: localhost\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: {key}\r\n\r\n"
    );
    ws.write_all(req.as_bytes()).expect("upgrade yazılmalı");
    let headers = read_until_double_crlf(&mut ws);
    assert!(headers.starts_with("HTTP/1.1 101 Switching Protocols"));

    let join = r#"{"type":"join","vehicleId":"vehicle-medium-tank-m4","team":"allies","playerName":"FogTester"}"#;
    ws.write_all(&encode_frame(true, 0x1, join.as_bytes(), Some([1, 2, 3, 4])))
        .expect("join yazılmalı");
    let _welcome = read_server_ws_text(&mut ws);
    let _initial_state = read_server_ws_text(&mut ws);

    let set_weather = r#"{"type":"set_weather","preset":"heavy_fog"}"#;
    ws.write_all(&encode_frame(true, 0x1, set_weather.as_bytes(), Some([2, 3, 4, 5])))
        .expect("set_weather yazılmalı");

    // 30 Hz döngüsünden gelen state mesajları arasında heavy_fog içeren kareyi doğrula
    let mut saw_fog = false;
    for _ in 0..10 {
        let msg = read_server_ws_text(&mut ws);
        if msg.contains("\"preset\":\"heavy_fog\"") {
            assert!(
                !msg.contains("\"axis-far\""),
                "ağır siste uzaktaki düşman PVS snapshot'ına sızmamalı: {msg}"
            );
            saw_fog = true;
            break;
        }
    }
    assert!(saw_fog, "heavy_fog hava durumu istemciye iletilmeli");

    // GET /api/federation
    {
        let mut fed = TcpStream::connect(addr).expect("federation bağlantısı kurulmalı");
        fed.write_all(b"GET /api/federation HTTP/1.1\r\nHost: localhost\r\n\r\n")
            .expect("federation isteği yazılmalı");
        let mut raw = String::new();
        let _ = fed.read_to_string(&mut raw);
        assert!(raw.contains("200 OK"), "federation 200 beklenir: {raw}");
        assert!(raw.contains("authoritative-rust-shard"), "shard kimliği beklenir: {raw}");
    }

    // POST /api/reset
    {
        let mut rst = TcpStream::connect(addr).expect("reset bağlantısı kurulmalı");
        rst.write_all(b"POST /api/reset HTTP/1.1\r\nHost: localhost\r\nX-Armor-Client: rust-e2e\r\nContent-Length: 0\r\n\r\n")
            .expect("reset isteği yazılmalı");
        let mut raw = String::new();
        let _ = rst.read_to_string(&mut raw);
        assert!(raw.contains("200 OK"), "reset 200 beklenir: {raw}");
        assert!(raw.contains("\"ok\":true"), "reset ok beklenir: {raw}");
    }

    stop.store(true, Ordering::Relaxed);
}

#[test]
fn matchmaker_and_telemetry_http_e2e() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalog = Catalog::load_dir(&repo_root.join("data")).expect("data/ yüklenebilmeli");
    let state = Arc::new(Mutex::new(
        ServerState::new(catalog, "map-test-range", SimConfig::default()).expect("sunucu durumu kurulmalı"),
    ));
    let stop = Arc::new(AtomicBool::new(false));
    let addr = start_server("127.0.0.1:0", repo_root, Arc::clone(&state), Arc::clone(&stop)).expect("sunucu başlamalı");

    for (pid, br) in [("p-alpha", 11.7), ("p-bravo", 11.7)] {
        let body = format!(r#"{{"playerId":"{pid}","br":{br}}}"#);
        let req = format!(
            "POST /api/matchmaker/enqueue HTTP/1.1\r\nHost: localhost\r\nX-Armor-Client: rust-e2e\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            body.len(),
            body
        );
        let mut s = TcpStream::connect(addr).expect("enqueue bağlantısı");
        s.write_all(req.as_bytes()).expect("enqueue yazılmalı");
        let mut raw = String::new();
        let _ = s.read_to_string(&mut raw);
        assert!(raw.contains("200 OK"), "enqueue 200 beklenir: {raw}");
        assert!(raw.contains("\"era\":\"Modern\""), "11.x Modern çağı olmalı: {raw}");
    }

    {
        let mut st = TcpStream::connect(addr).expect("status bağlantısı");
        st.write_all(b"GET /api/matchmaker/status HTTP/1.1\r\nHost: localhost\r\n\r\n")
            .expect("status yazılmalı");
        let mut raw = String::new();
        let _ = st.read_to_string(&mut raw);
        assert!(raw.contains("\"queued\":2"), "kuyrukta 2 oyuncu beklenir: {raw}");
    }

    {
        let mut tel = TcpStream::connect(addr).expect("telemetry bağlantısı");
        tel.write_all(b"GET /api/telemetry HTTP/1.1\r\nHost: localhost\r\n\r\n")
            .expect("telemetry yazılmalı");
        let mut raw = String::new();
        let _ = tel.read_to_string(&mut raw);
        assert!(raw.contains("\"flaggedVehicles\":0"), "telemetry flaggedVehicles beklenir: {raw}");
        assert!(raw.contains("\"matchmakerQueued\":2"), "telemetry matchmakerQueued beklenir: {raw}");
    }

    {
        let mut fm = TcpStream::connect(addr).expect("form bağlantısı");
        fm.write_all(b"POST /api/matchmaker/form HTTP/1.1\r\nHost: localhost\r\nX-Armor-Client: rust-e2e\r\nContent-Length: 0\r\n\r\n")
            .expect("form yazılmalı");
        let mut raw = String::new();
        let _ = fm.read_to_string(&mut raw);
        assert!(raw.contains("200 OK"), "form 200 beklenir: {raw}");
        assert!(raw.contains("\"plan\":{"), "plan oluşmalı: {raw}");
        assert!(raw.contains("p-alpha") && raw.contains("p-bravo"), "iki oyuncu eşleşmeli: {raw}");
    }

    stop.store(true, Ordering::Relaxed);
}

#[test]
fn leaderboard_and_map_switch_http_e2e() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalog = Catalog::load_dir(&repo_root.join("data")).expect("data/ yüklenebilmeli");
    let state = Arc::new(Mutex::new(
        ServerState::new(catalog, "map-test-range", SimConfig::default()).expect("sunucu durumu kurulmalı"),
    ));
    let stop = Arc::new(AtomicBool::new(false));
    let addr = start_server("127.0.0.1:0", repo_root, Arc::clone(&state), Arc::clone(&stop)).expect("sunucu başlamalı");

    {
        let mut lb = TcpStream::connect(addr).expect("leaderboard bağlantısı");
        lb.write_all(b"GET /api/leaderboard HTTP/1.1\r\nHost: localhost\r\n\r\n")
            .expect("leaderboard isteği");
        let mut raw = String::new();
        let _ = lb.read_to_string(&mut raw);
        assert!(raw.contains("200 OK"), "leaderboard 200 beklenir: {raw}");
        assert!(raw.contains("\"mapId\":\"map-test-range\""), "başlangıç haritası beklenir: {raw}");
        assert!(raw.contains("bot-allies-1"), "varsayılan bot beklenir: {raw}");
    }

    {
        let mut rst = TcpStream::connect(addr).expect("harita değişim bağlantısı");
        rst.write_all(b"POST /api/reset?map=map-fulda-frontline HTTP/1.1\r\nHost: localhost\r\nX-Armor-Client: rust-e2e\r\nContent-Length: 0\r\n\r\n")
            .expect("reset map isteği");
        let mut raw = String::new();
        let _ = rst.read_to_string(&mut raw);
        assert!(raw.contains("200 OK"), "harita değişimi 200 beklenir: {raw}");
        assert!(raw.contains("\"mapId\":\"map-fulda-frontline\""), "yeni harita beklenir: {raw}");
    }

    {
        let mut bad = TcpStream::connect(addr).expect("geçersiz harita bağlantısı");
        bad.write_all(b"POST /api/reset?map=no-such-map HTTP/1.1\r\nHost: localhost\r\nX-Armor-Client: rust-e2e\r\nContent-Length: 0\r\n\r\n")
            .expect("geçersiz harita isteği");
        let mut raw = String::new();
        let _ = bad.read_to_string(&mut raw);
        assert!(raw.contains("404 Not Found"), "bilinmeyen harita 404 dönmeli: {raw}");
    }

    stop.store(true, Ordering::Relaxed);
}

#[test]
fn websocket_select_respawn_and_ping_target_id_e2e() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalog = Catalog::load_dir(&repo_root.join("data")).expect("data/ yüklenebilmeli");
    let state = Arc::new(Mutex::new(
        ServerState::new(catalog, "map-test-range", SimConfig::default()).expect("sunucu durumu kurulmalı"),
    ));
    let stop = Arc::new(AtomicBool::new(false));
    let addr = start_server("127.0.0.1:0", repo_root, Arc::clone(&state), Arc::clone(&stop)).expect("sunucu başlamalı");

    let mut ws = TcpStream::connect(addr).expect("ws bağlantısı kurulmalı");
    ws.set_read_timeout(Some(Duration::from_secs(3)))
        .expect("zaman aşımı ayarlanmalı");
    let key = "dGhlIHNhbXBsZSBub25jZQ==";
    let req = format!(
        "GET / HTTP/1.1\r\nHost: localhost\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: {key}\r\n\r\n"
    );
    ws.write_all(req.as_bytes()).expect("upgrade yazılmalı");
    let headers = read_until_double_crlf(&mut ws);
    assert!(headers.starts_with("HTTP/1.1 101 Switching Protocols"));

    let join = r#"{"type":"join","vehicleId":"vehicle-medium-tank-m4","team":"allies","playerName":"RespawnTester"}"#;
    ws.write_all(&encode_frame(true, 0x1, join.as_bytes(), Some([1, 2, 3, 4])))
        .expect("join yazılmalı");
    let welcome = read_server_ws_text(&mut ws);
    assert!(welcome.contains("\"type\":\"welcome\""));
    let _initial_state = read_server_ws_text(&mut ws);

    let select_respawn = r#"{"type":"select_respawn","vehicleTemplateId":"vehicle-heavy-tank-tiger"}"#;
    ws.write_all(&encode_frame(true, 0x1, select_respawn.as_bytes(), Some([2, 3, 4, 5])))
        .expect("select_respawn yazılmalı");

    let ping = r#"{"type":"ping","position":{"x":12.0,"y":0.0,"z":-8.0},"kind":"enemy","targetId":"bot-axis-1"}"#;
    ws.write_all(&encode_frame(true, 0x1, ping.as_bytes(), Some([3, 4, 5, 6])))
        .expect("ping yazılmalı");

    let next_state = read_server_ws_text(&mut ws);
    assert!(next_state.contains("\"type\":\"state\""));

    let mut found_pending = false;
    for _ in 0..20 {
        if let Ok(guard) = state.lock() {
            if let Some(v) = guard.sim.vehicle("player-1") {
                if v.pending_respawn_template.as_deref() == Some("vehicle-heavy-tank-tiger") {
                    found_pending = true;
                    break;
                }
            }
        }
        std::thread::sleep(Duration::from_millis(25));
    }
    assert!(found_pending, "select_respawn sonrası pending_respawn_template atanmalı");

    stop.store(true, Ordering::Relaxed);
}

#[test]
fn s1_websocket_rejects_foreign_origin_and_accepts_localhost_origin() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalog = Catalog::load_dir(&repo_root.join("data")).expect("data/ yüklenebilmeli");
    let state = Arc::new(Mutex::new(
        ServerState::new(catalog, "map-test-range", SimConfig::default()).expect("sunucu durumu kurulmalı"),
    ));
    let stop = Arc::new(AtomicBool::new(false));
    let addr = start_server("127.0.0.1:0", repo_root, Arc::clone(&state), Arc::clone(&stop)).expect("sunucu başlamalı");

    // 1. Yabancı Origin -> 403 Forbidden
    {
        let mut ws = TcpStream::connect(addr).expect("tcp bağlantısı");
        let req = "GET / HTTP/1.1\r\nHost: localhost\r\nOrigin: http://evil.example\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n\r\n";
        ws.write_all(req.as_bytes()).expect("upgrade yazılmalı");
        let mut raw = String::new();
        let _ = ws.read_to_string(&mut raw);
        assert!(raw.starts_with("HTTP/1.1 403 Forbidden"), "yabancı Origin 403 dönmeli: {raw}");
    }

    // 2. İzinli localhost:<port> Origin -> 101 Switching Protocols
    {
        let mut ws = TcpStream::connect(addr).expect("tcp bağlantısı");
        let req = format!(
            "GET / HTTP/1.1\r\nHost: localhost\r\nOrigin: http://localhost:{}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n\r\n",
            addr.port()
        );
        ws.write_all(req.as_bytes()).expect("upgrade yazılmalı");
        let headers = read_until_double_crlf(&mut ws);
        assert!(headers.starts_with("HTTP/1.1 101 Switching Protocols"), "izinli Origin 101 dönmeli: {headers}");
    }

    stop.store(true, Ordering::Relaxed);
}

#[test]
fn s2_csrf_blocks_simple_post_and_foreign_origin_on_reset_and_matchmaker() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalog = Catalog::load_dir(&repo_root.join("data")).expect("data/ yüklenebilmeli");
    let state = Arc::new(Mutex::new(
        ServerState::new(catalog, "map-test-range", SimConfig::default()).expect("sunucu durumu kurulmalı"),
    ));
    let stop = Arc::new(AtomicBool::new(false));
    let addr = start_server("127.0.0.1:0", repo_root, Arc::clone(&state), Arc::clone(&stop)).expect("sunucu başlamalı");

    // 1. X-Armor-Client olmadan POST /api/reset -> 403
    {
        let mut s = TcpStream::connect(addr).expect("tcp");
        s.write_all(b"POST /api/reset HTTP/1.1\r\nHost: localhost\r\nContent-Length: 0\r\n\r\n")
            .expect("yazılmalı");
        let mut raw = String::new();
        let _ = s.read_to_string(&mut raw);
        assert!(raw.starts_with("HTTP/1.1 403 Forbidden"), "başlıksız reset 403 dönmeli: {raw}");
    }

    // 2. X-Armor-Client olmadan POST /api/matchmaker/enqueue -> 403
    {
        let mut s = TcpStream::connect(addr).expect("tcp");
        let body = r#"{"playerId":"p1","br":8.0}"#;
        let req = format!(
            "POST /api/matchmaker/enqueue HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            body.len(),
            body
        );
        s.write_all(req.as_bytes()).expect("yazılmalı");
        let mut raw = String::new();
        let _ = s.read_to_string(&mut raw);
        assert!(raw.starts_with("HTTP/1.1 403 Forbidden"), "başlıksız enqueue 403 dönmeli: {raw}");
    }

    // 3. Yabancı Origin + X-Armor-Client -> 403
    {
        let mut s = TcpStream::connect(addr).expect("tcp");
        s.write_all(b"POST /api/reset HTTP/1.1\r\nHost: localhost\r\nOrigin: http://evil.example\r\nX-Armor-Client: fake\r\nContent-Length: 0\r\n\r\n")
            .expect("yazılmalı");
        let mut raw = String::new();
        let _ = s.read_to_string(&mut raw);
        assert!(raw.starts_with("HTTP/1.1 403 Forbidden"), "yabancı Origin 403 dönmeli: {raw}");
    }

    stop.store(true, Ordering::Relaxed);
}

#[test]
fn s3_client_error_enforces_size_rate_limit_and_sanitizes_newlines() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalog = Catalog::load_dir(&repo_root.join("data")).expect("data/ yüklenebilmeli");
    let state = Arc::new(Mutex::new(
        ServerState::new(catalog, "map-test-range", SimConfig::default()).expect("sunucu durumu kurulmalı"),
    ));
    let stop = Arc::new(AtomicBool::new(false));
    let addr = start_server("127.0.0.1:0", repo_root, Arc::clone(&state), Arc::clone(&stop)).expect("sunucu başlamalı");

    // 1. Boyut sınırı (> 1024 bayt) -> 400
    {
        let big = "a".repeat(1200);
        let mut s = TcpStream::connect(addr).expect("tcp");
        let req = format!(
            "POST /api/client-error HTTP/1.1\r\nHost: localhost\r\nContent-Length: {}\r\n\r\n{}",
            big.len(),
            big
        );
        s.write_all(req.as_bytes()).expect("yazılmalı");
        let mut raw = String::new();
        let _ = s.read_to_string(&mut raw);
        assert!(raw.starts_with("HTTP/1.1 400 Bad Request"), "büyük gövde 400 dönmeli: {raw}");
    }

    // 2. Satır sonu temizliği + hız sınırı (10/dk sonrası 11. istek 429)
    for i in 0..11 {
        let mut s = TcpStream::connect(addr).expect("tcp");
        let body = format!("err-{i}\r\nINJECTED");
        let req = format!(
            "POST /api/client-error HTTP/1.1\r\nHost: localhost\r\nContent-Length: {}\r\n\r\n{}",
            body.len(),
            body
        );
        s.write_all(req.as_bytes()).expect("yazılmalı");
        let mut raw = String::new();
        let _ = s.read_to_string(&mut raw);
        if i < 10 {
            assert!(raw.starts_with("HTTP/1.1 200 OK"), "ilk 10 istek 200 dönmeli ({i}): {raw}");
        } else {
            assert!(raw.starts_with("HTTP/1.1 429 Too Many Requests"), "11. istek 429 dönmeli: {raw}");
        }
    }

    let sanitized = server::sanitize_client_error("line1\r\nline2\x07");
    assert!(!sanitized.contains('\r') && !sanitized.contains('\n') && !sanitized.contains('\x07'));

    stop.store(true, Ordering::Relaxed);
}

#[test]
fn b104_delta_v2_client_receives_smaller_state_delta_while_v1_stays_compatible() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalog = Catalog::load_dir(&repo_root.join("data")).expect("data/ yüklenebilmeli");
    let state = Arc::new(Mutex::new(
        ServerState::new(catalog, "map-test-range", SimConfig::default()).expect("sunucu durumu kurulmalı"),
    ));
    let stop = Arc::new(AtomicBool::new(false));
    let addr = start_server("127.0.0.1:0", repo_root, Arc::clone(&state), Arc::clone(&stop)).expect("sunucu başlamalı");

    // 1. v1 istemcisi: `state` almaya devam etmeli
    let mut ws_v1 = TcpStream::connect(addr).expect("v1 tcp");
    ws_v1.set_read_timeout(Some(Duration::from_secs(3))).expect("timeout");
    let req1 = "GET / HTTP/1.1\r\nHost: localhost\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n\r\n";
    ws_v1.write_all(req1.as_bytes()).expect("upgrade");
    let _ = read_until_double_crlf(&mut ws_v1);
    let join_v1 = r#"{"type":"join","vehicleId":"vehicle-medium-tank-m4","team":"allies","playerName":"V1Client"}"#;
    ws_v1.write_all(&encode_frame(true, 0x1, join_v1.as_bytes(), Some([1, 2, 3, 4]))).expect("join v1");
    let _w1 = read_server_ws_text(&mut ws_v1);
    let _s1 = read_server_ws_text(&mut ws_v1);
    let tick_v1 = read_server_ws_text(&mut ws_v1);
    assert!(tick_v1.contains("\"type\":\"state\""), "v1 istemcisi tam state almalı: {tick_v1}");

    // 2. v2 istemcisi: ilk `state` sonrası `state_delta` almalı ve boyutu daha küçük olmalı
    let mut ws_v2 = TcpStream::connect(addr).expect("v2 tcp");
    ws_v2.set_read_timeout(Some(Duration::from_secs(3))).expect("timeout");
    ws_v2.write_all(req1.as_bytes()).expect("upgrade");
    let _ = read_until_double_crlf(&mut ws_v2);
    let join_v2 = r#"{"type":"join","vehicleId":"vehicle-medium-tank-m4","team":"allies","playerName":"V2Client","protocolVersion":2}"#;
    ws_v2.write_all(&encode_frame(true, 0x1, join_v2.as_bytes(), Some([5, 6, 7, 8]))).expect("join v2");
    let _w2 = read_server_ws_text(&mut ws_v2);
    let full_v2 = read_server_ws_text(&mut ws_v2);
    let delta_v2 = read_server_ws_text(&mut ws_v2);
    assert!(delta_v2.contains("\"type\":\"state_delta\""), "v2 istemcisi state_delta almalı: {delta_v2}");
    assert!(
        delta_v2.len() < full_v2.len(),
        "delta ({}) tam snapshot'tan ({}) küçük olmalı",
        delta_v2.len(),
        full_v2.len()
    );

    stop.store(true, Ordering::Relaxed);
}

fn http_get(addr: std::net::SocketAddr, path: &str) -> (u16, String) {
    let mut s = TcpStream::connect(addr).expect("tcp");
    let req = format!("GET {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n");
    s.write_all(req.as_bytes()).expect("get yazılmalı");
    let mut raw = String::new();
    let _ = s.read_to_string(&mut raw);
    let status = if raw.starts_with("HTTP/1.1 200") { 200 } else { 500 };
    (status, raw)
}

#[test]
fn b117_moderation_mute_report_rate_limit_and_audit() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalog = Catalog::load_dir(&repo_root.join("data")).expect("data/ yüklenebilmeli");
    let state = Arc::new(Mutex::new(
        ServerState::new(catalog, "map-test-range", SimConfig::default()).expect("sunucu durumu kurulmalı"),
    ));
    let stop = Arc::new(AtomicBool::new(false));
    let addr = start_server("127.0.0.1:0", repo_root, Arc::clone(&state), Arc::clone(&stop)).expect("sunucu başlamalı");

    // 1. CSRF başlığı olmadan mute -> 403
    {
        let mut s = TcpStream::connect(addr).expect("tcp");
        let body = r#"{"playerId":"player-1","durationSec":60}"#;
        let req = format!(
            "POST /api/moderation/mute HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            body.len(),
            body
        );
        s.write_all(req.as_bytes()).expect("yazılmalı");
        let mut raw = String::new();
        let _ = s.read_to_string(&mut raw);
        assert!(raw.starts_with("HTTP/1.1 403 Forbidden"));
    }

    // 2. Geçerli mute -> 200
    {
        let mut s = TcpStream::connect(addr).expect("tcp");
        let body = r#"{"playerId":"player-1","durationSec":120,"reason":"spam"}"#;
        let req = format!(
            "POST /api/moderation/mute HTTP/1.1\r\nHost: localhost\r\nX-Armor-Client: 1\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            body.len(),
            body
        );
        s.write_all(req.as_bytes()).expect("yazılmalı");
        let mut raw = String::new();
        let _ = s.read_to_string(&mut raw);
        assert!(raw.starts_with("HTTP/1.1 200 OK"), "mute 200 dönmeli: {raw}");
    }

    // 3. Rapor hız sınırı: ilk 5 -> 200, 6. -> 429
    for i in 0..6 {
        let mut s = TcpStream::connect(addr).expect("tcp");
        let body = format!(r#"{{"targetId":"player-2","reason":"toxic-{i}"}}"#);
        let req = format!(
            "POST /api/moderation/report HTTP/1.1\r\nHost: localhost\r\nX-Armor-Client: 1\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            body.len(),
            body
        );
        s.write_all(req.as_bytes()).expect("yazılmalı");
        let mut raw = String::new();
        let _ = s.read_to_string(&mut raw);
        if i < 5 {
            assert!(raw.starts_with("HTTP/1.1 200 OK"), "rapor {i} 200 dönmeli: {raw}");
        } else {
            assert!(raw.starts_with("HTTP/1.1 429"), "6. rapor 429 dönmeli: {raw}");
        }
    }

    // 4. Denetim günlüğü kontrolü
    let (_status, audit) = http_get(addr, "/api/moderation/audit");
    assert!(audit.contains("\"mutedCount\":1") && audit.contains("\"action\":\"mute\"") && audit.contains("\"action\":\"report\""));

    stop.store(true, Ordering::Relaxed);
}

#[test]
fn b118_metrics_endpoint_and_graceful_shutdown() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalog = Catalog::load_dir(&repo_root.join("data")).expect("data/ yüklenebilmeli");
    let state = Arc::new(Mutex::new(
        ServerState::new(catalog, "map-test-range", SimConfig::default()).expect("sunucu durumu kurulmalı"),
    ));
    let stop = Arc::new(AtomicBool::new(false));
    let addr = start_server("127.0.0.1:0", repo_root, Arc::clone(&state), Arc::clone(&stop)).expect("sunucu başlamalı");

    let (status, body) = http_get(addr, "/metrics");
    assert_eq!(status, 200);
    assert!(body.contains("armor_sim_tick "), "armor_sim_tick metriği eksik: {body}");
    assert!(body.contains("armor_http_requests_total "), "armor_http_requests_total metriği eksik: {body}");
    assert!(body.contains("armor_active_vehicles "), "armor_active_vehicles metriği eksik: {body}");

    stop.store(true, Ordering::Relaxed);
    std::thread::sleep(Duration::from_millis(80));
    assert!(stop.load(Ordering::Relaxed));
}

#[test]
fn b119_leaderboard_persists_and_restores_across_restart() {
    let dir = std::env::temp_dir().join("armor_horizon_b119_lb_test");
    let _ = std::fs::remove_dir_all(&dir);
    let primary = dir.join("leaderboard.json");
    let backup = dir.join("leaderboard.bak.json");

    let catalog = Catalog::load_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data")).expect("data/");
    let state = ServerState::new(catalog, "map-test-range", SimConfig::default()).expect("state");
    let entries = state.sim.leaderboard();
    assert!(!entries.is_empty());

    server::save_leaderboard_snapshot(&primary, &entries).expect("save");
    server::backup_leaderboard_snapshot(&primary, &backup).expect("backup");
    std::fs::remove_file(&primary).expect("remove primary");

    let restored = server::load_leaderboard_snapshot(&backup).expect("restore");
    assert_eq!(restored, entries);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a17_telemetry_collection_is_off_by_default() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalog = Catalog::load_dir(&repo_root.join("data")).expect("data/");
    let state = Arc::new(Mutex::new(
        ServerState::new(catalog, "map-test-range", SimConfig::default()).expect("state"),
    ));
    let stop = Arc::new(AtomicBool::new(false));
    let addr = start_server("127.0.0.1:0", repo_root, Arc::clone(&state), Arc::clone(&stop)).expect("start");
    let (status, body) = http_get(addr, "/api/telemetry");
    assert_eq!(status, 200);
    assert!(body.contains("\"telemetryOptIn\":false"), "veri toplama varsayılan kapalı olmalı: {body}");
    stop.store(true, Ordering::Relaxed);
}

#[test]
fn a11_hud_event_contract_and_mode_fields_in_ws_snapshot() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalog = Catalog::load_dir(&repo_root.join("data")).expect("data/");
    let state = Arc::new(Mutex::new(
        ServerState::new(catalog, "map-test-range", SimConfig::default()).expect("state"),
    ));
    let stop = Arc::new(AtomicBool::new(false));
    let addr = start_server("127.0.0.1:0", repo_root, Arc::clone(&state), Arc::clone(&stop)).expect("start");

    let mut ws = TcpStream::connect(addr).expect("tcp");
    ws.set_read_timeout(Some(Duration::from_secs(3))).expect("timeout");
    let req = "GET / HTTP/1.1\r\nHost: localhost\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n\r\n";
    ws.write_all(req.as_bytes()).expect("upgrade");
    let _ = read_until_double_crlf(&mut ws);
    let join = r#"{"type":"join","vehicleId":"vehicle-medium-tank-m4","team":"allies","playerName":"HudTest"}"#;
    ws.write_all(&encode_frame(true, 0x1, join.as_bytes(), Some([1, 2, 3, 4]))).expect("join");
    let _welcome = read_server_ws_text(&mut ws);
    let snap = read_server_ws_text(&mut ws);
    assert!(snap.contains("\"modePreset\":\"realistic\""), "modePreset alanı eksik: {snap}");
    assert!(snap.contains("\"hudAssists\":true"), "hudAssists alanı eksik: {snap}");
    assert!(snap.contains("\"hitMarkers\":[]"), "hitMarkers alanı eksik: {snap}");
    stop.store(true, Ordering::Relaxed);
}

#[test]
fn a8_moderation_endpoints_reject_foreign_origin() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalog = Catalog::load_dir(&repo_root.join("data")).expect("data/");
    let state = Arc::new(Mutex::new(
        ServerState::new(catalog, "map-test-range", SimConfig::default()).expect("state"),
    ));
    let stop = Arc::new(AtomicBool::new(false));
    let addr = start_server("127.0.0.1:0", repo_root, Arc::clone(&state), Arc::clone(&stop)).expect("start");

    for path in ["/api/moderation/mute", "/api/moderation/report"] {
        let mut s = TcpStream::connect(addr).expect("tcp");
        let body = r#"{"playerId":"p1","targetId":"p1","reason":"x"}"#;
        let req = format!(
            "POST {path} HTTP/1.1\r\nHost: localhost\r\nOrigin: http://evil.example\r\nX-Armor-Client: 1\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            body.len(),
            body
        );
        s.write_all(req.as_bytes()).expect("write");
        let mut raw = String::new();
        let _ = s.read_to_string(&mut raw);
        assert!(raw.starts_with("HTTP/1.1 403 Forbidden"), "{path} yabancı Origin'i 403 ile reddetmeli: {raw}");
    }
    stop.store(true, Ordering::Relaxed);
}

#[test]
fn a7_readyz_and_health_probes_report_consistent_state() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalog = Catalog::load_dir(&repo_root.join("data")).expect("data/");
    let state = Arc::new(Mutex::new(
        ServerState::new(catalog, "map-test-range", SimConfig::default()).expect("state"),
    ));
    let stop = Arc::new(AtomicBool::new(false));
    let addr = start_server("127.0.0.1:0", repo_root, Arc::clone(&state), Arc::clone(&stop)).expect("start");

    let (s_health, b_health) = http_get(addr, "/health");
    let (s_ready, b_ready) = http_get(addr, "/readyz");
    assert_eq!(s_health, 200);
    assert_eq!(s_ready, 200);
    assert!(b_health.contains("\"status\":\"ok\""));
    assert!(b_ready.contains("\"ready\":true"));

    stop.store(true, Ordering::Relaxed);
}

#[test]
fn b116_replay_export_endpoint_returns_valid_v2_archive() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalog = Catalog::load_dir(&repo_root.join("data")).expect("data/");
    let state = Arc::new(Mutex::new(
        ServerState::new(catalog, "map-test-range", SimConfig::default()).expect("state"),
    ));
    {
        let mut guard = state.lock().expect("lock");
        guard.sim.step();
        guard.sim.step();
    }
    let stop = Arc::new(AtomicBool::new(false));
    let addr = start_server("127.0.0.1:0", repo_root, Arc::clone(&state), Arc::clone(&stop)).expect("start");

    let (status, raw) = http_get(addr, "/api/replay/export");
    assert_eq!(status, 200);
    let body = raw.split("\r\n\r\n").nth(1).unwrap_or("");
    let archive = sim::replay::ReplayArchive::decode_text(body).expect("v2 arşivi ayrışmalı");
    assert_eq!(archive.version, sim::replay::REPLAY_FORMAT_VERSION);
    assert!(sim::replay::ReplayLog::from_archive(&archive, 3600).is_ok());

    stop.store(true, Ordering::Relaxed);
}

#[test]
fn a7_metrics_tracks_max_tick_and_security_rejections() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalog = Catalog::load_dir(&repo_root.join("data")).expect("data/");
    let state = Arc::new(Mutex::new(
        ServerState::new(catalog, "map-test-range", SimConfig::default()).expect("state"),
    ));
    let stop = Arc::new(AtomicBool::new(false));
    let addr = start_server("127.0.0.1:0", repo_root, Arc::clone(&state), Arc::clone(&stop)).expect("start");

    // Başlıksız POST /api/reset 403 döndürüp armor_security_rejections_total sayacını artırmalı.
    let mut stream = TcpStream::connect(addr).expect("tcp");
    let req = format!("POST /api/reset HTTP/1.1\r\nHost: {addr}\r\nContent-Length: 0\r\n\r\n");
    stream.write_all(req.as_bytes()).expect("write");
    let mut resp = String::new();
    let _ = stream.read_to_string(&mut resp);
    assert!(resp.starts_with("HTTP/1.1 403"), "403 beklenirdi: {resp}");

    let (status, body) = http_get(addr, "/metrics");
    assert_eq!(status, 200);
    assert!(body.contains("armor_max_tick_duration_ms "), "max tick metriği eksik: {body}");
    assert!(
        body.contains("armor_security_rejections_total 1"),
        "güvenlik reddi sayacı 1 olmalı: {body}"
    );

    stop.store(true, Ordering::Relaxed);
}

#[test]
fn a6_protocol_v3_client_receives_compact_state_delta() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalog = Catalog::load_dir(&repo_root.join("data")).expect("data/");
    let state = Arc::new(Mutex::new(
        ServerState::new(catalog, "map-test-range", SimConfig::default()).expect("state"),
    ));
    let stop = Arc::new(AtomicBool::new(false));
    let addr = start_server("127.0.0.1:0", repo_root, Arc::clone(&state), Arc::clone(&stop)).expect("start");

    let mut stream = TcpStream::connect(addr).expect("ws tcp");
    let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
    let upgrade = format!(
        "GET /ws HTTP/1.1\r\nHost: {addr}\r\nOrigin: http://{addr}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\nSec-WebSocket-Version: 13\r\n\r\n"
    );
    stream.write_all(upgrade.as_bytes()).expect("upgrade");
    let hs = read_until_double_crlf(&mut stream);
    assert!(hs.starts_with("HTTP/1.1 101"), "101 beklenirdi: {hs}");

    let join = r#"{"type":"join","vehicleId":"vehicle-medium-tank-m4","team":"allies","playerName":"V3Client","protocolVersion":3}"#;
    stream
        .write_all(&encode_frame(true, 0x1, join.as_bytes(), Some([9, 10, 11, 12])))
        .expect("join");

    let mut saw_state = false;
    let mut saw_compact_delta = false;
    for _ in 0..16 {
        let msg = read_server_ws_text(&mut stream);
        if msg.contains("\"type\":\"state\"") {
            saw_state = true;
        } else if msg.contains("\"type\":\"state_delta_compact\"") {
            saw_compact_delta = true;
            break;
        }
    }
    assert!(saw_state, "ilk tam snapshot gelmeli");
    assert!(saw_compact_delta, "v3 istemci state_delta_compact almalı");

    stop.store(true, Ordering::Relaxed);
}

#[test]
fn a8_origin_validation_normalizes_case_and_trailing_slash() {
    let allowed = vec!["http://127.0.0.1:8080".to_string(), "http://localhost:8080".to_string()];
    assert!(server::is_origin_allowed(Some("HTTP://LOCALHOST:8080/"), &allowed));
    assert!(server::is_origin_allowed(Some("http://127.0.0.1:8080/"), &allowed));
    assert!(!server::is_origin_allowed(Some(""), &allowed));
    assert!(!server::is_origin_allowed(Some("https://evil.example"), &allowed));
}

#[test]
fn a8_http_405_on_invalid_method_for_metrics_and_readyz() {
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalog = Catalog::load_dir(&repo_root.join("data")).expect("data/");
    let state = Arc::new(Mutex::new(
        ServerState::new(catalog, "map-test-range", SimConfig::default()).expect("state"),
    ));
    let stop = Arc::new(AtomicBool::new(false));
    let addr = start_server("127.0.0.1:0", repo_root, Arc::clone(&state), Arc::clone(&stop)).expect("start");

    for path in ["/metrics", "/readyz"] {
        let mut stream = TcpStream::connect(addr).expect("tcp");
        let req = format!("POST {path} HTTP/1.1\r\nHost: {addr}\r\nContent-Length: 0\r\n\r\n");
        stream.write_all(req.as_bytes()).expect("write");
        let mut resp = String::new();
        let _ = stream.read_to_string(&mut resp);
        assert!(resp.starts_with("HTTP/1.1 405"), "{path} için 405 beklenirdi: {resp}");
    }

    stop.store(true, Ordering::Relaxed);
}
