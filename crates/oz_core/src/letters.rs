//! Letters to read: capitals, small letters and the accents of most of Europe, each drawn as a few
//! lines and arcs and made into a real font here. [`Face`] says how: as wide as they are for words,
//! or all as wide as each other for code. ([`crate::strokes`] is lettering for show.)

use crate::ttf::{self, Glyph};
use glam::Vec2;

/// Paths, parted by ` / `. Within one: `x,y` a point; `@cx,cy,rx,ry,a,b` an arc from angle `a`
/// to `b` in degrees, going on from the point before; `&x0,y0,x1,y1,r` a box with round corners;
/// `!x,y,r` a full circle. A path that begins with `#` is filled. Capitals are 640 high, small
/// letters 460.
pub const LETTERS: &[(char, &str)] = &[
    ('A', "0,0 240,640 480,0 / 82,220 398,220"),
    ('B', "0,0 0,640 210,640 @210,487,153,153,90,-90 0,334 / 210,334 @225,167,167,167,90,-90 0,0"),
    ('C', "@285,320,285,320,48,312"),
    ('D', "0,0 0,640 180,640 @180,320,310,320,90,-90 0,0"),
    ('E', "370,640 0,640 0,0 370,0 / 0,330 330,330"),
    ('F', "365,640 0,640 0,0 / 0,318 320,318"),
    ('G', "@290,320,290,320,48,360 340,320"),
    ('H', "0,0 0,640 / 460,0 460,640 / 0,330 460,330"),
    ('I', "0,0 0,640"),
    ('J', "290,640 290,160 @145,160,145,160,0,-165"),
    ('K', "0,0 0,640 / 410,640 0,225 / 145,372 430,0"),
    ('L', "0,640 0,0 345,0"),
    ('M', "0,0 0,640 285,190 570,640 570,0"),
    ('N', "0,0 0,640 460,0 460,640"),
    ('O', "@310,320,310,320,0,360"),
    ('P', "0,0 0,640 220,640 @220,460,180,180,90,-90 0,280"),
    ('Q', "@310,320,310,320,0,360 / 390,150 580,-30"),
    ('R', "0,0 0,640 220,640 @220,460,180,180,90,-90 0,280 / 220,280 415,0"),
    ('S', "@205,484,185,156,35,270 @205,164,205,164,90,-145"),
    ('T', "0,640 470,640 / 235,640 235,0"),
    ('U', "0,640 0,220 @225,220,225,220,180,360 450,640"),
    ('V', "0,640 235,0 470,640"),
    ('W', "0,640 175,0 350,590 525,0 700,640"),
    ('X', "0,0 440,640 / 0,640 440,0"),
    ('Y', "0,640 220,300 440,640 / 220,300 220,0"),
    ('Z', "0,640 420,640 0,0 430,0"),
    ('a', "@200,230,200,230,0,360 / 400,460 400,0"),
    ('b', "0,640 0,0 / @200,230,200,230,0,360"),
    ('c', "@205,230,205,230,48,312"),
    ('d', "@200,230,200,230,0,360 / 400,640 400,0"),
    ('e', "5,235 405,235 @205,230,202,230,1,312"),
    ('f', "85,0 85,510 @215,510,130,130,180,75 / 0,440 220,440"),
    ('g', "@200,230,200,230,0,360 / 400,460 400,-20 @205,-20,195,170,0,-145"),
    ('h', "0,640 0,0 / 0,265 @180,265,180,195,180,0 360,0"),
    ('i', "0,0 0,460 / !0,625,52"),
    ('j', "110,460 110,-70 @-10,-70,120,120,0,-90 / !110,625,52"),
    ('k', "0,640 0,0 / 325,460 0,150 / 122,266 345,0"),
    ('l', "0,640 0,95 @95,95,95,95,180,275"),
    ('m', "0,460 0,0 / 0,290 @143,290,143,170,180,0 286,0 / 286,290 @429,290,143,170,180,0 572,0"),
    ('n', "0,460 0,0 / 0,265 @180,265,180,195,180,0 360,0"),
    ('o', "@210,230,210,230,0,360"),
    ('p', "0,460 0,-190 / @200,230,200,230,0,360"),
    ('q', "@200,230,200,230,0,360 / 400,460 400,-190"),
    ('r', "0,460 0,0 / 0,265 @185,265,185,195,180,72"),
    ('s', "@160,348,142,112,35,270 @160,118,160,118,90,-145"),
    ('t', "90,590 90,115 @205,115,115,115,180,280 / 0,440 225,440"),
    ('u', "0,460 0,195 @180,195,180,195,180,360 360,460 / 360,195 360,0"),
    ('v', "0,460 185,0 370,460"),
    ('w', "0,460 142,0 284,420 426,0 568,460"),
    ('x', "0,0 340,460 / 0,460 340,0"),
    ('y', "0,460 200,-10 / 385,460 135,-190"),
    ('z', "0,460 330,460 0,0 340,0"),
    ('0', "@210,320,210,320,0,360"),
    ('1', "70,520 220,640 220,0"),
    ('2', "@208,452,190,188,165,-35 0,0 420,0"),
    ('3', "@200,484,180,156,150,-90 @200,164,212,164,90,-150"),
    ('4', "310,0 310,640 0,180 430,180"),
    ('5', "380,640 62,640 32,345 @200,205,208,205,138,-148"),
    ('6', "@210,205,208,205,0,360 / 330,640 28,282"),
    ('7', "0,640 420,640 140,0"),
    ('8', "@210,487,163,153,0,360 / @210,167,207,167,0,360"),
    ('9', "@210,435,208,205,0,360 / 90,0 392,358"),
    ('.', "!0,12,52"),
    (',', "35,20 0,-110"),
    (':', "!0,12,52 / !0,380,52"),
    (';', "35,20 0,-110 / !35,380,52"),
    ('!', "0,640 0,210 / !0,12,52"),
    ('?', "@170,470,170,170,170,-50 170,250 170,200 / !170,12,52"),
    ('-', "0,250 230,250"),
    ('+', "0,270 400,270 / 200,70 200,470"),
    ('=', "0,180 380,180 / 0,360 380,360"),
    ('/', "0,-60 270,700"),
    ('\\', "0,700 270,-60"),
    ('(', "@230,300,230,480,125,235"),
    (')', "@-80,300,230,480,55,-55"),
    ('[', "140,700 0,700 0,-90 140,-90"),
    (']', "0,700 140,700 140,-90 0,-90"),
    ('{', "170,700 @170,600,90,100,90,180 80,400 0,305 80,210 80,10 @170,10,90,100,180,270"),
    ('}', "0,700 @0,600,90,100,90,0 90,400 170,305 90,210 90,10 @0,10,90,100,0,-90"),
    ('<', "330,500 0,270 330,40"),
    ('>', "0,500 330,270 0,40"),
    ('%', "0,0 440,640 / @95,520,95,115,0,360 / @345,120,95,115,0,360"),
    ('\'', "0,640 0,480"),
    ('"', "0,640 0,480 / 130,640 130,480"),
    ('`', "0,640 90,540"),
    ('_', "0,-90 420,-90"),
    ('|', "0,-120 0,720"),
    ('*', "150,640 150,340 / 20,565 280,415 / 20,415 280,565"),
    ('#', "120,0 180,640 / 320,0 380,640 / 0,210 480,210 / 20,430 500,430"),
    ('$', "@205,464,185,146,35,270 @205,164,205,154,90,-145 / 205,-70 205,710"),
    ('&', "470,0 95,420 @200,515,125,125,205,-40 45,265 @185,150,180,150,140,300 440,270"),
    ('@', "@300,260,130,140,0,360 / 430,400 430,220 @505,220,75,100,180,360 580,270 @300,270,280,330,0,290"),
    ('^', "0,430 150,640 300,430"),
    ('~', "0,230 @95,230,95,85,180,20 @285,280,100,85,200,360"),
    ('£', "@230,480,150,160,20,180 80,0 / 0,0 380,0 / 0,300 270,300"),
    ('€', "@320,320,250,320,48,312 / 0,395 330,395 / 0,245 310,245"),
    ('°', "@95,530,95,105,0,360"),
    ('×', "0,90 340,430 / 0,430 340,90"),
    ('·', "!0,250,52"),
    ('•', "!60,250,95"),
    ('–', "0,250 380,250"),
    ('—', "0,250 640,250"),
    ('…', "!0,12,52 / !200,12,52 / !400,12,52"),
    ('‘', "35,640 0,520"),
    ('’', "35,640 0,520"),
    ('“', "35,640 0,520 / 165,640 130,520"),
    ('”', "35,640 0,520 / 165,640 130,520"),
    ('„', "35,20 0,-110 / 165,20 130,-110"),
    ('«', "180,420 0,240 180,60 / 380,420 200,240 380,60"),
    ('»', "0,420 180,240 0,60 / 200,420 380,240 200,60"),
    ('¡', "0,430 0,-180 / !0,440,52"),
    ('¿', "@170,-20,170,170,350,130 170,200 170,250 / !170,440,52"),
    ('©', "@320,320,320,320,0,360 / @320,320,150,150,48,312"),
    ('→', "0,270 560,270 / 340,490 560,270 340,50"),
    ('←', "560,270 0,270 / 220,490 0,270 220,50"),
    ('ß', "0,0 0,470 @165,470,165,170,180,-60 200,330 @215,165,175,165,90,-110"),
    ('ø', "@210,230,210,230,0,360 / 20,-20 400,480"),
    ('Ø', "@310,320,310,320,0,360 / 60,-20 560,660"),
    ('æ', "@180,230,180,230,0,360 / 360,460 360,235 720,235 @540,230,180,230,1,312"),
    ('Æ', "0,0 280,640 700,640 / 90,200 330,200 / 330,640 330,0 700,0 / 330,330 650,330"),
    ('œ', "@210,230,210,230,0,360 / 420,235 800,235 @610,230,190,230,1,312"),
    ('ł', "90,640 90,95 @185,95,95,95,180,275 / 0,270 185,390"),
    ('Ł', "90,640 90,0 435,0 / 0,250 230,410"),
    ('đ', "@200,230,200,230,0,360 / 400,640 400,0 / 260,540 510,540"),
    ('ı', "0,0 0,460"),
];

