//! Armor Horizon Faz 3 — Godot İstemci Köprüsü (`RFC-2026-007`).
//! İstemci otorite değildir: yalnızca kontrol girdisi gönderir ve sunucudan
//! `Viewer::Team` tabanlı `Snapshot` görünümü alır.
#![deny(unsafe_code)]

use std::io::{ErrorKind, Read, Write};
use std::net::TcpStream;
use std::time::Duration;

use ballistics::penetration::{self, Material};
use content::Team;
use net::handshake::compute_accept_key;
use net::{encode_frame, Limits};
use serde::Deserialize;

/// İstemciden sunucuya giden basitleştirilmiş kontrol girdisi.
#[derive(Clone, Debug, Default)]
pub struct GodotControlInput {
    pub throttle: f64,
    pub steer: f64,
    pub aim_yaw: Option<f64>,
    pub aim_pitch: Option<f64>,
    pub fire: bool,
    pub smoke: bool,
    pub repair: bool,
    pub recover: bool,
    pub coax_fire: bool,
    pub launch_drone: bool,
}

/// Sunucudan gelen çözümlenmiş WebSocket mesajları.
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMessage {
    Welcome {
        #[serde(rename = "playerId")]
        player_id: String,
        team: Team,
        #[serde(rename = "tickRate")]
        tick_rate: u32,
    },
    State {
        snapshot: serde_json::Value,
    },
    Radio {
        #[serde(rename = "senderName")]
        sender_name: String,
        team: Team,
        text: String,
    },
}

/// İstemci bağlantı veya protokol hatası.
#[derive(Debug)]
pub enum ClientError {
    Io(std::io::Error),
    HandshakeFailed,
    Protocol(String),
}

impl From<std::io::Error> for ClientError {
    fn from(err: std::io::Error) -> Self {
        ClientError::Io(err)
    }
}

/// Yetkili Rust oyun sunucusuna WebSocket üzerinden bağlanan Godot istemcisi.
pub struct GodotClient {
    stream: TcpStream,
    rx_buf: Vec<u8>,
    max_frame_bytes: usize,
    mask_counter: u32,
    pub player_id: Option<String>,
    pub team: Option<Team>,
    pub latest_snapshot: Option<serde_json::Value>,
}

impl GodotClient {
    /// Belirtilen `host:port` adresine WebSocket el sıkışmasıyla bağlanır.
    pub fn connect(addr: &str) -> Result<Self, ClientError> {
        let mut stream = TcpStream::connect(addr)?;
        stream.set_read_timeout(Some(Duration::from_millis(50)))?;
        let key = "Z29kb3QtY2xpZW50LWtleQ==";
        let req = format!(
            "GET / HTTP/1.1\r\nHost: {addr}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: 13\r\n\r\n"
        );
        stream.write_all(req.as_bytes())?;

        let mut raw = Vec::new();
        let mut byte = [0u8; 1];
        for _ in 0..4096 {
            match stream.read(&mut byte) {
                Ok(0) => return Err(ClientError::HandshakeFailed),
                Ok(_) => {
                    raw.push(byte[0]);
                    if raw.windows(4).any(|w| w == b"\r\n\r\n") {
                        break;
                    }
                }
                Err(err) if err.kind() == ErrorKind::WouldBlock || err.kind() == ErrorKind::TimedOut => {
                    continue;
                }
                Err(err) => return Err(ClientError::Io(err)),
            }
        }
        let header_str = String::from_utf8_lossy(&raw);
        let expected = compute_accept_key(key);
        if !header_str.starts_with("HTTP/1.1 101") || !header_str.contains(&expected) {
            return Err(ClientError::HandshakeFailed);
        }
        stream.set_nonblocking(true)?;

        Ok(GodotClient {
            stream,
            rx_buf: Vec::new(),
            max_frame_bytes: Limits::default().max_frame_bytes,
            mask_counter: 1,
            player_id: None,
            team: None,
            latest_snapshot: None,
        })
    }

    fn next_mask(&mut self) -> [u8; 4] {
        self.mask_counter = self.mask_counter.wrapping_add(1);
        self.mask_counter.to_be_bytes()
    }

    fn send_json(&mut self, value: &serde_json::Value) -> Result<(), ClientError> {
        let text = serde_json::to_string(value).map_err(|e| ClientError::Protocol(e.to_string()))?;
        let mask = self.next_mask();
        let frame = encode_frame(true, 0x1, text.as_bytes(), Some(mask));
        self.stream.write_all(&frame)?;
        Ok(())
    }

