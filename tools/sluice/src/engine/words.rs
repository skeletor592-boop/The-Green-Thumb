//! What the programs in a room say to each other, and the limits on what is believed.
//!
//! Everything arrives from another machine, so nothing here is trusted: sizes are capped before
//! anything is allocated, and [`Offer::sound`] and [`Manifest::sound`] throw out what makes no
//! sense before it gets any further.

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{io, net::SocketAddr};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

/// Raised whenever two programs would no longer understand each other.
pub const VERSION: u16 = 1;
/// Files travel in pieces of this size.
pub const PIECE: u64 = 1 << 20;
/// The largest message, and the largest list of files in a folder.
pub const MAX_SAY: usize = 24 << 20;
pub const MAX_MANIFEST: usize = 256 << 20;
/// 64 TB: more is a mistake or a trick.
const MAX_SIZE: u64 = 1 << 46;
const MAX_NAME: usize = 255;
const MAX_THUMB: usize = 96 * 1024;
pub const MAX_TEXT: usize = 100_000;

pub type PeerId = u64;

/// Names one file or folder someone shares. The same for the same unchanged thing, so a
/// download can go on where it stopped, even days later.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct FileId(pub [u8; 16]);

impl FileId {
    pub fn hex(&self) -> String {
        self.0.iter().map(|b| format!("{b:02x}")).collect()
    }
}

impl std::fmt::Debug for FileId {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", &self.hex()[..8])
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    /// Which of the colors for people, see the interface.
    pub color: u8,
    /// Who came first keeps the room's code alive; milliseconds, and 0 for whoever opened it.
    pub since: u64,
}

/// Something to download.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Offer {
    pub id: FileId,
    pub owner: PeerId,
    /// The owner's name, which outlasts the owner.
    pub by: String,
    pub name: String,
    pub size: u64,
    pub files: u32,
    pub folder: bool,
    /// blake3 of the list of files, so it can be had from anyone.
    pub list: [u8; 32],
    /// A small JPEG of a picture.
    pub thumb: Vec<u8>,
    /// Seconds since 1970.
    pub at: u64,
    /// Only for one person.
    pub private: bool,
    /// What its owner signs with ([`super::seal`]), and their seal on the above.
    pub key: [u8; 32],
    pub seal: Vec<u8>,
}

impl Offer {
    pub fn pieces(&self) -> usize {
        self.size.div_ceil(PIECE) as usize
    }

    pub fn sound(&self) -> bool {
        self.size <= MAX_SIZE && self.name.len() <= MAX_NAME && self.by.len() <= MAX_NAME && self.thumb.len() <= MAX_THUMB && self.seal.len() == super::seal::LENGTH && self.files as usize <= MAX_MANIFEST / 16 && !self.name.is_empty()
    }
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct Entry {
    /// Below the folder, parted by `/`. For a single file: its name.
    pub path: String,
    pub size: u64,
    /// A program (on systems that say so).
    pub runs: bool,
}

/// The files in an offer. They are sent as one long stream of bytes, one after the other, so ten
/// thousand small files travel as fast as a big one.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct Manifest {
    pub files: Vec<Entry>,
    /// Folders with nothing in them.
    pub empty: Vec<String>,
}

impl Manifest {
    pub fn hash(bytes: &[u8]) -> [u8; 32] {
        *blake3::hash(bytes).as_bytes()
    }

    /// Whether it adds up to what was offered.
    pub fn sound(&self, offer: &Offer) -> bool {
        let total = self.files.iter().try_fold(0u64, |sum, f| sum.checked_add(f.size));
        total == Some(offer.size) && self.files.len() == offer.files as usize && (offer.folder || self.files.len() == 1)
    }
}

/// Something said in the room.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Line {
    pub id: u64,
    pub from: PeerId,
    pub by: String,
    pub color: u8,
    pub at: u64,
    pub text: String,
    /// Only between two.
    pub private: bool,
}

