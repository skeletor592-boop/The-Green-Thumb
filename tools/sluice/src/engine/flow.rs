//! Moving files: answering those who ask for pieces, and fetching pieces from everyone who has
//! them at once.
//!
//! A download asks each friend who has something of it for several short runs of pieces side by
//! side, so the line never waits for an answer, and whoever is fast gets asked more. Those who
//! are still downloading pass on what they already have. A friend who shares with five others so
//! uploads each piece about once, not five times.

use super::{
    seal,
    disk::{Arriving, CHANGED, Store},
    room::Note,
    words::{self, Ask, Bits, FileId, Head, Kind, MAX_MANIFEST, Offer, PIECE, PeerId},
};
use bytes::Bytes;
use std::{
    collections::HashMap,
    io,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, RwLock,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};
use tokio::{
    io::AsyncReadExt,
    sync::mpsc::{self, UnboundedSender},
    task::JoinSet,
};

/// Runs asked of one friend side by side, and the most pieces in one.
const LANES: usize = 6;
const RUN: usize = 8;
const MOST_ASKED: u32 = 64;
/// How long nothing may come before another friend is asked for the same.
const STALLED: Duration = Duration::from_secs(20);
/// A piece this late is asked of a second friend as well once nothing else is left to ask for.
const LATE: Duration = Duration::from_millis(1_200);
/// After a friend could not give something.
const COOL: Duration = Duration::from_millis(700);
const SHUNNED: Duration = Duration::from_secs(20);
/// Packing is tried on this much of a piece first, and worth it if less than this is left.
const TASTE: usize = 48 * 1024;
const WORTH: f32 = 0.88;

/// A connection to a friend.
#[derive(Debug)]
pub struct Link {
    pub id: PeerId,
    pub line: quinn::Connection,
    pub say: UnboundedSender<Vec<u8>>,
    pub up: AtomicU64,
    pub down: AtomicU64,
}

/// Spreads what is sent over time.
#[derive(Debug, Default)]
pub struct Limit {
    /// Bytes a second; 0 is no limit.
    pub rate: AtomicU64,
    next: Mutex<Option<Instant>>,
}

impl Limit {
    async fn pass(&self, bytes: usize) {
        let rate = self.rate.load(Ordering::Relaxed);
        if rate == 0 {
            return;
        }
        let at = {
            let Ok(mut next) = self.next.lock() else { return };
            let at = next.unwrap_or_else(Instant::now).max(Instant::now());
            *next = Some(at + Duration::from_secs_f64(bytes as f64 / rate as f64));
            at
        };
        tokio::time::sleep_until(at.into()).await;
    }
}

/// What the tasks that move files share with [`super::room`].
#[derive(Debug, Default)]
pub struct Hold {
    /// What others can have from us.
    pub stores: RwLock<HashMap<FileId, Arc<Store>>>,
    pub links: RwLock<HashMap<PeerId, Arc<Link>>>,
    /// Who has which pieces of what.
    pub sources: RwLock<HashMap<FileId, HashMap<PeerId, Arc<Bits>>>>,
    /// Friends without a connection of our own, and who can pass things on to them.
    pub routes: RwLock<HashMap<PeerId, PeerId>>,
    /// What only one of them may have.
    pub private: RwLock<HashMap<FileId, PeerId>>,
    pub limit: Limit,
    /// Bytes of each file that went out.
    pub sent: Mutex<HashMap<FileId, u64>>,
}

fn read<T: Clone, K: std::hash::Hash + Eq>(map: &RwLock<HashMap<K, T>>, key: &K) -> Option<T> {
    map.read().ok()?.get(key).cloned()
}

impl Hold {
    pub fn link(&self, id: PeerId) -> Option<Arc<Link>> {
        read(&self.links, &id)
    }

