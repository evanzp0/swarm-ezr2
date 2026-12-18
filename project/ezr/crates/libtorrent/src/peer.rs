use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::mpsc;

use crate::peerwire::*;

pub const KEEP_ALIVE_INTERVAL: Duration = Duration::from_secs(120);
pub const READ_BUF: usize = 64 * 1024;
#[derive(Clone, Debug)]
pub enum PeerCmd {
    SendBitfield(Vec<u8>),
    SendHave(u32),
    SendRequests(Vec<BlockRequest>),
    Cancel(BlockRequest),
    SendUnchoke,
    SendChoke,
    SendInterested,
    SendNotInterested,
    SendPort(u16),
    SendExtHandshake(ExtensionCaps),
    Disconnect,
    SendPiece {
        index: u32,
        begin: u32,
        data: Arc<Vec<u8>>,
    },
    SendMetadataRequest {
        ext_id: u8,
        piece: u32,
    },
    SendMetadataData {
        ext_id: u8,
        piece: u32,
        total_size: usize,
        data: Arc<Vec<u8>>,
    },
}

#[derive(Clone, Debug)]
pub enum PeerEvent {
    Connected {
        peer_id: [u8; 20],
        client: Option<String>,
        caps: ExtensionCaps,
        bitfield: Option<Vec<u8>>,
    },
    CapsUpdate {
        client: Option<String>,
        caps: ExtensionCaps,
    },
    Bitfield {
        bytes: Vec<u8>,
    },
    Piece {
        index: u32,
        begin: u32,
        data: Vec<u8>,
    },
    Request {
        block: BlockRequest,
    },
    Cancel {
        block: BlockRequest,
    },
    Have {
        index: u32,
    },
    Choke,
    Unchoke,
    Interested,
    NotInterested,
    KeepAlive,
    Pex {
        added: Vec<(std::net::IpAddr, u16)>,
        dropped: Vec<(std::net::IpAddr, u16)>,
    },
    Metadata {
        piece: u32,
        total_size: usize,
        bytes: Vec<u8>,
    },
    MetadataRequest {
        piece: u32,
    },
    Disconnected {
        reason: String,
    },
}

#[derive(Clone, Debug)]
pub struct PeerFrame {
    pub addr: SocketAddr,
    pub evt: PeerEvent,
}

#[derive(Clone)]
pub struct PeerContext {
    pub infohash: [u8; 20],
    pub peer_id: [u8; 20],
    pub caps: ExtensionCaps,
}

pub struct PeerTask {
    stream: TcpStream,
    addr: SocketAddr,
    ctx: PeerContext,
    inbound_handshake: Option<Handshake>,
}

impl PeerTask {
    pub async fn dial(
        addr: SocketAddr,
        ctx: PeerContext,
        timeout: Duration,
    ) -> Result<PeerTask, String> {
        let stream = tokio::time::timeout(timeout, TcpStream::connect(addr))
            .await
            .map_err(|_| "连接超时".to_string())?
            .map_err(|e| format!("连接失败：{e}"))?;
        Ok(PeerTask {
            stream,
            addr,
            ctx,
            inbound_handshake: None,
        })
    }

    pub fn adopt(
        stream: TcpStream,
        addr: SocketAddr,
        ctx: PeerContext,
        their_handshake: Handshake,
    ) -> PeerTask {
        PeerTask {
            stream,
            addr,
            ctx,
            inbound_handshake: Some(their_handshake),
        }
    }

    pub fn addr(&self) -> SocketAddr {
        self.addr
    }

    pub async fn run(
        mut self,
        mut cmd_rx: mpsc::Receiver<PeerCmd>,
        frame_tx: mpsc::Sender<PeerFrame>,
        io_timeout: Duration,
    ) -> SocketAddr {
        let addr = self.addr;
        let evt_tx = FrameSink {
            addr,
            tx: &frame_tx,
        };
        if let Err(reason) = self.run_inner(&mut cmd_rx, &evt_tx, io_timeout).await {
            evt_tx.send(PeerEvent::Disconnected { reason });
        }
        addr
    }

