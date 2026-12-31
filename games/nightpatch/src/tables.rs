//! The games on the games table, and darts: their rules, who moves next, and players who are
//! not people. A game is plain data and every move is checked, so the same moves make the same
//! game everywhere. What they look like is in `together`.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Four,
    Reversi,
    Draughts,
    Chess,
    LastCard,
    Pairs,
    Dice,
    Darts,
}

impl Kind {
    pub const TABLE: [Kind; 7] = [Kind::Chess, Kind::Draughts, Kind::Reversi, Kind::Four, Kind::LastCard, Kind::Pairs, Kind::Dice];
    pub fn name(self) -> &'static str {
        ["FOUR IN A ROW", "TURN THEM OVER", "DRAUGHTS", "CHESS", "LAST CARD", "PAIRS", "TEN DICE NIGHTS", "DARTS"][self as usize]
    }
    pub fn rules(self) -> &'static str {
        [
            "DROP A DISC. FOUR IN A LINE WINS", "CLOSE THEM IN AND THEY ARE YOURS", "JUMP THEM ALL. A JUMP IS A MUST", "MATE THE KING",
            "SAME SUIT OR SAME NUMBER. 2: TAKE TWO, 8: ANY SUIT, ACE: SKIP", "FIND TWO ALIKE AND GO AGAIN", "ROLL, OR KEEP WHAT YOU HAVE. A ONE LOSES IT. FIRST TO 100", "301 DOWN TO NOTHING, THREE DARTS A TURN",
        ][self as usize]
    }
    /// How many can play.
    pub fn most(self) -> u8 {
        if matches!(self, Kind::Four | Kind::Reversi | Kind::Draughts | Kind::Chess) { 2 } else { 6 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Move {
    New { kind: Kind, players: u8, seed: u32 },
    /// On a square, in a column, a card on the table.
    Put(u8),
    Step { from: u8, to: u8 },
    /// A card from the hand, by its place there; and the suit to go on in, for an eight.
    Card(u8, u8),
    Draw,
    Roll,
    Keep,
    /// In thousandths of the board's half width, from its middle, y up.
    Throw(i16, i16),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Game {
    pub kind: Kind,
    pub players: u8,
    pub turn: u8,
    /// Who won; `players` is nobody.
    pub over: Option<u8>,
    /// Squares to show: what moved last.
    pub last: Vec<u8>,
    /// Boards: who has each square; chess: which piece, minus for the second player.
    pub board: Vec<i8>,
    /// Cards on the table or in the pack; 0 to 51, four suits of thirteen, ace first.
    pub pack: Vec<u8>,
    pub pile: Vec<u8>,
    pub hands: Vec<Vec<u8>>,
    /// Points, pairs won, or what is left to throw.
    pub points: Vec<i32>,
    /// Games won.
    pub wins: Vec<u8>,
    /// Draughts: the piece that goes on jumping. Cards: the suit now. Chess: who may still castle.
    pub mark: u8,
    /// Chess: where a pawn just ran past. Cards: how many must be taken. Darts: how many thrown.
    pub count: u8,
    /// Dice: this turn's, and the last roll. Darts: what this turn began with.
    pub pot: i32,
    pub rolled: u8,
    pub darts: Vec<(i16, i16)>,
    seed: u32,
}

const NONE: u8 = 255;

impl Default for Game {
    fn default() -> Self {
        Self::start(Kind::Chess, 2, 7, vec![])
    }
}

fn next(seed: &mut u32) -> u32 {
    *seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    let x = *seed;
    (x >> 16) ^ x.wrapping_mul(0x9e37_79b1)
}

const DIAG: [(i8, i8); 4] = [(1, 1), (-1, 1), (1, -1), (-1, -1)];
const ALL: [(i8, i8); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)];
const KNIGHT: [(i8, i8); 8] = [(1, 2), (2, 1), (-1, 2), (-2, 1), (1, -2), (2, -1), (-1, -2), (-2, -1)];

fn go(at: u8, d: (i8, i8)) -> Option<u8> {
    let (x, y) = (at as i8 % 8 + d.0, at as i8 / 8 + d.1);
    ((0..8).contains(&x) && (0..8).contains(&y)).then_some((y * 8 + x) as u8)
}

impl Game {
    pub fn darts() -> Self {
        Self::start(Kind::Darts, 2, 11, vec![])
    }

    pub fn start(kind: Kind, players: u8, seed: u32, wins: Vec<u8>) -> Self {
        let players = players.clamp(2, kind.most());
        let mut g = Self {
            kind, players, turn: 0, over: None, last: vec![], board: vec![], pack: vec![], pile: vec![], hands: vec![], points: vec![0; players as usize], wins, mark: NONE, count: 0, pot: 0, rolled: 0, darts: vec![], seed,
        };
        g.wins.resize(players as usize, 0);
        let mut shuffled = |mut all: Vec<u8>| {
            for n in (1..all.len()).rev() {
                all.swap(n, next(&mut g.seed) as usize % (n + 1));
            }
            all
        };
        match kind {
            Kind::Four => g.board = vec![0; 42],
            Kind::Reversi => {
                g.board = vec![0; 64];
                (g.board[27], g.board[36], g.board[28], g.board[35]) = (2, 2, 1, 1);
            }
            Kind::Draughts => g.board = (0..64).map(|n| if (n % 8 + n / 8) % 2 == 0 { 0 } else if n < 24 { 1 } else if n >= 40 { -1 } else { 0 }).collect(),
            Kind::Chess => {
                g.board = vec![0; 64];
                for (x, p) in [4, 2, 3, 5, 6, 3, 2, 4].into_iter().enumerate() {
                    (g.board[x], g.board[8 + x], g.board[48 + x], g.board[56 + x]) = (p, 1, -1, -p);
                }
                (g.mark, g.count) = (15, NONE);
            }
            Kind::LastCard => {
                g.pack = shuffled((0..52).collect());
                g.hands = (0..players).map(|_| { let mut h = g.pack.split_off(g.pack.len() - 6); h.sort_unstable(); h }).collect();
                // (No trick card to begin with.)
                let n = g.pack.iter().rposition(|c| ![0, 1, 7].contains(&(c % 13))).unwrap_or(0);
                let first = g.pack.remove(n);
                g.mark = first / 13;
                g.pile = vec![first];
            }
            Kind::Pairs => {
                let faces = shuffled((0..52).collect());
                g.pack = shuffled(faces[..12].iter().flat_map(|f| [*f, *f]).collect());
                g.board = vec![0; 24];
            }
            Kind::Dice => {}
            Kind::Darts => {
                g.points = vec![301; players as usize];
                g.pot = 301;
            }
        }
        g
    }

    /// From outside: is it a game at all?
    pub fn fixed(self) -> Option<Self> {
        let n = self.players as usize;
        let size = match self.kind { Kind::Four => 42, Kind::Pairs => 24, Kind::Reversi | Kind::Draughts | Kind::Chess => 64, _ => 0 };
        let cards = self.pack.iter().chain(&self.pile).chain(self.hands.iter().flatten()).all(|c| *c < 52);
        let fits = match self.kind { Kind::LastCard => self.hands.len() == n && !self.pile.is_empty() && self.mark < 4, Kind::Pairs => self.pack.len() == 24, _ => true };
        ((2..=self.kind.most()).contains(&self.players) && self.turn < self.players && self.board.len() == size && self.points.len() == n && self.wins.len() == n && cards && fits && self.last.len() <= 8 && self.darts.len() <= 3 && self.over.is_none_or(|o| o <= self.players)).then_some(self)
    }

    /// Does it, or says no and changes nothing.
    pub fn play(&mut self, seat: usize, m: Move) -> bool {
        if let Move::New { kind, players, seed } = m {
            if (kind == Kind::Darts) != (self.kind == Kind::Darts) {
                return false;
            }
            let wins = if kind == self.kind && players == self.players { self.wins.clone() } else { vec![] };
            *self = Self::start(kind, players, seed, wins);
            return true;
        }
        if self.over.is_some() || seat != self.turn as usize || !self.legal(m) {
            return false;
        }
        self.do_it(m);
        if let Some(w) = self.over.and_then(|w| self.wins.get_mut(w as usize)) {
            *w = w.saturating_add(1);
        }
        true
    }

    fn legal(&self, m: Move) -> bool {
        match m {
            Move::Throw(x, y) => self.kind == Kind::Darts && x.abs() <= 1400 && y.abs() <= 1400,
            Move::Card(n, suit) => self.kind == Kind::LastCard && suit < 4 && self.hands[self.turn as usize].get(n as usize).is_some_and(|c| self.goes(*c)),
            _ => self.moves().contains(&m),
        }
    }

    /// Whether a card may be put down now.
    pub fn goes(&self, card: u8) -> bool {
        let top = self.pile.last().copied().unwrap_or(0);
        if self.count > 0 { card % 13 == 1 } else { card % 13 == 7 || card / 13 == self.mark || card % 13 == top % 13 }
    }

    /// Everything the one whose turn it is can do.
    pub fn moves(&self) -> Vec<Move> {
        let me = self.turn as i8 + 1;
        match self.kind {
            Kind::Four => [3u8, 2, 4, 1, 5, 0, 6].into_iter().filter(|x| self.board[35 + *x as usize] == 0).map(Move::Put).collect(),
            Kind::Reversi => (0..64).filter(|n| self.board[*n as usize] == 0 && !self.caught(*n, me).is_empty()).map(Move::Put).collect(),
            Kind::Draughts => self.draughts(),
            Kind::Chess => self.chess().into_iter().filter(|(a, b)| {
                let mut next = self.clone();
                next.shift(*a, *b);
                !next.in_check(self.turn)
            }).map(|(from, to)| Move::Step { from, to }).collect(),
            Kind::LastCard => {
                let mut all: Vec<Move> = self.hands[self.turn as usize].iter().enumerate().filter(|c| self.goes(*c.1)).map(|(n, c)| Move::Card(n as u8, c / 13)).collect();
                all.push(Move::Draw);
                all
            }
            // (Two that are up and not alike lie there until the next one turns a card.)
            Kind::Pairs => (0..24).filter(|n| self.board[*n as usize] == 0 && (self.last.len() == 2 || !self.last.contains(n))).map(Move::Put).collect(),
            Kind::Dice => if self.pot > 0 { vec![Move::Roll, Move::Keep] } else { vec![Move::Roll] },
            Kind::Darts => vec![],
        }
    }

    fn caught(&self, at: u8, me: i8) -> Vec<u8> {
        let mut all = Vec::new();
        for d in ALL {
            let mut line = Vec::new();
            let mut p = go(at, d);
            while let Some(q) = p {
                match self.board[q as usize] {
                    0 => break,
                    v if v == me => {
                        all.append(&mut line);
                        break;
                    }
                    _ => line.push(q),
                }
                p = go(q, d);
            }
        }
        all
    }

    fn draughts(&self) -> Vec<Move> {
        let me = if self.turn == 0 { 1i8 } else { -1 };
        let (mut steps, mut jumps) = (Vec::new(), Vec::new());
        for from in 0..64u8 {
            let p = self.board[from as usize];
            if p * me <= 0 || (self.mark != NONE && self.mark != from) {
                continue;
            }
            for d in DIAG.iter().filter(|d| p.abs() == 2 || d.1 == me) {
                let Some(to) = go(from, *d) else { continue };
                let there = self.board[to as usize];
                if there == 0 {
                    steps.push(Move::Step { from, to });
                } else if there * me < 0 && let Some(to) = go(to, *d) && self.board[to as usize] == 0 {
                    jumps.push(Move::Step { from, to });
                }
            }
        }
        if !jumps.is_empty() { jumps } else if self.mark != NONE { vec![] } else { steps }
    }

    /// Where pieces can go, not minding the king.
    fn chess(&self) -> Vec<(u8, u8)> {
        let me = if self.turn == 0 { 1i8 } else { -1 };
        let mut all = Vec::with_capacity(48);
        for from in 0..64u8 {
            let p = self.board[from as usize] * me;
            if p <= 0 {
                continue;
            }
            let mut slide = |dirs: &[(i8, i8)], far: usize| {
                for d in dirs {
                    let mut at = from;
                    for _ in 0..far {
                        let Some(to) = go(at, *d) else { break };
                        let there = self.board[to as usize] * me;
                        if there <= 0 {
                            all.push((from, to));
                        }
                        if there != 0 {
                            break;
                        }
                        at = to;
                    }
                }
            };
            match p {
                2 => slide(&KNIGHT, 1),
                3 => slide(&DIAG, 7),
                4 => slide(&ALL[..4], 7),
                5 => slide(&ALL, 7),
                6 => {
                    slide(&ALL, 1);
                    let home = if self.turn == 0 { 4 } else { 60 };
                    let bits = self.mark >> (self.turn * 2);
                    if from == home && !self.hit(home, self.turn) {
                        let free = |n: &[u8]| n.iter().all(|n| self.board[*n as usize] == 0);
                        if bits & 1 != 0 && free(&[home + 1, home + 2]) && !self.hit(home + 1, self.turn) {
                            all.push((home, home + 2));
                        }
                        if bits & 2 != 0 && free(&[home - 1, home - 2, home - 3]) && !self.hit(home - 1, self.turn) {
                            all.push((home, home - 2));
                        }
                    }
                }
                _ => {
                    if let Some(to) = go(from, (0, me)).filter(|t| self.board[*t as usize] == 0) {
                        all.push((from, to));
                        let start = if self.turn == 0 { 1 } else { 6 };
                        if from / 8 == start && let Some(to) = go(to, (0, me)).filter(|t| self.board[*t as usize] == 0) {
                            all.push((from, to));
                        }
                    }
                    for x in [-1, 1] {
                        if let Some(to) = go(from, (x, me)).filter(|t| self.board[*t as usize] * me < 0 || *t == self.count) {
                            all.push((from, to));
                        }
                    }
                }
            }
        }
        all
    }

    /// Whether the other side reaches a square of `side`'s.
    fn hit(&self, at: u8, side: u8) -> bool {
        let me = if side == 0 { 1i8 } else { -1 };
        let is = |to: u8, kinds: &[i8]| kinds.contains(&(self.board[to as usize] * -me));
        KNIGHT.iter().any(|d| go(at, *d).is_some_and(|t| is(t, &[2])))
            || ALL.iter().any(|d| go(at, *d).is_some_and(|t| is(t, &[6])))
            || [-1, 1].iter().any(|x| go(at, (*x, me)).is_some_and(|t| is(t, &[1])))
            || ALL.iter().enumerate().any(|(n, d)| {
                let mut at = at;
                while let Some(to) = go(at, *d) {
                    if self.board[to as usize] != 0 {
                        return is(to, if n < 4 { &[4, 5] } else { &[3, 5] });
                    }
                    at = to;
                }
                false
            })
    }

    pub fn in_check(&self, side: u8) -> bool {
        let king = if side == 0 { 6 } else { -6 };
        self.board.iter().position(|p| *p == king).is_none_or(|at| self.hit(at as u8, side))
    }

    /// Moves a chess piece, and whatever goes with that.
    fn shift(&mut self, from: u8, to: u8) {
        let p = self.board[from as usize];
        let past = std::mem::replace(&mut self.count, NONE);
        self.board[from as usize] = 0;
        self.board[to as usize] = p;
        if p.abs() == 1 {
            if to == past {
                self.board[(from / 8 * 8 + to % 8) as usize] = 0;
            }
            if from.abs_diff(to) == 16 {
                self.count = from.midpoint(to);
            }
            if to / 8 == 0 || to / 8 == 7 {
                self.board[to as usize] = p * 5;
            }
        }
        if p.abs() == 6 && from.abs_diff(to) == 2 {
            let (a, b) = if to > from { (to + 1, to - 1) } else { (to - 2, to + 1) };
            self.board.swap(a as usize, b as usize);
        }
        for (at, bits) in [(4, 3), (60, 12), (7, 1), (0, 2), (63, 4), (56, 8)] {
            if from == at || to == at {
                self.mark &= !bits;
            }
        }
    }

    fn pass_on(&mut self) {
        self.turn = (self.turn + 1) % self.players;
    }

    fn do_it(&mut self, m: Move) {
        let me = self.turn as i8 + 1;
        let nobody = self.players;
        match (self.kind, m) {
            (Kind::Four, Move::Put(x)) => {
                let at = (0..6).map(|y| y * 7 + x as usize).find(|n| self.board[*n] == 0).unwrap_or(0);
                self.board[at] = me;
                self.last = vec![at as u8];
                let b = &self.board;
                let line = |n: usize, dx: i32, dy: i32| -> Option<Vec<u8>> {
                    (0..4).map(|k| { let (x, y) = (n as i32 % 7 + dx * k, n as i32 / 7 + dy * k); ((0..7).contains(&x) && (0..6).contains(&y) && b[(y * 7 + x) as usize] == me).then_some((y * 7 + x) as u8) }).collect()
                };
                if let Some(four) = (0..42).flat_map(|n| [(1, 0), (0, 1), (1, 1), (-1, 1)].map(|d| (n, d))).find_map(|(n, d)| line(n, d.0, d.1)) {
                    self.last = four;
                    self.over = Some(self.turn);
                } else if self.board.iter().all(|v| *v != 0) {
                    self.over = Some(nobody);
                }
                self.pass_on();
            }
            (Kind::Reversi, Move::Put(n)) => {
                for c in self.caught(n, me) {
                    self.board[c as usize] = me;
                }
                self.board[n as usize] = me;
                self.last = vec![n];
                self.points = [1, 2].map(|w| self.board.iter().filter(|v| **v == w).count() as i32).into();
                self.pass_on();
                if self.moves().is_empty() {
                    self.pass_on();
                    if self.moves().is_empty() {
                        self.over = Some(match self.points[0].cmp(&self.points[1]) { std::cmp::Ordering::Greater => 0, std::cmp::Ordering::Less => 1, _ => nobody });
                    }
                }
            }
            (Kind::Draughts, Move::Step { from, to }) => {
                let p = std::mem::take(&mut self.board[from as usize]);
                self.board[to as usize] = p;
                self.last = vec![from, to];
                let jumped = from.abs_diff(to) > 9;
                let crown = p.abs() == 1 && (to / 8 == if self.turn == 0 { 7 } else { 0 });
                if crown {
                    self.board[to as usize] = p * 2;
                }
                self.mark = NONE;
                if jumped {
                    self.board[from.midpoint(to) as usize] = 0;
                    self.mark = to;
                    if !crown && self.draughts().iter().any(|_| true) {
                        return;
                    }
                    self.mark = NONE;
                }
                self.pass_on();
                self.points = [1i8, -1].map(|s| self.board.iter().filter(|v| **v * s > 0).count() as i32).into();
                // (Forty moves with nobody taken: enough.)
                self.count = if jumped { 0 } else { self.count + 1 };
                if self.moves().is_empty() {
                    self.over = Some(1 - self.turn);
                } else if self.count > 80 {
                    self.over = Some(nobody);
                }
            }
            (Kind::Chess, Move::Step { from, to }) => {
                let quiet = self.board[to as usize] == 0 && self.board[from as usize].abs() != 1;
                self.shift(from, to);
                self.last = vec![from, to];
                self.pass_on();
                self.pot = if quiet { self.pot + 1 } else { 0 };
                if self.moves().is_empty() {
                    self.over = Some(if self.in_check(self.turn) { 1 - self.turn } else { nobody });
                } else if self.pot >= 100 || self.board.iter().filter(|p| **p != 0).count() <= 2 {
                    self.over = Some(nobody);
                }
            }
            (Kind::LastCard, Move::Card(n, suit)) => {
                let c = self.hands[self.turn as usize].remove(n as usize);
                self.pile.push(c);
                self.mark = if c % 13 == 7 { suit } else { c / 13 };
                if c % 13 == 1 {
                    self.count += 2;
                }
                if self.hands[self.turn as usize].is_empty() {
                    self.over = Some(self.turn);
                    return;
                }
                self.pass_on();
                if c.is_multiple_of(13) {
                    self.pass_on();
                }
            }
            (Kind::LastCard, Move::Draw) => {
                for _ in 0..self.count.max(1) {
                    if self.pack.is_empty() && self.pile.len() > 1 {
                        let top = self.pile.split_off(self.pile.len() - 1);
                        self.pack = std::mem::replace(&mut self.pile, top);
                        for n in (1..self.pack.len()).rev() {
                            let k = next(&mut self.seed) as usize % (n + 1);
                            self.pack.swap(n, k);
                        }
                    }
                    if let Some(c) = self.pack.pop() {
                        let h = &mut self.hands[self.turn as usize];
                        h.push(c);
                        h.sort_unstable();
                    }
                }
                self.count = 0;
                self.pass_on();
            }
            (Kind::Pairs, Move::Put(n)) => {
                if self.last.len() == 2 {
                    self.last.clear();
                }
                self.last.push(n);
                // Seen once: players who are not people remember it, mostly.
                self.mark = self.mark.wrapping_add(1);
                if !self.pile.contains(&n) {
                    self.pile.push(n);
                }
                if let [a, b] = self.last[..] {
                    if self.pack[a as usize] == self.pack[b as usize] {
                        (self.board[a as usize], self.board[b as usize]) = (me, me);
                        self.points[self.turn as usize] += 1;
                        self.last.clear();
                        if self.board.iter().all(|v| *v != 0) {
                            let best = self.points.iter().max().copied().unwrap_or(0);
                            let first: Vec<usize> = (0..self.points.len()).filter(|n| self.points[*n] == best).collect();
                            self.over = Some(if first.len() == 1 { first[0] as u8 } else { nobody });
                        }
                    } else {
                        self.pass_on();
                    }
                }
            }
            (Kind::Dice, Move::Roll) => {
                self.rolled = (next(&mut self.seed) % 6) as u8 + 1;
                if self.rolled == 1 {
                    self.pot = 0;
                    self.pass_on();
                } else {
                    self.pot += self.rolled as i32;
                }
            }
            (Kind::Dice, Move::Keep) => {
                let t = self.turn as usize;
                self.points[t] += std::mem::take(&mut self.pot);
                if self.points[t] >= 100 { self.over = Some(self.turn) } else { self.pass_on() }
            }
            (Kind::Darts, Move::Throw(x, y)) => {
                let t = self.turn as usize;
                if self.darts.len() == 3 || self.count == 0 {
                    self.darts.clear();
                    self.pot = self.points[t];
                }
                self.darts.push((x, y));
                self.count += 1;
                let left = self.points[t] - ring(x, y).0;
                if left == 0 {
                    self.points[t] = 0;
                    self.over = Some(self.turn);
                } else if left < 0 {
                    // Too much: the turn counts for nothing.
                    self.points[t] = self.pot;
                    self.count = 0;
                    self.pass_on();
                } else {
                    self.points[t] = left;
                    if self.count == 3 {
                        self.count = 0;
                        self.pass_on();
                    }
                }
            }
            _ => {}
        }
    }

    // ---- Players who are not people --------------------------------------------------------

    /// How good it looks for `side` on a board.
    fn worth(&self, side: u8) -> i32 {
        if let Some(w) = self.over {
            return if w == side { 100_000 } else if w < self.players { -100_000 } else { 0 };
        }
        let sum: i32 = match self.kind {
            Kind::Four => {
                // Lines of four that are still open, by how full they are.
                let mut sum = 0;
                for n in 0..42i32 {
                    for (dx, dy) in [(1, 0), (0, 1), (1, 1), (-1, 1)] {
                        let (x, y) = (n % 7, n / 7);
                        if !(0..7).contains(&(x + dx * 3)) || y + dy * 3 > 5 {
                            continue;
                        }
                        let v: [i8; 4] = std::array::from_fn(|k| self.board[((y + dy * k as i32) * 7 + x + dx * k as i32) as usize]);
                        let (a, b) = (v.iter().filter(|v| **v == 1).count(), v.iter().filter(|v| **v == 2).count());
                        if b == 0 { sum += [0, 1, 6, 30, 0][a] }
                        if a == 0 { sum -= [0, 1, 6, 30, 0][b] }
                    }
                }
                sum
            }
            Kind::Reversi => {
                let place = |n: usize| { let (x, y) = ((n % 8).min(7 - n % 8), (n / 8).min(7 - n / 8)); match (x.min(y), x.max(y)) { (0, 0) => 60, (0, 1) => -15, (1, 1) => -30, (0, _) => 6, _ => 1 } };
                self.board.iter().enumerate().map(|(n, v)| match v { 1 => place(n), 2 => -place(n), _ => 0 }).sum()
            }
            Kind::Draughts => self.board.iter().enumerate().map(|(n, v)| *v as i32 * 100 + match v { 1 => n as i32 / 8 * 3, -1 => n as i32 / 8 * 3 - 21, _ => 0 }).sum(),
            _ => self.board.iter().enumerate().map(|(n, v)| {
                let mid = 6 - (n as i32 % 8 * 2 - 7).abs().max((n as i32 / 8 * 2 - 7).abs());
                let up = if *v > 0 { n as i32 / 8 } else { 7 - n as i32 / 8 };
                v.signum() as i32 * match v.abs() { 1 => 100 + up * 4 + mid * 2, 2 => 320 + mid * 6, 3 => 330 + mid * 4, 4 => 500, 5 => 900 + mid, 6 => -mid * 6, _ => 0 }
            }).sum(),
        };
        if side == 0 { sum } else { -sum }
    }

    fn think(&self, side: u8, deep: u8, mut low: i32, mut high: i32) -> i32 {
        if deep == 0 || self.over.is_some() {
            return self.worth(side) + if self.over == Some(side) { deep as i32 } else { 0 };
        }
        let mine = self.turn == side;
        let mut best = if mine { i32::MIN } else { i32::MAX };
        for m in self.sorted() {
            let mut g = self.clone();
            g.do_it(m);
            let v = g.think(side, deep - 1, low, high);
            if mine {
                best = best.max(v);
                low = low.max(v);
            } else {
                best = best.min(v);
                high = high.min(v);
            }
            if low >= high {
                break;
            }
        }
        best
    }

    /// What takes something first: most of the rest need not be looked at then.
    fn sorted(&self) -> Vec<Move> {
        let mut all = self.moves();
        if self.kind == Kind::Chess {
            all.sort_by_key(|m| if let Move::Step { to, .. } = m { -(self.board[*to as usize].abs() as i32) } else { 0 });
        }
        all
    }

    /// What a player who is not a person does now.
    pub fn bot(&self) -> Option<Move> {
        if self.over.is_some() {
            return None;
        }
        let mut seed = self.seed ^ self.board.iter().fold(self.points.iter().sum::<i32>() as u32 + self.pile.len() as u32 * 77 + self.darts.len() as u32 * 7, |a, v| a.wrapping_mul(31).wrapping_add(*v as u32)) ^ (self.turn as u32) << 9;
        next(&mut seed);
        match self.kind {
            Kind::LastCard => {
                let hand = &self.hands[self.turn as usize];
                let much = (0..4u8).max_by_key(|s| hand.iter().filter(|c| *c / 13 == *s).count()).unwrap_or(0);
                let best = hand.iter().enumerate().filter(|c| self.goes(*c.1)).max_by_key(|(_, c)| match *c % 13 { 7 => 0, 1 => 3, 0 => 2, _ => 1 });
                Some(best.map_or(Move::Draw, |(n, _)| Move::Card(n as u8, much)))
            }
            Kind::Pairs => {
                let free = |n: &u8| self.board[*n as usize] == 0;
                let known: Vec<u8> = self.pile.iter().copied().filter(free).filter(|n| (n.wrapping_mul(37) ^ (self.seed >> 8) as u8) % 10 < 7).collect();
                let all: Vec<u8> = self.moves().into_iter().filter_map(|m| if let Move::Put(n) = m { Some(n) } else { None }).collect();
                let any = || all.get(next(&mut seed.clone()) as usize % all.len().max(1)).copied();
                let same = |a: u8, b: u8| a != b && self.pack[a as usize] == self.pack[b as usize];
                match self.last[..] {
                    [up] => known.iter().copied().find(|n| same(*n, up)).or_else(any),
                    _ => known.iter().copied().find(|a| known.iter().any(|b| same(*a, *b))).or_else(|| all.iter().copied().find(|n| !self.pile.contains(n))).or_else(any),
                }.map(Move::Put)
            }
            Kind::Dice => Some(if self.pot >= 20 || self.pot + self.points[self.turn as usize] >= 100 { Move::Keep } else { Move::Roll }),
            Kind::Darts => {
                let left = self.points[self.turn as usize];
                let aim = if left > 60 { spot(20, 0.6) } else if left <= 20 { spot(left as u8, 0.8) } else if left <= 40 && left % 2 == 0 { spot(left as u8 / 2, 0.975) } else { spot((left - 20).clamp(1, 20) as u8, 0.8) };
                let mut off = || ((next(&mut seed) % 1000 + next(&mut seed) % 1000) as f32 / 1000.0 - 1.0) * 170.0;
                let (a, b) = (off(), off());
                Some(Move::Throw((aim.0 * 1000.0 + a) as i16, (aim.1 * 1000.0 + b) as i16))
            }
            _ => {
                let deep = match self.kind { Kind::Four => 5, Kind::Reversi => 3, Kind::Draughts => 5, _ => 2 };
                let mut best: Option<(i32, Move)> = None;
                for m in self.sorted() {
                    let mut g = self.clone();
                    g.do_it(m);
                    // (A little chance, so no two games are the same.)
                    let v = g.think(self.turn, deep, i32::MIN + 1, i32::MAX - 1) + (next(&mut seed) % 5) as i32;
                    if best.is_none_or(|b| v > b.0) {
                        best = Some((v, m));
                    }
                }
                best.map(|b| b.1)
            }
        }
    }
}

/// The numbers round a dartboard from the top, clockwise.
pub const AROUND: [u8; 20] = [20, 1, 18, 4, 13, 6, 10, 15, 2, 17, 3, 19, 7, 16, 8, 11, 14, 9, 12, 5];
/// Where the rings end: the bull, the ring round it, the treble's two, the double's two.
pub const RINGS: [f32; 6] = [0.037, 0.094, 0.582, 0.629, 0.953, 1.0];

/// What a dart is worth, and how that is said.
pub fn ring(x: i16, y: i16) -> (i32, String) {
    let (x, y) = (x as f32 / 1000.0, y as f32 / 1000.0);
    let r = x.hypot(y);
    let part = (x.atan2(y) / std::f32::consts::TAU * 20.0 + 0.5).rem_euclid(20.0) as usize % 20;
    let n = AROUND[part] as i32;
    match RINGS.iter().position(|e| r <= *e) {
        Some(0) => (50, "BULL".into()),
        Some(1) => (25, "25".into()),
        Some(3) => (n * 3, format!("TREBLE {n}")),
        Some(5) => (n * 2, format!("DOUBLE {n}")),
        Some(_) => (n, format!("{n}")),
        None => (0, "MISSED".into()),
    }
}

fn spot(n: u8, r: f32) -> (f32, f32) {
    let a = AROUND.iter().position(|v| *v == n).unwrap_or(0) as f32 / 20.0 * std::f32::consts::TAU;
    (a.sin() * r, a.cos() * r)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn finish(kind: Kind, players: u8, seed: u32) -> (Game, usize) {
        let mut g = if kind == Kind::Darts { Game::darts() } else { Game::default() };
        assert!(g.play(0, Move::New { kind, players, seed }));
        for n in 0..1500 {
            let Some(m) = g.bot() else { return (g, n) };
            let was = g.clone();
            assert!(!g.play((g.turn as usize + 1) % g.players as usize, m), "{kind:?}: out of turn");
            assert_eq!(g, was);
            assert!(g.play(g.turn as usize, m), "{kind:?}: {m:?} is not allowed: {g:?}");
            assert!(g.clone().fixed().is_some(), "{kind:?}: {g:?}");
        }
        panic!("{kind:?} never ends: {:?}", g.points);
    }

    #[test]
    fn every_game_comes_to_an_end() {
        for kind in Kind::TABLE.into_iter().chain([Kind::Darts]) {
            for seed in [1, 99] {
                let (g, n) = finish(kind, kind.most().min(4), seed);
                assert!(g.over.is_some() && n > 6, "{kind:?} {n}");
                assert!(g.moves().len() < 300);
            }
        }
    }

    #[test]
    fn chess_goes_by_the_book() {
        let mut g = Game::default();
        assert_eq!(g.moves().len(), 20);
        let sq = |s: &str| { let b = s.as_bytes(); (b[1] - b'1') * 8 + b[0] - b'a' };
        let go = |g: &mut Game, m: &str| g.play(g.turn as usize, Move::Step { from: sq(&m[..2]), to: sq(&m[2..]) });
        // Three leaps and a mate; and nobody moves twice or through others.
        assert!(!go(&mut g, "e2e5") && !go(&mut g, "a1a3") && !go(&mut g, "e7e5"));
        for m in ["f2f3", "e7e5", "g2g4", "d8h4"] { assert!(go(&mut g, m), "{m}") }
        assert_eq!((g.over, g.wins[1]), (Some(1), 1));
        // Castling, and a pawn taken as it runs past.
        let mut g = Game::default();
        for m in ["e2e4", "a7a6", "e4e5", "d7d5", "e5d6", "a6a5", "g1f3", "a5a4", "f1e2", "a4a3", "e1g1"] { assert!(go(&mut g, m), "{m}") }
        assert_eq!((g.board[35], g.board[43], g.board[5], g.board[6]), (0, 1, 4, 6));
        // It sees a mate in one.
        let mut g = Game::default();
        for m in ["f2f3", "e7e5", "g2g4"] { assert!(go(&mut g, m)) }
        assert_eq!(g.bot(), Some(Move::Step { from: sq("d8"), to: sq("h4") }));
    }

    #[test]
    fn darts_count() {
        assert_eq!(ring(0, 0).0, 50);
        assert_eq!(ring(0, 600).0, 60);
        assert_eq!(ring(0, 980).0, 40);
        assert_eq!(ring(700, 0).0, 6);
        assert_eq!(ring(0, -700).0, 3);
        assert_eq!(ring(900, 900).0, 0);
    }
}
