//! One UDP socket that carries everything: QUIC for what friends send each other, and the few
//! small packets with which they find each other and get through each other's routers.
//!
//! QUIC (the transport under HTTP/3) encrypts, fills the line without choking it, and sends many
//! things side by side. Here it runs on [`Line`], which takes out the packets that are not QUIC's
//! and speaks IPv4 and IPv6 as one.

use super::words::PeerId;
use oz_net::doorway::{Doorway, bind_v6};
use quinn::{AsyncUdpSocket, Runtime, UdpPoller, congestion::BbrConfig};
use quinn_udp::{RecvMeta, Transmit};
use std::{
    io::{self, IoSliceMut},
    net::{IpAddr, SocketAddr, UdpSocket},
    pin::Pin,
    sync::Arc,
    task::{Context, Poll},
    time::Duration,
};
use tokio::sync::mpsc::UnboundedSender;

/// What the system should hold for us while we are busy. (It may give less.)
const BUFFER: usize = 8 << 20;
/// How much may be on its way before the first of it is confirmed: a gigabit line halfway round
/// the world, or ten in the same city.
const WINDOW: u32 = 64 << 20;
const PER_STREAM: u32 = 16 << 20;
/// Bytes sent before the first answer. More than the careful standard: files are large.
const HEAD_START: u64 = 128 * 1024;
/// Someone who says nothing for this long is gone; see [`super::room`] for how they come back.
const SILENCE: Duration = Duration::from_secs(9);
const PULSE: Duration = Duration::from_secs(2);

/// A knock on a router's door: "are you there?" and "I am".
const PROBE: [u8; 3] = *b"OZS";
const PROBE_LENGTH: usize = 12;

/// A packet that was not QUIC's.
#[derive(Debug)]
pub enum Other {
    Probe { from: SocketAddr, by: PeerId, answer: bool },
    Finding { from: SocketAddr, packet: Vec<u8> },
}

pub fn probe(by: PeerId, answer: bool) -> [u8; PROBE_LENGTH] {
    let mut packet = [0; PROBE_LENGTH];
    packet[..3].copy_from_slice(&PROBE);
    packet[3] = answer as u8;
    packet[4..].copy_from_slice(&by.to_le_bytes());
    packet
}

fn other(packet: &[u8], from: SocketAddr) -> Option<Other> {
    if packet.len() == PROBE_LENGTH && packet[..3] == PROBE {
        let by = PeerId::from_le_bytes(packet[4..].try_into().ok()?);
        return Some(Other::Probe { from, by, answer: packet[3] == 1 });
    }
    Doorway::is_ours(packet).then(|| Other::Finding { from, packet: packet.to_vec() })
}

#[derive(Debug)]
pub struct Line {
    v4: Arc<dyn AsyncUdpSocket>,
    v6: Option<Arc<dyn AsyncUdpSocket>>,
    others: UnboundedSender<Other>,
}

/// IPv4 addresses the way IPv6 writes them, and back. QUIC sees one kind only.
fn wide(addr: SocketAddr) -> SocketAddr {
    match addr {
        SocketAddr::V4(a) => SocketAddr::new(IpAddr::V6(a.ip().to_ipv6_mapped()), a.port()),
        v6 => v6,
    }
}

pub fn plain(addr: SocketAddr) -> SocketAddr {
    SocketAddr::new(addr.ip().to_canonical(), addr.port())
}

impl Line {
    fn socket(&self, to: SocketAddr) -> &Arc<dyn AsyncUdpSocket> {
        match &self.v6 {
            Some(v6) if plain(to).is_ipv6() => v6,
            _ => &self.v4,
        }
    }

    /// Hands on what is not QUIC's and leaves it out.
    fn sort(&self, bufs: &[IoSliceMut<'_>], meta: &mut [RecvMeta], count: usize) {
        for (buf, meta) in bufs.iter().zip(meta).take(count) {
            let bytes = &buf[..meta.len];
            // (Packets arrive in bundles of one length from one sender, so of one kind.)
            let stride = meta.stride.clamp(1, meta.len.max(1));
            if !bytes.is_empty() && other(&bytes[..stride.min(bytes.len())], meta.addr).is_some() {
                for packet in bytes.chunks(stride) {
                    if let Some(other) = other(packet, plain(meta.addr)) {
                        let _ = self.others.send(other);
                    }
                }
                meta.len = 0;
            }
            if self.v6.is_some() {
                meta.addr = wide(meta.addr);
            }
        }
    }
}

impl AsyncUdpSocket for Line {
    fn create_io_poller(self: Arc<Self>) -> Pin<Box<dyn UdpPoller>> {
        Box::pin(Both { v4: self.v4.clone().create_io_poller(), v6: self.v6.clone().map(|s| s.create_io_poller()) })
    }

    fn try_send(&self, transmit: &Transmit) -> io::Result<()> {
        let destination = plain(transmit.destination);
        let part = Transmit { destination, ecn: transmit.ecn, contents: transmit.contents, segment_size: transmit.segment_size, src_ip: transmit.src_ip.map(|ip| ip.to_canonical()).filter(|ip| ip.is_ipv6() == destination.is_ipv6()) };
        self.socket(destination).try_send(&part)
    }

