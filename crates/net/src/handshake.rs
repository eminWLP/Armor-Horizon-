//! RFC 6455 WebSocket el sıkışma katmanı (sıfır dış bağımlılık, sıfır `unsafe`).
//! HTTP Upgrade başlığından `Sec-WebSocket-Key` değerini okur ve 101 Switching Protocols yanıtı üretir.

const WS_MAGIC: &str = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11";
const BASE64_TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// HTTP Upgrade isteği için azami başlık boyutu (8 KiB).
pub const MAX_UPGRADE_HEADER_BYTES: usize = 8192;

/// RFC 3174 SHA-1 özeti (yalnızca RFC 6455 el sıkışma anahtarı türetimi için).
pub fn sha1(data: &[u8]) -> [u8; 20] {
    let mut h: [u32; 5] = [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0];
    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut msg = Vec::with_capacity(data.len() + 72);
    msg.extend_from_slice(data);
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 80];
        for (i, word) in chunk.chunks_exact(4).enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let [mut a, mut b, mut c, mut d, mut e] = h;
        for (i, &wi) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5A827999u32),
                20..=39 => (b ^ c ^ d, 0x6ED9EBA1u32),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1BBCDCu32),
                _ => (b ^ c ^ d, 0xCA62C1D6u32),
            };
            let temp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(wi);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temp;
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
    }

    let mut out = [0u8; 20];
    for (i, word) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

/// Base64 kodlama (RFC 4648).
pub fn base64_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(((bytes.len() + 2) / 3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = u32::from(chunk[0]);
        let b1 = u32::from(chunk.get(1).copied().unwrap_or(0));
        let b2 = u32::from(chunk.get(2).copied().unwrap_or(0));
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(char::from(BASE64_TABLE[((n >> 18) & 0x3F) as usize]));
        out.push(char::from(BASE64_TABLE[((n >> 12) & 0x3F) as usize]));
        out.push(if chunk.len() > 1 {
            char::from(BASE64_TABLE[((n >> 6) & 0x3F) as usize])
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            char::from(BASE64_TABLE[(n & 0x3F) as usize])
        } else {
            '='
        });
    }
    out
}

/// `Sec-WebSocket-Key` değerinden `Sec-WebSocket-Accept` değerini üretir.
pub fn compute_accept_key(sec_websocket_key: &str) -> String {
    let mut combined = String::with_capacity(sec_websocket_key.len() + WS_MAGIC.len());
    combined.push_str(sec_websocket_key.trim());
    combined.push_str(WS_MAGIC);
    base64_encode(&sha1(combined.as_bytes()))
}

/// Ham HTTP isteğinden `Sec-WebSocket-Key` başlığını çıkarır. Upgrade yoksa `None` döner.
pub fn extract_websocket_key(raw_http: &str) -> Option<String> {
    let mut is_upgrade = false;
    let mut key: Option<String> = None;
    for line in raw_http.lines().skip(1) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            break;
        }
        if let Some((name, val)) = trimmed.split_once(':') {
            let lower = name.trim().to_ascii_lowercase();
            if lower == "upgrade" && val.trim().eq_ignore_ascii_case("websocket") {
                is_upgrade = true;
            } else if lower == "sec-websocket-key" {
                let k = val.trim();
                if !k.is_empty() && k.len() <= 64 {
                    key = Some(k.to_string());
                }
            }
        }
    }
    if is_upgrade {
        key
    } else {
        None
    }
}

/// HTTP 101 Switching Protocols el sıkışma yanıtını üretir.
pub fn format_upgrade_response(sec_websocket_key: &str) -> String {
    let accept = compute_accept_key(sec_websocket_key);
    format!(
        "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {accept}\r\n\r\n"
    )
}
