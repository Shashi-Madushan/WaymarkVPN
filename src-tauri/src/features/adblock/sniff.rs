//! Reads the website name out of the first bytes of a connection: the TLS greeting or a plain web request.
//!
//! The engine hands a blocked connection over by address only, so without this the counts would show
//! `142.251.153.155` in place of the ad server's name.

/// A TLS greeting record is at most 16 KB plus its 5-byte header.
pub const MAX: usize = 16 * 1024 + 5;

/// Whether reading more could still reveal the name.
pub fn needs_more(data: &[u8]) -> bool {
    match data.first() {
        None => true,
        Some(0x16) if data.len() < 5 => true,
        Some(0x16) => data.len() < (5 + usize::from(u16::from_be_bytes([data[3], data[4]]))).min(MAX),
        Some(_) => data.len() < 8192 && !data.windows(4).any(|w| w == b"\r\n\r\n"),
    }
}

/// The name the connection was for, if the bytes say.
pub fn name(data: &[u8]) -> Option<String> {
    let found = if data.first() == Some(&0x16) { tls_name(data) } else { http_host(data) }?.to_ascii_lowercase();
    super::parse::valid_name(&found).then_some(found)
}

fn http_host(data: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(data);
    let line = text.lines().skip(1).take_while(|l| !l.is_empty()).find(|l| l.get(..5).is_some_and(|k| k.eq_ignore_ascii_case("host:")))?;
    Some(line[5..].trim().split(':').next()?.to_string())
}

/// Walks a byte slice without ever reading past its end.
struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, count: usize) -> Option<&'a [u8]> {
        let (head, rest) = (self.0.get(..count)?, self.0.get(count..)?);
        self.0 = rest;
        Some(head)
    }
    fn number(&mut self, bytes: usize) -> Option<usize> {
        Some(self.take(bytes)?.iter().fold(0, |n, b| (n << 8) | usize::from(*b)))
    }
    /// A field that starts with its own length.
    fn field(&mut self, length_bytes: usize) -> Option<&'a [u8]> {
        let length = self.number(length_bytes)?;
        self.take(length)
    }
}

/// The server name in a TLS ClientHello.
fn tls_name(data: &[u8]) -> Option<String> {
    let mut hello = Reader(data);
    hello.take(5)?; // record header
    if hello.number(1)? != 1 {
        return None;
    }
    hello.take(3 + 2 + 32)?; // length, version, random
    hello.field(1)?; // session
    hello.field(2)?; // ciphers
    hello.field(1)?; // compression
    let mut extensions = Reader(hello.field(2)?);
    while let Some(kind) = extensions.number(2) {
        let body = extensions.field(2)?;
        if kind == 0 {
            let mut names = Reader(body);
            names.take(2 + 1)?; // list length, kind of name
            return String::from_utf8(names.field(2)?.to_vec()).ok();
        }
    }
    None
}