    /// The connection that leads to a friend, and the friend to name if it is not their own.
    pub fn way(&self, to: PeerId) -> Option<(Arc<Link>, Option<PeerId>)> {
        if let Some(link) = self.link(to) {
            return Some((link, None));
        }
        Some((self.link(read(&self.routes, &to)?)?, Some(to)))
    }

    fn may(&self, file: FileId, who: PeerId) -> bool {
        match read(&self.private, &file) {
            Some(only) => only == who || read(&self.routes, &only) == Some(who),
            None => true,
        }
    }

    pub fn sources(&self, file: FileId) -> Vec<(PeerId, Arc<Bits>)> {
        self.sources.read().ok().and_then(|s| s.get(&file).map(|m| m.iter().map(|(p, b)| (*p, b.clone())).collect())).unwrap_or_default()
    }
}

/// Answers everything a friend asks, until they are gone.
pub async fn serve(hold: Arc<Hold>, link: Arc<Link>, notes: UnboundedSender<Note>) {
    while let Ok((to, from)) = link.line.accept_bi().await {
        let (hold, link, notes) = (hold.clone(), link.clone(), notes.clone());
        tokio::spawn(async move {
            let _ = answer(&hold, &link, &notes, to, from).await;
        });
    }
}

async fn answer(hold: &Arc<Hold>, link: &Arc<Link>, notes: &UnboundedSender<Note>, mut to: quinn::SendStream, mut from: quinn::RecvStream) -> io::Result<()> {
    let ask: Ask = words::read(&mut from, 256).await?;
    let (file, hop) = match ask {
        Ask::Manifest { file, hop } | Ask::Pieces { file, hop, .. } => (file, hop),
    };
    let store = read(&hold.stores, &file).filter(|_| hold.may(file, link.id));
    // Not for us: for a friend we can reach and they cannot. One hop only.
    if let Some(next) = hop.and_then(|hop| hold.link(hop)).filter(|_| store.is_none()) {
        return pass_on(link, &next, ask, to).await;
    }
    match (ask, store) {
        (Ask::Manifest { .. }, Some(store)) => {
            to.write_all(&(store.list.len() as u32).to_le_bytes()).await?;
            to.write_chunk(Bytes::from(store.list.clone())).await?;
        }
        (Ask::Pieces { first, count, pack, .. }, Some(store)) => pieces(hold, link, notes, &store, first as usize, count.min(MOST_ASKED) as usize, pack, &mut to).await?,
        (_, None) => to.write_all(&Head::MISSING.bytes()).await?,
    }
    let _ = to.finish();
    Ok(())
}

async fn pass_on(link: &Link, next: &Link, ask: Ask, mut to: quinn::SendStream) -> io::Result<()> {
    let ask = match ask {
        Ask::Manifest { file, .. } => Ask::Manifest { file, hop: None },
        Ask::Pieces { file, first, count, pack, .. } => Ask::Pieces { file, first, count, pack, hop: None },
    };
    let (mut ahead, mut back) = next.line.open_bi().await?;
    words::send(&mut ahead, &ask).await?;
    let _ = ahead.finish();
    while let Some(chunk) = back.read_chunk(256 * 1024, true).await? {
        let length = chunk.bytes.len() as u64;
        next.down.fetch_add(length, Ordering::Relaxed);
        to.write_chunk(chunk.bytes).await?;
        link.up.fetch_add(length, Ordering::Relaxed);
    }
    let _ = to.finish();
    Ok(())
}

/// Reads, checks and packs a piece. Blocks.
fn prepare(store: &Store, piece: usize, pack: bool) -> io::Result<(Head, Bytes)> {
    let data = store.read(piece)?;
    let hash = *blake3::hash(&data).as_bytes();
    let seal = store.seal(piece, &hash).ok_or(io::ErrorKind::NotFound)?;
    if pack && data.len() > 512 {
        let taste = &data[..data.len().min(TASTE)];
        let promising = zstd::bulk::compress(taste, 1).is_ok_and(|p| (p.len() as f32) < taste.len() as f32 * WORTH);
        if promising
            && let Ok(packed) = zstd::bulk::compress(&data, 1)
            && packed.len() < data.len()
        {
            return Ok((Head { kind: Kind::Packed, length: packed.len() as u32, hash, seal }, packed.into()));
        }
    }
    Ok((Head { kind: Kind::Plain, length: data.len() as u32, hash, seal }, data.into()))
}

