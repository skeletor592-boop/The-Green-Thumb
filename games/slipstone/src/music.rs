//! The soundtrack: the songs written for Slipstone. How they are played is in
//! [`oz_arcade::song`].

pub use oz_arcade::song::{RATE, wav};
use oz_arcade::song::{Beat, DORIAN, HARMONIC, LYDIAN, Lead, MAJOR, MINOR, MIXO, PHRYGIAN, PLAIN, Pad, Song};

const SONGS: &[Song] = &[
    Song {
        name: "SLIPSTONE", home: 0,
        bpm: 98.0, key: 50, scale: MAJOR, chords: [4, 1, 5, 6, 4, 1, 5, 3],
        tune: ["6---5-3-", "5-------", "a---7-5-", "6-------", "6---a-c-", "b-a-5---", "7---b-7-", "a-------"],
        lead: Lead::Bell, arp: [0, 2, 1, 3, 2, 4, 3, 1], arp_voice: Lead::Pluck, beat: Beat::Soft, grit: 0.1, pump: false, seed: 1, ..PLAIN
    },
    Song {
        name: "GREENHOUSE LIGHTS", home: 1,
        bpm: 122.0, key: 48, scale: LYDIAN, chords: [1, 5, 6, 3, 1, 5, 2, 5],
        tune: ["3-5-a-5-", "b-a-7-5-", "6-a-c-b-", "a-7-5---", "3-5-a-c-", "e-d-b-7-", "a-b-d-f-", "e---b---"],
        lead: Lead::Pluck, arp: [0, 1, 2, 3, 4, 3, 2, 1], arp_voice: Lead::Bell, beat: Beat::House, grit: 0.15, pump: true, seed: 2, ..PLAIN
    },
    Song {
        name: "WET NEON", home: 2,
        bpm: 108.0, key: 45, scale: MINOR, chords: [1, 6, 3, 7, 1, 6, 4, 5],
        tune: ["5-5-a-b-", "c--b--a-", "5-5-a-b-", "b--a--7-", "c-c-d-e-", "f--e--c-", "d-d-c-b-", "a---7---"],
        lead: Lead::Saw, arp: [0, 2, 4, 2, 0, 2, 4, 5], arp_voice: Lead::Square, beat: Beat::Wave, grit: 0.45, pump: false, seed: 3, ..PLAIN
    },
    Song {
        name: "FIRST ICE", home: 3,
        bpm: 126.0, key: 52, scale: DORIAN, chords: [1, 3, 7, 4, 1, 3, 7, 4],
        tune: ["5---a---", "c---b---", "d---b---", "a---6---", "5---a-c-", "e---d---", "c-b-a-b-", "a-------"],
        lead: Lead::Bell, arp: [0, 3, 1, 4, 2, 5, 3, 1], arp_voice: Lead::Bell, beat: Beat::Half, grit: 0.2, pump: false, seed: 4, ..PLAIN
    },
    Song {
        name: "BLAST FURNACE", home: 4,
        bpm: 134.0, key: 40, scale: PHRYGIAN, chords: [1, 1, 2, 7, 1, 1, 6, 2],
        tune: ["a.a.b.a.", "a.a.d.c.", "b.b.c.b.", "7.a.b.7.", "e.e.f.e.", "e.d.c.b.", "f.e.d.c.", "b-c-b-7-"],
        lead: Lead::Square, arp: [0, 0, 3, 0, 0, 4, 0, 1], arp_voice: Lead::Square, beat: Beat::Factory, grit: 0.95, pump: false, seed: 5, ..PLAIN
    },
    Song {
        name: "ESCAPE VELOCITY", home: 5,
        bpm: 132.0, key: 41, scale: MINOR, chords: [1, 6, 7, 5, 1, 6, 3, 7],
        tune: ["a-.a-.c-", "c-.c-.b-", "b-.b-.d-", "e---d-c-", "a-.a-.e-", "f-.e-.c-", "d-.d-.e-", "g---e---"],
        lead: Lead::Saw, arp: [0, 1, 2, 4, 3, 2, 5, 4], arp_voice: Lead::Saw, beat: Beat::Trance, grit: 0.55, pump: true, seed: 6, ..PLAIN
    },
    Song {
        name: "MARBLE RUN", home: 0,
        bpm: 112.0, key: 53, scale: MIXO, chords: [1, 7, 4, 1, 1, 7, 4, 5],
        tune: ["5-5-a-5-", "4-6-b---", "6-4-6-a-", "5-------", "5-5-a-c-", "d-b-7-6-", "6-a-b-c-", "b-------"],
        lead: Lead::Marimba, arp: [0, 2, 1, 2, 3, 2, 1, 2], arp_voice: Lead::String, beat: Beat::Funk, grit: 0.3, pump: false, seed: 7,
        other: Some(([6, 4, 1, 5], ["c-c-a---", "6-a-c---", "e-c-a---", "b-7-5---"])), pad: Pad::Warm, swing: 0.3,
    },
    Song {
        name: "SUNDAY SHELF", home: 0,
        bpm: 86.0, key: 51, scale: MAJOR, chords: [1, 6, 2, 5, 1, 6, 4, 5],
        tune: ["3---5---", "6---5-3-", "4---6---", "7---5---", "a---5---", "c---a-6-", "6---4---", "5-------"],
        lead: Lead::String, arp: [0, 1, 2, 3, 2, 1, 2, 1], arp_voice: Lead::Marimba, beat: Beat::Soft, grit: 0.05, pump: false, seed: 8,
        other: Some(([4, 5, 3, 6], ["a---c---", "b---7---", "7---5---", "6-------"])), pad: Pad::Glass, swing: 0.45,
    },
    Song {
        name: "CLOUD NURSERY", home: 1,
        bpm: 104.0, key: 55, scale: MAJOR, chords: [1, 3, 4, 5, 1, 3, 4, 1],
        tune: ["5---3-5-", "7---5---", "6-a-6-4-", "5-------", "a---5-a-", "b---7---", "c-a-6---", "a-------"],
        lead: Lead::Flute, arp: [0, 2, 4, 2, 3, 2, 1, 2], arp_voice: Lead::String, beat: Beat::Soft, grit: 0.1, pump: false, seed: 9,
        other: Some(([2, 5, 6, 4], ["6-4-6---", "7-5-7---", "a-6-c---", "c---a---"])), pad: Pad::Glass, swing: 0.3,
    },
    Song {
        name: "KITE STRING", home: 1,
        bpm: 128.0, key: 50, scale: MIXO, chords: [1, 4, 1, 7, 1, 4, 7, 1],
        tune: ["a-5-a-c-", "a-6-4---", "5-a-c-e-", "d-b-7---", "e-c-a-c-", "d-c-a-6-", "7-b-d-b-", "a-------"],
        lead: Lead::String, arp: [0, 2, 3, 2, 4, 3, 2, 1], arp_voice: Lead::String, beat: Beat::Disco, grit: 0.2, pump: true, seed: 10,
        other: Some(([6, 7, 1, 4], ["c---a-c-", "d---b-d-", "e---c-e-", "f-d-a---"])), pad: Pad::Warm, swing: 0.0,
    },
    Song {
        name: "PETAL STORM", home: 1,
        bpm: 140.0, key: 45, scale: DORIAN, chords: [1, 4, 1, 4, 3, 7, 1, 1],
        tune: ["a---c-e-", "d-c-a---", "e---c-a-", "6-a-b-d-", "e-g-e-c-", "d-b-7---", "a-b-c-e-", "a-------"],
        lead: Lead::Flute, arp: [0, 1, 2, 3, 4, 5, 4, 2], arp_voice: Lead::Bell, beat: Beat::Break, grit: 0.3, pump: false, seed: 11,
        other: Some(([6, 7, 1, 1], ["c---f---", "d---b---", "c---e---", "a-------"])), pad: Pad::Glass, swing: 0.0,
    },
    Song {
        name: "LAST TRAM", home: 2,
        bpm: 96.0, key: 43, scale: DORIAN, chords: [1, 1, 4, 4, 6, 7, 1, 1],
        tune: ["..5-a-c-", "--b-a---", "..6-a-d-", "--c-a---", "..a-c-f-", "--d-b---", "c-a-5-7-", "a-------"],
        lead: Lead::Organ, arp: [0, 0, 2, 0, 3, 0, 2, 1], arp_voice: Lead::Pluck, beat: Beat::Funk, grit: 0.4, pump: false, seed: 12,
        other: Some(([4, 5, 1, 1], ["d---a---", "e---b---", "c-b-a-c-", "5-------"])), pad: Pad::Organ, swing: 0.35,
    },
    Song {
        name: "RAIN ON CHROME", home: 2,
        bpm: 88.0, key: 49, scale: MINOR, chords: [1, 6, 4, 5, 1, 6, 7, 7],
        tune: ["c-----a-", "c-----e-", "d-----a-", "b-------", "e-----c-", "f-----c-", "d-----b-", "b-------"],
        lead: Lead::Brass, arp: [0, 2, 4, 5, 4, 2, 1, 2], arp_voice: Lead::Bell, beat: Beat::Trap, grit: 0.35, pump: false, seed: 13,
        other: Some(([6, 7, 3, 1], ["a-c-f---", "d-b-g---", "e-g-e---", "c-------"])), pad: Pad::Choir, swing: 0.0,
    },
    Song {
        name: "ARCADE AFTER DARK", home: 2,
        bpm: 138.0, key: 47, scale: MINOR, chords: [1, 7, 6, 7, 1, 7, 6, 5],
        tune: ["a-a.c-e-", "d-d.b-7-", "c-c.f-c-", "d-b-d---", "e-e.c-a-", "b-b.d-f-", "f-e-c-a-", "b-----7-"],
        lead: Lead::Chip, arp: [0, 1, 2, 3, 0, 1, 2, 4], arp_voice: Lead::Chip, beat: Beat::Disco, grit: 0.5, pump: true, seed: 14,
        other: Some(([4, 1, 5, 1], ["d-f-a-d-", "c-e-a-c-", "b-e-b-7-", "a-------"])), pad: Pad::Warm, swing: 0.0,
    },
    Song {
        name: "GLACIER STEPS", home: 3,
        bpm: 92.0, key: 57, scale: LYDIAN, chords: [1, 2, 1, 2, 6, 5, 2, 1],
        tune: ["5-----3-", "4-----6-", "5-----a-", "b-6-----", "a-----6-", "7-----5-", "6-----4-", "3-------"],
        lead: Lead::Marimba, arp: [0, 2, 4, 3, 5, 3, 4, 2], arp_voice: Lead::Bell, beat: Beat::Half, grit: 0.1, pump: false, seed: 15,
        other: Some(([3, 4, 5, 1], ["7---b---", "a---6---", "b---7---", "5-------"])), pad: Pad::Glass, swing: 0.0,
    },
    Song {
        name: "SKATE BLADES", home: 3,
        bpm: 174.0, key: 45, scale: MINOR, chords: [1, 1, 6, 6, 3, 3, 7, 7],
        tune: ["a---e---", "--c-a---", "c---f---", "--e-c---", "e---g---", "--e-c---", "d---b---", "7-------"],
        lead: Lead::Bell, arp: [0, 2, 4, 2, 5, 4, 2, 4], arp_voice: Lead::Pluck, beat: Beat::Break, grit: 0.45, pump: false, seed: 16,
        other: Some(([4, 1, 5, 1], ["d---f---", "e---c---", "b---e---", "c---a---"])), pad: Pad::Choir, swing: 0.0,
    },
    Song {
        name: "AURORA", home: 3,
        bpm: 118.0, key: 52, scale: MAJOR, chords: [6, 4, 1, 5, 6, 4, 1, 5],
        tune: ["c---e-c-", "a---c---", "5---a-c-", "b-------", "e---c-e-", "f---d-c-", "e---c-a-", "b---d---"],
        lead: Lead::Flute, arp: [0, 1, 2, 4, 3, 2, 4, 1], arp_voice: Lead::Bell, beat: Beat::House, grit: 0.15, pump: true, seed: 17,
        other: Some(([2, 4, 5, 5], ["d---f---", "f---a---", "d---g---", "b-------"])), pad: Pad::Choir, swing: 0.0,
    },
    Song {
        name: "ANVIL CHOIR", home: 4,
        bpm: 116.0, key: 42, scale: HARMONIC, chords: [1, 4, 5, 1, 6, 4, 5, 5],
        tune: ["a---c---", "d---a---", "b---7---", "a-------", "c---f---", "d---f---", "e---b---", "7-------"],
        lead: Lead::Brass, arp: [0, 0, 2, 0, 0, 2, 3, 2], arp_voice: Lead::Square, beat: Beat::Drums, grit: 0.8, pump: false, seed: 18,
        other: Some(([1, 2, 5, 1], ["e-c-a---", "d-b-f---", "b-7-e---", "c---a---"])), pad: Pad::Choir, swing: 0.0,
    },
    Song {
        name: "SLAG RIVER", home: 4,
        bpm: 100.0, key: 40, scale: PHRYGIAN, chords: [1, 2, 1, 2, 1, 2, 7, 1],
        tune: ["a-..a-b-", "b-..d-b-", "c-..a-c-", "d-c-b---", "e-..c-e-", "f-..d-b-", "d-b-7-b-", "a-------"],
        lead: Lead::Square, arp: [0, 3, 0, 2, 0, 3, 4, 2], arp_voice: Lead::Pluck, beat: Beat::Trap, grit: 0.9, pump: false, seed: 19,
        other: Some(([6, 2, 1, 1], ["c-f-c---", "d-b-f---", "e---c---", "a-------"])), pad: Pad::Warm, swing: 0.0,
    },
    Song {
        name: "CONVEYOR", home: 4,
        bpm: 146.0, key: 45, scale: MINOR, chords: [1, 1, 4, 4, 6, 6, 5, 5],
        tune: ["a.a-c.c-", "e.e-c.a-", "d.d-f.f-", "a.f-d.a-", "c.c-f.f-", "a.c-f.c-", "b.b-e.e-", "g-e-b-7-"],
        lead: Lead::Chip, arp: [0, 2, 0, 3, 0, 2, 4, 3], arp_voice: Lead::Square, beat: Beat::Factory, grit: 0.8, pump: false, seed: 20,
        other: Some(([1, 7, 6, 5], ["e---a---", "d---b---", "c---a---", "b-7-5---"])), pad: Pad::Warm, swing: 0.0,
    },
    Song {
        name: "LOW ORBIT", home: 5,
        bpm: 110.0, key: 48, scale: LYDIAN, chords: [1, 1, 2, 2, 1, 1, 7, 2],
        tune: ["e-----b-", "c-------", "d-----b-", "6-------", "e-----g-", "e-------", "d-----b-", "b-------"],
        lead: Lead::Flute, arp: [0, 2, 4, 5, 7, 5, 4, 2], arp_voice: Lead::Bell, beat: Beat::Half, grit: 0.2, pump: false, seed: 21,
        other: Some(([6, 3, 2, 5], ["c---e---", "b---e---", "d---f---", "g---d---"])), pad: Pad::Choir, swing: 0.0,
    },
    Song {
        name: "ZERO G FUNK", home: 5,
        bpm: 106.0, key: 46, scale: DORIAN, chords: [1, 4, 1, 4, 1, 4, 3, 7],
        tune: ["a.c-a.5-", "6.a-d-a-", "a.c-e.c-", "d-c-a-6-", "e.e-c.a-", "d.f-d-a-", "c-e-g-e-", "d---b---"],
        lead: Lead::Brass, arp: [0, 2, 1, 3, 2, 4, 3, 1], arp_voice: Lead::Organ, beat: Beat::Funk, grit: 0.55, pump: false, seed: 22,
        other: Some(([6, 7, 1, 1], ["c-a-c-f-", "d-b-d-f-", "e---c---", "a-------"])), pad: Pad::Organ, swing: 0.4,
    },
    Song {
        name: "PERIHELION", home: 5,
        bpm: 150.0, key: 44, scale: MINOR, chords: [1, 3, 7, 4, 1, 3, 7, 5],
        tune: ["a-c-e---", "g-e-c---", "d-f-d-b-", "a---d---", "e-c-e-a-", "g-e-g---", "f-d-b-d-", "e---b---"],
        lead: Lead::Saw, arp: [0, 2, 4, 5, 2, 4, 5, 7], arp_voice: Lead::Saw, beat: Beat::Trance, grit: 0.5, pump: true, seed: 23,
        other: Some(([6, 7, 1, 1], ["f-c-f---", "f-d-b---", "e-c-a-c-", "e-------"])), pad: Pad::Choir, swing: 0.0,
    },
    Song {
        name: "NO BRAKES", home: 6,
        bpm: 160.0, key: 45, scale: MINOR, chords: [1, 6, 3, 7, 1, 6, 3, 7],
        tune: ["a-a-e-c-", "f-e-c-a-", "e-e-g-e-", "d-b-7-b-", "a-c-e-a-", "c-a-f-c-", "g-e-c-e-", "f-d-b---"],
        lead: Lead::Saw, arp: [0, 1, 2, 4, 2, 1, 2, 4], arp_voice: Lead::Chip, beat: Beat::Disco, grit: 0.6, pump: true, seed: 24,
        other: Some(([4, 4, 5, 5], ["d---f-a-", "f---d---", "e---g-b-", "b-e-g---"])), pad: Pad::Warm, swing: 0.0,
    },
    Song {
        name: "THE DARK BEHIND", home: 6,
        bpm: 168.0, key: 41, scale: HARMONIC, chords: [1, 1, 6, 6, 4, 4, 5, 5],
        tune: ["a---..c-", "e---c---", "f---..c-", "a---c---", "d---..f-", "a---f---", "e---..g-", "b---7---"],
        lead: Lead::Brass, arp: [0, 2, 3, 2, 0, 2, 3, 4], arp_voice: Lead::Pluck, beat: Beat::Break, grit: 0.7, pump: false, seed: 25,
        other: Some(([1, 6, 4, 5], ["e-c-a---", "f-c-a---", "d-a-f---", "e-b-7---"])), pad: Pad::Choir, swing: 0.0,
    },
    Song {
        name: "HORIZON LINE", home: 6,
        bpm: 124.0, key: 50, scale: MIXO, chords: [1, 7, 4, 4, 1, 7, 4, 5],
        tune: ["5---a---", "b---d---", "c---a---", "6-------", "e---c---", "d---b---", "c-a-6-a-", "b-------"],
        lead: Lead::Organ, arp: [0, 2, 4, 2, 3, 2, 4, 2], arp_voice: Lead::String, beat: Beat::House, grit: 0.25, pump: true, seed: 26,
        other: Some(([2, 4, 1, 5], ["d-f-d---", "c-a-c---", "e-c-g---", "d---b---"])), pad: Pad::Warm, swing: 0.0,
    },
    Song {
        name: "RUNNING TALLY", home: 6,
        bpm: 132.0, key: 43, scale: DORIAN, chords: [1, 1, 7, 7, 4, 4, 1, 5],
        tune: ["a-c-..e-", "c-a-....", "b-d-..f-", "d-b-....", "d-f-..a-", "f-d-....", "e-c-a-c-", "b-----7-"],
        lead: Lead::Marimba, arp: [0, 2, 3, 2, 1, 2, 3, 4], arp_voice: Lead::Marimba, beat: Beat::Drums, grit: 0.4, pump: false, seed: 27,
        other: Some(([6, 3, 7, 1], ["f---c---", "e---g---", "d---f---", "e---a---"])), pad: Pad::Glass, swing: 0.15,
    },
];

