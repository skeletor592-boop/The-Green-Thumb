//! Who gets in: only those who know the room's code, and nobody in between can listen.
//!
//! QUIC encrypts everything, but by itself it cannot tell a friend from someone who sits on the
//! line and pretends to be one: there is no authority here that vouches for anybody. So right
//! after connecting, both sides prove to each other that they know the code, with SPAKE2: a way
//! to do that where neither the other side nor a listener learns anything they could try codes
//! against. Each attempt to get in is one guess, and [`super::room`] slows guessing down. The proof
//! covers the encrypted connection itself, so someone in between, who has two different ones,
//! has nothing to pass on.
//!
//! **A code has two parts.** The first six letters are what friends look each other up by. That
//! leaves a trace (scrambled) with strangers' computers, and with much effort it could be undone.
//! The last four are never looked up and never sent, so whoever managed that still stands
//! outside with one guess in 900,000 at a time.

use super::words::{self, VERSION};
use oz_net::rendezvous::{new_code, normalize_code};
use quinn::rustls::{
    self, DigitallySignedStruct, SignatureScheme,
    client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier},
    crypto::CryptoProvider,
    pki_types::{CertificateDer, PrivatePkcs8KeyDer, ServerName, UnixTime},
};
use ring::hmac;
use serde::{Deserialize, Serialize};
use spake2::{Ed25519Group, Identity, Password, Spake2};
use std::{
    io,
    sync::{Arc, OnceLock},
    time::Duration,
};

/// Letters to be looked up by, and secret ones.
const LOOKUP: usize = 6;
const SECRET: usize = 4;
const PROTOCOL: &[u8] = b"sluice/1";
const PATIENCE: Duration = Duration::from_secs(8);
/// How long someone at the door waits for an answer.
pub const DOOR: Duration = Duration::from_secs(90);

/// A room's code.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Code(String);

impl Code {
    /// One nobody has yet.
    pub fn fresh() -> Self {
        // (Two draws: each has more than enough chance in it for its own part.)
        Self(new_code() + &new_code()[..SECRET])
    }

    /// From however someone typed or pasted it.
    pub fn read(text: &str) -> Option<Self> {
        let all: String = text.chars().filter(|c| !matches!(c, ' ' | '-' | '\n' | '\r' | '\t')).collect::<String>().to_ascii_uppercase();
        if all.len() != LOOKUP + SECRET || !all.is_ascii() {
            return None;
        }
        // Both parts use the letters codes are made of.
        let part = |s: &str| normalize_code(&format!("{s:2<LOOKUP$}"));
        part(&all[..LOOKUP]).and(part(&all[LOOKUP..])).map(|_| Self(all))
    }

    /// The part to be looked up by.
    pub fn lookup(&self) -> &str {
        &self.0[..LOOKUP]
    }

    /// As people read it: `K7Q-4MZ-P2XA`.
    pub fn pretty(&self) -> String {
        format!("{}-{}-{}", &self.0[..3], &self.0[3..LOOKUP], &self.0[LOOKUP..])
    }
}

/// How someone came to the door.
pub enum Caller {
    /// Knows the code.
    Friend,
    /// Does not, and asks to be let in.
    Stranger { name: String, check: u16 },
}

#[derive(Serialize, Deserialize)]
struct First {
    version: u16,
    /// Empty from someone without the code.
    pake: Vec<u8>,
    name: String,
}

fn no(what: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, what)
}

pub const WRONG_CODE: &str = "That code does not fit";
pub const LOCKED: &str = "The room is locked";
pub const OTHER_VERSION: &str = "Your friend has another version of Sluice";

/// Something only the two ends of this very connection have.
fn binding(line: &quinn::Connection) -> io::Result<[u8; 32]> {
    let mut out = [0; 32];
    line.export_keying_material(&mut out, b"sluice proof", b"").map_err(|_| no("NO KEY"))?;
    Ok(out)
}

/// Four digits both ends can compare: the same only if nobody is in between.
fn check(line: &quinn::Connection) -> io::Result<u16> {
    let all = binding(line)?;
    let digest = blake3::derive_key("sluice check digits", &all);
    Ok(u16::from_le_bytes([digest[0], digest[1]]) % 10_000)
}