#[allow(clippy::too_many_arguments)]
async fn pieces(hold: &Arc<Hold>, link: &Arc<Link>, notes: &UnboundedSender<Note>, store: &Arc<Store>, first: usize, count: usize, pack: bool, to: &mut quinn::SendStream) -> io::Result<()> {
    // One piece is read while the one before is sent.
    let (tx, mut ready) = mpsc::channel(1);
    let source = store.clone();
    let reader = tokio::spawn(async move {
        for piece in first..first.saturating_add(count).min(source.offer.pieces()) {
            let store = source.clone();
            let work = tokio::task::spawn_blocking(move || if store.has(piece) { prepare(&store, piece, pack) } else { Err(io::ErrorKind::NotFound.into()) });
            if tx.send(work).await.is_err() {
                break;
            }
        }
    });
    let mut piece = first;
    while let Some(work) = ready.recv().await {
        match work.await.map_err(io::Error::other)? {
            Ok((head, data)) => {
                to.write_all(&head.bytes()).await?;
                // (As large as it is on the disk, not as it travels.)
                let raw = store.layout.piece_length(piece) as u64;
                piece += 1;
                // Small enough steps that a limit is a steady stream and not gusts.
                let step = if hold.limit.rate.load(Ordering::Relaxed) > 0 { 32 * 1024 } else { 256 * 1024 };
                let mut left = data;
                while !left.is_empty() {
                    let part = left.split_to(left.len().min(step));
                    hold.limit.pass(part.len()).await;
                    link.up.fetch_add(part.len() as u64, Ordering::Relaxed);
                    to.write_chunk(part).await?;
                }
                if let Ok(mut sent) = hold.sent.lock() {
                    *sent.entry(store.offer.id).or_default() += raw;
                }
            }
            Err(e) => {
                to.write_all(&Head::MISSING.bytes()).await?;
                if e.to_string() == CHANGED || e.kind() == io::ErrorKind::NotFound && store.has(first) {
                    let _ = notes.send(Note::Changed(store.offer.id));
                }
                break;
            }
        }
    }
    reader.abort();
    Ok(())
}

/// Which pieces are still to get, and who was asked for which.
#[derive(Debug)]
struct Plan {
    me: PeerId,
    have: Bits,
    asked: HashMap<usize, (PeerId, Instant, u8)>,
    /// Where to look next. Everyone starts somewhere else, so that there is something to swap.
    next: usize,
}

/// Pieces of one share that lie side by side.
const SHARE: usize = 4;

