//! Everything that can stand in a studio: one line each. What it looks like is in `build`.

use oz_rack::{Form, def::Group, face::{ROWS, UNIT_H, UNIT_W}, modules};
use std::sync::OnceLock;

/// Metres a panel cell measures in a rack, and on things that stand on a desk.
pub const CELL: f32 = 0.042;
pub const DECK_CELL: f32 = 0.036;
/// How high one unit of nineteen-inch gear is, and how wide it is with its ears.
pub const UNIT: f32 = UNIT_H * DECK_CELL;
pub const UNIT_WIDE: f32 = UNIT_W * DECK_CELL;
/// A rack row, with its rails.
pub const ROW: f32 = ROWS * CELL + 0.022;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Shelf {
    Racks,
    Module(Group),
    Desks,
    Seats,
    Lights,
    Plants,
    Walls,
    Fun,
}

impl Shelf {
    pub fn all() -> Vec<Shelf> {
        let mut out = vec![Shelf::Racks];
        out.extend(Group::ALL.into_iter().map(Shelf::Module));
        out.extend([Shelf::Desks, Shelf::Seats, Shelf::Lights, Shelf::Plants, Shelf::Walls, Shelf::Fun]);
        out
    }
    pub fn name(self) -> &'static str {
        match self {
            Shelf::Racks => "RACKS",
            Shelf::Module(g) => g.name(),
            Shelf::Desks => "DESKS & SHELVES",
            Shelf::Seats => "SEATS & RUGS",
            Shelf::Lights => "LIGHTS",
            Shelf::Plants => "PLANTS",
            Shelf::Walls => "WALLS & ACOUSTICS",
            Shelf::Fun => "HANGING OUT",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum What {
    /// Rows of modules, cells wide, the lowest row this high off the floor, leaning back so far.
    Rack { rows: u8, cells: u16, foot: f32, lean: f32 },
    /// Goes in a rack.
    Module(usize),
    /// A wide rack for studio gear, so many units high.
    Bay { units: u8, foot: f32, lean: f32 },
    /// Goes in one of those.
    Unit(usize),
    /// Has a panel and stands by itself.
    Gear(usize),
    Decor,
}

/// What it stands on or hangs from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum On {
    Floor,
    Wall,
    Ceiling,
}

#[derive(Clone, Debug)]
pub struct Item {
    pub key: &'static str,
    pub name: &'static str,
    pub shelf: Shelf,
    pub what: What,
    /// Width, height, depth in metres.
    pub size: [f32; 3],
    pub on: On,
    /// How high the top is that other things can stand on.
    pub top: Option<f32>,
    /// Square metres of open window it is worth to the sound in the room.
    pub soft: f32,
    /// How strong it shines when it is on.
    pub light: f32,
    /// Somewhere to sit, this high.
    pub seat: Option<f32>,
    /// Does something when it is used.
    pub trick: bool,
    /// Colours to choose from start here.
    pub color: u8,
}

/// Colours things come in.
pub const COLORS: [(&str, u32); 14] = [
    ("BLACK", 0x1a1b20), ("CHARCOAL", 0x3b3e47), ("SILVER", 0xb9bec6), ("CREAM", 0xe9dfc8), ("WALNUT", 0x5b3a26), ("OAK", 0xb98a57), ("TEAL", 0x1f7a78), ("NAVY", 0x36405c), ("PLUM", 0x6a3a78),
    ("BRICK", 0xa8452f), ("MUSTARD", 0xd9a02f), ("MOSS", 0x4d6b3a), ("ROSE", 0xd88a92), ("SKY", 0x7fb2d9),
];
/// Colours lamps and signs shine in.
pub const GLOWS: [(&str, u32); 14] = [
    ("WARM", 0xffb066), ("CANDLE", 0xff8a3a), ("WHITE", 0xfff1df), ("ICE", 0xbfe3ff), ("RED", 0xff3040), ("CORAL", 0xff6a4a), ("AMBER", 0xffa21f), ("LIME", 0x9cff3d),
    ("MINT", 0x3dffb0), ("CYAN", 0x2fe6ff), ("BLUE", 0x3f6bff), ("VIOLET", 0x9a4dff), ("PINK", 0xff4dc4), ("ROSE", 0xff8ab8),
];

fn item(key: &'static str, name: &'static str, shelf: Shelf, size: [f32; 3], color: u8) -> Item {
    Item { key, name, shelf, what: What::Decor, size, on: On::Floor, top: None, soft: 0.0, light: 0.0, seat: None, trick: false, color }
}

impl Item {
    fn top(mut self, y: f32) -> Self {
        self.top = Some(y);
        self
    }
    fn soft(mut self, m2: f32) -> Self {
        self.soft = m2;
        self
    }
    fn light(mut self, k: f32) -> Self {
        self.light = k;
        self
    }
    fn seat(mut self, y: f32) -> Self {
        self.seat = Some(y);
        self
    }
    fn on(mut self, on: On) -> Self {
        self.on = on;
        self
    }
    fn trick(mut self) -> Self {
        self.trick = true;
        self
    }
    /// Lamps are coloured by what they shine.
    pub fn glows(&self) -> bool {
        self.light > 0.0
    }
    pub fn module(&self) -> Option<usize> {
        match self.what {
            What::Module(n) | What::Gear(n) | What::Unit(n) => Some(n),
            _ => None,
        }
    }
}

fn rack(key: &'static str, name: &'static str, rows: u8, cells: u16, foot: f32, lean: f32, depth: f32, color: u8) -> Item {
    let high = foot + rows as f32 * ROW + 0.06;
    Item { what: What::Rack { rows, cells, foot, lean }, ..item(key, name, Shelf::Racks, [cells as f32 * CELL + 0.08, high, depth], color) }.top(high)
}

fn bay(key: &'static str, name: &'static str, units: u8, foot: f32, lean: f32, depth: f32, color: u8) -> Item {
    let high = foot + units as f32 * UNIT + 0.07;
    Item { what: What::Bay { units, foot, lean }, ..item(key, name, Shelf::Racks, [UNIT_WIDE + 0.1, high, depth], color) }.top(high)
}

pub fn items() -> &'static [Item] {
    static ALL: OnceLock<Vec<Item>> = OnceLock::new();
    ALL.get_or_init(|| {
        use Shelf::*;
        let mut all = vec![
            rack("rack_wall", "WALL OF MODULES", 5, 56, 0.16, 0.0, 0.42, 4),
            rack("rack_tall", "TALL RACK", 5, 30, 0.16, 0.0, 0.42, 0),
            rack("rack_studio", "STUDIO RACK", 3, 42, 0.42, 0.10, 0.44, 4),
            rack("rack_half", "HALF RACK", 2, 30, 0.5, 0.12, 0.42, 5),
            rack("rack_desk", "DESKTOP CASE", 1, 42, 0.03, 0.22, 0.3, 4),
            rack("rack_two", "DESKTOP DOUBLE", 2, 30, 0.03, 0.14, 0.32, 0),
            rack("rack_mini", "SUITCASE", 1, 24, 0.03, 0.22, 0.28, 9),
            bay("bay_tall", "19 INCH RACK: TALL", 28, 0.12, 0.0, 0.56, 0),
            bay("bay_mid", "19 INCH RACK: STUDIO", 18, 0.12, 0.0, 0.56, 4),
            bay("bay_lean", "19 INCH RACK: LEANING", 12, 0.34, 0.24, 0.56, 5),
            bay("bay_low", "19 INCH RACK: SIDECAR", 10, 0.12, 0.0, 0.54, 5),
            bay("bay_road", "19 INCH RACK: ON WHEELS", 8, 0.14, 0.0, 0.6, 1),
            bay("bay_desk", "19 INCH RACK: DESKTOP", 4, 0.03, 0.2, 0.42, 4),
            item("tape", "CASSETTE", Module(Group::Tape), [0.106, 0.014, 0.068], 3),
            item("tape_case", "CASSETTE DRAWERS", Module(Group::Tape), [0.36, 0.24, 0.2], 4).top(0.24),
            item("desk_big", "STUDIO DESK", Desks, [2.4, 0.76, 0.95], 4).top(0.76),
            item("desk_mid", "DESK", Desks, [1.6, 0.76, 0.8], 5).top(0.76),
            item("desk_corner", "BENCH", Desks, [3.2, 0.76, 0.7], 5).top(0.76),
            item("stand_keys", "KEYBOARD STAND", Desks, [1.3, 0.74, 0.4], 0).top(0.74),
            item("table_low", "COFFEE TABLE", Desks, [1.1, 0.38, 0.6], 4).top(0.38),
            item("table_round", "SIDE TABLE", Desks, [0.5, 0.52, 0.5], 3).top(0.52),
            item("shelf_tall", "BOOKSHELF", Desks, [1.0, 2.0, 0.34], 5).top(2.0).soft(1.6),
            item("shelf_records", "RECORD SHELF", Desks, [1.5, 0.82, 0.4], 4).top(0.82).soft(1.0),
            item("stand_speaker", "SPEAKER STAND", Desks, [0.34, 0.95, 0.34], 0).top(0.95),
            item("crate", "CRATE", Desks, [0.44, 0.4, 0.44], 5).top(0.4),
            item("chair", "DESK CHAIR", Seats, [0.62, 1.1, 0.62], 0).seat(0.48).soft(0.3),
            item("stool", "STOOL", Seats, [0.38, 0.5, 0.38], 0).seat(0.5),
            item("bench", "PIANO BENCH", Seats, [0.8, 0.5, 0.36], 0).seat(0.5),
            item("sofa", "SOFA", Seats, [2.1, 0.8, 0.95], 6).seat(0.42).soft(2.6),
            item("armchair", "ARMCHAIR", Seats, [1.0, 0.85, 0.95], 10).seat(0.42).soft(1.4),
            item("beanbag", "BEANBAG", Seats, [0.95, 0.65, 0.95], 9).seat(0.32).soft(1.1),
            item("rug_round", "ROUND RUG", Seats, [2.4, 0.02, 2.4], 8).soft(1.6),
            item("rug_long", "WOVEN RUG", Seats, [3.0, 0.02, 1.9], 9).soft(2.0),
            item("rug_plain", "PLAIN RUG", Seats, [2.4, 0.02, 1.6], 1).soft(1.5),
            item("lamp_floor", "FLOOR LAMP", Lights, [0.45, 1.7, 0.45], 0).light(1.0),
            item("lamp_desk", "DESK LAMP", Lights, [0.2, 0.5, 0.36], 0).light(0.5),
            item("lamp_paper", "PAPER LANTERN", Lights, [0.5, 0.75, 0.5], 0).on(On::Ceiling).light(1.1),
            item("lamp_pendant", "PENDANT", Lights, [0.36, 0.9, 0.36], 0).on(On::Ceiling).light(1.0),
            item("lamp_tube", "LIGHT TUBE", Lights, [0.1, 1.5, 0.1], 11).light(0.7),
            item("lamp_bar", "WALL BAR", Lights, [1.4, 0.06, 0.06], 12).on(On::Wall).light(0.7),
            item("lamp_ring", "WALL RING", Lights, [0.9, 0.9, 0.06], 9).on(On::Wall).light(0.8),
            item("lamp_salt", "SALT LAMP", Lights, [0.18, 0.24, 0.18], 1).light(0.35),
            item("lamp_lava", "LAVA LAMP", Lights, [0.16, 0.46, 0.16], 5).light(0.35),
            item("fairy", "FAIRY LIGHTS", Lights, [2.4, 0.4, 0.08], 0).on(On::Wall).light(0.35),
            item("neon_note", "NEON: NOTES", Lights, [0.9, 0.7, 0.06], 12).on(On::Wall).light(0.8),
            item("neon_wave", "NEON: WAVE", Lights, [1.5, 0.5, 0.06], 9).on(On::Wall).light(0.8),
            item("neon_live", "NEON: ON AIR", Lights, [0.9, 0.32, 0.08], 4).on(On::Wall).light(0.6),
            item("neon_moon", "NEON: MOON", Lights, [0.7, 0.8, 0.06], 0).on(On::Wall).light(0.8),
            item("disco", "MIRROR BALL", Lights, [0.5, 0.8, 0.5], 2).on(On::Ceiling).light(0.6),
            item("plant_palm", "PALM", Plants, [1.1, 1.9, 1.1], 3).soft(0.5),
            item("plant_split", "SPLIT-LEAF", Plants, [1.0, 1.2, 1.0], 9).soft(0.5),
            item("plant_snake", "SNAKE PLANT", Plants, [0.36, 0.8, 0.36], 3).soft(0.2),
            item("plant_fern", "FERN", Plants, [0.6, 0.5, 0.6], 6).soft(0.2),
            item("plant_cactus", "CACTUS", Plants, [0.22, 0.42, 0.22], 9),
            item("plant_hang", "HANGING IVY", Plants, [0.6, 1.0, 0.6], 3).on(On::Ceiling).soft(0.3),
            item("plant_bonsai", "BONSAI", Plants, [0.4, 0.42, 0.3], 7).soft(0.1),
            item("foam", "FOAM TILE", Walls, [0.9, 0.9, 0.08], 1).on(On::Wall).soft(0.75),
            item("panel_wood", "WOOD DIFFUSER", Walls, [1.2, 0.9, 0.12], 5).on(On::Wall).soft(0.45),
            item("panel_cloth", "CLOTH PANEL", Walls, [0.7, 1.3, 0.08], 6).on(On::Wall).soft(0.85),
            item("trap", "BASS TRAP", Walls, [0.45, 2.2, 0.45], 1).soft(1.6),
            item("curtain", "CURTAIN", Walls, [1.6, 2.4, 0.14], 8).on(On::Wall).soft(1.8),
            item("poster_sun", "POSTER: SUN", Walls, [0.6, 0.85, 0.02], 0).on(On::Wall),
            item("poster_wave", "POSTER: SIGNAL", Walls, [0.6, 0.85, 0.02], 0).on(On::Wall),
            item("poster_robot", "POSTER: HEAD", Walls, [0.6, 0.85, 0.02], 0).on(On::Wall),
            item("records", "FRAMED RECORDS", Walls, [1.2, 0.4, 0.04], 0).on(On::Wall),
            item("guitars", "GUITAR HOOKS", Walls, [1.1, 1.1, 0.14], 9).on(On::Wall),
            item("wallclock", "CLOCK", Walls, [0.36, 0.36, 0.05], 3).on(On::Wall),
            item("divider", "GLASS SCREEN", Walls, [1.6, 2.1, 0.08], 0),
            item("coffee", "COFFEE MACHINE", Fun, [0.34, 0.42, 0.36], 9).trick(),
            item("fridge", "LITTLE FRIDGE", Fun, [0.55, 0.86, 0.55], 6).top(0.86).trick(),
            item("arcade", "ARCADE CABINET", Fun, [0.68, 1.75, 0.75], 8).trick(),
            item("arcade_duo", "TWO PLAYER ARCADE", Fun, [1.02, 1.75, 0.78], 2).trick(),
            item("arcade_table", "ARCADE TABLE", Fun, [0.84, 0.72, 0.8], 4).trick(),
            item("pinball", "PINBALL", Fun, [0.68, 1.68, 1.42], 8).trick(),
            item("fishtank", "FISH TANK", Fun, [0.9, 0.5, 0.38], 0).light(0.5),
            item("cat", "ROBOT CAT", Fun, [0.3, 0.36, 0.5], 10).trick(),
            item("globe", "SNOW GLOBE", Fun, [0.16, 0.2, 0.16], 4).trick(),
            item("mug", "MUG", Fun, [0.1, 0.1, 0.1], 9),
            item("books", "PILE OF BOOKS", Fun, [0.26, 0.2, 0.2], 7).top(0.2),
            item("fan", "FAN", Fun, [0.36, 0.5, 0.26], 2).trick(),
            item("fireplace", "FIREPLACE", Fun, [1.4, 1.1, 0.5], 1).top(1.1).light(1.2),
            item("dice", "GIANT DICE", Fun, [0.3, 0.3, 0.3], 9).trick(),
            item("desk_stand", "STANDING DESK", Desks, [1.5, 1.05, 0.7], 5).top(1.05),
            item("bar", "BAR COUNTER", Desks, [2.0, 1.05, 0.6], 4).top(1.05),
            item("shelf_cube", "CUBE SHELF", Desks, [1.2, 1.2, 0.36], 3).top(1.2).soft(0.9),
            item("cart", "ROLLING CART", Desks, [0.7, 0.8, 0.45], 0).top(0.8),
            item("pedestal", "PEDESTAL", Desks, [0.4, 1.0, 0.4], 3).top(1.0),
            item("cases", "FLIGHT CASES", Desks, [0.9, 0.92, 0.6], 1).top(0.92),
            item("stand_music", "MUSIC STAND: WORDS", Desks, [0.5, 1.3, 0.42], 0).trick(),
            item("stand_mic", "MICROPHONE ON A STAND", Desks, [0.48, 1.62, 0.48], 0),
            item("stand_guitar", "ELECTRIC GUITAR", Desks, [0.4, 1.15, 0.36], 9).trick(),
            item("stand_acoustic", "BIG GUITAR", Desks, [0.44, 1.32, 0.36], 5).trick(),
            item("bass_big", "DOUBLE BASS", Desks, [0.62, 1.8, 0.42], 4).trick(),
            item("bar_stool", "BAR STOOL", Seats, [0.4, 0.75, 0.4], 9).seat(0.75),
            item("cushion", "FLOOR CUSHION", Seats, [0.62, 0.16, 0.62], 10).seat(0.14).soft(0.4),
            item("pouf", "POUF", Seats, [0.56, 0.41, 0.56], 12).seat(0.38).soft(0.5),
            item("throne", "BIG CHAIR", Seats, [0.86, 1.36, 0.8], 8).seat(0.42).soft(1.2),
            item("rug_star", "STAR RUG", Seats, [2.2, 0.02, 2.2], 7).soft(1.2),
            item("rug_check", "CHECKED RUG", Seats, [2.6, 0.02, 1.9], 3).soft(1.7),
            item("candles", "CANDLES", Lights, [0.28, 0.24, 0.28], 1).light(0.3),
            item("lamp_mushroom", "MUSHROOM LAMP", Lights, [0.3, 0.32, 0.3], 5).light(0.45),
            item("lamp_arc", "ARC LAMP", Lights, [1.3, 1.95, 0.4], 0).light(1.0),
            item("lamp_tree", "TREE OF LIGHT", Lights, [0.9, 1.6, 0.9], 0).light(0.7),
            item("lanterns", "STRING OF LANTERNS", Lights, [2.8, 0.5, 0.2], 5).on(On::Ceiling).light(0.8),
            item("lamp_star", "STAR PROJECTOR", Lights, [0.18, 0.22, 0.18], 3).light(0.3),
            item("lamp_traffic", "TRAFFIC LIGHT", Lights, [0.3, 1.34, 0.3], 7).light(0.4),
            item("neon_heart", "NEON: HEART", Lights, [0.8, 0.76, 0.06], 4).on(On::Wall).light(0.8),
            item("neon_star", "NEON: STARS", Lights, [0.8, 0.9, 0.06], 6).on(On::Wall).light(0.8),
            item("neon_planet", "NEON: PLANET", Lights, [0.9, 0.56, 0.06], 11).on(On::Wall).light(0.8),
            item("neon_bolt", "NEON: BOLT", Lights, [0.5, 0.96, 0.06], 9).on(On::Wall).light(0.8),
            item("neon_tape", "NEON: CASSETTE", Lights, [0.94, 0.6, 0.06], 9).on(On::Wall).light(0.8),
            item("plant_tree", "INDOOR TREE", Plants, [1.1, 2.3, 1.1], 3).soft(0.8),
            item("plant_bamboo", "BAMBOO SCREEN", Plants, [1.3, 2.0, 0.4], 0).soft(0.8),
            item("plant_flowers", "FLOWERS", Plants, [0.28, 0.42, 0.28], 13),
            item("plant_sun", "SUNFLOWERS", Plants, [0.5, 0.95, 0.5], 6).soft(0.1),
            item("plant_succulents", "LITTLE SUCCULENTS", Plants, [0.32, 0.13, 0.11], 5),
            item("plant_wall", "MOSS WALL", Plants, [1.4, 0.9, 0.12], 4).on(On::Wall).soft(1.1),
            item("whiteboard", "WHITEBOARD: WORDS", Walls, [1.6, 1.0, 0.03], 2).on(On::Wall).trick(),
            item("clock_beat", "BAR COUNTER CLOCK", Walls, [0.9, 0.34, 0.05], 0).on(On::Wall),
            item("pegboard", "CABLE HOOKS", Walls, [1.1, 0.7, 0.1], 5).on(On::Wall).soft(0.2),
            item("skateboards", "BOARDS ON THE WALL", Walls, [0.9, 0.84, 0.12], 8).on(On::Wall),
            item("flag", "STRIPED FLAG", Walls, [1.5, 0.95, 0.05], 6).on(On::Wall).soft(0.5),
            item("coats", "COAT HOOKS", Walls, [0.9, 0.8, 0.16], 9).on(On::Wall).soft(0.3),
            item("poster_moon", "POSTER: NIGHT SHIFT", Walls, [0.6, 0.85, 0.02], 0).on(On::Wall),
            item("poster_cat", "POSTER: CAT", Walls, [0.6, 0.85, 0.02], 0).on(On::Wall),
            item("poster_keys", "POSTER: KEYS", Walls, [0.6, 0.85, 0.02], 0).on(On::Wall),
            item("poster_grid", "POSTER: GRID", Walls, [0.6, 0.85, 0.02], 0).on(On::Wall),
            item("vending", "DRINKS MACHINE", Fun, [0.92, 1.86, 0.78], 6).light(0.7).trick(),
            item("popcorn", "POPCORN CART", Fun, [0.62, 1.58, 0.5], 1).light(0.4).trick(),
            item("water", "WATER COOLER", Fun, [0.34, 1.36, 0.34], 3).trick(),
            item("dancefloor", "DANCE FLOOR", Fun, [2.6, 0.03, 2.6], 11).light(0.6),
            item("football", "TABLE FOOTBALL", Fun, [1.4, 1.0, 0.76], 4).trick(),
            item("pool", "POOL TABLE", Fun, [2.2, 0.82, 1.24], 11).top(0.82).trick(),
            item("tripod", "CAMERA ON A TRIPOD", Fun, [0.6, 1.5, 0.6], 0).trick(),
            item("telescope", "TELESCOPE", Fun, [0.6, 1.4, 0.7], 7),
            item("gong", "GONG", Fun, [0.9, 1.2, 0.5], 4).trick(),
            item("train", "TOY TRAIN", Fun, [1.0, 0.14, 1.0], 9).trick(),
            item("laptop", "LAPTOP", Fun, [0.33, 0.24, 0.25], 2),
            item("ball", "BOUNCY BALL", Fun, [0.22, 0.22, 0.22], 9),
            item("hoop", "HOOP", Walls, [0.7, 0.5, 0.52], 3).on(On::Wall),
            item("rubber_duck", "RUBBER DUCK", Fun, [0.1, 0.15, 0.14], 10).trick(),
            item("bear", "BEAR", Fun, [0.3, 0.44, 0.34], 5).trick(),
            item("gnome", "GNOME", Fun, [0.16, 0.36, 0.16], 9),
            item("trophy", "TROPHY", Fun, [0.2, 0.28, 0.13], 10),
            item("chess", "CHESS", Fun, [0.4, 0.08, 0.4], 4),
            item("tea", "TEA", Fun, [0.34, 0.14, 0.34], 6),
            item("pizza", "PIZZA", Fun, [0.4, 0.06, 0.42], 0),
            item("skateboard", "SKATEBOARD", Fun, [0.2, 0.12, 0.8], 9),
            item("boxes", "MOVING BOXES", Fun, [0.95, 0.76, 0.5], 5),
            item("dartboard", "DARTBOARD", Fun, [1.14, 0.84, 0.05], 5).on(On::Wall).trick(),
            item("games_table", "GAMES TABLE: CHESS, CARDS, DICE", Fun, [1.0, 0.76, 1.0], 4).trick(),
        ];
        for (n, def) in modules::all().iter().enumerate() {
            let shelf = Module(def.group);
            all.push(match def.form {
                Form::Module => {
                    let w = oz_rack::face::face(def).w;
                    Item { what: What::Module(n), ..item(def.key, def.name, shelf, [w * CELL, ROWS * CELL, 0.12], 0) }
                }
                Form::Unit { u } => Item { what: What::Unit(n), ..item(def.key, def.name, shelf, [UNIT_WIDE, u as f32 * UNIT, 0.3], [0, 0, 2, 1, 7, 0, 3, 2][def.key.bytes().map(usize::from).sum::<usize>() % 8]) },
                Form::Deck { w, h } => {
                    let (w, h) = (w * DECK_CELL, h * DECK_CELL);
                    // (Width, height, depth): most are as deep as their panel; loudspeakers carry it on the back.
                    let (size, top, color, soft) = if let Some(body) = crate::loud::size(def.key, w, h) { body } else { match def.key {
                        "monitor" => ([0.26, 0.4, 0.3], Some(0.4), 0, 0.0),
                        "tower" => ([0.44, 1.35, 0.46], Some(1.35), 0, 0.0),
                        "subwoofer" => ([0.56, 0.5, 0.54], Some(0.5), 0, 0.0),
                        "amp" => ([0.62, 0.52, 0.3], Some(0.52), 3, 0.0),
                        "piano" => ([w + 0.08, 1.22, 0.62], Some(1.22), 4, 0.0),
                        "drumkit" => ([1.7, 1.25, 1.35], None, 9, 0.2),
                        "marimba" => ([w + 0.1, 0.86, 0.6], None, 4, 0.0),
                        "strings" | "poly" | "stage" | "keys" => ([w + 0.05, 0.1, h + 0.04], None, [2, 4, 9, 1][["strings", "poly", "stage", "keys"].iter().position(|k| *k == def.key).unwrap_or(0)], 0.0),
                        "theremin" => ([w + 0.04, 0.16, h + 0.02], None, 4, 0.0),
                        "chimes" => ([0.3, 0.75, 0.3], None, 2, 0.0),
                        "wallbox" => ([w, h, 0.06], None, 0, 0.0),
                        "tv" => ([1.5, 1.42, 0.4], None, 4, 0.0),
                        "wallscreen" => ([3.0, 1.92, 0.06], None, 0, 0.0),
                        "oldtv" => ([0.78, 0.5, 0.45], Some(0.5), 5, 0.0),
                        "projector" => ([w + 0.03, 0.13, h + 0.08], None, 9, 0.0),
                        "spot" => ([0.28, 0.6, 0.3], None, 0, 0.0),
                        "laser" => ([0.36, 0.22, 0.22], None, 1, 0.0),
                        "tubes" => ([1.2, 1.5, 0.3], None, 0, 0.0),
                        "organ" => ([w + 0.1, 0.96, 0.6], Some(0.96), 4, 0.0),
                        "radio" => ([0.36, 0.2, 0.13], None, 6, 0.0),
                        "bowls" => ([w, 0.06, h], None, 4, 0.0),
                        _ => ([w + 0.02, 0.09, h + 0.02], None, [3, 0, 2, 9, 6, 10, 1][n % 7], 0.0),
                    } };
                    let on = match def.key { "chimes" | "spot" => On::Ceiling, "wallbox" | "wallscreen" => On::Wall, _ => On::Floor };
                    Item { what: What::Gear(n), top, soft, ..item(def.key, def.name, shelf, size, color) }.on(on)
                }
            });
        }
        all
    })
}

pub fn find(key: &str) -> Option<&'static Item> {
    static MAP: OnceLock<std::collections::HashMap<&'static str, usize>> = OnceLock::new();
    MAP.get_or_init(|| items().iter().enumerate().map(|(n, i)| (i.key, n)).collect()).get(key).map(|n| &items()[*n])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_has_its_own_name_and_a_shelf() {
        let mut seen = std::collections::HashSet::new();
        for i in items() {
            assert!(seen.insert(i.key), "{}", i.key);
            assert!(Shelf::all().contains(&i.shelf));
            assert!((i.color as usize) < COLORS.len());
            assert!(i.size.iter().all(|v| *v > 0.0));
        }
        assert!(find("vco").is_some_and(|i| i.module().is_some()));
    }
}
