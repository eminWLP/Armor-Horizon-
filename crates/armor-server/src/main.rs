//! Armor Horizon — Yerel Rust HTTP, Balistik Analiz ve Telemetri Sunucusu.
//! Harici crate bağımlılığı olmadan `std::net` ve `ballistics` üzerinde çalışır.

use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::thread;

use ballistics::ffi::{compute_ricochet_probability, compute_spall_fraction, estimate_effective_penetration, resolve_effective_armor, simulate_flight_impact_speed, solve_tdoa_3};
use ballistics::SPEED_OF_SOUND;

fn parse_query_f64(query: &str, key: &str, default: f64) -> f64 {
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            if k == key {
                if let Ok(parsed) = v.parse::<f64>() {
                    if parsed.is_finite() {
                        return parsed;
                    }
                }
            }
        }
    }
    default
}

fn parse_query_i32(query: &str, key: &str, default: i32) -> i32 {
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            if k == key {
                if let Ok(parsed) = v.parse::<i32>() {
                    return parsed;
                }
            }
        }
    }
    default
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

pub fn route_request(method: &str, full_path: &str, repo_root: &Path) -> (u16, &'static str, Vec<u8>) {
    if method != "GET" {
        return (405, "application/json", b"{\"ok\":false,\"error\":\"Method Not Allowed\"}".to_vec());
    }

    let (path, query) = full_path.split_once('?').unwrap_or((full_path, ""));

    if path == "/health" {
        let body = "{\"status\":\"ok\",\"engine\":\"rust-native\",\"ballistics\":\"ballistics\"}";
        return (200, "application/json", body.as_bytes().to_vec());
    }

    if path == "/api/armor-analyze" {
        let muzzle_vel = parse_query_f64(query, "muzzleVelocity", 1000.0).clamp(50.0, 2500.0);
        let range = parse_query_f64(query, "range", 500.0).clamp(10.0, 4000.0);
        let drag = parse_query_f64(query, "drag", 0.00018).clamp(0.0, 0.01);
        let angle = parse_query_f64(query, "angle", 0.0).clamp(0.0, 89.0);
        let armor = parse_query_f64(query, "armor", 100.0).clamp(1.0, 2000.0);
        let diameter = parse_query_f64(query, "diameter", 88.0).clamp(5.0, 300.0);
        let mass_kg = parse_query_f64(query, "mass_kg", 10.2).clamp(0.01, 200.0);
        let length_mm = parse_query_f64(query, "length_mm", 0.0).clamp(0.0, 1500.0);
        let density_kgm3 = parse_query_f64(query, "density_kgm3", 17500.0).clamp(1000.0, 25000.0);
        let pen_mode = parse_query_i32(query, "mode", if length_mm > 0.0 { 0 } else { 1 });

        let impact_speed = simulate_flight_impact_speed(muzzle_vel, range, drag, 0.0, 0.0);
        let eff_pen = estimate_effective_penetration(
            pen_mode, impact_speed, diameter, 100.0, angle, mass_kg, length_mm, density_kgm3, 0,
        );
        let eff_armor = resolve_effective_armor(armor, diameter, angle);
        let ricochet_prob = compute_ricochet_probability(angle, diameter, armor);
        let penetrated = eff_pen >= eff_armor && ricochet_prob < 0.5;
        let spall = if penetrated { compute_spall_fraction(eff_pen, eff_armor, armor) } else { 0.0 };

        let json = format!(
            "{{\"engine\":\"rust-native\",\"impactSpeed\":{:.2},\"effectivePenetration\":{:.2},\"effectiveArmor\":{:.2},\"ricochetProbability\":{:.4},\"penetrated\":{},\"spallFraction\":{:.4}}}",
            impact_speed, eff_pen, eff_armor, ricochet_prob, penetrated, spall
        );
        return (200, "application/json", json.into_bytes());
    }

    if path == "/api/tdoa-demo" {
        let sx = parse_query_f64(query, "x", 120.0).clamp(-300.0, 300.0);
        let sz = parse_query_f64(query, "z", -80.0).clamp(-300.0, 300.0);
        let t0 = (sx - -200.0).hypot(sz - -200.0) / SPEED_OF_SOUND;
        let t1 = (sx - 200.0).hypot(sz - -200.0) / SPEED_OF_SOUND;
        let t2 = (sx - 0.0).hypot(sz - 220.0) / SPEED_OF_SOUND;
        let est_x = solve_tdoa_3(-200.0, -200.0, t0, 200.0, -200.0, t1, 0.0, 220.0, t2, 300.0, 0);
        let est_z = solve_tdoa_3(-200.0, -200.0, t0, 200.0, -200.0, t1, 0.0, 220.0, t2, 300.0, 1);
        let json = format!(
            "{{\"engine\":\"rust-native\",\"targetX\":{:.2},\"targetZ\":{:.2},\"estimatedX\":{:.2},\"estimatedZ\":{:.2}}}",
            sx, sz, est_x, est_z
        );
        return (200, "application/json", json.into_bytes());
    }

    if path == "/ballistics.wasm" {
        let wasm_path = repo_root.join("src").join("core").join("ballistics.wasm");
        if let Ok(bytes) = fs::read(wasm_path) {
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

fn handle_client(mut stream: TcpStream, repo_root: PathBuf) {
    let mut buf = [0u8; 4096];
    let n = match stream.read(&mut buf) {
        Ok(n) if n > 0 => n,
        _ => return,
    };
    let req = String::from_utf8_lossy(&buf[..n]);
    let first_line = req.lines().next().unwrap_or("");
    let mut parts = first_line.split_whitespace();
    let method = parts.next().unwrap_or("GET");
    let path = parts.next().unwrap_or("/");

    let (status, ctype, body) = route_request(method, path, &repo_root);
    let reason = match status {
        200 => "OK",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "Error",
    };
    let header = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        status, reason, ctype, body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(&body);
}

fn main() {
    let port = std::env::var("RUST_PORT").unwrap_or_else(|_| "8081".to_string());
    let addr = format!("127.0.0.1:{}", port);
    let repo_root = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let listener = TcpListener::bind(&addr).unwrap_or_else(|err| { eprintln!("{}: {err}", "Rust HTTP sunucusu porta bağlanamadı"); std::process::exit(1) });
    println!("Armor Horizon Rust native server listening on http://{}", addr);

    for stream in listener.incoming().flatten() {
        let root = repo_root.clone();
        thread::spawn(move || handle_client(stream, root));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rust_server_routes_and_security() {
        let root = PathBuf::from(".");
        let (st, _, body) = route_request("GET", "/health", &root);
        assert_eq!(st, 200);
        assert!(String::from_utf8_lossy(&body).contains("rust-native"));

        let (st_arm, _, body_arm) = route_request("GET", "/api/armor-analyze?muzzleVelocity=1000&range=10&armor=150&diameter=88&mass_kg=10.2", &root);
        assert_eq!(st_arm, 200);
        assert!(String::from_utf8_lossy(&body_arm).contains("\"penetrated\":true"));

        let (st_tdoa, _, body_tdoa) = route_request("GET", "/api/tdoa-demo?x=120&z=-80", &root);
        assert_eq!(st_tdoa, 200);
        assert!(String::from_utf8_lossy(&body_tdoa).contains("estimatedX"));

        let (st_trav, _, _) = route_request("GET", "/../package.json", &root);
        assert_eq!(st_trav, 403);
    }
}