/// Whoever gets the highest number for a piece fetches it for all. Everyone comes to the same
/// result without a word about it, and most of it stays when someone comes or goes.
fn share(who: PeerId, piece: usize) -> u64 {
    let mut x = who ^ ((piece / SHARE) as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

impl Plan {
    /// The next run to ask `peer` for. `others`: those who are still getting it as well, and what
    /// they have. Whoever has everything is asked first for our own share of what nobody has yet,
    /// then for the rest of that, and only then for what a friend could give us too: so what goes
    /// out first is a different part to everyone, and they swap.
    fn claim(&mut self, peer: PeerId, theirs: &Bits, others: &[(PeerId, Arc<Bits>)], most: usize) -> Option<std::ops::Range<usize>> {
        let count = self.have.count();
        let free = |plan: &Self, i: usize| !plan.have.get(i) && !plan.asked.contains_key(&i) && theirs.get(i);
        let rare = |i: usize| !others.iter().any(|(_, o)| o.get(i));
        let me = self.me;
        let ours = |i: usize| others.iter().all(|(o, _)| share(*o, i) < share(me, i));
        let first_share = |i: usize| ours(i) && rare(i);
        let any = |_: usize| true;
        // As long as some of our own share is on its way, theirs will be as well: asking for it now
        // would only bring everything twice.
        let busy = !others.is_empty() && theirs.is_full() && self.asked.iter().any(|(i, (who, ..))| *who == peer && ours(*i));
        let ways: &[&dyn Fn(usize) -> bool] = if others.is_empty() {
            &[&any]
        } else if busy {
            &[&first_share]
        } else if theirs.is_full() {
            &[&first_share, &rare, &any]
        } else {
            &[&rare, &any]
        };
        let found = ways.iter().find_map(|wanted| {
            let first = (0..count).map(|k| (self.next + k) % count).find(|i| free(self, *i) && wanted(*i))?;
            let end = (first..count.min(first + most)).take_while(|i| free(self, *i) && wanted(*i)).last().map_or(first, |i| i + 1);
            Some((first, end))
        });
        let now = Instant::now();
        if let Some((first, end)) = found {
            (first..end).for_each(|i| {
                self.asked.insert(i, (peer, now, 1));
            });
            // (Only whoever has everything moves the mark; others would drag it to and fro.)
            if theirs.is_full() {
                self.next = end % count;
            }
            return Some(first..end);
        }
        if busy {
            return None;
        }
        // Nothing left to ask for: help out with what is late somewhere else.
        let late = self.asked.iter().filter(|(i, (who, at, times))| *who != peer && *times < 2 && at.elapsed() > LATE && theirs.get(**i)).min_by_key(|(_, (_, at, _))| *at).map(|(i, _)| *i)?;
        self.asked.insert(late, (peer, now, 2));
        Some(late..late + 1)
    }

    fn release(&mut self, peer: PeerId, run: std::ops::Range<usize>) {
        run.for_each(|i| {
            if self.asked.get(&i).is_some_and(|(who, ..)| *who == peer) {
                self.asked.remove(&i);
            }
        });
    }
}

/// How a download is doing, for the screen.
#[derive(Debug, Default)]
pub struct Progress {
    /// Bytes of the file that are here.
    pub done: AtomicU64,
    /// Whether anything is under way at all.
    pub active: AtomicU64,
}

/// Fetches a file or folder. It only gives up when the disk does: without friends who have it, it
/// waits for one. Stopping it is dropping it; what arrived stays for the next time.
pub async fn fetch(hold: Arc<Hold>, offer: Offer, downloads: PathBuf, shift: bool, me: PeerId, progress: Arc<Progress>) -> Result<(PathBuf, Store), String> {
    let list = list(&hold, &offer, &downloads).await;
    let (place, thing) = (downloads.clone(), offer.clone());
    let arriving = blocking(move || {
        std::fs::create_dir_all(&place)?;
        Arriving::begin(&place, thing, list)
    })
    .await?;
    let arriving = Guard(Arc::new(arriving));
    let store = arriving.0.store.clone();
    if let Ok(mut stores) = hold.stores.write() {
        stores.insert(offer.id, store.clone());
    }
    let have = store.have.lock().map(|h| h.clone()).unwrap_or_default();
    let done: u64 = (0..have.count()).filter(|i| have.get(*i)).map(|i| store.layout.piece_length(i) as u64).sum();
    progress.done.store(done, Ordering::Relaxed);
    let pieces = have.count();
    let next = if shift && pieces > 0 { (me % pieces as u64) as usize } else { 0 };
    let plan = Arc::new(Mutex::new(Plan { me, have, asked: HashMap::new(), next }));

    let mut lanes: JoinSet<(PeerId, io::Result<()>)> = JoinSet::new();
    let mut busy: HashMap<PeerId, usize> = HashMap::new();
    let mut cool: HashMap<PeerId, Instant> = HashMap::new();
    let mut noted = Instant::now();
    while !plan.lock().is_ok_and(|p| p.have.is_full()) {
        let sources = hold.sources(offer.id);
        for (peer, _) in &sources {
            let count = busy.entry(*peer).or_default();
            if cool.get(peer).is_some_and(|at| at.elapsed() < COOL) || hold.way(*peer).is_none() {
                continue;
            }
            // (Lanes with nothing to do end at once and come back when there may be something.)
            for _ in *count..LANES {
                *count += 1;
                let (hold, arriving, plan, progress, peer) = (hold.clone(), arriving.0.clone(), plan.clone(), progress.clone(), *peer);
                lanes.spawn(async move { (peer, lane(&hold, peer, &arriving, &plan, &progress).await) });
            }
        }
        progress.active.store(busy.values().sum::<usize>() as u64, Ordering::Relaxed);
        let pause = tokio::time::sleep(Duration::from_millis(100));
        tokio::pin!(pause);
        loop {
            tokio::select! {
                Some(ended) = lanes.join_next(), if !lanes.is_empty() => {
                    let Ok((peer, result)) = ended else { continue };
                    if let Some(count) = busy.get_mut(&peer) {
                        *count = count.saturating_sub(1);
                    }
                    if let Err(e) = result {
                        if let Some(trouble) = e.get_ref().and_then(|e| e.downcast_ref::<Disk>()) {
                            return Err(trouble.0.clone());
                        }
                        // (Whoever sends what is not right is left alone for longer.)
                        cool.insert(peer, Instant::now() + if e.kind() == io::ErrorKind::InvalidData { SHUNNED } else { Duration::ZERO });
                    }
                    if plan.lock().is_ok_and(|p| p.have.is_full()) {
                        break;
                    }
                }
                () = &mut pause => break,
            }
        }
        if noted.elapsed() > Duration::from_secs(1) {
            noted = Instant::now();
            let arriving = arriving.0.clone();
            tokio::task::spawn_blocking(move || arriving.note());
        }
    }
    drop(lanes);
    let last = arriving.0.clone();
    blocking(move || last.finish()).await
}

/// However a download ends, how far it got is written down.
struct Guard(Arc<Arriving>);

impl Drop for Guard {
    fn drop(&mut self) {
        self.0.note();
    }
}

/// Trouble with our own disk, which no friend can help with.
#[derive(Debug)]
struct Disk(String);
impl std::fmt::Display for Disk {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        self.0.fmt(f)
    }
}
impl std::error::Error for Disk {}

fn explain(e: &io::Error) -> String {
    match e.kind() {
        io::ErrorKind::StorageFull => "The disk is full".into(),
        io::ErrorKind::PermissionDenied | io::ErrorKind::ReadOnlyFilesystem => "The download folder cannot be written to".into(),
        _ => e.to_string(),
    }
}

async fn blocking<T: Send + 'static>(work: impl FnOnce() -> io::Result<T> + Send + 'static) -> Result<T, String> {
    match tokio::task::spawn_blocking(work).await {
        Ok(result) => result.map_err(|e| explain(&e)),
        Err(_) => Err("Something went wrong".into()),
    }
}

