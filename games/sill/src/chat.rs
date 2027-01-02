//! What friends write to each other while they play together: the newest lines stand over the lower left corner
//! for a while, and all of the last ones while one writes oneself.

use crate::files;

/// Letters in one line: no more than goes over the wire.
pub const MOST_LETTERS: usize = 72;
/// Lines that are kept, which are also as many as are shown.
pub const MOST_LINES: usize = 7;
/// Seconds that a line is seen after it came, and that it takes to go.
const SEEN: f32 = 11.0;
const FADES: f32 = 1.0;
/// Lines that wait to be sent, if the line is broken for a while.
const MOST_WAITING: usize = 5;

/// For those with a controller in their hands, for whom letters are slow.
pub const READY: [&str; 12] = [
    "HELLO!", "YES", "NO", "THANK YOU!", "COME AND LOOK AT THIS", "WHERE ARE YOU?", "WAIT FOR ME", "THIS ONE NEEDS WATER",
    "I WATER THE PLANTS", "READY TO HARVEST", "WE NEED MORE SEEDS", "LET US GO TO BED",
];

/// Something somebody wrote.
#[derive(Clone, PartialEq, Debug)]
pub struct Line {
    pub seat: u8,
    pub name: String,
    pub text: String,
    /// Seconds since it came.
    age: f32,
}

#[derive(Clone, Default, Debug)]
pub struct Chat {
    pub lines: Vec<Line>,
    /// What is being written, if anything is.
    pub writing: Option<String>,
    /// The key that opened it was let go of: what is pressed from now on are letters.
    pub let_go: bool,
    /// Which of the ready words was last taken.
    ready: Option<usize>,
    /// Written, and not yet sent.
    waiting: Vec<String>,
}

impl Chat {
    /// Begins to write.
    pub fn open(&mut self) {
        (self.writing, self.let_go, self.ready) = (Some(String::new()), false, None);
    }

    /// Thinks better of it. False if nothing was being written.
    pub fn close(&mut self) -> bool {
        self.writing.take().is_some()
    }

    /// What was written goes to everybody, if it is anything.
    pub fn send(&mut self) {
        let text = files::tidy(&self.writing.take().unwrap_or_default(), MOST_LETTERS);
        if !text.is_empty() && self.waiting.len() < MOST_WAITING {
            self.waiting.push(text);
        }
    }

    /// Puts the next of the ready words in place of what is written, or the one before.
    pub fn take_ready(&mut self, by: i32) {
        let many = READY.len() as i32;
        let next = match self.ready {
            Some(i) => (i as i32 + by).rem_euclid(many),
            None if by < 0 => many - 1,
            None => 0,
        };
        (self.ready, self.writing) = (Some(next as usize), Some(READY[next as usize].into()));
    }

    /// What is to be sent now.
    pub fn outgoing(&mut self) -> Vec<String> {
        std::mem::take(&mut self.waiting)
    }

    /// Somebody wrote something, perhaps oneself. (It may come from anywhere, and so is made tidy again.)
    pub fn came(&mut self, seat: u8, name: &str, text: &str) -> bool {
        let text = files::tidy(text, MOST_LETTERS);
        if text.is_empty() {
            return false;
        }
        self.lines.push(Line { seat, name: name.into(), text, age: 0.0 });
        let over = self.lines.len().saturating_sub(MOST_LINES);
        self.lines.drain(..over);
        true
    }

    pub fn pass(&mut self, dt: f32) {
        for line in &mut self.lines {
            line.age += dt;
        }
    }

    /// How much of a line is to be seen.
    pub fn there(&self, line: &Line) -> f32 {
        if self.writing.is_some() { 1.0 } else { ((SEEN - line.age) / FADES).clamp(0.0, 1.0) }
    }

    /// The company is over.
    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_is_sent_once_seen_for_a_while_and_there_again_while_one_writes() {
        let mut c = Chat::default();
        c.open();
        c.send();
        assert!(c.writing.is_none() && c.outgoing().is_empty(), "nothing is not sent");
        c.open();
        c.writing = Some("  come here ".into());
        c.send();
        assert_eq!(c.outgoing(), ["COME HERE"]);
        assert!(c.outgoing().is_empty());
        for i in 0..MOST_LINES + 3 {
            assert!(c.came(1, "BEN", &format!("LINE {i}")));
        }
        assert!(!c.came(1, "BEN", " \n"));
        assert!(c.lines.len() == MOST_LINES && c.lines[0].text == "LINE 3");
        assert_eq!(c.there(&c.lines[0]), 1.0);
        c.pass(SEEN + 1.0);
        assert_eq!(c.there(&c.lines[0]), 0.0);
        c.open();
        assert_eq!(c.there(&c.lines[0]), 1.0);
        assert!(c.close() && !c.close());
    }

    #[test]
    fn the_ready_words_go_round_and_fit() {
        let mut c = Chat::default();
        c.open();
        c.take_ready(1);
        assert_eq!(c.writing.as_deref(), Some(READY[0]));
        c.take_ready(-1);
        assert_eq!(c.writing.as_deref(), Some(READY[READY.len() - 1]));
        assert!(READY.iter().all(|r| r.len() <= MOST_LETTERS && files::tidy(r, MOST_LETTERS) == *r));
    }
}