/// Small letters and capitals with something above or below: (letters, on what, mark).
pub const ACCENTS: &[(&str, &str, char)] = &[
    ("àèìòùÀÈÌÒÙ", "aeıouAEIOU", '`'),
    ("áéíóúýćńśźÁÉÍÓÚÝĆŃŚŹ", "aeıouycnszAEIOUYCNSZ", '\''),
    ("âêîôûÂÊÎÔÛ", "aeıouAEIOU", '^'),
    ("ãñõÃÑÕ", "anoANO", '~'),
    ("äëïöüÿÄËÏÖÜ", "aeıouyAEIOU", ':'),
    ("åůÅŮ", "auAU", 'o'),
    ("čďěňřšťžČĎĚŇŘŠŤŽ", "cdenrstzCDENRSTZ", 'v'),
    ("çşÇŞ", "csCS", ','),
    ("ąęĄĘ", "aeAE", ';'),
    ("żŻİ", "zZI", '.'),
    ("őűŐŰ", "ouOU", '"'),
    ("ğĞ", "gG", 'u'),
];

/// A mark above or below, around `x = 0`; `y` counts from the top of its letter, or from the
/// baseline for those below.
pub fn mark(kind: char) -> &'static str {
    match kind {
        '`' => "-70,190 40,95",
        '\'' => "70,190 -40,95",
        '^' => "-105,95 0,190 105,95",
        'v' => "-105,190 0,95 105,190",
        '~' => "-130,115 @-65,115,65,60,180,20 @65,155,65,60,200,360",
        ':' => "!-100,150,48 / !100,150,48",
        'o' => "@0,150,70,70,0,360",
        '.' => "!0,150,50",
        '"' => "-20,190 -80,95 / 120,190 60,95",
        'u' => "@0,180,110,95,190,350",
        ',' => "0,-10 30,-110 @-20,-125,55,55,30,-120",
        ';' => "90,0 @110,-100,70,70,140,300",
        _ => "",
    }
}

