//! The sockets under a connection: IPv4 always, IPv6 as well when the machine has it.
//!
//! They stay two separate sockets because each platform has its own idea of what an IPv6
//! socket does with IPv4 traffic. The IPv6 one takes any free port and is advertised with it.

use std::{
    io::{self, ErrorKind},
    net::{IpAddr, SocketAddr, ToSocketAddrs, UdpSocket},
};

pub struct Wire {
    v4: UdpSocket,
    v6: Option<(UdpSocket, SocketAddr)>,
}

impl Wire {
    pub fn bind(addr: impl ToSocketAddrs) -> io::Result<Self> {
        let v4 = UdpSocket::bind(addr)?;
        v4.set_nonblocking(true)?;
        let open = v4.local_addr().is_ok_and(|a| a.ip().is_unspecified());
        Ok(Self { v4, v6: if open { bind_v6() } else { None } })
    }

    pub fn v4(&self) -> &UdpSocket {
        &self.v4
    }

    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.v4.local_addr()
    }

    pub fn v6_addr(&self) -> Option<SocketAddr> {
        self.v6.as_ref().map(|(_, addr)| *addr)
    }

    pub fn send_to(&self, packet: &[u8], to: SocketAddr) -> io::Result<usize> {
        match (&self.v6, to.is_ipv6() && !self.v4.local_addr()?.is_ipv6()) {
            (Some((v6, _)), true) => v6.send_to(packet, to),
            (None, true) => Err(ErrorKind::AddrNotAvailable.into()),
            _ => self.v4.send_to(packet, to),
        }
    }

    /// Reads every waiting datagram.
    pub fn drain(&self, mut handle: impl FnMut(&[u8], SocketAddr)) {
        let mut buffer = [0u8; 2048];
        for socket in [Some(&self.v4), self.v6.as_ref().map(|(s, _)| s)].into_iter().flatten() {
            loop {
                match socket.recv_from(&mut buffer) {
                    Ok((n, from)) => handle(&buffer[..n], from),
                    Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                    // ICMP "port unreachable" from an earlier send shows up here on some systems; skip it.
                    Err(e) if matches!(e.kind(), ErrorKind::ConnectionReset | ErrorKind::ConnectionRefused | ErrorKind::Interrupted) => {}
                    Err(_) => break,
                }
            }
        }
    }
}

/// An IPv6 socket and its internet address, if this machine has a routable one.
pub fn bind_v6() -> Option<(UdpSocket, SocketAddr)> {
    // Connecting a UDP socket sends nothing; it only asks which address would be used.
    let probe = UdpSocket::bind("[::]:0").ok()?;
    probe.connect("[2001:4860:4860::8888]:53").ok()?;
    let IpAddr::V6(ip) = probe.local_addr().ok()?.ip() else { return None };
    // Global unicast (2000::/3) only: private and link-local addresses mean nothing to a friend.
    if ip.segments()[0] & 0xe000 != 0x2000 {
        return None;
    }
    let socket = UdpSocket::bind("[::]:0").ok()?;
    socket.set_nonblocking(true).ok()?;
    let port = socket.local_addr().ok()?.port();
    Some((socket, SocketAddr::new(IpAddr::V6(ip), port)))
}
