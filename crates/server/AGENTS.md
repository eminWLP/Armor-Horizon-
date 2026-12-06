# AGENTS.md — `crates/server`

Amaç (Faz 2): Tek otoriter Rust oyun sunucusu (HTTP, RFC 6455 WebSocket, 30 Hz `MatchSim` döngüsü ve `Viewer` bazlı PVS yayını).

## Kurallar
- `#![deny(unsafe_code)]`; üretim kodunda `unwrap()`, `expect(`, `panic!` yasak.
- Her istemciye yalnızca kendi takımının `MatchSim::snapshot(Viewer::Team(team))` çıktısı gönderilir.
- İstemciden gelen tüm `Control` girdileri `MatchSim::set_control` üzerinden temizlenir; istemci konum/hasar iddiası kabul edilmez.
- Çerçeve ve mesaj boyutu `net::FrameDecoder` tarafından başlıkta sınırlanır.