/// A path, and whether it is filled.
#[derive(Clone, Debug)]
pub struct Path {
    /// Where it goes.
    pub points: Vec<Vec2>,
    /// Whether it is a shape rather than a line.
    pub filled: bool,
}

/// The paths of one letter, as they are written in [`LETTERS`]. What makes no sense is left out.
pub fn read(text: &str) -> Vec<Path> {
    let numbers = |s: &str| -> Vec<f32> { s.split(',').filter_map(|n| n.parse().ok()).collect() };
    text.split(" / ")
        .map(|path| {
            let filled = path.starts_with(['#', '!']);
            let mut points: Vec<Vec2> = Vec::new();
            let mut arc = |c: Vec2, r: Vec2, from: f32, to: f32| {
                let steps = ((to - from).abs() / 11.0).ceil().max(1.0);
                points.extend((0..=steps as usize).map(|i| c + r * Vec2::from_angle((from + (to - from) * i as f32 / steps).to_radians())));
            };
            for word in path.trim_start_matches('#').split_whitespace() {
                match (word.as_bytes().first(), numbers(word.trim_start_matches(['@', '&', '!'])).as_slice()) {
                    (Some(b'@'), &[x, y, rx, ry, a, b]) => arc(Vec2::new(x, y), Vec2::new(rx, ry), a, b),
                    (Some(b'!'), &[x, y, r]) => arc(Vec2::new(x, y), Vec2::splat(r), 0.0, 360.0),
                    (Some(b'&'), &[x0, y0, x1, y1, r]) => {
                        for (x, y, a) in [(x1 - r, y1 - r, 0.0), (x0 + r, y1 - r, 90.0), (x0 + r, y0 + r, 180.0), (x1 - r, y0 + r, 270.0)] {
                            arc(Vec2::new(x, y), Vec2::splat(r), a, a + 90.0);
                        }
                        arc(Vec2::new(x1 - r, y1 - r), Vec2::splat(r), 0.0, 0.0);
                    }
                    (_, &[x, y]) => arc(Vec2::new(x, y), Vec2::ZERO, 0.0, 0.0),
                    _ => {}
                }
            }
            points.dedup_by(|a, b| a.distance(*b) < 0.5);
            Path { points, filled }
        })
        .collect()
}

