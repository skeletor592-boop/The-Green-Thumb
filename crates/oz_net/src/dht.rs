//! Join codes with no service behind them at all: the BitTorrent "mainline" DHT.
//!
//! The DHT is a phone book kept by millions of ordinary computers, each holding a few
//! entries. Nobody runs it, so nobody can close it or charge for it. Both players look up the
//! same number (stretched from the join code) and leave their address under it; each then
//! finds the other's. The questions go out of the game socket itself, so the address the DHT
//! records is exactly the one the router gave the game (`implied_port`), and the answers also
//! say what that address is, which makes STUN optional too.
//!
//! We only ask, never store for others (`ro`, BEP 43): a player comes and goes too quickly to
//! be a useful member. The first contacts are a few well-known entry points; nodes met along
//! the way are remembered on disk, so later sessions do not even need those.

use std::{
    collections::HashSet,
    fs,
    net::{Ipv4Addr, SocketAddr, SocketAddrV4, ToSocketAddrs, UdpSocket},
    path::PathBuf,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

const ENTRY_POINTS: [&str; 4] = ["router.bittorrent.com:6881", "dht.transmissionbt.com:6881", "router.utorrent.com:6881", "dht.libtorrent.org:25401"];
/// Nodes a value is stored on, and nodes we keep in view while closing in.
const CLOSEST: usize = 8;
const KEEP: usize = 80;
const PATIENCE: Duration = Duration::from_millis(1_500);

type Id = [u8; 20];

struct Node {
    id: Option<Id>,
    addr: SocketAddr,
    asked: Option<Instant>,
    answered: bool,
    token: Vec<u8>,
}

/// What the background thread works out: the number to look up and the first nodes to ask.
type Start = Arc<Mutex<Option<(Id, Vec<SocketAddr>)>>>;

pub struct Dht {
    start: Start,
    target: Id,
    id: Id,
    nodes: Vec<Node>,
    next: Instant,
    began: Instant,
    announced: Option<Instant>,
    refreshed: Instant,
    peers: HashSet<SocketAddr>,
    fresh: Vec<SocketAddr>,
    /// Whether to leave our address there, or only to ask.
    announce: bool,
    /// Our address as other nodes see it.
    pub public: Option<SocketAddr>,
    remember: Option<PathBuf>,
}

impl Dht {
    /// Meets under `code`.
    pub fn meet(code: &str) -> Self {
        let remember = remembered();
        let start = Start::default();
        let (slot, code, path) = (start.clone(), code.to_string(), remember.clone());
        std::thread::spawn(move || {
            let mut first: Vec<SocketAddr> = path.and_then(|p| fs::read_to_string(p).ok()).unwrap_or_default().lines().filter_map(|l| l.parse().ok()).take(40).collect();
            first.extend(ENTRY_POINTS.iter().filter_map(|s| s.to_socket_addrs().ok()).flatten().filter(SocketAddr::is_ipv4));
            let target = crate::rendezvous::lookup_id(&code);
            if let Ok(mut slot) = slot.lock() {
                *slot = Some((target, first));
            }
        });
        Self::new(start, remember)
    }

    /// Meets nobody and leaves nothing behind: only finds out our own address, which every
    /// answer mentions.
    pub fn mirror() -> Self {
        let mut dht = Self::meet(&format!("{:x}", super::random_u64()));
        dht.announce = false;
        dht
    }

    fn new(start: Start, remember: Option<PathBuf>) -> Self {
        let mut id = [0u8; 20];
        for chunk in id.chunks_mut(8) {
            let bytes = super::random_u64().to_le_bytes();
            chunk.copy_from_slice(&bytes[..chunk.len()]);
        }
        let now = Instant::now();
        Self {
            start, target: [0; 20], id, nodes: Vec::new(), next: now, began: now, announce: true, announced: None, refreshed: now,
            peers: HashSet::new(), fresh: Vec::new(), public: None, remember,
        }
    }

    /// Addresses found since the last call. Our own is among them.
    pub fn take_peers(&mut self) -> Vec<SocketAddr> {
        std::mem::take(&mut self.fresh)
    }

    fn query(&self, method: &str, extra: &[u8]) -> Vec<u8> {
        // Keys in a bencoded dictionary are sorted: a, q, ro, t, y.
        let mut out = b"d1:ad2:id20:".to_vec();
        out.extend(self.id);
        out.extend(extra);
        out.extend(format!("e1:q{}:{method}2:roi1e1:t2:oz1:y1:qe", method.len()).as_bytes());
        out
    }

    pub fn poll(&mut self, socket: &UdpSocket) {
        let now = Instant::now();
        if now < self.next {
            return;
        }
        self.next = now + Duration::from_millis(100);
        if let Some((target, first)) = self.start.lock().ok().and_then(|mut s| s.take()) {
            self.target = target;
            self.nodes.extend(first.into_iter().map(|addr| Node { id: None, addr, asked: None, answered: false, token: Vec::new() }));
        }
        if self.nodes.is_empty() {
            return;
        }
        // Nodes that never answered make room for ones that do.
        self.nodes.retain(|n| n.answered || n.asked.is_none_or(|at| now - at < PATIENCE));
        let target = self.target;
        self.nodes.sort_by_key(|n| n.id.map_or([0xff; 20], |id| distance(&id, &target)));
        self.nodes.truncate(KEEP);

        let mut ask = b"9:info_hash20:".to_vec();
        ask.extend(target);
        let packet = self.query("get_peers", &ask);
        let waiting = self.nodes.iter().filter(|n| !n.answered && n.asked.is_some()).count();
        let budget = 6usize.saturating_sub(waiting);
        // Close in: ask whoever is nearest and has not been asked (the unnamed first ones as well).
        let mut asked = 0;
        for node in self.nodes.iter_mut().filter(|n| n.asked.is_none()).take(budget) {
            node.asked = Some(now);
            asked += 1;
            let _ = socket.send_to(&packet, node.addr);
        }
        let settled = self.nodes.iter().filter(|n| n.id.is_some()).take(CLOSEST).filter(|n| n.answered).count();
        let found = self.nodes.iter().filter(|n| n.answered && !n.token.is_empty()).count();
        if settled < CLOSEST.min(found.max(1)) || asked > 0 && found < CLOSEST {
            return;
        }
        // The nearest nodes are known: leave our address with them...
        if self.announce && self.announced.is_none_or(|at| now - at > Duration::from_secs(8 * 60)) {
            self.announced = Some(now);
            let port = socket.local_addr().map_or(0, |a| a.port());
            for node in self.nodes.iter().filter(|n| !n.token.is_empty()).take(CLOSEST) {
                let mut extra = b"12:implied_porti1e9:info_hash20:".to_vec();
                extra.extend(target);
                extra.extend(format!("4:porti{port}e5:token{}:", node.token.len()).as_bytes());
                extra.extend(&node.token);
                let _ = socket.send_to(&self.query("announce_peer", &extra), node.addr);
            }
            self.save();
        }
        // ...and keep asking them who else did, often at first and gently in a long wait.
        let every = if now - self.began < Duration::from_secs(120) { 2 } else { 6 };
        if now - self.refreshed > Duration::from_secs(every) {
            self.refreshed = now;
            for node in self.nodes.iter().filter(|n| n.answered).take(CLOSEST) {
                let _ = socket.send_to(&packet, node.addr);
            }
        }
    }

    /// Takes a datagram if it belongs to the DHT.
    pub fn handle(&mut self, packet: &[u8], from: SocketAddr) -> bool {
        if packet.first() != Some(&b'd') || packet.last() != Some(&b'e') {
            return false;
        }
        let Some(message) = parse(packet) else { return false };
        let Some(answer) = message.get("r") else { return true };
        let Some(node) = self.nodes.iter_mut().find(|n| n.addr == from) else { return true };
        node.answered = true;
        node.id = answer.get("id").and_then(Value::bytes).and_then(|b| b.try_into().ok()).or(node.id);
        if let Some(token) = answer.get("token").and_then(Value::bytes).filter(|t| t.len() <= 64) {
            node.token = token.to_vec();
        }
        if let Some(ours) = message.get("ip").and_then(Value::bytes).and_then(compact) {
            self.public.get_or_insert(ours);
        }
        for peer in answer.get("values").map(Value::list).unwrap_or_default().iter().filter_map(|v| v.bytes().and_then(compact)) {
            if self.peers.len() < 64 && self.peers.insert(peer) {
                self.fresh.push(peer);
            }
        }
        for entry in answer.get("nodes").and_then(Value::bytes).unwrap_or_default().as_chunks::<26>().0 {
            let (Ok(id), Some(addr)) = (entry[..20].try_into(), compact(&entry[20..])) else { continue };
            if self.nodes.len() < KEEP * 2 && !self.nodes.iter().any(|n| n.addr == addr) {
                self.nodes.push(Node { id: Some(id), addr, asked: None, answered: false, token: Vec::new() });
            }
        }
        true
    }

    fn save(&self) {
        let Some(path) = &self.remember else { return };
        let list: String = self.nodes.iter().filter(|n| n.answered).take(40).map(|n| format!("{}\n", n.addr)).collect();
        if let Some(dir) = path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let _ = fs::write(path, list);
    }
}

fn remembered() -> Option<PathBuf> {
    let base = ["XDG_CACHE_HOME", "LOCALAPPDATA"].iter().find_map(std::env::var_os).map(PathBuf::from);
    base.or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".cache"))).map(|dir| dir.join("opnix-zone").join("dht-nodes.txt"))
}

