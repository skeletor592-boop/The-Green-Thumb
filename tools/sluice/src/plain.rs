//! Numbers and names as people read them.

/// The sign for where one is typing; it takes no room. (Drawn in [`crate::face`].)
pub const CARET: char = '\u{E0FF}';

/// The web addresses in a text, at most a few.
pub fn links(text: &str) -> Vec<String> {
    let link = |word: &str| {
        let word = word.trim_matches(|c: char| "()<>[]\"',.;!".contains(c));
        let rest = word.strip_prefix("https://").or_else(|| word.strip_prefix("http://"))?;
        // Nothing hidden: plain letters only, and a real place behind it.
        let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
        (word.len() < 2_000 && word.bytes().all(|b| b.is_ascii_graphic()) && host.contains(|c: char| c.is_ascii_alphanumeric()) && !host.contains('@')).then(|| word.to_string())
    };
    text.split_whitespace().filter_map(link).take(3).collect()
}

pub fn size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let (mut value, mut unit) = (bytes as f64, 0);
    // (999.6 KB would be written as 1000.)
    while value >= 999.5 && unit + 1 < UNITS.len() {
        value /= 1000.0;
        unit += 1;
    }
    if unit == 0 || value >= 99.5 { format!("{value:.0} {}", UNITS[unit]) } else { format!("{value:.1} {}", UNITS[unit]) }
}

pub fn speed(bytes_per_second: f32) -> String {
    size(bytes_per_second.max(0.0) as u64) + "/s"
}

/// How long it still takes.
pub fn time(seconds: f32) -> String {
    let s = seconds.max(0.0).round() as u64;
    match s {
        0..60 => format!("{s} s"),
        60..3600 => format!("{} min {:02} s", s / 60, s % 60),
        3600..360_000 => format!("{} h {:02} min", s / 3600, s % 3600 / 60),
        _ => "days".into(),
    }
}

/// How long ago, roughly.
pub fn ago(then: u64, now: u64) -> String {
    match now.saturating_sub(then) {
        0..60 => "now".into(),
        s @ 60..3600 => format!("{} min ago", s / 60),
        s @ 3600..86_400 => format!("{} h ago", s / 3600),
        s => format!("{} d ago", s / 86_400),
    }
}

pub fn count(n: usize, one: &str, many: &str) -> String {
    if n == 1 { format!("1 {one}") } else { format!("{n} {many}") }
}

#[cfg(test)]
mod tests {
    #[test]
    fn links_are_found_and_tricks_are_not() {
        assert_eq!(super::links("see (https://example.com/a?b=1), or http://x.org."), ["https://example.com/a?b=1", "http://x.org"]);
        assert!(super::links("file:///etc/passwd javascript:alert(1) https:// https://bank.com@evil.org/ https://ex\u{202e}ample.com").is_empty());
    }

    #[test]
    fn numbers_read_well() {
        assert_eq!([0, 999, 1_000, 999_600, 12_340_000, 5_000_000_000].map(super::size), ["0 B", "999 B", "1.0 KB", "1.0 MB", "12.3 MB", "5.0 GB"]);
        assert_eq!([5.0, 65.0, 3_700.0].map(super::time), ["5 s", "1 min 05 s", "1 h 01 min"]);
        assert_eq!(super::ago(0, 7_300), "2 h ago");
    }
}
