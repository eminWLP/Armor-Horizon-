//! S5: HTTP başlık, Origin, temizleme ve ClientMessage ayrıştırıcıları için 100.000 rastgele girdili std-only fuzz testi.
use server::{extract_header, is_origin_allowed, sanitize_client_error, ClientMessage};

struct Lcg(u64);

impl Lcg {
    fn next_u32(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 32) as u32
    }
}

#[test]
fn s5_http_header_and_json_parsers_survive_100k_random_inputs_without_panic() {
    let mut rng = Lcg(0xDEAD_BEEF_2026_0001);
    let allowed = vec!["http://127.0.0.1:8080".to_string(), "http://localhost:8080".to_string()];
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
        let s = String::from_utf8_lossy(&buf[..len]);
        let origin = extract_header(&s, "Origin");
        let _ = is_origin_allowed(origin, &allowed);
        let cleaned = sanitize_client_error(&s);
        assert!(!cleaned.contains('\r') && !cleaned.contains('\n'));
        let _ = serde_json::from_str::<ClientMessage>(&s);
    }
}
