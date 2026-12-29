//! Two tiny servers on this Mac that sing-box sends blocked traffic to, so every block can be counted.
//!
//! The DNS sink answers a blocked name with an empty address. The connection sink accepts the
//! connection, reads which name it was for from its first bytes, and closes it, so the app fails at once and quietly.

use std::net::{Ipv4Addr, Ipv6Addr};
use std::sync::Arc;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream, UdpSocket};
use tauri::async_runtime::JoinHandle;

use super::settings::BlockMode;
use super::sniff;
use super::stats::{Layer, Stats};

const IO_TIMEOUT: Duration = Duration::from_secs(5);
/// How long to wait for the bytes that carry the name.
const NAME_TIMEOUT: Duration = Duration::from_secs(1);
const ANSWER_TTL: u32 = 60;

pub struct Sinks {
    pub dns_port: u16,
    pub connection_port: u16,
    tasks: Vec<JoinHandle<()>>,
}

impl Sinks {
    pub async fn start(stats: Arc<Stats>, mode: BlockMode) -> std::io::Result<Self> {
        let loopback = Ipv4Addr::LOCALHOST;
        let udp = UdpSocket::bind((loopback, 0)).await?;
        let tcp = TcpListener::bind((loopback, 0)).await?;
        let (dns_port, connection_port) = (udp.local_addr()?.port(), tcp.local_addr()?.port());
        let dns_stats = stats.clone();
        let tasks = vec![
            tauri::async_runtime::spawn(serve_dns(udp, dns_stats, mode)),
            tauri::async_runtime::spawn(serve_connections(tcp, stats)),
        ];
        Ok(Self { dns_port, connection_port, tasks })
    }
}

impl Drop for Sinks {
    fn drop(&mut self) {
        self.tasks.iter().for_each(JoinHandle::abort);
    }
}

async fn serve_dns(socket: UdpSocket, stats: Arc<Stats>, mode: BlockMode) {
    let mut buffer = [0u8; 1500];
    while let Ok((len, from)) = socket.recv_from(&mut buffer).await {
        let Some(question) = parse_question(&buffer[..len]) else { continue };
        if question.kind == KIND_A || question.kind == KIND_AAAA {
            stats.record(Layer::Dns, &question.name);
        }
        let _ = socket.send_to(&answer(&buffer[..len], &question, mode), from).await;
    }
}

const KIND_A: u16 = 1;
const KIND_AAAA: u16 = 28;

#[derive(Debug, PartialEq, Eq)]
pub struct Question {
    pub name: String,
    pub kind: u16,
    /// Where the question ends, so the answer can copy it.
    pub end: usize,
}

/// The first question of a DNS query, or `None` if it is not a plain query.
pub fn parse_question(packet: &[u8]) -> Option<Question> {
    if packet.len() < 17 || packet[2] & 0x80 != 0 || u16::from_be_bytes([packet[4], packet[5]]) < 1 {
        return None;
    }
    let (mut at, mut name) = (12usize, String::new());
    loop {
        let len = *packet.get(at)? as usize;
        at += 1;
        if len == 0 {
            break;
        }
        if len > 63 {
            return None;
        }
        if !name.is_empty() {
            name.push('.');
        }
        name.push_str(&String::from_utf8_lossy(packet.get(at..at + len)?).to_lowercase());
        at += len;
    }
    let kind = u16::from_be_bytes([*packet.get(at)?, *packet.get(at + 1)?]);
    Some(Question { name, kind, end: at + 4 })
}

/// A reply with the empty address for A and AAAA (or "no such name"), and no answer for other kinds.
pub fn answer(query: &[u8], question: &Question, mode: BlockMode) -> Vec<u8> {
    let rdata: Option<Vec<u8>> = match question.kind {
        _ if mode == BlockMode::Nxdomain => None,
        KIND_A => Some(Ipv4Addr::UNSPECIFIED.octets().to_vec()),
        KIND_AAAA => Some(Ipv6Addr::UNSPECIFIED.octets().to_vec()),
        _ => None,
    };
    let mut reply = Vec::with_capacity(question.end + 28);
    reply.extend_from_slice(&query[..2]);
    let rcode = if mode == BlockMode::Nxdomain { 3 } else { 0 };
    reply.extend_from_slice(&[0x81, 0x80 | rcode, 0, 1, 0, u8::from(rdata.is_some()), 0, 0, 0, 0]);
    reply.extend_from_slice(&query[12..question.end]);
    if let Some(rdata) = rdata {
        reply.extend_from_slice(&[0xC0, 0x0C]);
        reply.extend_from_slice(&question.kind.to_be_bytes());
        reply.extend_from_slice(&[0, 1]);
        reply.extend_from_slice(&ANSWER_TTL.to_be_bytes());
        reply.extend_from_slice(&(rdata.len() as u16).to_be_bytes());
        reply.extend_from_slice(&rdata);
    }
    reply
}

async fn serve_connections(listener: TcpListener, stats: Arc<Stats>) {
    while let Ok((stream, _)) = listener.accept().await {
        let stats = stats.clone();
        tauri::async_runtime::spawn(async move {
            let _ = tokio::time::timeout(IO_TIMEOUT, handle_socks(stream, &stats)).await;
        });
    }
}

/// Reads one SOCKS5 request, counts it and says "connected" before closing.
async fn handle_socks(mut stream: TcpStream, stats: &Stats) -> std::io::Result<()> {
    let mut head = [0u8; 2];
    stream.read_exact(&mut head).await?;
    let mut methods = vec![0u8; head[1] as usize];
    stream.read_exact(&mut methods).await?;
    stream.write_all(&[5, 0]).await?;

    let mut request = [0u8; 4];
    stream.read_exact(&mut request).await?;
    let target = match request[3] {
        1 => {
            let mut octets = [0u8; 4];
            stream.read_exact(&mut octets).await?;
            Ipv4Addr::from(octets).to_string()
        }
        3 => {
            let mut len = [0u8; 1];
            stream.read_exact(&mut len).await?;
            let mut name = vec![0u8; len[0] as usize];
            stream.read_exact(&mut name).await?;
            String::from_utf8_lossy(&name).to_lowercase()
        }
        4 => {
            let mut octets = [0u8; 16];
            stream.read_exact(&mut octets).await?;
            Ipv6Addr::from(octets).to_string()
        }
        _ => return Ok(()),
    };
    let mut port = [0u8; 2];
    stream.read_exact(&mut port).await?;
    if request[1] == 1 {
        let reply = [5u8, 0, 0, 1, 0, 0, 0, 0, 0, 0];
        stream.write_all(&reply).await?;
        let name = first_name(&mut stream).await;
        stats.record(Layer::Connection, name.as_deref().unwrap_or(&target));
    }
    stream.shutdown().await
}

/// The website name from what the app sends first. Nothing is ever sent back, so the ad still never loads.
async fn first_name(stream: &mut TcpStream) -> Option<String> {
    let mut data = Vec::new();
    let read = async {
        let mut chunk = [0u8; 4096];
        while sniff::needs_more(&data) {
            match stream.read(&mut chunk).await {
                Ok(count) if count > 0 => data.extend_from_slice(&chunk[..count]),
                _ => break,
            }
        }
    };
    let _ = tokio::time::timeout(NAME_TIMEOUT, read).await;
    sniff::name(&data)
}
