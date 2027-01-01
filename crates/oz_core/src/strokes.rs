//! Lettering drawn as strokes on a small grid: thickened into a real font here, or drawn
//! straight onto a picture by whoever needs small signs and labels.

use crate::ttf::{self, Glyph};
use glam::Vec2;

/// Paths of points on a grid, two digits each (`x` 0-4, `y` 0-6 up from the baseline,
/// `a` = one below it), parted by spaces.
pub const STROKES: &[(char, &str)] = &[
    ('A', "000516364540 0242"),
    ('B', "00063645443303 3342413000"),
    ('C', "4536160501103041"),
    ('D', "00063645413000"),
    ('E', "46060040 0333"),
    ('F', "460600 0333"),
    ('G', "45361605011030414323"),
    ('H', "0006 4046 0343"),
    ('I', "0006"),
    ('J', "4641301001"),
    ('K', "0006 461340 0313"),
    ('L', "060040"),
    ('M', "0006234640"),
    ('N', "00064046"),
    ('O', "103041453616050110"),
    ('P', "00063645443303"),
    ('Q', "103041453616050110 2240"),
    ('R', "00063645443303 2340"),
    ('S', "453616050413334241301001"),
    ('T', "0646 2620"),
    ('U', "060110304146"),
    ('V', "062046"),
    ('W', "0610233046"),
    ('X', "0046 0640"),
    ('Y', "062346 2320"),
    ('Z', "06460040"),
    ('0', "103041453616050110 1234"),
    ('1', "152620 1030"),
    ('2', "05163645440040"),
    ('3', "0516364544334241301001 1333"),
    ('4', "30360242"),
    ('5', "4606033342413000"),
    ('6', "36160501103041423303"),
    ('7', "064620"),
    ('8', "13040516364544331302011030414233"),
    ('9', "10304145361605041343"),
    ('.', "00"),
    (',', "000a"),
    (':', "01 04"),
    (';', "04 010a"),
    ('!', "0602 00"),
    ('?', "05163645442322 20"),
    ('-', "0333"),
    ('+', "0343 2125"),
    ('=', "0242 0444"),
    ('/', "0046"),
    ('\\', "0640"),
    ('(', "16050110"),
    (')', "06151100"),
    ('[', "16060010"),
    (']', "06161000"),
    ('<', "350331"),
    ('>', "053301"),
    ('%', "0046 0616150506 3141403031"),
    ('\'', "0605"),
    ('"', "0605 2625"),
    ('_', "0a4a"),
    ('|', "0006"),
    ('*', "2125 0244 0442"),
    ('#', "1016 3036 0242 0444"),
    ('$', "453616050413334241301001 2620"),
    ('&', "40040516252401102042"),
    ('@', "303010010516364532222434"),
    ('^', "042644"),
    ('~', "02133243"),
    ('{', "36252413222130"),
    ('}', "16252433222110"),
];

/// Small letters, and signs only code has: [`build_plain`] uses them.
pub const SMALL: &[(char, &str)] = &[
    ('a', "4440 4334140301103041"),
    ('b', "0600 0314344341301001"),
    ('c', "4334140301103041"),
    ('d', "4640 4334140301103041"),
    ('e', "02424334140301103041"),
    ('f', "36261510 0434"),
    ('g', "44403a1a 4334140301103041"),
    ('h', "0600 0314344340"),
    ('i', "142420 26 1030"),
    ('j', "2434302a1a 36"),
    ('k', "0600 4402 2340"),
    ('l', "162620 1030"),
    ('m', "0400 03142320 23344340"),
    ('n', "0400 0314344340"),
    ('o', "103041433414030110"),
    ('p', "040a 0314344341301001"),
    ('q', "444a 4334140301103041"),
    ('r', "1410 13243443"),
    ('s', "43341403123241301001"),
    ('t', "16112030 0434"),
    ('u', "0401103041 4440"),
    ('v', "042044"),
    ('w', "0410233044"),
    ('x', "0440 0044"),
    ('y', "042144 211a"),
    ('z', "04440040"),
    ('`', "1625"),
    ('…', "00 20 40"),
];

fn number(c: u8) -> f32 {
    if c == b'a' { -1.0 } else { (c - b'0') as f32 }
}

/// A letter's strokes on the grid, for whoever draws letters without a font. Small letters are
/// the same as capitals; an unknown one is `None`.
pub fn paths(ch: char) -> Option<impl Iterator<Item = Vec<Vec2>>> {
    let ch = ch.to_ascii_uppercase();
    let (_, strokes) = STROKES.iter().find(|(c, _)| *c == ch)?;
    Some(strokes.split(' ').map(|p| p.as_bytes().chunks(2).map(|c| Vec2::new(number(c[0]), number(c[1]))).collect()))
}