/// The list of files, from whoever has it.
async fn list(hold: &Hold, offer: &Offer, downloads: &Path) -> Vec<u8> {
    let (place, thing) = (downloads.to_path_buf(), offer.clone());
    if let Ok(Some(list)) = tokio::task::spawn_blocking(move || Arriving::known_list(&place, &thing)).await {
        return list;
    }
    loop {
        for (peer, _) in hold.sources(offer.id) {
            let Some((link, hop)) = hold.way(peer) else { continue };
            let ask = async {
                let (mut to, mut from) = link.line.open_bi().await?;
                words::send(&mut to, &Ask::Manifest { file: offer.id, hop }).await?;
                let _ = to.finish();
                words::read_bytes(&mut from, MAX_MANIFEST).await
            };
            if let Ok(Ok(list)) = tokio::time::timeout(STALLED, ask).await
                && words::Manifest::hash(&list) == offer.list
            {
                return list;
            }
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
}

/// Asks one friend for run after run until they have nothing more that is needed.
async fn lane(hold: &Hold, peer: PeerId, arriving: &Arc<Arriving>, plan: &Arc<Mutex<Plan>>, progress: &Arc<Progress>) -> io::Result<()> {
    let file = arriving.store.offer.id;
    loop {
        let sources = hold.sources(file);
        let Some(theirs) = sources.iter().find(|(p, _)| *p == peer).map(|(_, b)| b.clone()) else { return Ok(()) };
        let others: Vec<_> = sources.iter().filter(|(p, b)| *p != peer && !b.is_full()).cloned().collect();
        let Some((link, hop)) = hold.way(peer) else { return Ok(()) };
        let run = {
            let Ok(mut plan) = plan.lock() else { return Ok(()) };
            let left = plan.have.count() - plan.have.have();
            let most = (left / (LANES * 3 * sources.len().max(1))).clamp(1, RUN);
            plan.claim(peer, &theirs, &others, most)
        };
        let Some(run) = run else { return Ok(()) };
        // Whatever happens, what did not come can be asked for again.
        let _back = Release(plan, peer, run.clone());
        ask(&link, hop, run, arriving, plan, progress).await?;
    }
}

struct Release<'a>(&'a Arc<Mutex<Plan>>, PeerId, std::ops::Range<usize>);
impl Drop for Release<'_> {
    fn drop(&mut self) {
        if let Ok(mut plan) = self.0.lock() {
            plan.release(self.1, self.2.clone());
        }
    }
}