/// A closed outline in font units.
pub type Contour = Vec<(i16, i16)>;

fn whole(points: impl Iterator<Item = Vec2>) -> Contour {
    points.map(|p| (p.x.round() as i16, p.y.round() as i16)).collect()
}

/// A line of some width: an outline for each stretch that bends gently, and a disc at every end
/// and sharp corner.
fn round_stroke(points: &[Vec2], half: f32, out: &mut Vec<Contour>) {
    let disc = |at: Vec2| whole((0..16).map(move |i| at + Vec2::from_angle(-i as f32 / 16.0 * std::f32::consts::TAU) * half));
    let mut from = 0;
    for i in 0..points.len() {
        let last = i + 1 == points.len();
        let sharp = i > 0 && !last && (points[i] - points[i - 1]).angle_to(points[i + 1] - points[i]).abs() > 0.45;
        if i == 0 || last || sharp {
            out.push(disc(points[i]));
        }
        if i > from && (last || sharp) {
            let run = &points[from..=i];
            // At a bend the side is moved out along the middle of the two directions.
            let side = |k: usize| {
                let before = if k > 0 { (run[k] - run[k - 1]).normalize_or_zero() } else { Vec2::ZERO };
                let after = if k + 1 < run.len() { (run[k + 1] - run[k]).normalize_or_zero() } else { Vec2::ZERO };
                let way = (before + after).normalize_or(Vec2::X);
                let straight = if before == Vec2::ZERO { after } else { before };
                way.perp() * half / way.dot(straight).max(0.5)
            };
            out.push(whole((0..run.len()).map(|k| run[k] + side(k)).chain((0..run.len()).rev().map(|k| run[k] - side(k)))));
            from = i;
        }
    }
}