/// How far a letter reaches to the right on the grid.
pub fn width(ch: char) -> f32 {
    paths(ch).map_or(2.0, |p| p.flatten().map(|v| v.x).fold(0.0, f32::max))
}

/// Font units between two points of the grid.
const PX: f32 = 116.0;

/// How wide words are, for letters one unit tall, in the font [`build`] makes with that weight.
pub fn long(text: &str, weight: f32) -> f32 {
    text.chars().map(|c| if c.is_whitespace() { 330.0 } else if c.is_ascii_digit() { 4.0 * PX + weight + 94.0 } else { width(c) * PX + weight + 94.0 }).sum::<f32>() / 1000.0
}

/// A letter thickened: its paths in font units, and the outlines around them.
fn thicken(strokes: &str, half: f32, lean: f32, place: impl Fn(Vec2) -> Vec2) -> (Vec<Vec<Vec2>>, Vec<Vec<(i16, i16)>>) {
    let point = |v: Vec2| ((v.x + v.y * lean).round() as i16, v.y.round() as i16);
    let paths: Vec<Vec<Vec2>> = strokes.split(' ').map(|p| p.as_bytes().chunks(2).map(|c| place(Vec2::new(number(c[0]), number(c[1])))).collect()).collect();
    let mut contours = Vec::new();
    for path in &paths {
        for p in path {
            contours.push((0..12).map(|i| point(*p + Vec2::from_angle(-i as f32 / 12.0 * std::f32::consts::TAU) * half)).collect());
        }
        for pair in path.windows(2) {
            let side = (pair[1] - pair[0]).normalize_or(Vec2::X).perp() * half;
            contours.push([pair[0] + side, pair[1] + side, pair[1] - side, pair[0] - side].map(point).to_vec());
        }
    }
    (paths, contours)
}

/// A letter nobody has, and a space this wide.
fn blanks(space: u16) -> Vec<Glyph> {
    vec![Glyph::from_rects(560, &[(0, 0, 460, 80), (0, 620, 460, 700), (0, 80, 80, 620), (380, 80, 460, 620)]), Glyph::from_rects(space, &[])]
}

/// `weight`: stroke width in font units. `lean`: sideways per unit of height.
pub fn build(family: &str, weight: f32, lean: f32) -> Vec<u8> {
    let half = weight * 0.5;
    let mut glyphs = blanks(330);
    let mut map = vec![(32, 1), (0xA0, 1)];
    for (ch, strokes) in STROKES {
        let (paths, contours) = thicken(strokes, half, lean, |v| v * PX + half + Vec2::X * 20.0);
        let width = paths.iter().flatten().map(|p| p.x).fold(0.0, f32::max) + half + 74.0;
        let id = glyphs.len() as u16;
        // Digits are all as wide as each other, so a running clock does not jitter.
        glyphs.push(Glyph { advance: if ch.is_ascii_digit() { 4.0 * PX + weight + 94.0 } else { width } as u16, contours });
        map.push((*ch as u16, id));
        if ch.is_ascii_uppercase() {
            map.push((ch.to_ascii_lowercase() as u16, id));
        }
    }
    ttf::build(family, &glyphs, map)
}

/// Letters for reading rather than for show: small ones too. `even`: all as wide as each other,
/// as code wants them.
pub fn build_plain(family: &str, weight: f32, even: bool) -> Vec<u8> {
    /// Narrower than high, and the air between two letters.
    const NARROW: f32 = 0.82;
    const AIR: f32 = 74.0;
    let half = weight * 0.5;
    let step = Vec2::new(PX * NARROW, PX);
    let whole = 4.0 * step.x + weight + AIR;
    let mut glyphs = blanks(if even { whole } else { whole * 0.5 } as u16);
    let mut map = vec![(32, 1), (0xA0, 1)];
    for (ch, strokes) in STROKES.iter().chain(SMALL) {
        let grid: Vec<Vec2> = strokes.split(' ').flat_map(|p| p.as_bytes().chunks(2)).map(|c| Vec2::new(number(c[0]), number(c[1]))).collect();
        let (low, high) = grid.iter().fold((f32::MAX, f32::MIN), |(l, h), v| (l.min(v.x), h.max(v.x)));
        // In code what is narrow stands in the middle of its place.
        let (from, advance) = if even { ((4.0 - (high - low)) * 0.5 - low, whole) } else { (-low, (high - low) * step.x + weight + AIR) };
        let (_, contours) = thicken(strokes, half, 0.0, |v| (v + Vec2::X * from) * step + half + Vec2::X * AIR * 0.5);
        map.push((*ch as u16, glyphs.len() as u16));
        glyphs.push(Glyph { advance: advance as u16, contours });
    }
    ttf::build(family, &glyphs, map)
}