async fn ask(link: &Arc<Link>, hop: Option<PeerId>, run: std::ops::Range<usize>, arriving: &Arc<Arriving>, plan: &Arc<Mutex<Plan>>, progress: &Arc<Progress>) -> io::Result<()> {
    let (mut to, mut from) = link.line.open_bi().await?;
    // (Within one machine nothing is slow enough for packing to help.)
    let pack = !super::line::plain(link.line.remote_address()).ip().is_loopback();
    words::send(&mut to, &Ask::Pieces { file: arriving.store.offer.id, first: run.start as u32, count: run.len() as u32, pack, hop }).await?;
    let _ = to.finish();
    // One piece is checked and written while the next one arrives.
    let mut writing: Option<tokio::task::JoinHandle<io::Result<()>>> = None;
    for piece in run {
        let (head, data) = tokio::time::timeout(STALLED, receive(&mut from, link)).await??;
        if let Some(before) = writing.take() {
            before.await.map_err(io::Error::other)??;
        }
        let (arriving, plan, progress) = (arriving.clone(), plan.clone(), progress.clone());
        writing = Some(tokio::task::spawn_blocking(move || {
            let length = arriving.store.layout.piece_length(piece);
            let data = if head.kind == Kind::Packed { zstd::bulk::decompress(&data, length)? } else { data };
            if data.len() != length || *blake3::hash(&data).as_bytes() != head.hash || !seal::is_piece(&arriving.store.offer.key, piece, &head.hash, &head.seal) {
                return Err(io::Error::new(io::ErrorKind::InvalidData, "damaged"));
            }
            let Ok(new) = plan.lock().map(|p| !p.have.get(piece)) else { return Ok(()) };
            if new {
                arriving.write(piece, &data, &head.seal).map_err(|e| io::Error::other(Disk(explain(&e))))?;
                if let Ok(mut plan) = plan.lock()
                    && !plan.have.get(piece)
                {
                    plan.have.set(piece);
                    progress.done.fetch_add(length as u64, Ordering::Relaxed);
                }
            }
            Ok(())
        }));
    }
    match writing {
        Some(last) => last.await.map_err(io::Error::other)?,
        None => Ok(()),
    }
}

