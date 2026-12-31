//! Recordings. The sound thread writes and reads them while other threads draw, save or send
//! them: every sample is its own atomic, so nobody ever waits.

use std::sync::atomic::{AtomicI16, AtomicU32, Ordering::Relaxed};

/// Volts of a full-scale sample: headroom above the usual five.
pub const FULL: f32 = 10.0;

pub struct Reel {
    data: Box<[AtomicI16]>,
    pub tracks: usize,
    pub frames: usize,
    pub rate: u32,
    /// Frames of each track that have ever been recorded on, from the start.
    pub used: [AtomicU32; 4],
}

impl Reel {
    pub fn new(tracks: usize, seconds: f32, sr: f32) -> Self {
        let tracks = tracks.clamp(1, 4);
        let frames = (seconds * sr) as usize;
        let blank: Box<[i16]> = vec![0i16; tracks * frames].into_boxed_slice();
        // SAFETY: `AtomicI16` has the same size, alignment and bit validity as `i16`, and the
        // box is the only owner. (Made this way the memory stays untouched until it is used.)
        let data = unsafe { Box::from_raw(Box::into_raw(blank) as *mut [AtomicI16]) };
        Self { data, tracks, frames, rate: sr as u32, used: Default::default() }
    }

    #[inline]
    pub fn get(&self, track: usize, frame: usize) -> f32 {
        self.data.get(track * self.frames + frame).map_or(0.0, |s| s.load(Relaxed) as f32 * (FULL / 32767.0))
    }

    /// Between two frames, going round at the end.
    #[inline]
    pub fn at(&self, track: usize, frame: f64) -> f32 {
        let n = self.frames.max(1) as f64;
        let frame = frame - (frame / n).floor() * n;
        let i = frame as usize;
        let t = (frame - i as f64) as f32;
        let a = self.get(track, i.min(self.frames - 1));
        a + (self.get(track, (i + 1) % self.frames) - a) * t
    }

    #[inline]
    pub fn put(&self, track: usize, frame: usize, volts: f32) {
        if frame < self.frames && track < self.tracks {
            self.data[track * self.frames + frame].store((volts.clamp(-FULL, FULL) * (32767.0 / FULL)) as i16, Relaxed);
            self.used[track].fetch_max(frame as u32 + 1, Relaxed);
        }
    }

    pub fn erase(&self, track: usize) {
        let used = self.used[track].swap(0, Relaxed) as usize;
        for s in &self.data[track * self.frames..track * self.frames + used] {
            s.store(0, Relaxed);
        }
    }

    /// Everything on a track so far, for a file or a friend.
    pub fn copy(&self, track: usize) -> Vec<i16> {
        let used = self.used[track].load(Relaxed) as usize;
        self.data[track * self.frames..track * self.frames + used].iter().map(|s| s.load(Relaxed)).collect()
    }

    pub fn fill(&self, track: usize, from: usize, samples: &[i16]) {
        if track >= self.tracks || from >= self.frames {
            return;
        }
        let n = samples.len().min(self.frames - from);
        for (s, v) in self.data[track * self.frames + from..][..n].iter().zip(samples) {
            s.store(*v, Relaxed);
        }
        self.used[track].fetch_max((from + n) as u32, Relaxed);
    }

    /// The loudest of each of `points` equal pieces, 0 to 1.
    pub fn outline(&self, track: usize, points: usize) -> Vec<f32> {
        let span = (self.frames / points.max(1)).max(1);
        let used = self.used[track].load(Relaxed) as usize;
        (0..points)
            .map(|p| {
                let from = p * span;
                if from >= used {
                    return 0.0;
                }
                (from..(from + span).min(used)).step_by((span / 64).max(1)).map(|f| self.get(track, f).abs()).fold(0.0, f32::max) / FULL
            })
            .collect()
    }
}

/// A quarter the size of 16-bit sound at little cost to the ear: every sample becomes a step on a
/// scale that follows how lively the sound is (adaptive, four bits each).
pub fn pack(samples: &[i16]) -> Vec<u8> {
    let mut coder = Coder::default();
    samples
        .chunks(2)
        .map(|pair| {
            let a = coder.encode(pair[0]);
            let b = coder.encode(*pair.get(1).unwrap_or(&pair[0]));
            a | b << 4
        })
        .collect()
}

pub fn unpack(bytes: &[u8]) -> Vec<i16> {
    let mut coder = Coder::default();
    bytes.iter().flat_map(|b| [b & 15, b >> 4]).map(|n| coder.decode(n)).collect()
}

struct Coder {
    guess: f32,
    step: f32,
}

impl Default for Coder {
    fn default() -> Self {
        Self { guess: 0.0, step: 16.0 }
    }
}

impl Coder {
    fn encode(&mut self, sample: i16) -> u8 {
        let gap = sample as f32 - self.guess;
        let code = ((gap.abs() / self.step) as u8).min(7) | if gap < 0.0 { 8 } else { 0 };
        self.decode(code);
        code
    }
    fn decode(&mut self, code: u8) -> i16 {
        const GROW: [f32; 8] = [0.9, 0.9, 0.9, 0.92, 1.2, 1.55, 2.0, 2.5];
        let size = (code & 7) as f32 + 0.5;
        self.guess += self.step * size * if code & 8 != 0 { -1.0 } else { 1.0 };
        self.guess = self.guess.clamp(-32768.0, 32767.0);
        self.step = (self.step * GROW[(code & 7) as usize]).clamp(4.0, 12_000.0);
        self.guess as i16
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reel_keeps_what_it_is_given() {
        let reel = Reel::new(2, 0.1, 48_000.0);
        reel.put(1, 100, 2.5);
        assert!((reel.get(1, 100) - 2.5).abs() < 0.001);
        assert_eq!(reel.get(0, 100), 0.0);
        assert_eq!(reel.copy(1).len(), 101);
        reel.erase(1);
        assert_eq!(reel.get(1, 100), 0.0);
    }

    #[test]
    fn packing_keeps_the_sound() {
        let tone: Vec<i16> = (0..9600).map(|i| ((i as f32 * 0.06).sin() * 9000.0) as i16).collect();
        let back = unpack(&pack(&tone));
        assert_eq!(back.len(), tone.len());
        let (mut err, mut all) = (0.0f64, 0.0f64);
        for (a, b) in tone.iter().zip(&back).skip(200) {
            err += ((*a - *b) as f64).powi(2);
            all += (*a as f64).powi(2);
        }
        assert!(err / all < 0.003, "{}", err / all);
    }
}