/// Someone to connect to.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Known {
    pub id: PeerId,
    pub profile: Profile,
    pub addrs: Vec<SocketAddr>,
    /// Whether whoever says this is connected to them.
    pub linked: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Say {
    Me { profile: Profile, addrs: Vec<SocketAddr> },
    Roster(Vec<Known>),
    Share(Offer),
    Unshare(FileId),
    /// Which pieces of something not its own someone has. Empty: all of them.
    Have { file: FileId, pieces: Vec<u8> },
    /// No longer.
    Dropped(FileId),
    Chat(Line),
    /// For those who came later.
    History(Vec<Line>),
    /// On something in the chat or a file, by its number.
    Heart { on: u128, set: bool },
    Typing,
    Nudge,
    /// Nobody new gets in.
    Lock(bool),
    /// For someone the sender has no way to; one hop, never more.
    Relay { to: PeerId, say: Box<Say> },
    Relayed { from: PeerId, say: Box<Say> },
}

/// The first thing on every stream that asks for data.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Ask {
    Manifest { file: FileId, hop: Option<PeerId> },
    Pieces {
        file: FileId,
        first: u32,
        count: u32,
        /// The line is slower than packing: worth it where it helps.
        pack: bool,
        /// Not to answer but to fetch from this one, whom the asker cannot reach.
        hop: Option<PeerId>,
    },
}

/// Before each piece.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Head {
    pub kind: Kind,
    pub length: u32,
    pub hash: [u8; 32],
    /// The owner's, on the hash.
    pub seal: super::seal::Seal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Missing = 0,
    Plain = 1,
    Packed = 2,
}

impl Head {
    pub const LENGTH: usize = 37 + super::seal::LENGTH;
    pub const MISSING: Self = Self { kind: Kind::Missing, length: 0, hash: [0; 32], seal: [0; super::seal::LENGTH] };

    pub fn bytes(&self) -> [u8; Self::LENGTH] {
        let mut out = [0; Self::LENGTH];
        out[0] = self.kind as u8;
        out[1..5].copy_from_slice(&self.length.to_le_bytes());
        out[5..37].copy_from_slice(&self.hash);
        out[37..].copy_from_slice(&self.seal);
        out
    }

    pub fn read(bytes: &[u8; Self::LENGTH]) -> Option<Self> {
        let kind = match bytes[0] {
            0 => Kind::Missing,
            1 => Kind::Plain,
            2 => Kind::Packed,
            _ => return None,
        };
        let length = u32::from_le_bytes([bytes[1], bytes[2], bytes[3], bytes[4]]);
        let mut hash = [0; 32];
        hash.copy_from_slice(&bytes[5..37]);
        let mut seal = [0; super::seal::LENGTH];
        seal.copy_from_slice(&bytes[37..]);
        (length as u64 <= PIECE).then_some(Self { kind, length, hash, seal })
    }
}

fn bad(what: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, what)
}

pub fn encode<T: Serialize>(what: &T) -> Vec<u8> {
    bincode::serialize(what).unwrap_or_default()
}

/// Takes only what is exactly one message.
pub fn decode<T: DeserializeOwned>(bytes: &[u8]) -> Option<T> {
    use bincode::Options;
    // (The limit also stops a length that promises more than has arrived.)
    bincode::DefaultOptions::new().with_fixint_encoding().with_limit(bytes.len() as u64).deserialize(bytes).ok()
}

pub async fn send<T: Serialize>(to: &mut (impl AsyncWrite + Unpin), what: &T) -> io::Result<()> {
    let body = encode(what);
    let mut all = Vec::with_capacity(body.len() + 4);
    all.extend((body.len() as u32).to_le_bytes());
    all.extend(body);
    to.write_all(&all).await
}

pub async fn read_bytes(from: &mut (impl AsyncRead + Unpin), most: usize) -> io::Result<Vec<u8>> {
    let length = from.read_u32_le().await? as usize;
    if length > most {
        return Err(bad("too long"));
    }
    // Grows with what really comes, not with what was promised.
    let mut body = Vec::with_capacity(length.min(1 << 16));
    from.take(length as u64).read_to_end(&mut body).await?;
    if body.len() < length { Err(io::ErrorKind::UnexpectedEof.into()) } else { Ok(body) }
}

