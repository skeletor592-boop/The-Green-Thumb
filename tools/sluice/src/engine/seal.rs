//! What is shared carries the seal of whoever shared it. Files come from everyone who has them, and
//! some of them through a third friend; so each piece is signed by its owner, and nobody who passes
//! it on can change a thing, not even once the owner is gone.
//!
//! Every offer has a key of its own, and its number is made from that key: nobody else can use it.

use super::words::{FileId, Offer};
use ring::signature::{ED25519, Ed25519KeyPair, KeyPair, UnparsedPublicKey};
use std::io;

pub const LENGTH: usize = 64;
pub type Seal = [u8; LENGTH];

/// Signs for one offer. The seed must be a secret.
#[derive(Debug)]
pub struct Signer(Ed25519KeyPair);

pub fn number(key: &[u8; 32]) -> FileId {
    let mut number = [0; 16];
    number.copy_from_slice(&blake3::hash(key).as_bytes()[..16]);
    FileId(number)
}

impl Signer {
    pub fn new(seed: &[u8; 32]) -> io::Result<Self> {
        Ed25519KeyPair::from_seed_unchecked(seed).map(Self).map_err(|e| io::Error::other(e.to_string()))
    }

    pub fn key(&self) -> [u8; 32] {
        let mut key = [0; 32];
        key.copy_from_slice(self.0.public_key().as_ref());
        key
    }

    fn sign(&self, what: &[u8]) -> Seal {
        let mut seal = [0; LENGTH];
        seal.copy_from_slice(self.0.sign(what).as_ref());
        seal
    }

    pub fn offer(&self, offer: &Offer) -> Seal {
        self.sign(&about(offer))
    }

    pub fn piece(&self, piece: usize, hash: &[u8; 32]) -> Seal {
        self.sign(&part(piece, hash))
    }
}

/// What must not change on the way. (Not who has it now, nor what the owner is called.)
fn about(offer: &Offer) -> Vec<u8> {
    let mut all = b"sluice offer".to_vec();
    all.extend(offer.list);
    all.extend(offer.size.to_le_bytes());
    all.extend(offer.files.to_le_bytes());
    all.extend([offer.folder as u8, offer.private as u8]);
    all.extend(offer.name.as_bytes());
    all
}

fn part(piece: usize, hash: &[u8; 32]) -> Vec<u8> {
    let mut all = b"sluice piece".to_vec();
    all.extend((piece as u64).to_le_bytes());
    all.extend(hash);
    all
}

fn fits(key: &[u8; 32], what: &[u8], seal: &[u8]) -> bool {
    UnparsedPublicKey::new(&ED25519, key).verify(what, seal).is_ok()
}

pub fn is_offer(offer: &Offer) -> bool {
    offer.id == number(&offer.key) && fits(&offer.key, &about(offer), &offer.seal)
}

pub fn is_piece(key: &[u8; 32], piece: usize, hash: &[u8; 32], seal: &Seal) -> bool {
    fits(key, &part(piece, hash), seal)
}
