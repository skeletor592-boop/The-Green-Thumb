//! A line of text being typed.

use crate::plain::CARET;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Field {
    pub text: String,
    /// In bytes, always between two characters.
    at: usize,
    /// All of it is chosen: the next thing typed takes its place.
    pub all: bool,
    pub most: usize,
    pub lines: bool,
}

impl Field {
    pub fn new(most: usize, lines: bool) -> Self {
        Self { most, lines, ..Self::default() }
    }

    pub fn set(&mut self, text: &str) {
        self.clear();
        self.insert(text);
    }

    pub fn clear(&mut self) {
        self.text.clear();
        (self.at, self.all) = (0, false);
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    pub fn insert(&mut self, what: &str) {
        if std::mem::take(&mut self.all) {
            self.clear();
        }
        let room = self.most.saturating_sub(self.text.chars().count());
        let what: String = what.replace("\r\n", "\n").chars().map(|c| if c == '\t' || c == '\n' && !self.lines { ' ' } else { c }).filter(|c| !c.is_control() || *c == '\n').take(room).collect();
        self.text.insert_str(self.at, &what);
        self.at += what.len();
    }

    /// The place `by` characters on.
    fn step(&self, by: i32) -> usize {
        match by {
            ..0 => self.text[..self.at].chars().next_back().map_or(0, |c| self.at - c.len_utf8()),
            _ => self.text[self.at..].chars().next().map_or(self.text.len(), |c| self.at + c.len_utf8()),
        }
    }

    /// The end of the word before or after.
    fn word(&self, by: i32) -> usize {
        let (before, after) = self.text.split_at(self.at);
        if by < 0 {
            let kept = before.trim_end();
            kept.rfind(char::is_whitespace).map_or(0, |i| i + kept[i..].chars().next().map_or(1, char::len_utf8))
        } else {
            let start = after.len() - after.trim_start().len();
            after[start..].find(char::is_whitespace).map_or(self.text.len(), |i| self.at + start + i)
        }
    }

    pub fn walk(&mut self, by: i32, word: bool) {
        self.all = false;
        self.at = if word { self.word(by) } else { self.step(by) };
    }

    pub fn home(&mut self) {
        (self.at, self.all) = (0, false);
    }

    pub fn end(&mut self) {
        (self.at, self.all) = (self.text.len(), false);
    }

    /// Takes out what is between here and there.
    fn cut(&mut self, to: usize) {
        if std::mem::take(&mut self.all) {
            return self.clear();
        }
        let (from, to) = (self.at.min(to), self.at.max(to));
        self.text.replace_range(from..to, "");
        self.at = from;
    }

    pub fn erase(&mut self) {
        self.cut(self.step(-1));
    }
    pub fn erase_word(&mut self) {
        self.cut(self.word(-1));
    }
    pub fn delete(&mut self) {
        self.cut(self.step(1));
    }

    /// With the caret in it. (Its sign takes no room, so nothing moves as it blinks.)
    pub fn shown(&self, lit: bool) -> String {
        let (before, after) = self.text.split_at(self.at);
        if lit { format!("{before}{CARET}{after}") } else { self.text.clone() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typing_works_in_any_script() {
        let mut f = Field::new(20, false);
        f.insert("héllo wörld");
        f.erase();
        f.walk(-1, true);
        f.insert("ø");
        assert_eq!(f.text, "héllo øwörl");
        f.walk(-1, false);
        f.erase_word();
        assert_eq!(f.text, "øwörl");
        f.delete();
        f.delete();
        assert_eq!(f.text, "örl");
        f.walk(1, true);
        assert_eq!(f.shown(true), format!("örl{CARET}"));
        f.all = true;
        f.insert("a\nb\u{7}");
        assert_eq!(f.text, "a b");
        f.insert(&"x".repeat(99));
        assert_eq!(f.text.len(), 20);
    }

    #[test]
    fn an_empty_one_stands_everything() {
        let mut f = Field::new(5, true);
        for by in [-1, 1] {
            f.walk(by, false);
            f.walk(by, true);
        }
        f.erase();
        f.erase_word();
        f.delete();
        f.insert("a\r\nb");
        assert_eq!(f.text, "a\nb");
    }
}