fn proof(key: &[u8], role: &[u8], line: &[u8; 32]) -> hmac::Tag {
    let mut all = role.to_vec();
    all.extend(line);
    hmac::sign(&hmac::Key::new(hmac::HMAC_SHA256, key), &all)
}

fn proven(key: &[u8], role: &[u8], line: &[u8; 32], tag: &[u8]) -> bool {
    let mut all = role.to_vec();
    all.extend(line);
    hmac::verify(&hmac::Key::new(hmac::HMAC_SHA256, key), &all, tag).is_ok()
}

fn names() -> (Identity, Identity) {
    (Identity::new(b"sluice caller"), Identity::new(b"sluice answerer"))
}

type Streams = (quinn::SendStream, quinn::RecvStream);

/// The caller's side. The streams are then the ones to talk on.
pub async fn call(line: &quinn::Connection, code: &Code, name: &str) -> io::Result<Streams> {
    tokio::time::timeout(PATIENCE, async {
        let (mut to, mut from) = line.open_bi().await?;
        let (a, b) = names();
        let (pake, hello) = Spake2::<Ed25519Group>::start_a(&Password::new(code.0.as_bytes()), &a, &b);
        words::send(&mut to, &First { version: VERSION, pake: hello, name: name.into() }).await?;
        let answer: First = words::read(&mut from, 1024).await.map_err(|e| refusal(line, e))?;
        if answer.version != VERSION {
            return Err(no(OTHER_VERSION));
        }
        let key = pake.finish(&answer.pake).map_err(|_| no(WRONG_CODE))?;
        let own = binding(line)?;
        words::send(&mut to, &proof(&key, b"caller", &own).as_ref().to_vec()).await?;
        let tag: Vec<u8> = words::read(&mut from, 64).await.map_err(|e| refusal(line, e))?;
        if !proven(&key, b"answerer", &own, &tag) {
            return Err(no(WRONG_CODE));
        }
        Ok((to, from))
    })
    .await?
}

/// Why the other side hung up, if it said so.
fn refusal(line: &quinn::Connection, otherwise: io::Error) -> io::Error {
    match line.close_reason() {
        Some(quinn::ConnectionError::ApplicationClosed(why)) => match &*why.reason {
            r if r == WRONG_CODE.as_bytes() => no(WRONG_CODE),
            r if r == LOCKED.as_bytes() => no(LOCKED),
            r if r == OTHER_VERSION.as_bytes() => no(OTHER_VERSION),
            _ => otherwise,
        },
        _ => otherwise,
    }
}

/// The answering side.
pub async fn answer(line: &quinn::Connection, code: &Code) -> io::Result<(Caller, Streams)> {
    tokio::time::timeout(PATIENCE, async {
        let (mut to, mut from) = line.accept_bi().await?;
        let first: First = words::read(&mut from, 1024).await?;
        if first.version != VERSION {
            line.close(2u32.into(), OTHER_VERSION.as_bytes());
            return Err(no(OTHER_VERSION));
        }
        if first.pake.is_empty() {
            return Ok((Caller::Stranger { name: super::disk::clean_text(&first.name, 24), check: check(line)? }, (to, from)));
        }
        let (a, b) = names();
        let (pake, hello) = Spake2::<Ed25519Group>::start_b(&Password::new(code.0.as_bytes()), &a, &b);
        words::send(&mut to, &First { version: VERSION, pake: hello, name: String::new() }).await?;
        let key = pake.finish(&first.pake).map_err(|_| no(WRONG_CODE))?;
        let own = binding(line)?;
        // The caller proves it first: a wrong guess learns nothing but that it was wrong.
        let tag: Vec<u8> = words::read(&mut from, 64).await?;
        if !proven(&key, b"caller", &own, &tag) {
            line.close(1u32.into(), WRONG_CODE.as_bytes());
            return Err(no(WRONG_CODE));
        }
        words::send(&mut to, &proof(&key, b"answerer", &own).as_ref().to_vec()).await?;
        Ok((Caller::Friend, (to, from)))
    })
    .await?
}

/// Knocks at a room on this network without its code. `tell` gets the digits to compare; the
/// code comes back if someone inside says yes.
pub async fn knock(line: &quinn::Connection, name: &str, tell: impl FnOnce(u16)) -> io::Result<Code> {
    let (mut to, mut from) = line.open_bi().await?;
    words::send(&mut to, &First { version: VERSION, pake: Vec::new(), name: name.into() }).await?;
    tell(check(line)?);
    let code: String = tokio::time::timeout(DOOR, words::read(&mut from, 64)).await?.map_err(|e| refusal(line, e))?;
    Code::read(&code).ok_or_else(|| no("They said not this time"))
}