fn distance(a: &Id, b: &Id) -> Id {
    std::array::from_fn(|i| a[i] ^ b[i])
}

/// "Compact" form: four bytes of address, two of port.
fn compact(bytes: &[u8]) -> Option<SocketAddr> {
    let b: [u8; 6] = bytes.try_into().ok()?;
    let port = u16::from_be_bytes([b[4], b[5]]);
    let ip = Ipv4Addr::new(b[0], b[1], b[2], b[3]);
    (port != 0 && !ip.is_unspecified() && !ip.is_multicast() && !ip.is_broadcast()).then(|| SocketAddr::V4(SocketAddrV4::new(ip, port)))
}

/// Bencode, the DHT's data format.
#[derive(Debug, PartialEq)]
enum Value<'a> {
    Int(i64),
    Bytes(&'a [u8]),
    List(Vec<Value<'a>>),
    Dict(Vec<(&'a [u8], Value<'a>)>),
}

impl<'a> Value<'a> {
    fn get(&self, key: &str) -> Option<&Value<'a>> {
        match self {
            Value::Dict(entries) => entries.iter().find(|(k, _)| *k == key.as_bytes()).map(|(_, v)| v),
            _ => None,
        }
    }
    fn bytes(&self) -> Option<&'a [u8]> {
        if let Value::Bytes(b) = self { Some(b) } else { None }
    }
    fn list(&self) -> &[Value<'a>] {
        if let Value::List(l) = self { l } else { &[] }
    }
}