pub async fn read<T: DeserializeOwned>(from: &mut (impl AsyncRead + Unpin), most: usize) -> io::Result<T> {
    decode(&read_bytes(from, most).await?).ok_or_else(|| bad("makes no sense"))
}

/// A set of pieces.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Bits {
    words: Vec<u8>,
    count: usize,
    set: usize,
}

impl Bits {
    pub fn new(count: usize) -> Self {
        Self { words: vec![0; count.div_ceil(8)], count, set: 0 }
    }

    pub fn full(count: usize) -> Self {
        let mut all = Self::new(count);
        (0..count).for_each(|i| all.set(i));
        all
    }

    pub fn from_bytes(words: Vec<u8>, count: usize) -> Option<Self> {
        if words.len() != count.div_ceil(8) {
            return None;
        }
        let mut bits = Self { words, count, set: 0 };
        bits.set = (0..count).filter(|i| bits.get(*i)).count();
        Some(bits)
    }

    pub fn bytes(&self) -> &[u8] {
        &self.words
    }
    pub fn get(&self, i: usize) -> bool {
        i < self.count && self.words[i / 8] & 1 << (i % 8) != 0
    }
    pub fn set(&mut self, i: usize) {
        if i < self.count && !self.get(i) {
            self.words[i / 8] |= 1 << (i % 8);
            self.set += 1;
        }
    }
    pub fn count(&self) -> usize {
        self.count
    }
    pub fn have(&self) -> usize {
        self.set
    }
    pub fn is_full(&self) -> bool {
        self.set == self.count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_survive_and_nonsense_does_not() {
        let line = Say::Chat(Line { id: 1, from: 2, by: "Ada".into(), color: 3, at: 4, text: "hé".into(), private: false });
        let bytes = encode(&line);
        assert_eq!(decode::<Say>(&bytes), Some(line));
        assert_eq!(decode::<Say>(&bytes[..bytes.len() - 1]), None);
        assert_eq!(decode::<Say>(&[0xff; 64]), None);
        // A list that promises four billion entries allocates nothing.
        let mut lie = encode(&Say::Roster(Vec::new()));
        lie[4..12].copy_from_slice(&u64::from(u32::MAX).to_le_bytes());
        assert_eq!(decode::<Say>(&lie), None);
    }

    #[test]
    fn a_manifest_must_add_up() {
        let offer = Offer { id: FileId([0; 16]), owner: 1, by: "A".into(), name: "x".into(), size: 5, files: 2, folder: true, list: [0; 32], thumb: vec![], at: 0, private: false, key: [0; 32], seal: vec![0; 64] };
        let file = |size| Entry { path: "a".into(), size, runs: false };
        assert!(Manifest { files: vec![file(2), file(3)], empty: vec![] }.sound(&offer));
        assert!(!Manifest { files: vec![file(2), file(4)], empty: vec![] }.sound(&offer));
        assert!(!Manifest { files: vec![file(u64::MAX), file(6)], empty: vec![] }.sound(&offer), "it must not wrap round");
    }

    #[test]
    fn pieces_are_counted_once() {
        let mut bits = Bits::new(10);
        bits.set(9);
        bits.set(9);
        bits.set(10);
        assert_eq!((bits.have(), bits.get(9), bits.get(10)), (1, true, false));
        assert_eq!(Bits::from_bytes(bits.bytes().to_vec(), 10), Some(bits));
        assert!(Bits::full(10).is_full() && Bits::new(0).is_full());
        assert_eq!(Bits::from_bytes(vec![0], 10), None);
    }

    #[test]
    fn a_head_survives_and_a_piece_is_never_too_large() {
        let head = Head { kind: Kind::Packed, length: 77, hash: [9; 32], seal: [7; 64] };
        assert_eq!(Head::read(&head.bytes()), Some(head));
        assert_eq!(Head::read(&Head { length: PIECE as u32 + 1, ..head }.bytes()), None);
    }
}