    /// Maça katılım isteği gönderir.
    pub fn send_join(&mut self, vehicle_id: &str, team: Team, player_name: &str) -> Result<(), ClientError> {
        let payload = serde_json::json!({
            "type": "join",
            "vehicleId": vehicle_id,
            "team": team,
            "playerName": player_name,
        });
        self.send_json(&payload)
    }

    /// Kontrol girdisi gönderir.
    pub fn send_control(&mut self, input: &GodotControlInput) -> Result<(), ClientError> {
        let payload = serde_json::json!({
            "type": "control",
            "throttle": input.throttle,
            "steer": input.steer,
            "aimYaw": input.aim_yaw,
            "aimPitch": input.aim_pitch,
            "fire": input.fire,
            "smoke": input.smoke,
            "repair": input.repair,
            "recover": input.recover,
            "coaxFire": input.coax_fire,
            "launchDrone": input.launch_drone,
        });
        self.send_json(&payload)
    }

    /// Takım pingi gönderir.
    pub fn send_ping(&mut self, x: f64, z: f64, kind: &str, target_id: Option<&str>) -> Result<(), ClientError> {
        let payload = serde_json::json!({
            "type": "ping",
            "position": { "x": x, "y": 0.0, "z": z },
            "kind": kind,
            "targetId": target_id,
        });
        self.send_json(&payload)
    }

    /// Yeniden doğma araç şablonu seçer.
    pub fn send_select_respawn(&mut self, vehicle_template_id: &str) -> Result<(), ClientError> {
        let payload = serde_json::json!({
            "type": "select_respawn",
            "vehicleTemplateId": vehicle_template_id,
        });
        self.send_json(&payload)
    }

    /// Soketten gelen mesajları okur ve işler.
    pub fn poll_messages(&mut self) -> Result<Vec<ServerMessage>, ClientError> {
        let mut out = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            match self.stream.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => self.rx_buf.extend_from_slice(&buf[..n]),
                Err(err) if err.kind() == ErrorKind::WouldBlock || err.kind() == ErrorKind::TimedOut => break,
                Err(err) => return Err(ClientError::Io(err)),
            }
        }

        while self.rx_buf.len() >= 2 {
            let opcode = self.rx_buf[0] & 0x0F;
            let raw_len = self.rx_buf[1] & 0x7F;
            let (header_len, payload_len) = match raw_len {
                126 => {
                    if self.rx_buf.len() < 4 {
                        break;
                    }
                    let len = u16::from_be_bytes([self.rx_buf[2], self.rx_buf[3]]) as usize;
                    (4, len)
                }
                127 => {
                    if self.rx_buf.len() < 10 {
                        break;
                    }
                    let mut bytes = [0u8; 8];
                    bytes.copy_from_slice(&self.rx_buf[2..10]);
                    let len = u64::from_be_bytes(bytes) as usize;
                    (10, len)
                }
                n => (2, usize::from(n)),
            };
            if payload_len > self.max_frame_bytes {
                return Err(ClientError::Protocol("OversizedServerFrame".to_string()));
            }
            if self.rx_buf.len() < header_len + payload_len {
                break;
            }
            let payload: Vec<u8> = self.rx_buf.drain(..header_len + payload_len).skip(header_len).collect();
            if opcode == 0x1 {
                if let Ok(txt) = String::from_utf8(payload) {
                    if let Ok(msg) = serde_json::from_str::<ServerMessage>(&txt) {
                        match &msg {
                            ServerMessage::Welcome { player_id, team, .. } => {
                                self.player_id = Some(player_id.clone());
                                self.team = Some(*team);
                            }
                            ServerMessage::State { snapshot } => {
                                self.latest_snapshot = Some(snapshot.clone());
                            }
                            ServerMessage::Radio { .. } => {}
                        }
                        out.push(msg);
                    }
                }
            }
        }
        Ok(out)
    }

    /// İstemci tarafı balistik önizleme (otorite değildir).
    pub fn preview_de_marre(caliber: f64, mass_kg: f64, impact_speed: f64) -> f64 {
        penetration::de_marre_penetration(caliber, mass_kg, impact_speed, 1900.0)
    }

    /// İstemci tarafı APFSDS önizleme (otorite değildir).
    pub fn preview_lanz_odermatt(length_mm: f64, diameter: f64, density_kgm3: f64, impact_speed: f64, angle_deg: f64) -> f64 {
        penetration::lanz_odermatt_penetration(length_mm, diameter, density_kgm3, impact_speed, angle_deg, Material::Tungsten)
    }
}