fn parse(packet: &[u8]) -> Option<Value<'_>> {
    let mut rest = packet;
    value(&mut rest, 0).filter(|_| rest.is_empty())
}

fn value<'a>(rest: &mut &'a [u8], depth: u8) -> Option<Value<'a>> {
    let until = |rest: &mut &'a [u8], end: u8| -> Option<&'a str> {
        let at = rest.iter().take(24).position(|b| *b == end)?;
        let text = std::str::from_utf8(&rest[..at]).ok()?;
        *rest = &rest[at + 1..];
        Some(text)
    };
    if depth > 6 {
        return None;
    }
    match *rest.first()? {
        b'i' => {
            *rest = &rest[1..];
            until(rest, b'e')?.parse().ok().map(Value::Int)
        }
        b'l' => {
            *rest = &rest[1..];
            let mut items = Vec::new();
            while *rest.first()? != b'e' {
                items.push(value(rest, depth + 1)?);
            }
            *rest = &rest[1..];
            Some(Value::List(items))
        }
        b'd' => {
            *rest = &rest[1..];
            let mut entries = Vec::new();
            while *rest.first()? != b'e' {
                let key = value(rest, 6)?.bytes()?;
                entries.push((key, value(rest, depth + 1)?));
            }
            *rest = &rest[1..];
            Some(Value::Dict(entries))
        }
        b'0'..=b'9' => {
            let length: usize = until(rest, b':')?.parse().ok()?;
            let (head, tail) = rest.split_at_checked(length)?;
            *rest = tail;
            Some(Value::Bytes(head))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn bencode_takes_real_messages_and_rejects_nonsense() {
        let v = parse(b"d1:rd2:id3:abc5:token2:xye1:t2:oz1:y1:re").unwrap();
        assert_eq!(v.get("r").and_then(|r| r.get("token")).and_then(Value::bytes), Some(&b"xy"[..]));
        for bad in [&b"d"[..], b"d1:a", b"i12", b"99:abc", b"dli1ee", b"", b"d1:ai1eee", &[b'l'; 4000]] {
            assert_eq!(parse(bad), None);
        }
    }

    /// A little DHT on this machine: every node knows a few others and answers like a real one.
    fn swarm(count: usize) -> Vec<SocketAddr> {
        let sockets: Vec<UdpSocket> = (0..count).map(|_| UdpSocket::bind("127.0.0.1:0").unwrap()).collect();
        let nodes: Vec<(Id, SocketAddr)> = sockets
            .iter()
            .map(|s| {
                let mut id = [0u8; 20];
                id[..8].copy_from_slice(&crate::random_u64().to_le_bytes());
                (id, s.local_addr().unwrap())
            })
            .collect();
        for (at, socket) in sockets.into_iter().enumerate() {
            let nodes = nodes.clone();
            std::thread::spawn(move || {
                let mut stored: HashMap<Vec<u8>, Vec<SocketAddr>> = HashMap::new();
                let mut buffer = [0u8; 2048];
                while let Ok((n, from)) = socket.recv_from(&mut buffer) {
                    let query = parse(&buffer[..n]).expect("a well-formed query");
                    let args = query.get("a").unwrap();
                    let hash = args.get("info_hash").and_then(Value::bytes).unwrap().to_vec();
                    assert_eq!(query.get("t").and_then(Value::bytes), Some(&b"oz"[..]));
                    let pack = |a: &SocketAddr| {
                        let SocketAddr::V4(a) = a else { unreachable!() };
                        [&a.ip().octets()[..], &a.port().to_be_bytes()].concat()
                    };
                    let mut body = b"d2:id20:".to_vec();
                    body.extend(nodes[at].0);
                    if query.get("q").and_then(Value::bytes) == Some(b"announce_peer") {
                        assert_eq!(args.get("token").and_then(Value::bytes), Some(&b"tk"[..]));
                        assert_eq!(args.get("implied_port"), Some(&Value::Int(1)));
                        stored.entry(hash).or_default().push(from);
                    } else {
                        let target: Id = hash.clone().try_into().unwrap();
                        let mut near = nodes.clone();
                        // Each node only knows some of the others, so closing in takes a few hops.
                        near.retain(|(id, _)| !(id[0] as usize + at).is_multiple_of(3));
                        near.sort_by_key(|(id, _)| distance(id, &target));
                        let packed: Vec<u8> = near.iter().take(8).flat_map(|(id, a)| [&id[..], &pack(a)].concat()).collect();
                        body.extend(format!("5:nodes{}:", packed.len()).as_bytes());
                        body.extend(packed);
                        body.extend(b"5:token2:tk");
                        if let Some(peers) = stored.get(&hash) {
                            body.extend(b"6:valuesl");
                            peers.iter().for_each(|p| body.extend([&b"6:"[..], &pack(p)].concat()));
                            body.push(b'e');
                        }
                    }
                    let mut reply = b"d2:ip6:".to_vec();
                    reply.extend(pack(&from));
                    reply.extend(b"1:r");
                    reply.extend(body);
                    reply.extend(b"e1:t2:oz1:y1:re");
                    let _ = socket.send_to(&reply, from);
                }
            });
        }
        nodes.into_iter().map(|(_, a)| a).collect()
    }

    #[test]
    fn two_players_find_each_other_with_no_service_at_all() {
        let entries = swarm(40);
        let target = [0x5a; 20];
        let player = |entry: SocketAddr| {
            let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
            socket.set_nonblocking(true).unwrap();
            // One dead entry point among the good ones, as in life.
            let start = Arc::new(Mutex::new(Some((target, vec!["127.0.0.1:9".parse().unwrap(), entry]))));
            (socket, Dht::new(start, None))
        };
        let mut players = [player(entries[0]), player(entries[20])];
        let addrs = [players[0].0.local_addr().unwrap(), players[1].0.local_addr().unwrap()];
        let mut found = [HashSet::new(), HashSet::new()];
        let began = Instant::now();
        while !(found[0].contains(&addrs[1]) && found[1].contains(&addrs[0])) {
            for (i, (socket, dht)) in players.iter_mut().enumerate() {
                let mut buffer = [0u8; 2048];
                while let Ok((n, from)) = socket.recv_from(&mut buffer) {
                    assert!(dht.handle(&buffer[..n], from));
                }
                dht.poll(socket);
                found[i].extend(dht.take_peers());
            }
            assert!(began.elapsed() < Duration::from_secs(15), "never met: {found:?}");
            std::thread::sleep(Duration::from_millis(2));
        }
        assert_eq!(players[0].1.public, Some(addrs[0]), "the DHT also tells us our own address");
    }
}