    fn poll_recv(&self, cx: &mut Context, bufs: &mut [IoSliceMut<'_>], meta: &mut [RecvMeta]) -> Poll<io::Result<usize>> {
        for socket in [Some(&self.v4), self.v6.as_ref()].into_iter().flatten() {
            if let Poll::Ready(count) = socket.poll_recv(cx, bufs, meta) {
                let count = count?;
                self.sort(bufs, meta, count);
                return Poll::Ready(Ok(count));
            }
        }
        Poll::Pending
    }

    fn local_addr(&self) -> io::Result<SocketAddr> {
        self.v6.as_ref().unwrap_or(&self.v4).local_addr()
    }
    fn may_fragment(&self) -> bool {
        self.v4.may_fragment()
    }
    fn max_transmit_segments(&self) -> usize {
        self.v6.as_ref().map_or(usize::MAX, |s| s.max_transmit_segments()).min(self.v4.max_transmit_segments())
    }
    fn max_receive_segments(&self) -> usize {
        self.v6.as_ref().map_or(1, |s| s.max_receive_segments()).max(self.v4.max_receive_segments())
    }
}

/// Both sockets can be written to. (Hardly ever is one of them full and not the other.)
#[derive(Debug)]
struct Both {
    v4: Pin<Box<dyn UdpPoller>>,
    v6: Option<Pin<Box<dyn UdpPoller>>>,
}

impl UdpPoller for Both {
    fn poll_writable(mut self: Pin<&mut Self>, cx: &mut Context) -> Poll<io::Result<()>> {
        std::task::ready!(self.v4.as_mut().poll_writable(cx))?;
        match &mut self.v6 {
            Some(v6) => v6.as_mut().poll_writable(cx),
            None => Poll::Ready(Ok(())),
        }
    }
}

/// The QUIC end, the sockets for small packets, and where IPv6 friends reach us.
pub struct Open {
    pub quic: quinn::Endpoint,
    pub v4: UdpSocket,
    pub v6: Option<UdpSocket>,
    pub v6_addr: Option<SocketAddr>,
    pub port: u16,
}

impl Open {
    /// Must be called within the runtime. `inside`: this machine only.
    pub fn new(others: UnboundedSender<Other>, port: u16, inside: bool) -> io::Result<Self> {
        let host = if inside { "127.0.0.1" } else { "0.0.0.0" };
        let v4 = UdpSocket::bind((host, port)).or_else(|_| UdpSocket::bind((host, 0)))?;
        let six = if inside { None } else { bind_v6() };
        for socket in [Some(&v4), six.as_ref().map(|(s, _)| s)].into_iter().flatten() {
            socket.set_nonblocking(true)?;
            let socket = socket2::SockRef::from(socket);
            let _ = socket.set_recv_buffer_size(BUFFER);
            let _ = socket.set_send_buffer_size(BUFFER);
        }
        let port = v4.local_addr()?.port();
        let runtime = quinn::TokioRuntime;
        let small = (v4.try_clone()?, six.as_ref().map(|(s, _)| s.try_clone()).transpose()?);
        let v6_addr = six.as_ref().map(|(_, a)| *a);
        let line = Line { v4: runtime.wrap_udp_socket(v4)?, v6: six.map(|(s, _)| runtime.wrap_udp_socket(s)).transpose()?, others };
        let quic = quinn::Endpoint::new_with_abstract_socket(quinn::EndpointConfig::default(), Some(super::trust::server()?), Arc::new(line), Arc::new(runtime))?;
        Ok(Self { quic, v4: small.0, v6: small.1, v6_addr, port })
    }

    pub fn send(&self, packet: &[u8], to: SocketAddr) {
        let socket = if to.is_ipv6() { self.v6.as_ref() } else { Some(&self.v4) };
        let _ = socket.map(|s| s.send_to(packet, to));
    }

    /// Dials an address that is known to answer.
    pub async fn dial(&self, to: SocketAddr) -> io::Result<quinn::Connection> {
        let to = if self.v6.is_some() { wide(to) } else { to };
        let dialing: quinn::Connecting = self.quic.connect_with(super::trust::client()?, to, "sluice").map_err(io::Error::other)?;
        Ok(tokio::time::timeout(Duration::from_secs(8), dialing).await??)
    }
}

/// How both ends treat the line.
pub fn manners() -> quinn::TransportConfig {
    // BBR measures how much gets through and sends that much. The usual way slows down for every
    // packet that is lost, and on Wi-Fi some always are: on a line of 60 MB/s and 80 ms that loses
    // 2 in 1000, this brings 42 MB/s and the usual way less than one.
    let mut bbr = BbrConfig::default();
    bbr.initial_window(HEAD_START);
    let mut mtu = quinn::MtuDiscoveryConfig::default();
    // Whatever the way allows: 1452 on the internet, a lot more within a machine and on some
    // home networks. Fewer, larger packets are less work.
    mtu.upper_bound(8_900);
    let mut t = quinn::TransportConfig::default();
    t.congestion_controller_factory(Arc::new(bbr))
        .mtu_discovery_config(Some(mtu))
        .stream_receive_window(PER_STREAM.into())
        .receive_window(WINDOW.into())
        .send_window(WINDOW as u64)
        .max_concurrent_bidi_streams(256u32.into())
        .max_concurrent_uni_streams(0u32.into())
        .max_idle_timeout(SILENCE.try_into().ok())
        .keep_alive_interval(Some(PULSE))
        .datagram_receive_buffer_size(None);
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_packets_are_told_from_quic() {
        let from = SocketAddr::from(([1, 2, 3, 4], 5));
        assert!(matches!(other(&probe(7, true), from), Some(Other::Probe { by: 7, answer: true, .. })));
        assert!(other(&probe(7, true)[..11], from).is_none());
        assert!(other(&[0xc0; 1200], from).is_none());
    }

    #[test]
    fn addresses_go_there_and_back() {
        let a: SocketAddr = "192.0.2.1:9".parse().unwrap();
        assert!(wide(a).is_ipv6());
        assert_eq!(plain(wide(a)), a);
    }
}
