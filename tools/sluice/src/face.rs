//! Sluice's lettering and its small pictures, drawn as strokes in code: round ends, small
//! letters as well as capitals, and the accents of most of Europe. Anything else (other
//! scripts, emoji) comes from the fonts of the system.

use bevy::{prelude::*, text::GenericFontFamily};
use oz_core::ttf::{self, Glyph};

/// Paths, parted by ` / `. Within one: `x,y` a point; `@cx,cy,rx,ry,a,b` an arc from angle `a`
/// to `b` in degrees, going on from the point before; `&x0,y0,x1,y1,r` a box with round corners;
/// `!x,y,r` a full circle. A path that begins with `#` is filled. Capitals are 640 high, small
/// letters 460.
const LETTERS: &[(char, &str)] = &[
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
const ACCENTS: &[(&str, &str, char)] = &[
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
fn mark(kind: char) -> &'static str {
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

/// The small pictures, as characters of their own.
pub mod icon {
    pub const DOWN: char = '\u{E000}';
    pub const UP: char = '\u{E001}';
    pub const COPY: char = '\u{E002}';
    pub const LOCK: char = '\u{E003}';
    pub const UNLOCK: char = '\u{E004}';
    pub const FOLDER: char = '\u{E005}';
    pub const FILE: char = '\u{E006}';
    pub const PICTURE: char = '\u{E007}';
    pub const MUSIC: char = '\u{E008}';
    pub const FILM: char = '\u{E009}';
    pub const BOX: char = '\u{E00A}';
    pub const CODE: char = '\u{E00B}';
    pub const APP: char = '\u{E00C}';
    pub const PLAY: char = '\u{E00D}';
    pub const PAUSE: char = '\u{E00E}';
    pub const CLOSE: char = '\u{E00F}';
    pub const CHECK: char = '\u{E010}';
    pub const HEART: char = '\u{E011}';
    pub const LOVED: char = '\u{E012}';
    pub const SEARCH: char = '\u{E013}';
    pub const TUNE: char = '\u{E014}';
    pub const PERSON: char = '\u{E015}';
    pub const CHAT: char = '\u{E016}';
    pub const SEND: char = '\u{E017}';
    pub const PLUS: char = '\u{E018}';
    pub const BACK: char = '\u{E019}';
    pub const BELL: char = '\u{E01A}';
    pub const LINK: char = '\u{E01B}';
    pub const AGAIN: char = '\u{E01C}';
    pub const SORT: char = '\u{E01D}';
    pub const NEAR: char = '\u{E01E}';
    pub const CLOCK: char = '\u{E01F}';
    pub const MORE: char = '\u{E020}';
    pub const TRASH: char = '\u{E021}';
    pub const PEN: char = '\u{E022}';
    pub const NEXT: char = '\u{E023}';
    pub const OPEN: char = '\u{E024}';
    pub const TEXT: char = '\u{E025}';
    pub const LESS: char = '\u{E026}';
    pub const ERASE: char = '\u{E027}';
}

const ICONS: &[(char, &str)] = &[
    (icon::DOWN, "320,640 320,190 / 130,370 320,180 510,370 / 50,0 590,0"),
    (icon::UP, "320,190 320,640 / 130,450 320,640 510,450 / 50,0 590,0"),
    (icon::COPY, "&190,-10,610,440,70 / 90,200 @90,270,70,70,270,180 20,570 @90,570,70,70,180,90 370,640 @370,570,70,70,90,0 440,560"),
    (icon::LOCK, "&70,-10,570,370,70 / 165,370 165,480 @320,480,155,155,180,0 475,370 / !320,180,45"),
    (icon::UNLOCK, "&70,-10,570,370,70 / 165,370 165,480 @320,480,155,155,180,25 / !320,180,45"),
    (icon::FOLDER, "20,520 20,90 @90,90,70,70,180,270 550,20 @550,90,70,70,270,360 620,410 @550,410,70,70,0,90 330,480 250,590 90,590 @90,520,70,70,90,180 20,400"),
    (icon::FILE, "370,640 170,640 @170,570,70,70,90,180 100,60 @170,60,70,70,180,270 470,-10 @470,60,70,70,270,360 540,470 370,640 370,470 540,470"),
    (icon::PICTURE, "&20,50,620,590,80 / 40,150 210,330 330,210 430,310 600,150 / !440,450,52"),
    (icon::MUSIC, "220,100 220,590 560,640 560,150 / !135,95,85 / !475,145,85"),
    (icon::FILM, "&20,50,620,590,80 / #250,190 250,450 460,320"),
    (icon::BOX, "60,430 60,60 @120,60,60,60,180,270 520,0 @520,60,60,60,270,360 580,430 / 10,440 630,440 630,610 10,610 10,440 / 250,270 390,270"),
    (icon::CODE, "190,520 10,320 190,120 / 450,520 630,320 450,120 / 380,600 260,40"),
    (icon::APP, "&20,50,620,590,80 / 150,430 260,320 150,210 / 330,200 480,200"),
    (icon::PLAY, "#150,60 150,580 570,320"),
    (icon::PAUSE, "200,90 200,550 / 440,90 440,550"),
    (icon::CLOSE, "110,110 530,530 / 110,530 530,110"),
    (icon::CHECK, "50,310 240,110 590,530"),
    (icon::HEART, "320,30 62,318 @176,432,161,161,225,32 320,518 @464,432,161,161,148,-45 320,30"),
    (icon::LOVED, "#320,30 62,318 @176,432,161,161,225,32 320,518 @464,432,161,161,148,-45 320,30"),
    (icon::SEARCH, "@265,375,225,225,0,360 / 430,210 610,30"),
    (icon::TUNE, "40,530 600,530 / 40,320 600,320 / 40,110 600,110 / !210,530,85 / !440,320,85 / !250,110,85"),
    (icon::PERSON, "@320,470,155,155,0,360 / 50,-10 @320,-10,270,250,180,0"),
    (icon::CHAT, "&20,150,620,620,110 / #150,170 150,0 330,170"),
    (icon::SEND, "20,340 620,610 390,10 290,270 20,340 / 290,270 610,600"),
    (icon::PLUS, "320,70 320,570 / 70,320 570,320"),
    (icon::BACK, "610,320 40,320 / 270,550 40,320 270,90"),
    (icon::BELL, "50,130 590,130 / 90,130 140,240 140,390 @320,390,180,210,180,0 500,240 550,130 / 250,0 390,0"),
    (icon::LINK, "260,450 160,450 @160,320,130,130,90,270 260,190 / 380,450 480,450 @480,320,130,130,90,-90 380,190 / 220,320 420,320"),
    (icon::AGAIN, "@320,310,260,260,45,345 / 505,640 505,490 350,490"),
    (icon::SORT, "170,610 170,40 / 30,180 170,40 310,180 / 400,560 630,560 / 400,330 560,330 / 400,100 490,100"),
    (icon::NEAR, "!320,70,60 / @320,70,230,230,38,142 / @320,70,430,430,42,138"),
    (icon::CLOCK, "@320,320,300,300,0,360 / 320,490 320,320 430,250"),
    (icon::MORE, "!110,320,62 / !320,320,62 / !530,320,62"),
    (icon::TRASH, "50,520 590,520 / 230,520 230,640 410,640 410,520 / 120,520 160,0 480,0 520,520"),
    (icon::PEN, "50,20 90,190 480,580 600,460 210,70 50,20"),
    (icon::NEXT, "220,560 460,320 220,80"),
    (icon::OPEN, "280,570 60,570 60,10 610,10 610,230 / 380,630 620,630 620,390 / 610,620 300,310"),
    (icon::TEXT, "60,560 580,560 / 60,390 580,390 / 60,220 580,220 / 60,50 370,50"),
    (icon::LESS, "70,320 570,320"),
    (icon::ERASE, "200,560 610,560 610,80 200,80 10,320 200,560 / 290,410 450,240 / 450,410 290,240"),
];

/// A path, and whether it is filled.
struct Path {
    points: Vec<Vec2>,
    filled: bool,
}

/// Only our own tables come here; what makes no sense is left out.
fn read(text: &str) -> Vec<Path> {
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

type Contour = Vec<(i16, i16)>;

fn whole(points: impl Iterator<Item = Vec2>) -> Contour {
    points.map(|p| (p.x.round() as i16, p.y.round() as i16)).collect()
}

/// A line of some width: an outline for each stretch that bends gently, and a disc at every end
/// and sharp corner.
fn stroke(points: &[Vec2], half: f32, out: &mut Vec<Contour>) {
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

fn outline(paths: &[Path], half: f32, by: Vec2) -> Vec<Contour> {
    let mut out = Vec::new();
    for path in paths {
        let mut points: Vec<Vec2> = path.points.iter().map(|p| *p + by).collect();
        if !path.filled {
            stroke(&points, half, &mut out);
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

/// How wide a text is, for its size, near enough to cut it to fit. (What is not ours is taken to
/// be as wide as it is high.)
pub fn width(text: &str, size: f32, bold: bool) -> f32 {
    static WIDE: std::sync::OnceLock<std::collections::HashMap<char, f32>> = std::sync::OnceLock::new();
    let wide = WIDE.get_or_init(|| {
        let plain = LETTERS.iter().map(|(c, text)| {
            let (low, high) = read(text).iter().flat_map(|p| p.points.iter()).fold((f32::MAX, f32::MIN), |(l, h), p| (l.min(p.x), h.max(p.x)));
            (*c, if c.is_ascii_digit() { 430.0 } else { high - low })
        });
        let plain: std::collections::HashMap<char, f32> = plain.collect();
        let marked: Vec<(char, f32)> = ACCENTS.iter().flat_map(|(all, on, _)| all.chars().zip(on.chars())).filter_map(|(c, base)| Some((c, *plain.get(&base)?))).collect();
        plain.into_iter().chain(marked).collect()
    });
    let extra = if bold { 104.0 } else { 77.0 } + 84.0;
    text.chars().map(|c| if c == ' ' { 270.0 } else { wide.get(&c).map_or(1_000.0, |w| w + extra) }).sum::<f32>() * size / 1000.0
}

/// The text, or its beginning and end with dots between, so that it fits. Endings stay: they say
/// what a file is.
pub fn fit(text: &str, size: f32, bold: bool, most: f32) -> String {
    if width(text, size, bold) <= most {
        return text.into();
    }
    let all: Vec<char> = text.chars().collect();
    let tail = 9.min(all.len() / 3);
    let end: String = all[all.len() - tail..].iter().collect();
    let room = most - width(&end, size, bold) - width("…", size, bold);
    let mut used = 0.0;
    let start: String = all[..all.len() - tail].iter().take_while(|c| {
        used += width(c.encode_utf8(&mut [0; 4]), size, bold);
        used <= room
    }).collect();
    format!("{}…{end}", start.trim_end())
}

/// `weight` is the width of the strokes, in thousandths of the size of the text.
fn build(family: &str, weight: f32) -> Vec<u8> {
    const SIDE: f32 = 42.0;
    let half = weight * 0.5;
    let mut glyphs = vec![Glyph { advance: 500, contours: outline(&read("&60,0,440,640,60"), 24.0, Vec2::Y * 24.0) }, Glyph { advance: 270, contours: vec![] }];
    let mut map = vec![(b' ' as u16, 1), (0xA0, 1), (0x202F, 1)];
    let mut add = |ch: char, paths: &[Path], digit: bool| {
        let all = || paths.iter().flat_map(|p| p.points.iter());
        let (low, high) = all().fold((f32::MAX, f32::MIN), |(l, h), p| (l.min(p.x), h.max(p.x)));
        if low > high {
            return;
        }
        // (Digits are all as wide as each other, so running numbers stand still.)
        let (shift, wide) = if digit { ((430.0 - high - low) * 0.5, 430.0) } else { (-low, high - low) };
        let id = glyphs.len() as u16;
        glyphs.push(Glyph { advance: (wide + weight + SIDE * 2.0) as u16, contours: outline(paths, half, Vec2::new(shift + half + SIDE, half)) });
        map.push((ch as u16, id));
    };
    for (ch, text) in LETTERS {
        add(*ch, &read(text), ch.is_ascii_digit());
    }
    for (all, on, kind) in ACCENTS {
        for (ch, base) in all.chars().zip(on.chars()) {
            let Some((_, text)) = LETTERS.iter().find(|(c, _)| *c == base) else { continue };
            let mut paths = read(text);
            let middle = paths.iter().flat_map(|p| p.points.iter()).fold((f32::MAX, f32::MIN), |(l, h), p| (l.min(p.x), h.max(p.x)));
            let top = if matches!(kind, ',' | ';') { 0.0 } else if base.is_uppercase() || base == 'd' || base == 't' { 640.0 } else { 460.0 };
            // (Capitals already reach the top of the line: their marks sit closer.)
            let by = Vec2::new((middle.0 + middle.1) * 0.5, if top > 600.0 { top - 5.0 } else { top + 5.0 });
            paths.extend(read(mark(*kind)).into_iter().map(|p| Path { points: p.points.iter().map(|q| *q + by).collect(), ..p }));
            add(ch, &paths, false);
        }
    }
    for (ch, text) in ICONS {
        let id = glyphs.len() as u16;
        // (All in the same square, so they line up.)
        glyphs.push(Glyph { advance: 760, contours: outline(&read(text), half * 0.94, Vec2::new(60.0, half)) });
        map.push((*ch as u16, id));
    }
    map.push((crate::plain::CARET as u16, glyphs.len() as u16));
    glyphs.push(Glyph { advance: 0, contours: outline(&read("0,-130 0,700"), 34.0, Vec2::Y * half) });
    ttf::build(family, &glyphs, map)
}

#[derive(Resource, Clone)]
pub struct Faces {
    pub text: FontSource,
    pub bold: FontSource,
}

pub fn install(app: &mut App) {
    let mut fonts = app.world_mut().resource_mut::<Assets<Font>>();
    let mut add = |family: &str, weight: f32| {
        let own = fonts.add(Font::from_bytes(build(family, weight)));
        FontSource::List(vec![own.into(), FontSource::Generic(GenericFontFamily::SansSerif), FontSource::Generic(GenericFontFamily::Emoji)])
    };
    let faces = Faces { text: add("Sluice", 77.0), bold: add("Sluice Bold", 104.0) };
    app.insert_resource(faces);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_names_are_cut_in_the_middle() {
        assert_eq!(fit("a.txt", 16.0, false, 200.0), "a.txt");
        let cut = fit("the very long name of a holiday film from last summer.mkv", 16.0, false, 200.0);
        assert!(cut.starts_with("the very") && cut.ends_with(".mkv") && cut.contains('…') && width(&cut, 16.0, false) <= 200.0, "{cut}");
        assert!(fit("ありがとうございます.txt", 16.0, true, 90.0).ends_with("txt"));
        assert_eq!(fit("", 16.0, false, 0.0), "");
    }

    #[test]
    fn both_faces_are_valid_and_complete() {
        for (family, weight) in [("Sluice", 70.0), ("Sluice Bold", 104.0)] {
            let bytes = build(family, weight);
            if let Some(dir) = std::env::var_os("SLUICE_SHOTS") {
                std::fs::write(std::path::Path::new(&dir).join(format!("{family}.ttf")), &bytes).unwrap();
            }
            let mut fonts = bevy::text::FontCx::default();
            let families = fonts.collection.register_fonts(bytes.into(), None);
            assert!(families.len() == 1 && !families[0].1.is_empty());
        }
        for ch in (33u8..127).map(char::from) {
            assert!(LETTERS.iter().any(|(c, _)| *c == ch), "{ch} is missing");
        }
        for (all, on, kind) in ACCENTS {
            assert_eq!(all.chars().count(), on.chars().count(), "{all}");
            assert!(!mark(*kind).is_empty());
        }
        for (ch, text) in LETTERS.iter().chain(ICONS) {
            assert!(read(text).iter().all(|p| p.points.len() > 1 || p.points.len() == 1 && !p.filled), "{ch}: {text}");
        }
    }
}
