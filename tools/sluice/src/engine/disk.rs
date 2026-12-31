//! Files: reading what is shared, and writing what arrives where it belongs and nowhere else.
//!
//! Names come from other people's computers. [`clean`] turns any of them into one plain name
//! that every system takes, so nothing ever lands outside the folder for downloads.

use super::{
    seal::{self, Seal, Signer},
    words::{Bits, Entry, FileId, Manifest, Offer, PIECE},
};
use std::{
    collections::HashSet,
    fs::{self, File, OpenOptions},
    io,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}},
    time::UNIX_EPOCH,
};

/// Unfinished downloads wait here, inside the folder for downloads (so that finishing one is only
/// a change of name).
const UNFINISHED: &str = ".unfinished";
const STATE: &str = "state";
const LIST: &str = "list";
const SEALS: &str = "seals";
const DATA: &str = "data";
/// The deepest folder within a folder that is still shared.
const DEEPEST: usize = 64;
const MOST_FILES: usize = 1_000_000;

/// Something that can be shown and written anywhere: no control characters, not too long.
pub fn clean_text(text: &str, most: usize) -> String {
    // (Marks that turn the direction of writing make "gpj.exe" look like "exe.jpg".)
    let tricky = |c: char| c.is_control() || matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{feff}');
    text.chars().filter(|c| !tricky(*c)).take(most).collect::<String>().trim().to_string()
}

