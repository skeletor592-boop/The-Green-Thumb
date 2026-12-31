//! Looking through folders: to pick files to share, or the folder downloads go to.

use crate::{engine::disk, field::Field};
use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub path: PathBuf,
    pub name: String,
    pub folder: bool,
    pub size: u64,
}

#[derive(Clone, Debug)]
pub struct Browser {
    pub here: PathBuf,
    /// For a folder; otherwise for files to share.
    pub choosing: bool,
    pub hidden: bool,
    pub marked: Vec<PathBuf>,
    pub search: Field,
    pub trouble: Option<String>,
    pub places: Vec<(String, PathBuf)>,
    all: Vec<Entry>,
}

/// More would only be slow to look through.
const MOST: usize = 20_000;

/// Where one was last time.
static LAST: std::sync::Mutex<Option<PathBuf>> = std::sync::Mutex::new(None);

fn home() -> PathBuf {
    std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from).filter(|p| p.is_dir()).or_else(|| std::env::current_dir().ok()).unwrap_or_else(|| "/".into())
}

fn places() -> Vec<(String, PathBuf)> {
    let home = home();
    let mut all = vec![("Home".to_string(), home.clone())];
    for name in ["Desktop", "Downloads", "Documents", "Pictures", "Music", "Videos"] {
        let path = home.join(name);
        if path.is_dir() {
            all.push((name.into(), path));
        }
    }
    if cfg!(windows) {
        all.extend(('A'..='Z').map(|c| (format!("Disk {c}"), PathBuf::from(format!("{c}:\\")))).filter(|(_, p)| p.is_dir()));
    } else {
        // Sticks and other disks, where the usual systems put them.
        let user = std::env::var("USER").unwrap_or_default();
        for place in [format!("/run/media/{user}"), format!("/media/{user}"), "/media".into(), "/mnt".into(), "/Volumes".into()] {
            for disk in fs::read_dir(place).into_iter().flatten().flatten().take(12) {
                let path = disk.path();
                if path.is_dir() && !all.iter().any(|(_, p)| *p == path) && disk.file_name() != *user {
                    all.push((disk.file_name().to_string_lossy().into(), path));
                }
            }
        }
        all.push(("Everything".into(), "/".into()));
    }
    all
}

impl Browser {
    fn new(at: PathBuf, choosing: bool) -> Self {
        let mut b = Self { here: at, choosing, hidden: false, marked: Vec::new(), search: Field::new(60, false), trouble: None, places: places(), all: Vec::new() };
        b.read();
        b
    }

    pub fn to_share() -> Self {
        let last = LAST.lock().ok().and_then(|l| l.clone()).filter(|p| p.is_dir());
        Self::new(last.unwrap_or_else(home), false)
    }

    pub fn to_choose(now: &Path) -> Self {
        // (It may not have been made yet.)
        Self::new(now.ancestors().find(|p| p.is_dir()).map_or_else(home, Path::to_path_buf), true)
    }

    pub fn read(&mut self) {
        (self.all, self.trouble) = (Vec::new(), None);
        let entries = match fs::read_dir(&self.here) {
            Ok(entries) => entries,
            Err(e) => {
                self.trouble = Some(match e.kind() {
                    std::io::ErrorKind::PermissionDenied => "This folder is closed to you.".into(),
                    _ => format!("This folder cannot be read: {e}"),
                });
                return;
            }
        };
        for entry in entries.flatten().take(MOST) {
            let name = entry.file_name().to_string_lossy().into_owned();
            let Ok(about) = fs::metadata(entry.path()) else { continue };
            // (Pipes and devices would never end.)
            let fine = about.is_dir() || about.is_file();
            if fine && (self.hidden || !name.starts_with('.')) && (about.is_dir() || !self.choosing) {
                self.all.push(Entry { path: entry.path(), name: disk::clean_text(&name, 200), folder: about.is_dir(), size: about.len() });
            }
        }
        self.all.sort_by_cached_key(|e| (!e.folder, e.name.to_lowercase()));
    }

    pub fn go(&mut self, to: &Path) {
        self.here = to.into();
        self.search.clear();
        self.read();
        if let Ok(mut last) = LAST.lock().map_err(|_| ())
            && !self.choosing
        {
            *last = Some(self.here.clone());
        }
    }

    pub fn up(&mut self) {
        if let Some(parent) = self.here.parent().map(Path::to_path_buf) {
            self.go(&parent);
        }
    }

    pub fn search_empty(&self) -> bool {
        self.search.is_empty()
    }

    pub fn shown(&self) -> Vec<&Entry> {
        let words = self.search.text.to_lowercase();
        self.all.iter().filter(|e| words.is_empty() || e.name.to_lowercase().contains(&words)).collect()
    }

    pub fn is_marked(&self, path: &Path) -> bool {
        self.marked.iter().any(|m| m == path)
    }

    pub fn mark(&mut self, path: &Path) {
        if self.is_marked(path) {
            self.marked.retain(|m| m != path);
        } else {
            self.marked.push(path.into());
        }
    }

    /// Everything on show, or nothing if that is what is marked already.
    pub fn mark_all(&mut self) {
        let all: Vec<PathBuf> = self.shown().into_iter().map(|e| e.path.clone()).collect();
        if all.iter().all(|p| self.is_marked(p)) {
            self.marked.retain(|m| !all.contains(m));
        } else {
            let new: Vec<PathBuf> = all.into_iter().filter(|p| !self.is_marked(p)).collect();
            self.marked.extend(new);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folders_come_first_and_marks_last() {
        let dir = disk::tests::Temp::fresh();
        fs::create_dir(dir.0.join("zoo")).unwrap();
        for name in ["b.txt", "A.txt", ".secret"] {
            fs::write(dir.0.join(name), name).unwrap();
        }
        let names = |b: &Browser| b.shown().iter().map(|e| e.name.clone()).collect::<Vec<_>>();
        let mut b = Browser::new(dir.0.clone(), false);
        assert_eq!(names(&b), ["zoo", "A.txt", "b.txt"]);
        b.search.insert("TXT");
        b.mark_all();
        assert_eq!(b.marked.len(), 2);
        b.go(&dir.0.join("zoo"));
        assert!(b.shown().is_empty() && b.search_empty() && b.marked.len() == 2);
        b.up();
        assert_eq!(b.here, dir.0);
        b.go(&dir.0.join("nowhere"));
        assert!(b.trouble.is_some() && b.shown().is_empty());
        assert_eq!(names(&Browser::new(dir.0.clone(), true)), ["zoo"]);
        b.go("/".as_ref());
        b.up();
        assert_eq!(b.here, Path::new("/"));
    }
}