/// The outlines around paths, as wide as twice `half`, moved `by`.
pub fn outline(paths: &[Path], half: f32, by: Vec2) -> Vec<Contour> {
    let mut out = Vec::new();
    for path in paths {
        let mut points: Vec<Vec2> = path.points.iter().map(|p| *p + by).collect();
        if !path.filled {
            round_stroke(&points, half, &mut out);
            continue;
        }
        let area: f32 = (0..points.len()).map(|i| points[i].perp_dot(points[(i + 1) % points.len()])).sum();
        if area > 0.0 {
            points.reverse();
        }
        out.push(whole(points.iter().copied()));
    }
    out
}


/// What reads better in small sizes than its round sister in [`LETTERS`].
const CLEAR: &[(char, &str)] = &[
    ('a', "@175,300,170,160,146,0 345,0 / 345,272 160,272 @150,136,150,136,90,270 @160,170,185,170,270,350"),
    ('t', "95,585 95,110 @205,110,110,110,180,275 / 0,460 225,460"),
    ('f', "85,0 85,520 @200,520,115,120,180,82 / 0,460 215,460"),
    ('y', "0,460 192,0 / 385,460 192,0 150,-105 @70,-85,90,105,-20,-90 25,-190"),
    ('g', "@200,230,200,230,0,360 / 400,460 400,-20 @205,-20,195,170,0,-140"),
    ('1', "85,520 235,640 235,0"),
    ('k', "0,640 0,0 / 325,460 28,176 / 122,266 345,0"),
    ('K', "0,0 0,640 / 410,640 28,250 / 145,372 430,0"),
    ('G', "@290,320,290,320,45,335 / 330,310 572,310 572,150"),
    ('Q', "@310,320,310,320,0,360 / 380,170 590,-40"),
    ('J', "290,640 290,170 @145,170,145,170,0,-160"),
];

/// What tells itself apart in code, where all are as wide as each other.
const CODE: &[(char, &str)] = &[
    ('0', "@210,320,210,320,0,360 / 130,200 290,440"),
    ('1', "60,510 215,640 215,0 / 50,0 380,0"),
    ('i', "60,460 220,460 220,0 / 40,0 400,0 / !205,640,54"),
    ('j', "70,460 280,460 280,-70 @160,-70,120,120,0,-110 / !265,640,54"),
    ('l', "50,640 215,640 215,110 @325,110,110,110,180,275"),
    ('I', "40,640 380,640 / 210,640 210,0 / 40,0 380,0"),
    ('r', "60,460 60,0 / 60,250 @250,250,190,210,180,55"),
    ('f', "150,0 150,510 @285,510,135,130,180,70 / 20,430 370,430"),
    ('t', "130,600 130,120 @255,120,125,120,180,290 / 0,460 370,460"),
    ('*', "200,480 200,160 / 60,400 340,240 / 60,240 340,400"),
];

/// How a font is made of the letters here.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Face {
    /// How wide its lines are, in thousandths of its size.
    pub weight: f32,
    /// How wide a line lying down is, against one that stands.
    pub flat: f32,
    /// The air on either side of an upright line, in thousandths of its size.
    pub air: f32,
    /// How wide everything is, against how it is drawn.
    pub wide: f32,
    /// All as wide as each other, as code wants them.
    pub even: bool,
    /// The size, in pixels, at which every letter is a whole number of them wide, or 0. There all
    /// upright lines can be sharp and all gaps even at once.
    pub sharp_at: f32,
}

impl Face {
    /// For words.
    pub const PLAIN: Self = Self { weight: 84.0, flat: 0.88, air: 56.0, wide: 0.93, even: false, sharp_at: 14.0 };
    /// For headings and what is meant to stand out.
    pub const HEAVY: Self = Self { weight: 116.0, flat: 0.86, air: 50.0, wide: 0.95, even: false, sharp_at: 14.0 };
    /// For code.
    pub const CODE: Self = Self { weight: 78.0, flat: 0.9, air: 48.0, wide: 1.0, even: true, sharp_at: 14.0 };