/// One file or folder name, safe on every system.
pub fn clean(name: &str) -> String {
    let mut out: String = clean_text(name, 400).chars().map(|c| if matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') { '_' } else { c }).collect();
    // Windows drops dots and spaces at the end, and ".." is the folder above.
    out.truncate(out.trim_end_matches(['.', ' ']).len());
    // Most systems stop at 255 bytes. The ending is kept: it says what the file is.
    const MOST: usize = 200;
    if out.len() > MOST {
        let ending = out.rfind('.').filter(|at| out.len() - at <= 16).map_or(String::new(), |at| out[at..].to_string());
        let mut cut = MOST - ending.len();
        while !out.is_char_boundary(cut) {
            cut -= 1;
        }
        out.truncate(cut);
        out += &ending;
    }
    let stem = out.split('.').next().unwrap_or("").trim_end().to_ascii_uppercase();
    let device = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL") || stem.len() == 4 && (stem.starts_with("COM") || stem.starts_with("LPT")) && stem.as_bytes()[3].is_ascii_digit();
    if out.is_empty() || device { format!("_{out}") } else { out }
}

/// A path below a folder, from someone else's list. None if there is nothing left of it.
fn clean_path(path: &str) -> Option<PathBuf> {
    let parts: Vec<String> = path.split(['/', '\\']).filter(|p| !p.is_empty() && *p != ".").map(clean).collect();
    (!parts.is_empty() && parts.len() <= DEEPEST + 1).then(|| parts.iter().collect())
}

/// Where a piece begins, and which files it is made of.
#[derive(Debug, Clone)]
pub struct Layout {
    /// Where each file begins in the stream, and the end of the last.
    starts: Vec<u64>,
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Part {
    pub file: usize,
    /// Within the file.
    pub at: u64,
    pub length: usize,
}

impl Layout {
    pub fn new(manifest: &Manifest) -> Self {
        let mut starts = Vec::with_capacity(manifest.files.len() + 1);
        let mut at = 0;
        starts.push(0);
        for file in &manifest.files {
            at += file.size;
            starts.push(at);
        }
        Self { starts }
    }

    pub fn size(&self) -> u64 {
        self.starts.last().copied().unwrap_or(0)
    }

    pub fn piece_length(&self, piece: usize) -> usize {
        self.size().saturating_sub(piece as u64 * PIECE).min(PIECE) as usize
    }

    pub fn parts(&self, piece: usize) -> Vec<Part> {
        let (mut at, mut left) = (piece as u64 * PIECE, self.piece_length(piece) as u64);
        let mut file = self.starts.partition_point(|s| *s <= at).saturating_sub(1);
        let mut out = Vec::new();
        while left > 0 && file + 1 < self.starts.len() {
            let take = (self.starts[file + 1] - at).min(left);
            if take > 0 {
                out.push(Part { file, at: at - self.starts[file], length: take as usize });
                at += take;
                left -= take;
            }
            file += 1;
        }
        out
    }
}

#[cfg(unix)]
fn read_at(file: &File, buffer: &mut [u8], at: u64) -> io::Result<()> {
    std::os::unix::fs::FileExt::read_exact_at(file, buffer, at)
}
#[cfg(unix)]
fn write_at(file: &File, buffer: &[u8], at: u64) -> io::Result<()> {
    std::os::unix::fs::FileExt::write_all_at(file, buffer, at)
}
#[cfg(windows)]
fn read_at(file: &File, mut buffer: &mut [u8], mut at: u64) -> io::Result<()> {
    while !buffer.is_empty() {
        match std::os::windows::fs::FileExt::seek_read(file, buffer, at)? {
            0 => return Err(io::ErrorKind::UnexpectedEof.into()),
            n => (buffer, at) = (&mut buffer[n..], at + n as u64),
        }
    }
    Ok(())
}
#[cfg(windows)]
fn write_at(file: &File, mut buffer: &[u8], mut at: u64) -> io::Result<()> {
    while !buffer.is_empty() {
        match std::os::windows::fs::FileExt::seek_write(file, buffer, at)? {
            0 => return Err(io::ErrorKind::WriteZero.into()),
            n => (buffer, at) = (&buffer[n..], at + n as u64),
        }
    }
    Ok(())
}

/// When a file was last written, in nanoseconds; tells whether it is still the same.
fn written(meta: &fs::Metadata) -> u64 {
    meta.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos() as u64)
}

/// Files of ours that others can have: something we share, or a download that is finished or not.
#[derive(Debug)]
pub struct Store {
    pub offer: Offer,
    pub list: Vec<u8>,
    pub layout: Layout,
    files: Vec<PathBuf>,
    /// The file or folder itself.
    pub origin: PathBuf,
    /// When each was last written. Empty for downloads.
    dates: Vec<u64>,
    /// The file used last stays open: most of the time it is the next one, too.
    open: Mutex<Option<(usize, File)>>,
    /// What there is of it.
    pub have: Mutex<Bits>,
    seals: Seals,
}

/// Where the seal of a piece comes from: we make it, or it came along.
#[derive(Debug)]
enum Seals {
    Ours(Signer),
    Theirs(Mutex<Vec<u8>>),
}

/// The file is not what it was when it was shared.
pub const CHANGED: &str = "CHANGED";

impl Store {
    pub fn has(&self, piece: usize) -> bool {
        self.have.lock().is_ok_and(|h| h.get(piece))
    }

    /// The owner's seal on a piece with this hash.
    pub fn seal(&self, piece: usize, hash: &[u8; 32]) -> Option<Seal> {
        match &self.seals {
            Seals::Ours(signer) => Some(signer.piece(piece, hash)),
            Seals::Theirs(all) => all.lock().ok()?.get(piece * seal::LENGTH..(piece + 1) * seal::LENGTH)?.try_into().ok(),
        }
    }

    fn with<T>(&self, index: usize, work: impl FnOnce(&File) -> io::Result<T>) -> io::Result<T> {
        let kept = self.open.lock().ok().and_then(|o| o.as_ref().filter(|(i, _)| *i == index).and_then(|(_, f)| f.try_clone().ok()));
        let file = match kept {
            Some(file) => file,
            None => {
                let file = File::open(&self.files[index])?;
                if let (Ok(mut open), Ok(copy)) = (self.open.lock(), file.try_clone()) {
                    *open = Some((index, copy));
                }
                file
            }
        };
        if let Some(date) = self.dates.get(index)
            && written(&file.metadata()?) != *date
        {
            return Err(io::Error::other(CHANGED));
        }
        work(&file)
    }

    /// Blocks: not for the network's threads.
    pub fn read(&self, piece: usize) -> io::Result<Vec<u8>> {
        let mut data = vec![0; self.layout.piece_length(piece)];
        let mut done = 0;
        for part in self.layout.parts(piece) {
            self.with(part.file, |f| read_at(f, &mut data[done..done + part.length], part.at))?;
            done += part.length;
        }
        Ok(data)
    }
}

/// Counts and lists what is in the folder. Links to folders are left out: they can go in circles.
fn walk(dir: &Path, below: &str, depth: usize, out: &mut Manifest, files: &mut Vec<PathBuf>) -> io::Result<()> {
    let mut entries: Vec<_> = fs::read_dir(dir)?.filter_map(Result::ok).collect();
    entries.sort_by_key(|e| e.file_name());
    if entries.is_empty() && !below.is_empty() {
        out.empty.push(below.into());
    }
    for entry in entries {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        let inner = if below.is_empty() { name } else { format!("{below}/{name}") };
        let link = entry.file_type().is_ok_and(|t| t.is_symlink());
        // (One file that cannot be read does not stop the rest.)
        let Ok(meta) = fs::metadata(&path) else { continue };
        if meta.is_dir() {
            if !link && depth < DEEPEST {
                let _ = walk(&path, &inner, depth + 1, out, files);
            }
        } else if meta.is_file() {
            if files.len() >= MOST_FILES {
                return Err(io::Error::other("Too many files in one folder"));
            }
            if File::open(&path).is_ok() {
                out.files.push(Entry { path: inner, size: meta.len(), runs: runs(&meta) });
                files.push(path);
            }
        }
    }
    Ok(())
}

#[cfg(unix)]
fn runs(meta: &fs::Metadata) -> bool {
    std::os::unix::fs::PermissionsExt::mode(&meta.permissions()) & 0o111 != 0
}
#[cfg(not(unix))]
fn runs(_: &fs::Metadata) -> bool {
    false
}

/// Who shares: goes into every offer.
#[derive(Clone, Debug)]
pub struct Sharer {
    pub id: u64,
    pub name: String,
    /// Known to this computer alone, so nobody can make up an offer with the number of ours.
    pub secret: [u8; 32],
}

/// Gets a file or folder ready to share. Quick even for huge ones: nothing is read through.
pub fn share(path: &Path, who: &Sharer, private: bool) -> io::Result<Store> {
    let path = fs::canonicalize(path)?;
    let meta = fs::metadata(&path)?;
    let name = path.file_name().map_or_else(|| "Drive".into(), |n| n.to_string_lossy().to_string());
    let (mut manifest, mut files) = (Manifest::default(), Vec::new());
    if meta.is_dir() {
        walk(&path, "", 0, &mut manifest, &mut files)?;
    } else {
        File::open(&path)?;
        manifest.files.push(Entry { path: name.clone(), size: meta.len(), runs: runs(&meta) });
        files.push(path.clone());
    }
    let dates: Vec<u64> = files.iter().map(|f| fs::metadata(f).map_or(0, |m| written(&m))).collect();
    let list = super::words::encode(&manifest);
    let mut id = blake3::Hasher::new_keyed(&who.secret);
    id.update(path.to_string_lossy().as_bytes()).update(&list);
    dates.iter().for_each(|d| {
        id.update(&d.to_le_bytes());
    });
    if private {
        id.update(b"private");
    }
    let signer = Signer::new(id.finalize().as_bytes())?;
    let key = signer.key();
    let layout = Layout::new(&manifest);
    let mut offer = Offer {
        id: seal::number(&key),
        owner: who.id,
        by: who.name.clone(),
        name: clean(&name),
        size: layout.size(),
        files: files.len() as u32,
        folder: meta.is_dir(),
        list: Manifest::hash(&list),
        thumb: if meta.is_file() { super::thumb::of(&path, meta.len()) } else { Vec::new() },
        at: now(),
        private,
        key,
        seal: Vec::new(),
    };
    offer.seal = signer.offer(&offer).to_vec();
    let have = Mutex::new(Bits::full(offer.pieces()));
    Ok(Store { offer, list, layout, files, origin: path, dates, open: Mutex::default(), have, seals: Seals::Ours(signer) })
}

/// Seconds since 1970.
pub fn now() -> u64 {
    std::time::SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// A download on its way to the disk.
#[derive(Debug)]
pub struct Arriving {
    pub store: Arc<Store>,
    /// Given up: nothing more is written.
    over: AtomicBool,
    manifest: Manifest,
    waiting: PathBuf,
    downloads: PathBuf,
    /// Kept open for writing; like the one for reading.
    write: Mutex<Option<(usize, File)>>,
    sealed: Mutex<Option<File>>,
}

/// Unfinished downloads of this folder.
fn waiting(downloads: &Path, id: FileId) -> PathBuf {
    downloads.join(UNFINISHED).join(id.hex())
}

/// How much of it is already there from an earlier time (0 to 1).
pub fn unfinished(downloads: &Path, offer: &Offer) -> Option<f32> {
    let bits = Bits::from_bytes(fs::read(waiting(downloads, offer.id).join(STATE)).ok()?, offer.pieces())?;
    Some(bits.have() as f32 / bits.count().max(1) as f32)
}

/// Throws away what there is of it.
pub fn forget(downloads: &Path, id: FileId) {
    let _ = fs::remove_dir_all(waiting(downloads, id));
    let _ = fs::remove_dir(downloads.join(UNFINISHED));
}

impl Arriving {
    /// The list of files as it was when this download began, if it did before.
    pub fn known_list(downloads: &Path, offer: &Offer) -> Option<Vec<u8>> {
        fs::read(waiting(downloads, offer.id).join(LIST)).ok().filter(|l| Manifest::hash(l) == offer.list)
    }

    /// Makes room for it and finds what is already there. `list` must fit the offer.
    pub fn begin(downloads: &Path, offer: Offer, list: Vec<u8>) -> io::Result<Self> {
        let manifest: Manifest = Some(&list).filter(|l| Manifest::hash(l) == offer.list).and_then(|l| super::words::decode(l)).ok_or_else(|| io::Error::other("The list of files is damaged"))?;
        if !manifest.sound(&offer) {
            return Err(io::Error::other("The list of files is damaged"));
        }
        let place = waiting(downloads, offer.id);
        let data = place.join(DATA);
        fs::create_dir_all(&data)?;
        let layout = Layout::new(&manifest);
        let seals = fs::read(place.join(SEALS)).ok().filter(|s| s.len() == offer.pieces() * seal::LENGTH);
        // (Without their seals pieces are worth nothing.)
        let have = fs::read(place.join(STATE)).ok().filter(|_| seals.is_some()).and_then(|b| Bits::from_bytes(b, offer.pieces())).unwrap_or_else(|| Bits::new(offer.pieces()));
        let left = (offer.pieces() - have.have()) as u64 * PIECE;
        if let Ok(free) = fs4::available_space(downloads)
            && free < left.min(offer.size)
        {
            return Err(io::Error::other(format!("Not enough room on the disk: {} more needed", crate::plain::size(left.min(offer.size) - free))));
        }
        // Two names can become one when cleaned, or differ only in capitals.
        let mut taken = HashSet::new();
        let mut files = Vec::with_capacity(manifest.files.len());
        for entry in &manifest.files {
            let path = clean_path(&entry.path).unwrap_or_else(|| "_".into());
            files.push(data.join(free_name(&path, |p| !taken.insert(p.to_string_lossy().to_lowercase()))));
        }
        fs::write(place.join(LIST), &list)?;
        let sealed = OpenOptions::new().create(true).truncate(false).write(true).open(place.join(SEALS))?;
        sealed.set_len((offer.pieces() * seal::LENGTH) as u64)?;
        let seals = Seals::Theirs(Mutex::new(seals.unwrap_or_else(|| vec![0; offer.pieces() * seal::LENGTH])));
        let store = Arc::new(Store { layout, list, files, origin: data, dates: Vec::new(), open: Mutex::default(), have: Mutex::new(have), seals, offer });
        let arriving = Self { store, over: AtomicBool::new(false), manifest, waiting: place, downloads: downloads.into(), write: Mutex::default(), sealed: Mutex::new(Some(sealed)) };
        // A single file gets its full length at once, so its pieces can come in any order.
        if arriving.manifest.files.len() == 1 {
            arriving.create(0)?;
        }
        Ok(arriving)
    }

    fn create(&self, index: usize) -> io::Result<File> {
        let path = &self.store.files[index];
        let open = || OpenOptions::new().create(true).truncate(false).write(true).open(path);
        let file = match open() {
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                fs::create_dir_all(path.parent().unwrap_or(&self.waiting))?;
                open()?
            }
            other => other?,
        };
        let size = self.manifest.files[index].size;
        if file.metadata()?.len() != size {
            file.set_len(size)?;
        }
        Ok(file)
    }

    /// Writes a checked piece. Blocks.
    pub fn write(&self, piece: usize, data: &[u8], seal: &Seal) -> io::Result<()> {
        if self.over.load(Ordering::Relaxed) {
            return Err(io::ErrorKind::Interrupted.into());
        }
        let mut done = 0;
        for part in self.store.layout.parts(piece) {
            let bytes = data.get(done..done + part.length).ok_or(io::ErrorKind::UnexpectedEof)?;
            let kept = self.write.lock().ok().and_then(|o| o.as_ref().filter(|(i, _)| *i == part.file).and_then(|(_, f)| f.try_clone().ok()));
            let file = match kept {
                Some(file) => file,
                None => {
                    let file = self.create(part.file)?;
                    // (Only worth it for a file that has more to come.)
                    if self.manifest.files[part.file].size > PIECE
                        && let (Ok(mut open), Ok(copy)) = (self.write.lock(), file.try_clone())
                    {
                        *open = Some((part.file, copy));
                    }
                    file
                }
            };
            write_at(&file, bytes, part.at)?;
            done += part.length;
        }
        let at = piece * seal::LENGTH;
        if let Seals::Theirs(all) = &self.store.seals
            && let Ok(mut all) = all.lock()
            && let Some(place) = all.get_mut(at..at + seal::LENGTH)
        {
            place.copy_from_slice(seal);
        }
        if let Ok(sealed) = self.sealed.lock()
            && let Some(file) = &*sealed
        {
            write_at(file, seal, at as u64)?;
        }
        if let Ok(mut have) = self.store.have.lock() {
            have.set(piece);
        }
        Ok(())
    }

    pub fn give_up(&self) {
        self.over.store(true, Ordering::Relaxed);
    }

    /// Notes how far it is, for the next time.
    pub fn note(&self) {
        if self.over.load(Ordering::Relaxed) {
            return;
        }
        let Some(bits) = self.store.have.lock().ok().map(|h| h.bytes().to_vec()) else { return };
        let part = self.waiting.join("state.part");
        if fs::write(&part, bits).is_ok() {
            let _ = fs::rename(part, self.waiting.join(STATE));
        }
    }

    /// Everything is there: puts it into the folder for downloads under a free name. Returns where,
    /// and what others can have from there.
    pub fn finish(&self) -> io::Result<(PathBuf, Store)> {
        let data = self.waiting.join(DATA);
        for (index, entry) in self.manifest.files.iter().enumerate() {
            if entry.size == 0 {
                self.create(index)?;
            }
            if entry.runs {
                make_run(&self.store.files[index]);
            }
            mark(&self.store.files[index]);
        }
        for dir in self.manifest.empty.iter().filter_map(|d| clean_path(d)) {
            let _ = fs::create_dir_all(data.join(dir));
        }
        for slot in [&self.write, &self.store.open] {
            if let Ok(mut slot) = slot.lock() {
                *slot = None;
            }
        }
        if let Ok(mut sealed) = self.sealed.lock() {
            *sealed = None;
        }
        let offer = &self.store.offer;
        let from = if offer.folder { data.clone() } else { self.store.files[0].clone() };
        let place = self.downloads.join(free_name(Path::new(&clean(&offer.name)), |p| self.downloads.join(p).symlink_metadata().is_ok()));
        // (On Windows a file someone is just reading, such as a virus scanner, cannot move yet.)
        let mut tries = 0;
        while let Err(e) = fs::rename(&from, &place) {
            tries += 1;
            if tries > 20 {
                return Err(e);
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        let files = if offer.folder { self.store.files.iter().filter_map(|f| f.strip_prefix(&data).ok()).map(|f| place.join(f)).collect() } else { vec![place.clone()] };
        let seals = Seals::Theirs(Mutex::new(match &self.store.seals {
            Seals::Theirs(all) => all.lock().map(|a| a.clone()).unwrap_or_default(),
            Seals::Ours(_) => Vec::new(),
        }));
        self.give_up();
        forget(&self.downloads, offer.id);
        let store = Store { offer: offer.clone(), list: self.store.list.clone(), layout: self.store.layout.clone(), files, origin: place.clone(), dates: Vec::new(), open: Mutex::default(), have: Mutex::new(Bits::full(offer.pieces())), seals };
        Ok((place, store))
    }
}

/// The name itself, or with a number behind it: `photo (2).jpg`.
fn free_name(path: &Path, mut taken: impl FnMut(&Path) -> bool) -> PathBuf {
    if !taken(path) {
        return path.into();
    }
    let stem = path.file_stem().unwrap_or_default().to_string_lossy().to_string();
    let ending = path.extension().map_or(String::new(), |e| format!(".{}", e.to_string_lossy()));
    (2..).map(|n| path.with_file_name(format!("{stem} ({n}){ending}"))).find(|p| !taken(p)).unwrap_or_else(|| path.into())
}

#[cfg(unix)]
fn make_run(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    if let Ok(meta) = fs::metadata(path) {
        let mode = meta.permissions().mode();
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(mode | (mode & 0o444) >> 2));
    }
}
#[cfg(not(unix))]
fn make_run(_: &Path) {}

/// Tells Windows that this came from somewhere else, so it asks before running it.
#[cfg(windows)]
fn mark(path: &Path) {
    let mut name = path.as_os_str().to_os_string();
    name.push(":Zone.Identifier");
    let _ = fs::write(name, "[ZoneTransfer]\r\nZoneId=3\r\n");
}
#[cfg(not(windows))]
fn mark(_: &Path) {}

/// Whether opening it would run it.
pub fn is_program(path: &Path) -> bool {
    const ENDINGS: [&str; 34] = [
        "exe", "msi", "bat", "cmd", "com", "scr", "ps1", "vbs", "vbe", "js", "jse", "wsf", "hta", "lnk", "reg", "jar", "sh", "run", "appimage", "desktop", "command", "app", "dmg", "pkg", "deb", "rpm", "py", "pl", "rb", "cpl", "url",
        "msc", "scf", "pif",
    ];
    let ending = path.extension().map_or(String::new(), |e| e.to_string_lossy().to_lowercase());
    ENDINGS.contains(&ending.as_str()) || fs::metadata(path).is_ok_and(|m| m.is_file() && runs(&m) && cfg!(unix))
}

/// Whether something can be put into this folder. Tried, since nothing else is certain.
pub fn writable(folder: &Path) -> bool {
    let trial = folder.join(format!(".sluice-{:x}", oz_net::random_u64()));
    fs::write(&trial, b"").is_ok() && fs::remove_file(&trial).is_ok()
}

/// Where downloads go unless someone chose otherwise.
pub fn downloads() -> PathBuf {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map_or_else(|| PathBuf::from("."), PathBuf::from);
    // Linux desktops keep the name of the folder in the user's language in a file.
    let named = fs::read_to_string(home.join(".config/user-dirs.dirs")).ok().and_then(|text| {
        let line = text.lines().find_map(|l| l.strip_prefix("XDG_DOWNLOAD_DIR=\"$HOME/"))?;
        Some(home.join(line.trim_end_matches('"')))
    });
    named.unwrap_or_else(|| home.join("Downloads")).join("Sluice")
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A folder of its own for a test, gone afterwards.
    pub struct Temp(pub PathBuf);
    impl Temp {
        pub fn fresh() -> Self {
            let dir = std::env::temp_dir().join(format!("sluice-test-{:x}", oz_net::random_u64()));
            fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn stays_inside(path: &Path) -> bool {
        path.components().all(|c| matches!(c, std::path::Component::Normal(_)))
    }

    fn me() -> Sharer {
        Sharer { id: 1, name: "Ada".into(), secret: [7; 32] }
    }

    fn sealed(store: &Store, piece: usize) -> Seal {
        store.seal(piece, blake3::hash(&store.read(piece).unwrap()).as_bytes()).unwrap()
    }

    #[test]
    fn nobody_on_the_way_can_change_what_was_shared() {
        let (from, to) = (Temp::fresh(), Temp::fresh());
        let file = from.0.join("letter.txt");
        fs::write(&file, b"I owe you ten").unwrap();
        let shared = share(&file, &me(), false).unwrap();
        assert!(seal::is_offer(&shared.offer));
        // It is still sealed when it comes from someone who only downloaded it.
        let arriving = Arriving::begin(&to.0, shared.offer.clone(), shared.list.clone()).unwrap();
        arriving.write(0, &shared.read(0).unwrap(), &sealed(&shared, 0)).unwrap();
        let theirs = arriving.finish().unwrap().1;
        let (key, hash) = (theirs.offer.key, *blake3::hash(b"I owe you ten").as_bytes());
        let seal = theirs.seal(0, &hash).unwrap();
        assert!(seal::is_piece(&key, 0, &hash, &seal));
        assert!(!seal::is_piece(&key, 0, blake3::hash(b"I owe you two").as_bytes(), &seal));
        assert!(!seal::is_piece(&key, 1, &hash, &seal), "nor can pieces change places");
        // Another name, another list, or somebody else's key under the same number.
        assert!(!seal::is_offer(&Offer { name: "letter.exe".into(), ..shared.offer.clone() }));
        assert!(!seal::is_offer(&Offer { list: [1; 32], ..shared.offer.clone() }));
        let eve = Signer::new(&[7; 32]).unwrap();
        let mut forged = Offer { key: eve.key(), ..shared.offer.clone() };
        forged.seal = eve.offer(&forged).to_vec();
        assert!(!seal::is_offer(&forged));
    }

    #[test]
    fn no_name_leads_out_of_the_folder() {
        for bad in ["..", "../../etc/passwd", "/etc/passwd", "C:\\Windows\\x", "a/../../b", "...", " ", "", "nul", "CON.txt", "a\0b", "x\u{202e}gpj.exe", "..\\..\\x", "~", "a:b"] {
            let name = clean(bad);
            assert!(!name.is_empty() && stays_inside(Path::new(&name)) && !name.contains(['/', '\\', ':', '\0', '\u{202e}']), "{bad:?} became {name:?}");
            if let Some(path) = clean_path(bad) {
                assert!(stays_inside(&path) && path.components().all(|c| c.as_os_str() != ".."), "{bad:?} became {path:?}");
            }
        }
        assert_eq!(clean("Straße – März 2026.jpg"), "Straße – März 2026.jpg");
        let long = clean(&("ä".repeat(300) + ".jpeg"));
        assert!(long.len() <= 200 && long.ends_with(".jpeg"));
    }

    #[test]
    fn a_folder_arrives_as_it_was() {
        let (from, to) = (Temp::fresh(), Temp::fresh());
        let dir = from.0.join("trip");
        fs::create_dir_all(dir.join("a/b")).unwrap();
        fs::create_dir_all(dir.join("nothing here")).unwrap();
        let big: Vec<u8> = (0..PIECE as usize * 2 + 77).map(|i| (i * 7 % 251) as u8).collect();
        fs::write(dir.join("a/big.bin"), &big).unwrap();
        fs::write(dir.join("a/b/empty"), b"").unwrap();
        for i in 0..50 {
            fs::write(dir.join(format!("{i}.txt")), format!("number {i}")).unwrap();
        }
        let shared = share(&dir, &me(), false).unwrap();
        assert_eq!(shared.offer.files, 52);
        let arriving = Arriving::begin(&to.0, shared.offer.clone(), shared.list.clone()).unwrap();
        for piece in (0..shared.offer.pieces()).rev() {
            arriving.write(piece, &shared.read(piece).unwrap(), &sealed(&shared, piece)).unwrap();
        }
        let (place, copy) = arriving.finish().unwrap();
        assert_eq!(place, to.0.join("trip"));
        assert_eq!(fs::read(place.join("a/big.bin")).unwrap(), big);
        assert_eq!(fs::read(place.join("a/b/empty")).unwrap(), b"");
        assert_eq!(fs::read_to_string(place.join("49.txt")).unwrap(), "number 49");
        assert!(place.join("nothing here").is_dir());
        assert!(!to.0.join(UNFINISHED).exists());
        // And can be passed on from there.
        for piece in 0..copy.offer.pieces() {
            assert_eq!(copy.read(piece).unwrap(), shared.read(piece).unwrap());
        }
    }

    #[test]
    fn a_download_goes_on_where_it_stopped_and_never_replaces_a_file() {
        let (from, to) = (Temp::fresh(), Temp::fresh());
        let file = from.0.join("film.mkv");
        fs::write(&file, vec![5u8; PIECE as usize * 3]).unwrap();
        fs::write(to.0.join("film.mkv"), b"mine").unwrap();
        let shared = share(&file, &me(), false).unwrap();
        let again = share(&file, &me(), false).unwrap();
        assert_eq!(shared.offer.id, again.offer.id, "the same file has the same number");
        {
            let arriving = Arriving::begin(&to.0, shared.offer.clone(), shared.list.clone()).unwrap();
            arriving.write(1, &shared.read(1).unwrap(), &sealed(&shared, 1)).unwrap();
            arriving.note();
        }
        assert!((unfinished(&to.0, &shared.offer).unwrap() - 1.0 / 3.0).abs() < 0.01);
        let arriving = Arriving::begin(&to.0, shared.offer.clone(), Arriving::known_list(&to.0, &shared.offer).unwrap()).unwrap();
        assert!(arriving.store.has(1) && !arriving.store.has(0));
        for piece in [0, 2] {
            arriving.write(piece, &shared.read(piece).unwrap(), &sealed(&shared, piece)).unwrap();
        }
        assert_eq!(arriving.finish().unwrap().0, to.0.join("film (2).mkv"));
        assert_eq!(fs::read(to.0.join("film.mkv")).unwrap(), b"mine");
    }

    #[test]
    fn a_file_that_changed_is_not_sent_half_old_half_new() {
        let from = Temp::fresh();
        let file = from.0.join("notes.txt");
        fs::write(&file, b"one").unwrap();
        let shared = share(&file, &me(), false).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
        fs::write(&file, b"two").unwrap();
        assert_eq!(shared.read(0).unwrap_err().to_string(), CHANGED);
        assert_ne!(share(&file, &me(), false).unwrap().offer.id, shared.offer.id);
    }

    #[test]
    fn a_wicked_list_stays_inside_and_a_wrong_one_is_refused() {
        let to = Temp::fresh();
        let manifest = Manifest { files: vec![Entry { path: "../../../evil".into(), size: 1, runs: false }, Entry { path: "/abs".into(), size: 1, runs: false }, Entry { path: "Same".into(), size: 1, runs: false }, Entry { path: "same".into(), size: 1, runs: false }], empty: vec!["../../out".into()] };
        let list = super::super::words::encode(&manifest);
        let offer = Offer { id: FileId([3; 16]), owner: 2, by: "M".into(), name: "../x".into(), size: 4, files: 4, folder: true, list: Manifest::hash(&list), thumb: vec![], at: 0, private: false, key: [0; 32], seal: vec![0; 64] };
        assert!(Arriving::begin(&to.0, offer.clone(), vec![1, 2, 3]).is_err());
        let arriving = Arriving::begin(&to.0, offer, list).unwrap();
        arriving.write(0, b"abcd", &[0; 64]).unwrap();
        let (place, _) = arriving.finish().unwrap();
        assert_eq!(place.parent(), Some(&*to.0));
        assert_eq!(fs::read_dir(&to.0).unwrap().count(), 1);
        assert!(!to.0.parent().unwrap().join("evil").exists() && !to.0.parent().unwrap().join("out").exists());
        assert_eq!((fs::read(place.join("Same")).unwrap(), fs::read(place.join("same (2)")).unwrap()), (b"c".to_vec(), b"d".to_vec()));
    }
}
