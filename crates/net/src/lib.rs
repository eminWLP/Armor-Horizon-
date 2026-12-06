//! RFC 6455 çerçeve ve el sıkışma katmanı: ayrıştırma, kodlama ve HTTP Upgrade el sıkışması.
//! Bellek sınırı: tampon en fazla bir başlık (14 bayt) ve azami yük boyutu kadar büyür.
//! Azami boyut başlıkta, veri okunmadan denetlenir (AUDIT: sınırsız tampon).
#![deny(unsafe_code)]

pub mod handshake;

/// Bağlantı başına sınırlar (bayt).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    pub max_frame_bytes: usize,
    pub max_message_bytes: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            max_frame_bytes: 64 * 1024,
            max_message_bytes: 256 * 1024,
        }
    }
}

/// Çözülmüş olaylar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Text(String),
    Binary(Vec<u8>),
    Ping(Vec<u8>),
    Pong(Vec<u8>),
    Close { code: u16 },
}

/// Protokol ve sınır ihlalleri. Her biri bağlantının kapatılmasını gerektirir.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NetError {
    Malformed,
    FrameTooLarge { declared: u64, limit: usize },
    MessageTooLarge { limit: usize },
    Unmasked,
    ReservedBitsSet,
    UnknownOpcode(u8),
    ControlFrameInvalid,
    UnexpectedContinuation,
    UnexpectedDataFrame,
    InvalidUtf8,
}

#[derive(Clone, Copy, Debug)]
struct Header {
    fin: bool,
    opcode: u8,
    mask: [u8; 4],
    payload_len: usize,
}

#[derive(Debug)]
struct Pending {
    header: Header,
    payload: Vec<u8>,
}

#[derive(Debug)]
struct Message {
    text: bool,
    data: Vec<u8>,
}

/// Artımlı çerçeve ayrıştırıcı: veri parça parça beslenebilir.
#[derive(Debug)]
pub struct FrameDecoder {
    limits: Limits,
    header_bytes: Vec<u8>,
    pending: Option<Pending>,
    message: Option<Message>,
}

impl FrameDecoder {
    pub fn new(limits: Limits) -> Self {
        FrameDecoder {
            limits,
            header_bytes: Vec::with_capacity(14),
            pending: None,
            message: None,
        }
    }

    /// Tamponda şu an tutulan bayt sayısı (bellek sınırı testleri için).
    pub fn buffered_bytes(&self) -> usize {
        self.header_bytes.len() + self.pending.as_ref().map_or(0, |p| p.payload.len())
    }

    /// Veri parçası besler; tamamlanan olayları döndürür.
    pub fn push(&mut self, mut data: &[u8]) -> Result<Vec<Event>, NetError> {
        let mut events = Vec::new();
        while !data.is_empty() {
            if self.pending.is_none() {
                if !self.fill_header(&mut data) {
                    break;
                }
                let header = parse_header(&self.header_bytes, self.limits.max_frame_bytes)?;
                self.header_bytes.clear();
                if header.payload_len == 0 {
                    self.finish(Pending { header, payload: Vec::new() }, &mut events)?;
                } else {
                    self.pending = Some(Pending { header, payload: Vec::new() });
                }
                continue;
            }
            if let Some(pending) = self.pending.as_mut() {
                let want = pending.header.payload_len - pending.payload.len();
                let take = want.min(data.len());
                pending.payload.extend_from_slice(&data[..take]);
                data = &data[take..];
                if pending.payload.len() < pending.header.payload_len {
                    continue;
                }
            }
            if let Some(done) = self.pending.take() {
                self.finish(done, &mut events)?;
            }
        }
        Ok(events)
    }

    /// Başlık tamamlanana kadar veri alır. Veri biterse `false` döner.
    fn fill_header(&mut self, data: &mut &[u8]) -> bool {
        loop {
            let need = header_len_needed(&self.header_bytes);
            if self.header_bytes.len() >= need {
                return true;
            }
            if data.is_empty() {
                return false;
            }
            let take = (need - self.header_bytes.len()).min(data.len());
            self.header_bytes.extend_from_slice(&data[..take]);
            *data = &data[take..];
        }
    }

