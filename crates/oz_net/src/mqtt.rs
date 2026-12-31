//! Just enough MQTT 3.1.1 to use a public broker as a message board: connect, publish a
//! retained message, subscribe, stay alive. The broker pushes, so waiting costs it nothing.

use std::{
    io::{self, Read, Write},
    net::{TcpStream, ToSocketAddrs},
    time::{Duration, Instant},
};

const TIMEOUT: Duration = Duration::from_secs(6);
/// Seconds of silence the broker accepts; we ping at half that.
const KEEP_ALIVE: u16 = 90;
const MAX_PACKET: usize = 64 * 1024;

fn text(out: &mut Vec<u8>, s: &str) {
    out.extend((s.len() as u16).to_be_bytes());
    out.extend(s.as_bytes());
}

fn packet(first: u8, body: &[u8]) -> Vec<u8> {
    let mut out = vec![first];
    let mut n = body.len();
    loop {
        let byte = (n % 128) as u8;
        n /= 128;
        out.push(if n > 0 { byte | 0x80 } else { byte });
        if n == 0 {
            break;
        }
    }
    out.extend(body);
    out
}

/// Takes one whole packet off the front of `buffer`.
fn take_packet(buffer: &mut Vec<u8>) -> io::Result<Option<(u8, Vec<u8>)>> {
    let (mut length, mut shift, mut at) = (0usize, 0, 1);
    loop {
        let Some(byte) = buffer.get(at) else { return Ok(None) };
        length |= ((byte & 0x7f) as usize) << shift;
        at += 1;
        if byte & 0x80 == 0 {
            break;
        }
        shift += 7;
        if shift > 21 {
            return Err(io::ErrorKind::InvalidData.into());
        }
    }
    if length > MAX_PACKET {
        return Err(io::ErrorKind::InvalidData.into());
    }
    if buffer.len() < at + length {
        return Ok(None);
    }
    let first = buffer[0];
    let body = buffer[at..at + length].to_vec();
    buffer.drain(..at + length);
    Ok(Some((first, body)))
}

pub struct Mqtt {
    stream: TcpStream,
    buffer: Vec<u8>,
    pinged: Instant,
    heard: Instant,
}

impl Mqtt {
    pub fn connect(broker: &str) -> io::Result<Self> {
        let addrs = broker.to_socket_addrs()?;
        let mut last = io::Error::new(io::ErrorKind::NotFound, "broker did not resolve");
        for addr in addrs {
            match TcpStream::connect_timeout(&addr, TIMEOUT) {
                Ok(stream) => return Self::greet(stream),
                Err(e) => last = e,
            }
        }
        Err(last)
    }

    fn greet(mut stream: TcpStream) -> io::Result<Self> {
        stream.set_nodelay(true)?;
        stream.set_write_timeout(Some(TIMEOUT))?;
        // Short reads: this is how often the caller can notice it should stop.
        stream.set_read_timeout(Some(Duration::from_millis(400)))?;
        let mut body = Vec::new();
        text(&mut body, "MQTT");
        body.extend([4, 2]); // Version 3.1.1, clean session.
        body.extend(KEEP_ALIVE.to_be_bytes());
        text(&mut body, &format!("oz{:016x}", super::random_u64()));
        stream.write_all(&packet(0x10, &body))?;
        let mut mqtt = Self { stream, buffer: Vec::new(), pinged: Instant::now(), heard: Instant::now() };
        let start = Instant::now();
        while start.elapsed() < TIMEOUT {
            if let Some((first, body)) = mqtt.next()? {
                return if first == 0x20 && body.get(1) == Some(&0) { Ok(mqtt) } else { Err(io::Error::other("broker refused us")) };
            }
        }
        Err(io::ErrorKind::TimedOut.into())
    }

    /// The next packet, or `None` after a short wait without one.
    fn next(&mut self) -> io::Result<Option<(u8, Vec<u8>)>> {
        if let Some(found) = take_packet(&mut self.buffer)? {
            return Ok(Some(found));
        }
        let mut chunk = [0u8; 2048];
        match self.stream.read(&mut chunk) {
            Ok(0) => Err(io::ErrorKind::UnexpectedEof.into()),
            Ok(n) => {
                self.heard = Instant::now();
                self.buffer.extend(&chunk[..n]);
                take_packet(&mut self.buffer)
            }
            Err(e) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut | io::ErrorKind::Interrupted) => Ok(None),
            Err(e) => Err(e),
        }
    }

    /// Publishes a retained message: the broker hands it to whoever subscribes later. An empty
    /// one deletes it.
    pub fn publish(&mut self, topic: &str, message: &str) -> io::Result<()> {
        let mut body = Vec::new();
        text(&mut body, topic);
        body.extend(message.as_bytes());
        self.stream.write_all(&packet(0x31, &body))
    }

    pub fn subscribe(&mut self, filter: &str) -> io::Result<()> {
        let mut body = vec![0, 1];
        text(&mut body, filter);
        body.push(0);
        self.stream.write_all(&packet(0x82, &body))
    }

    /// Waits briefly for a published message: (topic, text).
    pub fn receive(&mut self) -> io::Result<Option<(String, String)>> {
        let half = Duration::from_secs(u64::from(KEEP_ALIVE) / 2);
        if self.pinged.elapsed() > half {
            self.pinged = Instant::now();
            self.stream.write_all(&packet(0xc0, &[]))?;
        }
        if self.heard.elapsed() > half * 3 {
            return Err(io::ErrorKind::TimedOut.into());
        }
        let Some((first, body)) = self.next()? else { return Ok(None) };
        if first >> 4 != 3 || body.len() < 2 {
            return Ok(None);
        }
        let n = u16::from_be_bytes([body[0], body[1]]) as usize;
        let Some(topic) = body.get(2..2 + n) else { return Ok(None) };
        Ok(Some((String::from_utf8_lossy(topic).into(), String::from_utf8_lossy(&body[2 + n..]).into())))
    }

    pub fn close(mut self) {
        let _ = self.stream.write_all(&packet(0xe0, &[]));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packets_survive_being_cut_up() {
        let long = "x".repeat(300);
        let mut wire = packet(0x31, long.as_bytes());
        wire.extend(packet(0xd0, &[]));
        let mut buffer = Vec::new();
        let mut found = Vec::new();
        for byte in wire {
            buffer.push(byte);
            while let Some(p) = take_packet(&mut buffer).unwrap() {
                found.push(p);
            }
        }
        assert_eq!(found, vec![(0x31, long.into_bytes()), (0xd0, vec![])]);
        assert!(take_packet(&mut vec![0x30, 0xff, 0xff, 0xff, 0xff, 1]).is_err(), "endless length");
    }
}
