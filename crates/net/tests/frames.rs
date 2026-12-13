//! RFC 6455 çerçeve katmanı: doğruluk ve bellek sınırı testleri.
use net::{encode_frame, encode_text, Event, FrameDecoder, Limits, NetError};

const KEY: [u8; 4] = [0x37, 0xfa, 0x21, 0x3d];

fn decoder() -> FrameDecoder {
    FrameDecoder::new(Limits::default())
}

#[test]
fn masked_text_frame_decodes() {
    let frame = encode_frame(true, 0x1, b"merhaba", Some(KEY));
    let events = decoder().push(&frame).expect("geçerli çerçeve");
    assert_eq!(events, vec![Event::Text("merhaba".into())]);
}

#[test]
fn byte_by_byte_feed_matches_single_feed() {
    let frame = encode_frame(true, 0x1, b"ayni sonuc", Some(KEY));
    let mut d = decoder();
    let mut events = Vec::new();
    for byte in &frame {
        events.extend(d.push(std::slice::from_ref(byte)).expect("parça beslemesi"));
    }
    assert_eq!(events, vec![Event::Text("ayni sonuc".into())]);
}

#[test]
fn unmasked_client_frame_is_rejected() {
    let frame = encode_frame(true, 0x1, b"x", None);
    assert_eq!(decoder().push(&frame), Err(NetError::Unmasked));
}

#[test]
fn oversized_declared_frame_is_rejected_before_buffering() {
    let mut d = FrameDecoder::new(Limits {
        max_frame_bytes: 1024,
        max_message_bytes: 4096,
    });
    let mut header = vec![0x81, 0x80 | 127];
    header.extend_from_slice(&1_000_000_000u64.to_be_bytes());
    header.extend_from_slice(&KEY);
    let err = d.push(&header).expect_err("1 GB başlık reddedilmeli");
    assert!(matches!(err, NetError::FrameTooLarge { .. }));
    assert!(d.buffered_bytes() <= 14, "tampon başlıktan fazla büyümemeli");
}

#[test]
fn fragmented_text_message_is_reassembled() {
    let mut d = decoder();
    let mut events = d.push(&encode_frame(false, 0x1, b"par", Some(KEY))).expect("ilk parça");
    events.extend(d.push(&encode_frame(false, 0x0, b"ca", Some(KEY))).expect("ara parça"));
    assert!(events.is_empty());
    events.extend(d.push(&encode_frame(true, 0x0, b"!", Some(KEY))).expect("son parça"));
    assert_eq!(events, vec![Event::Text("parca!".into())]);
}

#[test]
fn ping_between_fragments_is_delivered_immediately() {
    let mut d = decoder();
    let mut events = d.push(&encode_frame(false, 0x1, b"a", Some(KEY))).expect("ilk");
    events.extend(d.push(&encode_frame(true, 0x9, b"p", Some(KEY))).expect("ping"));
    assert_eq!(events, vec![Event::Ping(b"p".to_vec())]);
}

#[test]
fn message_over_limit_is_rejected() {
    let mut d = FrameDecoder::new(Limits {
        max_frame_bytes: 64,
        max_message_bytes: 10,
    });
    let frame = encode_frame(true, 0x2, &[0u8; 20], Some(KEY));
    assert!(matches!(d.push(&frame), Err(NetError::MessageTooLarge { .. })));
}

#[test]
fn reserved_bits_and_unknown_opcode_are_rejected() {
    let reserved = encode_frame(true, 0x1, b"x", Some(KEY));
    let mut bad_rsv = reserved.clone();
    bad_rsv[0] |= 0x40;
    assert_eq!(decoder().push(&bad_rsv), Err(NetError::ReservedBitsSet));
    let unknown = encode_frame(true, 0x3, b"x", Some(KEY));
    assert_eq!(decoder().push(&unknown), Err(NetError::UnknownOpcode(3)));
}

#[test]
fn close_frame_reports_code() {
    let frame = encode_frame(true, 0x8, &1000u16.to_be_bytes(), Some(KEY));
    assert_eq!(decoder().push(&frame), Ok(vec![Event::Close { code: 1000 }]));
}

#[test]
fn invalid_utf8_text_is_rejected() {
    let frame = encode_frame(true, 0x1, &[0xFF, 0xFE], Some(KEY));
    assert_eq!(decoder().push(&frame), Err(NetError::InvalidUtf8));
}

#[test]
fn continuation_without_start_is_rejected() {
    let frame = encode_frame(true, 0x0, b"x", Some(KEY));
    assert_eq!(decoder().push(&frame), Err(NetError::UnexpectedContinuation));
}

#[test]
fn server_encoding_is_unmasked_and_minimal() {
    assert_eq!(encode_text("a"), vec![0x81, 0x01, b'a']);
}

#[test]
fn rfc6455_handshake_accept_key_matches_spec_vector() {
    use net::handshake::{compute_accept_key, extract_websocket_key, format_upgrade_response};
    assert_eq!(
        compute_accept_key("dGhlIHNhbXBsZSBub25jZQ=="),
        "s3pPLMBiTxaQ9kYGzzhZRbK+xOo="
    );
    let req = "GET / HTTP/1.1\r\nHost: localhost\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==\r\n\r\n";
    let key = extract_websocket_key(req).expect("WS anahtarı çıkarılmalı");
    let resp = format_upgrade_response(&key);
    assert!(resp.starts_with("HTTP/1.1 101 Switching Protocols\r\n"));
    assert!(resp.contains("Sec-WebSocket-Accept: s3pPLMBiTxaQ9kYGzzhZRbK+xOo=\r\n"));
}

#[test]
fn a8_fragmented_or_oversized_control_frame_is_rejected() {
    let frag_ping = encode_frame(false, 0x9, b"hi", Some(KEY));
    assert!(decoder().push(&frag_ping).is_err(), "parçalı kontrol çerçevesi reddedilmeli");
    let big_ping = encode_frame(true, 0x9, &[b'a'; 126], Some(KEY));
    assert!(decoder().push(&big_ping).is_err(), "125 bayt üstü kontrol çerçevesi reddedilmeli");
}
