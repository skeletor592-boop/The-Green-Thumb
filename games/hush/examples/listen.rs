//! Writes the music and the sounds out, for whoever wants to hear them without playing.
//! `cargo run --release -p hush --example listen -- DIR [name...]`

use hush::sound::{cues::{Act, Bed, Cue, Far, Ground, Stuff, Voice}, score};
use oz_sound::{band::{Band, Sample}, mixer::{Bus, Command, Mixer, OneShot}, score::Piece, shelf::{Cue as _, Shelf}, tone::RATE};
use hush::sim::Snd;
use std::sync::{Arc, mpsc::channel};

fn write(path: &str, s: &[f32]) {
    std::fs::write(path, oz_core::synth::stereo_wav(s, RATE)).expect("somewhere to write");
    let (peak, sum) = s.iter().fold((0.0f32, 0.0f64), |(p, q), x| (p.max(x.abs()), q + f64::from(x * x)));
    println!("{path}: {:.1} s, peak {peak:.2}, rms {:.3}", s.len() as f32 / 2.0 / RATE as f32, (sum / s.len().max(1) as f64).sqrt());
}

fn main() {
    let mut args = std::env::args().skip(1);
    let dir = args.next().unwrap_or_else(|| ".".into());
    let ask: Vec<String> = args.collect();
    let t = std::time::Instant::now();
    let band = Arc::new(Band::gather(4));
    println!("the band: {:.2} s, {:.1} MB", t.elapsed().as_secs_f32(), band.weigh() as f32 / 1e6);
    let all: [(&str, &'static Piece, [f32; 3]); 26] = [
        ("title", &score::TITLE, [2.6, 0.5, 0.22]), ("home", &score::HOME, [0.9, 0.55, 0.12]), ("home_late", &score::HOME_LATE, [0.9, 0.55, 0.12]), ("crypt", &score::CRYPT, [1.9, 0.4, 0.3]),
        ("drowned", &score::DROWNED, [3.4, 0.3, 0.42]), ("clocks", &score::CLOCKS, [2.2, 0.22, 0.3]), ("mothwood", &score::MOTHWOOD, [1.2, 0.6, 0.2]), ("kilns", &score::KILNS, [2.8, 0.45, 0.34]),
        ("below", &score::BELOW, [1.0, 0.5, 0.18]), ("salt", &score::SALT, [5.0, 0.24, 0.5]), ("tower", &score::TOWER, [4.0, 0.3, 0.45]), ("hush", &score::HUSH, [6.0, 0.65, 0.5]),
        ("choirless", &score::CHOIRLESS, [1.9, 0.4, 0.3]), ("ferrywife", &score::FERRYWIFE, [3.4, 0.3, 0.42]), ("hourwarden", &score::HOURWARDEN, [2.2, 0.22, 0.3]), ("stag", &score::STAG, [1.2, 0.6, 0.2]),
        ("bellfounder", &score::BELLFOUNDER, [2.8, 0.45, 0.34]), ("other", &score::OTHER, [1.0, 0.5, 0.18]), ("choirmother", &score::CHOIRMOTHER, [5.0, 0.24, 0.5]), ("mae", &score::MAE, [4.0, 0.3, 0.45]),
        ("sleeper", &score::SLEEPER, [6.0, 0.65, 0.5]), ("miremaw", &score::MIREMAW, [3.4, 0.3, 0.42]), ("fifth", &score::FIFTH_DELVER, [1.9, 0.4, 0.3]), ("straw_king", &score::STRAW_KING, [1.0, 0.5, 0.18]),
        ("fallen", &score::FALLEN, [3.0, 0.4, 0.4]), ("sung", &score::SUNG, [3.0, 0.4, 0.4]),
    ];
    std::thread::scope(|s| {
        for chunk in all.chunks(7) {
            let (band, dir, ask) = (&band, &dir, &ask);
            s.spawn(move || for (name, piece, room) in chunk {
                if !ask.is_empty() && !ask.iter().any(|a| a == name) {
                    continue;
                }
                let (say, ears) = channel();
                let mut mixer = Mixer::new(ears);
                let tell = |s| say.send(s).expect("it is there");
                tell(Command::Band(band.clone()));
                tell(Command::Levels { all: 0.9, music: 1.0, world: 1.0 });
                tell(Command::Room { seconds: room[0], dull: room[1], wet: room[2] });
                tell(Command::Music(Some(piece), 5));
                let secs = 84;
                let mut out = Vec::new();
                let t = std::time::Instant::now();
                for third in 0..3 {
                    tell(Command::Intensity(third as f32));
                    out.extend(mixer.by_ref().take(RATE as usize * 2 * secs / 3));
                }
                write(&format!("{dir}/{name}.wav"), &out);
                println!("  {name}: played {:.0} times faster than life", secs as f32 / t.elapsed().as_secs_f32());
            });
        }
    });
    if ask.is_empty() || ask.iter().any(|a| a == "cues") {
        let (say, ears) = channel();
        let mut mixer = Mixer::new(ears);
        say.send(Command::Levels { all: 0.9, music: 1.0, world: 1.0 }).ok();
        let mut cues = vec![Cue::Snd(Snd::Swing), Cue::Struck(Stuff::Flesh, false), Cue::Snd(Snd::Swing), Cue::Struck(Stuff::Bone, false), Cue::Snd(Snd::BigSwing), Cue::Struck(Stuff::Flesh, true), Cue::Struck(Stuff::Metal, true), Cue::Struck(Stuff::Nothing, true), Cue::Snd(Snd::Block), Cue::Snd(Snd::Perfect), Cue::Snd(Snd::Clean), Cue::Snd(Snd::Reel), Cue::Snd(Snd::Kill), Cue::Snd(Snd::Hurt), Cue::Snd(Snd::Slam), Cue::Snd(Snd::Gate), Cue::Snd(Snd::Secret), Cue::Snd(Snd::LordWake)];
        for v in [Voice::Bone, Voice::Wet, Voice::Beast, Voice::Child, Voice::Robe, Voice::Brass, Voice::Moth, Voice::Stone, Voice::Fire, Voice::Man, Voice::Shade] {
            cues.extend([Act::Lurk, Act::See, Act::Hurt, Act::Die].map(|a| Cue::Foe(v, a)));
        }
        cues.extend([Far::Whisper, Far::Sob, Far::Hum, Far::Creak, Far::Howl, Far::Chant, Far::Gasp].map(Cue::Far));
        cues.extend([Ground::Stone, Ground::Wet, Ground::Leaf, Ground::Salt].map(Cue::Step));
        cues.extend([Bed::Rain, Bed::Water, Bed::Fire, Bed::Nave].map(Cue::Bed));
        let mut out = Vec::new();
        let t = std::time::Instant::now();
        for c in cues {
            let data = c.draw(0);
            let long = data.len().min(RATE as usize * 5) + RATE as usize / 5;
            println!("  {:.1} {c:?}", out.len() as f32 / 2.0 / RATE as f32);
            say.send(Command::Play(OneShot { sample: Arc::new(Sample { data, note: 0.0, round: None }), gain: 0.8, pan: 0.0, rate: 1.0, cutoff_hz: 16_000.0, wet: 0.3, bus: Bus::Player, delay: 0.0 })).ok();
            out.extend(mixer.by_ref().take(long * 2));
        }
        println!("drew and played them in {:.2} s", t.elapsed().as_secs_f32());
        write(&format!("{dir}/cues.wav"), &out);
        drop(Shelf::<Cue>::open(1));
    }
}