/// Lets a stranger in, by telling them the code, or not.
pub async fn admit(to: &mut quinn::SendStream, code: Option<&Code>) -> io::Result<()> {
    words::send(to, &code.map_or(String::new(), |c| c.0.clone())).await?;
    let _ = to.finish();
    let _ = tokio::time::timeout(PATIENCE, to.stopped()).await;
    Ok(())
}

fn provider() -> Arc<CryptoProvider> {
    static ONE: OnceLock<Arc<CryptoProvider>> = OnceLock::new();
    ONE.get_or_init(|| Arc::new(rustls::crypto::ring::default_provider())).clone()
}

/// A certificate made up for this run. It proves nothing; see above for what does.
pub fn server() -> io::Result<quinn::ServerConfig> {
    let made = rcgen::generate_simple_self_signed(vec!["sluice".into()]).map_err(io::Error::other)?;
    let key = PrivatePkcs8KeyDer::from(made.signing_key.serialize_der());
    let mut tls = rustls::ServerConfig::builder_with_provider(provider())
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(io::Error::other)?
        .with_no_client_auth()
        .with_single_cert(vec![made.cert.der().clone()], key.into())
        .map_err(io::Error::other)?;
    tls.alpn_protocols = vec![PROTOCOL.to_vec()];
    let mut config = quinn::ServerConfig::with_crypto(Arc::new(quinn::crypto::rustls::QuicServerConfig::try_from(tls).map_err(io::Error::other)?));
    config.transport_config(Arc::new(super::line::manners()));
    Ok(config)
}

pub fn client() -> io::Result<quinn::ClientConfig> {
    let mut tls = rustls::ClientConfig::builder_with_provider(provider())
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(io::Error::other)?
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(CodeDecides))
        .with_no_client_auth();
    tls.alpn_protocols = vec![PROTOCOL.to_vec()];
    // Nothing is said before the handshake is done.
    tls.enable_early_data = false;
    let mut config = quinn::ClientConfig::new(Arc::new(quinn::crypto::rustls::QuicClientConfig::try_from(tls).map_err(io::Error::other)?));
    config.transport_config(Arc::new(super::line::manners()));
    Ok(config)
}

/// Accepts any certificate, since every one here is made up, but still checks that the other side
/// holds its key. Whether it is a friend is decided by the code, over this connection.
#[derive(Debug)]
struct CodeDecides;

impl ServerCertVerifier for CodeDecides {
    fn verify_server_cert(&self, _: &CertificateDer<'_>, _: &[CertificateDer<'_>], _: &ServerName<'_>, _: &[u8], _: UnixTime) -> Result<ServerCertVerified, rustls::Error> {
        Ok(ServerCertVerified::assertion())
    }
    fn verify_tls12_signature(&self, message: &[u8], cert: &CertificateDer<'_>, dss: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls12_signature(message, cert, dss, &provider().signature_verification_algorithms)
    }
    fn verify_tls13_signature(&self, message: &[u8], cert: &CertificateDer<'_>, dss: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls13_signature(message, cert, dss, &provider().signature_verification_algorithms)
    }
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        provider().signature_verification_algorithms.supported_schemes()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_code_is_read_however_it_is_typed() {
        for _ in 0..200 {
            let code = Code::fresh();
            assert_eq!(Code::read(&code.pretty()), Some(code.clone()));
            assert_eq!(Code::read(&format!(" {} \n", code.pretty().to_lowercase().replace('-', " "))), Some(code));
        }
        for wrong in ["", "K7Q-4MZ", "K7Q-4MZ-P2X", "K7Q-4MZ-P2X0", "K7Q-4MZ-P2XAA", "K7Q-4MZ-P2Xé", "ILO-000-1111"] {
            assert_eq!(Code::read(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn the_part_that_is_looked_up_does_not_give_away_the_rest() {
        let code = Code::read("K7Q4MZP2XA").unwrap();
        assert_eq!(code.lookup(), "K7Q4MZ");
        assert_ne!(Code::fresh(), Code::fresh());
    }
}