    /// How wide everything is in an even font, and how much of it a letter may fill.
    const CELL: f32 = 600.0;
    /// The same for a digit in a font for words: running numbers stand still.
    const DIGIT: f32 = 430.0;
    /// How wide a space is.
    const SPACE: f32 = 270.0;

    /// So wide that it is a whole number of pixels at the size this font is made for.
    fn whole(&self, wide: f32) -> f32 {
        if self.sharp_at <= 0.0 {
            return wide;
        }
        let one = 1000.0 / self.sharp_at;
        (wide / one).round().max(1.0) * one
    }

    /// The paths of a letter as this font draws it.
    fn paths(&self, ch: char) -> Option<Vec<Path>> {
        let of = |list: &[(char, &'static str)]| list.iter().find(|(c, _)| *c == ch).map(|(_, t)| *t);
        let text = self.even.then(|| of(CODE)).flatten().or_else(|| of(CLEAR)).or_else(|| of(LETTERS))?;
        Some(read(text))
    }

    /// The font file.
    pub fn build(&self, family: &str) -> Vec<u8> {
        let half = self.weight * 0.5;
        let space = self.whole(if self.even { Self::CELL } else { Self::SPACE });
        let mut glyphs = vec![Glyph { advance: 500, contours: cut(&read("60,0 440,0 440,640 60,640 60,0"), 24.0, 1.0) }, Glyph { advance: space as u16, contours: vec![] }];
        let mut map = vec![(b' ' as u16, 1), (0xA0, 1), (0x202F, 1)];
        let mut add = |ch: char, mut paths: Vec<Path>| {
            let ends = |paths: &[Path]| paths.iter().flat_map(|p| p.points.iter()).fold((f32::MAX, f32::MIN), |(l, h), p| (l.min(p.x), h.max(p.x)));
            let (low, high) = ends(&paths);
            if low > high {
                return;
            }
            let digit = ch.is_ascii_digit();
            let most = Self::CELL - self.weight - self.air;
            let squeeze = if self.even { (most / (high - low).max(1.0)).min(1.0) } else { self.wide };
            for p in paths.iter_mut().filter(|p| !p.filled) {
                p.points.iter_mut().for_each(|p| p.x *= squeeze);
            }
            // (Dots keep their shape and only move.)
            for p in paths.iter_mut().filter(|p| p.filled) {
                let (l, h) = p.points.iter().fold((f32::MAX, f32::MIN), |(l, h), p| (l.min(p.x), h.max(p.x)));
                let by = (l + h) * 0.5 * (squeeze - 1.0);
                p.points.iter_mut().for_each(|p| p.x += by);
            }
            let mut contours = cut(&paths, half, self.flat);
            let edge = contours.iter().flatten().fold((i16::MAX, i16::MIN), |(l, h), p| (l.min(p.0), h.max(p.0)));
            let ink = f32::from(edge.1 - edge.0);
            let (left, advance) = if self.even {
                ((Self::CELL - ink) * 0.5, Self::CELL)
            } else if digit {
                let cell = Self::DIGIT * self.wide + self.weight + self.air * 1.1;
                ((cell - ink) * 0.5, cell)
            } else {
                let (l, r) = (self.side(&contours, edge, true), self.side(&contours, edge, false));
                (l, l + ink + r)
            };
            // (What is added or taken goes to both sides.)
            let whole = self.whole(advance);
            let (left, advance) = (left + (whole - advance) * 0.5, whole);
            let by = (left - f32::from(edge.0)).round() as i16;
            contours.iter_mut().flatten().for_each(|p| p.0 += by);
            map.push((ch as u16, glyphs.len() as u16));
            glyphs.push(Glyph { advance: advance.round() as u16, contours });
        };
        for (ch, _) in LETTERS {
            add(*ch, self.paths(*ch).unwrap_or_default());
        }
        for (all, on, kind) in ACCENTS {
            for (ch, base) in all.chars().zip(on.chars()) {
                let Some(mut paths) = self.paths(base) else { continue };
                if matches!(base, 'i' | 'j') && !matches!(kind, ',' | ';') {
                    paths.retain(|p| !p.filled);
                }
                let middle = paths.iter().flat_map(|p| p.points.iter()).fold((f32::MAX, f32::MIN), |(l, h), p| (l.min(p.x), h.max(p.x)));
                let top = if matches!(kind, ',' | ';') { 0.0 } else if base.is_uppercase() || base == 'd' || base == 't' { 640.0 } else { 460.0 };
                let by = Vec2::new((middle.0 + middle.1) * 0.5, if top > 600.0 { top - 5.0 } else { top + 5.0 });
                paths.extend(read(mark(*kind)).into_iter().map(|p| Path { points: p.points.iter().map(|q| *q + by).collect(), ..p }));
                add(ch, paths);
            }
        }
        ttf::build(family, &glyphs, map)
    }

    /// The air on one side of a letter: less where it is round, slants or is open, so that all
    /// letters seem as far from each other.
    fn side(&self, contours: &[Contour], edge: (i16, i16), left: bool) -> f32 {
        /// How far in one looks for ink, how many rows are looked at, and how much of the hollow counts.
        const DEEP: f32 = 150.0;
        const ROWS: usize = 9;
        const COUNTS: f32 = 0.42;
        let (low, high) = contours.iter().flatten().fold((i16::MAX, i16::MIN), |(l, h), p| (l.min(p.1), h.max(p.1)));
        let (low, high) = (f32::from(low.max(-20)), f32::from(high.min(700)));
        let hollow = |y: f32| -> f32 {
            let mut near = DEEP;
            for c in contours {
                for (i, a) in c.iter().enumerate() {
                    let b = c[(i + 1) % c.len()];
                    let (a, b) = (Vec2::new(a.0.into(), a.1.into()), Vec2::new(b.0.into(), b.1.into()));
                    if (a.y - y) * (b.y - y) <= 0.0 && a.y != b.y {
                        let x = a.x + (b.x - a.x) * (y - a.y) / (b.y - a.y);
                        near = near.min(if left { x - f32::from(edge.0) } else { f32::from(edge.1) - x });
                    }
                }
            }
            near.max(0.0)
        };
        let mean = (0..ROWS).map(|i| hollow(low + (high - low) * (i as f32 + 0.5) / ROWS as f32)).sum::<f32>() / ROWS as f32;
        (self.air - mean * COUNTS).max(4.0)
    }
}

/// The outlines around paths, with clean cuts at their ends and sharp corners. `flat`: how wide a
/// line lying down is, against one that stands. All of it stands on the baseline.
fn cut(paths: &[Path], half: f32, flat: f32) -> Vec<Contour> {
    let mut out = Vec::new();
    for path in paths {
        let mut points: Vec<Vec2> = path.points.iter().map(|p| *p + Vec2::Y * half * flat).collect();
        if path.filled {
            if points.first() == points.last() {
                points.pop();
            }
            let area: f32 = (0..points.len()).map(|i| points[i].perp_dot(points[(i + 1) % points.len()])).sum();
            if area > 0.0 {
                points.reverse();
            }
            out.push(whole(points.into_iter()));
            continue;
        }
        // (The pen is lower than it is wide: drawn round in a taller world.)
        points.iter_mut().for_each(|p| p.y /= flat);
        for mut c in crisp(&points, half) {
            c.iter_mut().for_each(|p| p.y *= flat);
            out.push(whole(c.into_iter()));
        }
    }
    out
}

/// A line of some width, going on around its corners.
fn crisp(points: &[Vec2], half: f32) -> Vec<Vec<Vec2>> {
    /// Straighter than this an end belongs to a line rather than to an arc, in font units.
    const LONG: f32 = 62.0;
    /// A corner sharper than this is cut off, for its tip would be far away.
    const TIP: f32 = 2.4;
    let n = points.len();
    if n < 2 {
        return Vec::new();
    }
    let ring = n > 3 && points[0].distance(points[n - 1]) < 1.0;
    let way = |i: usize| (points[i + 1] - points[i]).normalize_or(Vec2::X);
    let mut out = Vec::new();
    let mut from = 0;
    let (mut left, mut right): (Vec<Vec2>, Vec<Vec2>) = (Vec::new(), Vec::new());
    let mut close = |left: &mut Vec<Vec2>, right: &mut Vec<Vec2>| {
        right.reverse();
        left.append(right);
        out.push(std::mem::take(left));
    };
    for i in 0..n {
        let before = if i > 0 { Some(way(i - 1)) } else if ring { Some(way(n - 2)) } else { None };
        let after = if i + 1 < n { Some(way(i)) } else if ring { Some(way(0)) } else { None };
        let (l, r) = match (before, after) {
            (Some(b), Some(a)) => {
                let along = (b + a).normalize_or(b.perp());
                let reach = 1.0 / along.dot(b).max(0.01);
                if reach > TIP {
                    // Back nearly the way it came: this line ends here, the next one begins.
                    let end = b.perp() * half;
                    let tip = b * half * 0.35;
                    if i > from {
                        left.push(points[i] + end + tip);
                        right.push(points[i] - end + tip);
                        close(&mut left, &mut right);
                    }
                    let start = a.perp() * half;
                    from = i;
                    left.push(points[i] + start - a * half * 0.35);
                    right.push(points[i] - start - a * half * 0.35);
                    continue;
                }
                let side = along.perp() * half * reach;
                (points[i] + side, points[i] - side)
            }
            // An end.
            (b, a) => {
                let out_way = b.unwrap_or_else(|| -a.unwrap_or(Vec2::X));
                let length = if b.is_some() { points[i].distance(points[i - 1]) } else { points[i].distance(points[i + 1]) };
                let side = b.or(a).unwrap_or(Vec2::X).perp() * half;
                if length < LONG {
                    (points[i] + side, points[i] - side)
                } else {
                    // Lines end flat: those that go up and down on a level, the others upright.
                    let steep = out_way.y.abs() > 0.55;
                    let flat = |p: Vec2| {
                        let to = if steep { points[i].y + out_way.y.signum() * half } else { points[i].x + out_way.x.signum() * half };
                        let k = if steep { (to - p.y) / out_way.y } else { (to - p.x) / out_way.x };
                        p + out_way * k
                    };
                    (flat(points[i] + side), flat(points[i] - side))
                }
            }
        };
        left.push(l);
        right.push(r);
    }
    close(&mut left, &mut right);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_letter_is_there_and_has_an_inside() {
        for ch in (33u8..127).map(char::from) {
            assert!(LETTERS.iter().any(|(c, _)| *c == ch), "{ch} is missing");
        }
        for (all, on, kind) in ACCENTS {
            assert_eq!(all.chars().count(), on.chars().count(), "{all}");
            assert!(!mark(*kind).is_empty());
        }
        for (name, face) in [("plain", Face::PLAIN), ("heavy", Face::HEAVY), ("code", Face::CODE)] {
            for (ch, _) in LETTERS {
                let c = cut(&face.paths(*ch).unwrap(), face.weight * 0.5, face.flat);
                assert!(!c.is_empty() && c.iter().all(|c| c.len() > 2), "{name} {ch}");
                assert!(c.iter().flatten().all(|p| (-420..1000).contains(&p.0) && (-420..1000).contains(&p.1)), "{name} {ch} flies off");
            }
            for n in [100.0, 333.0, 611.0] {
                let pixels = face.whole(n) * face.sharp_at / 1000.0;
                assert!((pixels - pixels.round()).abs() < 1e-3 && (face.whole(n) - n).abs() <= 500.0 / face.sharp_at + 1e-3, "{name} {n}");
            }
            let bytes = face.build(name);
            if let Some(dir) = std::env::var_os("LETTERS") {
                std::fs::write(std::path::Path::new(&dir).join(format!("{name}.ttf")), &bytes).unwrap();
            }
            assert!(bytes.len() > 20_000);
        }
    }
}
