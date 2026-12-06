//! S5: HTTP el sıkışma ve WebSocket çerçeve ayrıştırıcıları için 100.000 rastgele girdili std-only fuzz testi.
use net::handshake::extract_websocket_key;
use net::{FrameDecoder, Limits};

struct Lcg(u64);

impl Lcg {
    fn next_u32(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1);
        (self.0 >> 32) as u32
    }
}

#[test]
fn s5_ws_and_handshake_parsers_survive_100k_random_inputs_without_panic() {
    let mut rng = Lcg(0x5A17_2026_CAFE_BABE);
    let mut buf = [0u8; 64];

    let iters = std::env::var("ARMOR_FUZZ_ITERS")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(100_000);
    for _ in 0..iters {
        let len = (rng.next_u32() as usize % buf.len()) + 1;
        for b in &mut buf[..len] {
            *b = (rng.next_u32() & 0xFF) as u8;
        }

        let as_text = String::from_utf8_lossy(&buf[..len]);
        let _ = extract_websocket_key(&as_text);

        let mut decoder = FrameDecoder::new(Limits::default());
        let _ = decoder.push(&buf[..len]);
    }
}