    fn finish(&mut self, frame: Pending, events: &mut Vec<Event>) -> Result<(), NetError> {
        let Pending { header, mut payload } = frame;
        for (i, byte) in payload.iter_mut().enumerate() {
            *byte ^= header.mask[i % 4];
        }
        match header.opcode {
            0x8 => {
                check_control(&header, &payload)?;
                let code = if payload.len() >= 2 {
                    u16::from_be_bytes([payload[0], payload[1]])
                } else {
                    1005
                };
                events.push(Event::Close { code });
            }
            0x9 => {
                check_control(&header, &payload)?;
                events.push(Event::Ping(payload));
            }
            0xA => {
                check_control(&header, &payload)?;
                events.push(Event::Pong(payload));
            }
            0x1 | 0x2 => {
                if self.message.is_some() {
                    return Err(NetError::UnexpectedDataFrame);
                }
                if payload.len() > self.limits.max_message_bytes {
                    return Err(NetError::MessageTooLarge { limit: self.limits.max_message_bytes });
                }
                let text = header.opcode == 0x1;
                if header.fin {
                    events.push(deliver(text, payload)?);
                } else {
                    self.message = Some(Message { text, data: payload });
                }
            }
            0x0 => {
                let limit = self.limits.max_message_bytes;
                let message = self.message.as_mut().ok_or(NetError::UnexpectedContinuation)?;
                if message.data.len() + payload.len() > limit {
                    return Err(NetError::MessageTooLarge { limit });
                }
                message.data.extend_from_slice(&payload);
                if header.fin {
                    if let Some(done) = self.message.take() {
                        events.push(deliver(done.text, done.data)?);
                    }
                }
            }
            other => return Err(NetError::UnknownOpcode(other)),
        }
        Ok(())
    }
}

fn check_control(header: &Header, payload: &[u8]) -> Result<(), NetError> {
    if !header.fin || payload.len() > 125 {
        return Err(NetError::ControlFrameInvalid);
    }
    Ok(())
}

fn deliver(text: bool, data: Vec<u8>) -> Result<Event, NetError> {
    if text {
        String::from_utf8(data).map(Event::Text).map_err(|_| NetError::InvalidUtf8)
    } else {
        Ok(Event::Binary(data))
    }
}

/// Başlığın şu ana kadar bilinen kısmına göre tam başlık uzunluğu.
fn header_len_needed(bytes: &[u8]) -> usize {
    match bytes.get(1) {
        None => 2,
        Some(b1) => {
            let ext = match b1 & 0x7F {
                126 => 2,
                127 => 8,
                _ => 0,
            };
            let mask = if b1 & 0x80 != 0 { 4 } else { 0 };
            2 + ext + mask
        }
    }
}

fn parse_header(bytes: &[u8], max_frame: usize) -> Result<Header, NetError> {
    let (b0, b1) = match (bytes.first(), bytes.get(1)) {
        (Some(&a), Some(&b)) => (a, b),
        _ => return Err(NetError::Malformed),
    };
    if b0 & 0x70 != 0 {
        return Err(NetError::ReservedBitsSet);
    }
    if b1 & 0x80 == 0 {
        return Err(NetError::Unmasked);
    }
    let fin = b0 & 0x80 != 0;
    let opcode = b0 & 0x0F;
    let (payload_len, offset) = match b1 & 0x7F {
        126 => {
            let ext = bytes.get(2..4).ok_or(NetError::Malformed)?;
            (u64::from(u16::from_be_bytes([ext[0], ext[1]])), 4)
        }
        127 => {
            let ext = bytes.get(2..10).ok_or(NetError::Malformed)?;
            let mut arr = [0u8; 8];
            arr.copy_from_slice(ext);
            let len = u64::from_be_bytes(arr);
            if len >> 63 != 0 {
                return Err(NetError::Malformed);
            }
            (len, 10)
        }
        n => (u64::from(n), 2),
    };
    if payload_len > max_frame as u64 {
        return Err(NetError::FrameTooLarge {
            declared: payload_len,
            limit: max_frame,
        });
    }
    let key = bytes.get(offset..offset + 4).ok_or(NetError::Malformed)?;
    let mut mask = [0u8; 4];
    mask.copy_from_slice(key);
    Ok(Header {
        fin,
        opcode,
        mask,
        payload_len: payload_len as usize,
    })
}

/// Çerçeve kodlar. `mask` `Some` ise istemci tarafı (maskeli) çerçeve üretir.
pub fn encode_frame(fin: bool, opcode: u8, payload: &[u8], mask: Option<[u8; 4]>) -> Vec<u8> {
    let fin_bit: u8 = if fin { 0x80 } else { 0x00 };
    let mask_bit: u8 = if mask.is_some() { 0x80 } else { 0x00 };
    let len = payload.len();
    let mut out = Vec::with_capacity(len + 14);
    out.push(fin_bit | (opcode & 0x0F));
    if len < 126 {
        out.push(mask_bit | len as u8);
    } else if len <= usize::from(u16::MAX) {
        out.push(mask_bit | 126);
        out.extend_from_slice(&(len as u16).to_be_bytes());
    } else {
        out.push(mask_bit | 127);
        out.extend_from_slice(&(len as u64).to_be_bytes());
    }
    match mask {
        Some(key) => {
            out.extend_from_slice(&key);
            out.extend(payload.iter().enumerate().map(|(i, b)| b ^ key[i % 4]));
        }
        None => out.extend_from_slice(payload),
    }
    out
}

/// Sunucudan istemciye tek parça metin çerçevesi (maskesiz).
pub fn encode_text(text: &str) -> Vec<u8> {
    encode_frame(true, 0x1, text.as_bytes(), None)
}