async fn receive(from: &mut quinn::RecvStream, link: &Link) -> io::Result<(Head, Vec<u8>)> {
    let mut head = [0; Head::LENGTH];
    from.read_exact(&mut head).await.map_err(io::Error::other)?;
    let head = Head::read(&head).filter(|h| h.kind != Kind::Missing).ok_or(io::ErrorKind::NotFound)?;
    let mut data = Vec::with_capacity(head.length as usize);
    let mut part = from.take(head.length as u64);
    while part.limit() > 0 {
        match part.read_buf(&mut data).await? {
            0 => return Err(io::ErrorKind::UnexpectedEof.into()),
            n => link.down.fetch_add(n as u64, Ordering::Relaxed),
        };
    }
    Ok((head, data))
}

const _: () = assert!(PIECE <= u32::MAX as u64);

#[cfg(test)]
mod tests {
    use super::*;

    fn plan(count: usize) -> Plan {
        Plan { me: 0, have: Bits::new(count), asked: HashMap::new(), next: 0 }
    }

    #[test]
    fn nobody_is_asked_for_what_someone_else_brings() {
        let mut p = plan(20);
        let all = Bits::full(20);
        assert_eq!(p.claim(1, &all, &[], 8), Some(0..8));
        assert_eq!(p.claim(2, &all, &[], 8), Some(8..16));
        assert_eq!(p.claim(1, &all, &[], 8), Some(16..20));
        assert_eq!(p.claim(2, &all, &[], 8), None);
        p.release(1, 0..8);
        assert_eq!(p.claim(2, &all, &[], 4), Some(0..4));
        p.release(1, 0..4);
        assert_eq!(p.claim(1, &all, &[], 20), Some(4..8), "someone else's claim stays");
    }

    #[test]
    fn whoever_has_everything_brings_first_what_no_one_else_has() {
        let mut p = plan(10);
        let mut friend = Bits::new(10);
        (0..5).for_each(|i| friend.set(i));
        let friend = (9, Arc::new(friend));
        let mut got = Vec::new();
        while got.len() < 5 {
            let run = p.claim(1, &Bits::full(10), std::slice::from_ref(&friend), 8).unwrap();
            // (It arrives.)
            p.release(1, run.clone());
            run.clone().for_each(|i| p.have.set(i));
            got.extend(run);
        }
        got.sort_unstable();
        assert_eq!(got, [5, 6, 7, 8, 9]);
        assert_eq!(p.claim(2, &friend.1, &[], 8), Some(0..5));
    }

    #[test]
    fn friends_who_start_together_fetch_different_parts() {
        let (all, none) = (Bits::full(300), Arc::new(Bits::new(300)));
        let mut times = [0; 300];
        for me in 1..=3 {
            let mut p = Plan { me, next: me as usize * 70, ..plan(300) };
            let others: Vec<_> = (1..=3).filter(|o| *o != me).map(|o| (o, none.clone())).collect();
            let mut got = 0;
            while got < 60 {
                let run = p.claim(9, &all, &others, 8).unwrap();
                got += run.len();
                run.for_each(|i| times[i] += 1);
            }
        }
        assert!(times.iter().all(|t| *t <= 1), "{times:?}");
    }

    #[test]
    fn a_late_piece_is_asked_for_twice_but_not_three_times() {
        let mut p = plan(1);
        let all = Bits::full(1);
        p.claim(1, &all, &[], 1);
        assert_eq!(p.claim(2, &all, &[], 1), None);
        p.asked.insert(0, (1, Instant::now() - LATE * 2, 1));
        assert_eq!(p.claim(2, &all, &[], 1), Some(0..1));
        p.asked.insert(0, (2, Instant::now() - LATE * 2, 2));
        assert_eq!(p.claim(3, &all, &[], 1), None);
    }
}