pub const COUNT: usize = SONGS.len();

pub fn name(song: usize) -> &'static str {
    SONGS[song % COUNT].name
}

/// The songs of a place, one after another as `turn` goes up.
pub fn of(home: u8, turn: usize) -> usize {
    let there: Vec<usize> = (0..COUNT).filter(|i| SONGS[*i].home == home).collect();
    there[turn % there.len()]
}

/// What the settings call them.
pub const NAMES: [&str; COUNT + 2] = {
    let mut names = ["THE LEVEL'S OWN"; COUNT + 2];
    names[1] = "SHUFFLED";
    let mut i = 0;
    while i < COUNT {
        names[i + 2] = SONGS[i].name;
        i += 1;
    }
    names
};

/// The tune and the drive, each as interleaved stereo.
pub fn render(index: usize) -> [Vec<f32>; 2] {
    oz_arcade::song::render(&SONGS[index % COUNT])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn songs_are_loud_clean_and_loop() {
        // (The quick test hears every fourth; `SONGS=folder` makes and checks them all.)
        let all = std::env::var_os("SONGS").is_some();
        for (i, song) in SONGS.iter().enumerate() {
            assert!(song.home < 7 && !SONGS[..i].iter().any(|s| s.name == song.name));
            assert!(song.tune.iter().all(|t| t.len() == 8));
            if !all && i % 4 != 1 {
                continue;
            }
            for (layer, s) in render(i).iter().enumerate() {
                assert!(s.iter().all(|v| v.is_finite() && v.abs() <= 1.0));
                let rms = (s.iter().map(|v| v * v).sum::<f32>() / s.len() as f32).sqrt();
                assert!(rms > 0.05 && rms < 0.5, "song {i} layer {layer} rms {rms}");
                let bias = s.iter().sum::<f32>() / s.len() as f32;
                assert!(bias.abs() < 0.02, "song {i} layer {layer} leans {bias}");
                // No click where it comes round.
                assert!((s[0] - s[s.len() - 2]).abs() < 0.6);
            }
            if let Some(dir) = std::env::var_os("SONGS") {
                let [tune, drive] = render(i);
                let both: Vec<f32> = tune.iter().zip(&drive).map(|(a, b)| (a + b) * 0.6).collect();
                std::fs::write(std::path::Path::new(&dir).join(format!("song{i}.wav")), wav(&both, 2)).unwrap();
            }
        }
    }
}