    async fn run_inner(
        &mut self,
        cmd_rx: &mut mpsc::Receiver<PeerCmd>,
        sink: &FrameSink<'_>,
        io_timeout: Duration,
    ) -> Result<(), String> {
        let _ = self.stream.set_nodelay(true);
        let reserved = ReservedBits::NONE.with_extension().with_dht();
        let hs = encode_handshake(&self.ctx.infohash, &self.ctx.peer_id, reserved);
        self.write_all(&hs).await?;
        let parsed = match self.inbound_handshake.take() {
            Some(parsed) => parsed,
            None => {
                let theirs = self.read_exact(HANDSHAKE_LEN, io_timeout).await?;
                parse_handshake(&theirs).ok_or("握手形态非法")?
            }
        };
        if parsed.infohash != self.ctx.infohash {
            return Err("infohash 不匹配".into());
        }
        let mut caps = ExtensionCaps::default();
        if parsed.reserved.supports_extension() {
            let our_ext = encode_ext_handshake(&self.ctx.caps);
            self.write_all(&our_ext).await?;
        }
        let mut buffer: Vec<u8> = Vec::with_capacity(READ_BUF);
        let mut reported = false;
        let mut last_outbound = tokio::time::Instant::now();
        let mut chunk = vec![0u8; READ_BUF];
        loop {
            tokio::select! {
                _ = tokio::time::sleep(KEEP_ALIVE_INTERVAL / 4) => {
                    if last_outbound.elapsed() >= KEEP_ALIVE_INTERVAL {
                        self.write_all(KEEP_ALIVE).await?;
                        last_outbound = tokio::time::Instant::now();
                    }
                    continue;
                }
                cmd = cmd_rx.recv() => {
                    match cmd {
                        Some(PeerCmd::Disconnect) | None => {
                            return Err("本地主动断开".into());
                        }
                        Some(PeerCmd::SendBitfield(bytes)) => {
                            let frame = encode_bitfield(&bytes);
                            self.write_all(&frame).await?;
                        }
                        Some(PeerCmd::SendHave(index)) => {
                            let frame = encode_have(index);
                            self.write_all(&frame).await?;
                        }
                        Some(PeerCmd::SendRequests(reqs)) => {
                            for r in reqs {
                                let frame = encode_request(r);
                                self.write_all(&frame).await?;
                            }
                        }
                        Some(PeerCmd::Cancel(block)) => {
                            let frame = encode_cancel(block);
                            self.write_all(&frame).await?;
                        }
                        Some(PeerCmd::SendUnchoke) => {
                            let frame = encode_frame(MSG_UNCHOKE, &[]);
                            self.write_all(&frame).await?;
                        }
                        Some(PeerCmd::SendChoke) => {
                            let frame = encode_frame(MSG_CHOKE, &[]);
                            self.write_all(&frame).await?;
                        }
                        Some(PeerCmd::SendInterested) => {
                            let frame = encode_frame(MSG_INTERESTED, &[]);
                            self.write_all(&frame).await?;
                        }
                        Some(PeerCmd::SendNotInterested) => {
                            let frame = encode_frame(MSG_NOT_INTERESTED, &[]);
                            self.write_all(&frame).await?;
                        }
                        Some(PeerCmd::SendPort(port)) => {
                            let frame = encode_port(port);
                            self.write_all(&frame).await?;
                        }
                        Some(PeerCmd::SendExtHandshake(caps)) => {
                            let frame = encode_ext_handshake(&caps);
                            self.write_all(&frame).await?;
                        }
                        Some(PeerCmd::SendPiece { index, begin, data }) => {
                            let frame = encode_piece(index, begin, &data);
                            self.write_all(&frame).await?;
                        }
                        Some(PeerCmd::SendMetadataRequest { ext_id, piece }) => {
                            let frame = encode_ut_metadata_request(ext_id, piece);
                            self.write_all(&frame).await?;
                        }
                        Some(PeerCmd::SendMetadataData { ext_id, piece, total_size, data }) => {
                            let frame = encode_ut_metadata_data(ext_id, piece, total_size, &data);
                            self.write_all(&frame).await?;
                        }
                    }
                    last_outbound = tokio::time::Instant::now();
                    continue;
                }
                read = tokio::time::timeout(KEEP_ALIVE_INTERVAL * 2, self.stream.read(&mut chunk)) => {
                    let n = read.map_err(|_| "读空闲超时".to_string())?.map_err(|e| e.to_string())?;
                    if n == 0 {
                        return Err("对端关闭".into());
                    }
                    buffer.extend_from_slice(&chunk[..n]);
                }
            }
            while buffer.len() >= 4 {
                let frame_len = u32::from_be_bytes(buffer[..4].try_into().unwrap()) as usize;
                if frame_len == 0 {
                    buffer.drain(..4);
                    sink.send(PeerEvent::KeepAlive);
                    continue;
                }
                if frame_len > 8 * 1024 * 1024 {
                    return Err("帧长超限".into());
                }
                if buffer.len() < 4 + frame_len {
                    break;
                }
                let id = buffer[4];
                let payload: Vec<u8> = buffer[5..4 + frame_len].to_vec();
                buffer.drain(..4 + frame_len);
                let Some(msg) = parse_message(id, &payload) else {
                    continue;
                };
                match msg {
                    WireMessage::KeepAlive => sink.send(PeerEvent::KeepAlive),
                    WireMessage::Choke => sink.send(PeerEvent::Choke),
                    WireMessage::Unchoke => sink.send(PeerEvent::Unchoke),
                    WireMessage::Interested => sink.send(PeerEvent::Interested),
                    WireMessage::NotInterested => sink.send(PeerEvent::NotInterested),
                    WireMessage::Have(index) => sink.send(PeerEvent::Have { index }),
                    WireMessage::Bitfield(bytes) => {
                        if !reported {
                            reported = true;
                            sink.send(PeerEvent::Connected {
                                peer_id: parsed.peer_id,
                                client: caps.client.clone(),
                                caps: caps.clone(),
                                bitfield: Some(bytes),
                            });
                        } else {
                            sink.send(PeerEvent::Bitfield { bytes });
                        }
                    }
                    WireMessage::Request(block) => sink.send(PeerEvent::Request { block }),
                    WireMessage::Piece { index, begin, data } => {
                        sink.send(PeerEvent::Piece { index, begin, data })
                    }
                    WireMessage::Cancel(block) => sink.send(PeerEvent::Cancel { block }),
                    WireMessage::Port(_) => {}
                    WireMessage::Extended { ext_id, payload } => {
                        if ext_id == EXT_HANDSHAKE_ID {
                            if let Some(parsed_caps) = parse_ext_handshake(&payload) {
                                caps = parsed_caps;
                            }
                            if reported {
                                sink.send(PeerEvent::CapsUpdate {
                                    client: caps.client.clone(),
                                    caps: caps.clone(),
                                });
                            } else {
                                reported = true;
                                sink.send(PeerEvent::Connected {
                                    peer_id: parsed.peer_id,
                                    client: caps.client.clone(),
                                    caps: caps.clone(),
                                    bitfield: None,
                                });
                            }
                        } else if caps.ut_metadata == Some(ext_id) {
                            match parse_ut_metadata(&payload) {
                                Some(UtMetadata::Data {
                                    piece,
                                    total_size,
                                    bytes,
                                }) => {
                                    sink.send(PeerEvent::Metadata {
                                        piece,
                                        total_size,
                                        bytes,
                                    });
                                }
                                Some(UtMetadata::Request { piece }) => {
                                    sink.send(PeerEvent::MetadataRequest { piece });
                                }
                                _ => {}
                            }
                        } else if caps.ut_pex == Some(ext_id) {
                            if let Some(pex) = parse_pex(&payload) {
                                sink.send(PeerEvent::Pex {
                                    added: pex.added,
                                    dropped: pex.dropped,
                                });
                            }
                        }
                    }
                    WireMessage::Unknown { .. } => {}
                }
            }
        }
    }

    async fn write_all(&mut self, bytes: &[u8]) -> Result<(), String> {
        tokio::time::timeout(Duration::from_secs(30), self.stream.write_all(bytes))
            .await
            .map_err(|_| "写超时".to_string())?
            .map_err(|e| e.to_string())
    }

    async fn read_exact(&mut self, len: usize, timeout: Duration) -> Result<Vec<u8>, String> {
        let mut buf = vec![0u8; len];
        tokio::time::timeout(timeout, self.stream.read_exact(&mut buf))
            .await
            .map_err(|_| "握手读取超时".to_string())?
            .map_err(|e| e.to_string())?;
        Ok(buf)
    }
}

struct FrameSink<'a> {
    addr: SocketAddr,
    tx: &'a mpsc::Sender<PeerFrame>,
}

impl FrameSink<'_> {
    fn send(&self, evt: PeerEvent) {
        let _ = self.tx.try_send(PeerFrame {
            addr: self.addr,
            evt,
        });
    }
}
