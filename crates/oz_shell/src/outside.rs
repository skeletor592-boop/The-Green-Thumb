//! Handing things to the system: opening a file with its program, showing it in its folder, an
//! address in the browser. Never through a shell, so a strange name is only ever a name.

use std::{
    path::Path,
    process::{Command, Stdio},
};

fn start(program: &str, args: &[&std::ffi::OsStr]) -> bool {
    let mut command = Command::new(program);
    command.args(args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    match command.spawn() {
        Ok(mut child) => {
            // (Someone has to wait for it, or it stays around as a ghost.)
            std::thread::spawn(move || child.wait());
            true
        }
        Err(_) => false,
    }
}

const OPENER: &str = if cfg!(windows) {
    "explorer.exe"
} else if cfg!(target_os = "macos") {
    "open"
} else {
    "xdg-open"
};

/// Opens a file or folder with whatever the system has for it. Programs must not come here.
pub fn open(path: &Path) -> bool {
    path.is_absolute() && path.exists() && start(OPENER, &[path.as_os_str()])
}

/// Shows it in its folder.
pub fn show(path: &Path) -> bool {
    if !path.is_absolute() || !path.exists() {
        return false;
    }
    if cfg!(windows) {
        let mut select = std::ffi::OsString::from("/select,");
        select.push(path);
        return start("explorer.exe", &[&select]);
    }
    if cfg!(target_os = "macos") {
        return start("open", &["-R".as_ref(), path.as_os_str()]);
    }
    let folder = if path.is_dir() { path } else { path.parent().unwrap_or(path) };
    start(OPENER, &[folder.as_os_str()])
}

/// Opens an address of the web in the browser; one that is not `http` or `https` is refused.
pub fn browse(address: &str) -> bool {
    (address.starts_with("https://") || address.starts_with("http://")) && start(OPENER, &[address.as_ref()])
}

#[cfg(test)]
mod tests {
    #[test]
    fn what_is_not_there_is_not_opened() {
        assert!(!super::open("relative.txt".as_ref()) && !super::show("/there/is/no/such/file".as_ref()));
        assert!(!super::browse("file:///etc/passwd"));
    }
}
