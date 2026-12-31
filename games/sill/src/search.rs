//! The field that is searched by, in the bag, at the computer, in the storage room and in the encyclopedia.

/// Letters that can be looked for: more than any name needs.
pub const MOST_LETTERS: usize = 20;

/// What is looked for.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Search {
    pub find: String,
    /// Letters go into it.
    pub typing: bool,
}

impl Search {
    /// Whether what is shown is what was found.
    pub fn on(&self) -> bool {
        !self.find.trim().is_empty()
    }

    /// Ends it. False if nothing was looked for.
    pub fn stop(&mut self) -> bool {
        let was = self.typing || !self.find.is_empty();
        *self = Self::default();
        was
    }

    /// Whether every word that is looked for stands somewhere in what is known of a thing.
    pub fn fits(&self, known: &[&str]) -> bool {
        self.find.split_whitespace().all(|word| known.iter().any(|k| k.contains(word)))
    }

    /// What stands in the field. The key is what opens it.
    pub fn says(&self, key: &str) -> String {
        match (self.typing, self.find.is_empty()) {
            (true, _) => format!("{}_", self.find),
            (_, true) => format!("SEARCH [{key}]"),
            _ => self.find.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_word_counts_wherever_it_stands() {
        let look = |find: &str| Search { find: find.into(), typing: false };
        let known = ["LEMON SEEDS", "TREES"];
        assert!(look("LEM").fits(&known) && look(" TREE  LEMON ").fits(&known) && !look("LEMON HERB").fits(&known));
        assert!(!look("  ").on() && !look("").stop() && look(" ").stop());
        assert_eq!((look("").says("F"), look("A").says("F")), ("SEARCH [F]".into(), "A".into()));
    }
}
