//! Hollowmere Hospital: a derelict hospital on a fog-bound hill, three storeys of it.
//!
//! A campus of separate buildings scattered over the hillside, each at its own angle. You start
//! in the reception hall of the main block, with the grand staircase behind it and the chapel
//! overhead. Round it stand the west ward (surgery upstairs), emergency (the children's ward
//! upstairs), the morgue (isolation) and the boiler house (records). On the ground they are
//! joined by the lawns, the ambulance court, the cemetery and a walk through the pines; on the
//! upper storey by covered bridges, and the roofs by open ones, to the reforge.
//!
//! Husks only come in through the ground floor's windows and breaches in the cliffs; upstairs
//! they come up the stairs.

use super::sites::{Bridge, Sides};
use super::{Cut, DOORWAY, HordeLayout, Land, Pose, T, perk_id};
use crate::{collide::Aabb, kit::gun, model::Paint, rng::Rng, worldgen::{land::Beyond, PropKind, World}};
use glam::{Vec2, Vec3};

/// Ground height of the hospital grounds.
pub(super) const HOSPITAL_GROUND: f32 = 0.5;
/// Floor of the upper storey and of the roof, above the ground.
const UP: f32 = 4.0;
const ROOF: f32 = 8.0;
/// Underside of each floor slab, above the floor below.
const CEILING: f32 = 3.75;

impl World {
    pub(in crate::worldgen) fn hospital(&mut self, rng: &mut Rng) {
        let g = HOSPITAL_GROUND;
        let (f2, roof) = (g + UP, g + ROOF);
        let mut lay = HordeLayout { name: "HOLLOWMERE HOSPITAL", ground: g, ..Default::default() };
        use Cut::{Door, Pass, Window};
        let v = Vec2::new;
        let down = Some((f32::MIN, g + 3.0));
        let up = Some((g + 3.0, g + 7.0));
        lay.zones = Self::zones(&[
            ("RECEPTION", down),
            ("WEST WARD", down),
            ("EMERGENCY", down),
            ("MORGUE", down),
            ("BOILER HOUSE", down),
            ("GRAND STAIRCASE", Some((f32::MIN, g + 7.0))),
            ("SURGERY", up),
            ("CHILDREN'S WARD", up),
            ("ISOLATION", up),
            ("RECORDS", up),
            ("CHAPEL", up),
            ("ROOFTOP", Some((g + 7.0, f32::MAX))),
            ("WEST LAWNS", down),
            ("AMBULANCE COURT", down),
            ("CEMETERY", down),
            ("PINE WALK", down),
        ]);
        self.land = Some(Box::new(Land {
            ground: g,
            cliff: 5.2,
            thick: 17.0,
            beyond: Beyond::Hills,
            rough: 1.1,
            humps: 0.6,
            colors: [[0.25, 0.29, 0.19], [0.40, 0.37, 0.31], [0.26, 0.27, 0.29], [0.15, 0.22, 0.14], [0.22, 0.22, 0.20]],
            peaks: vec![(v(-86.0, 8.0), 30.0, 10.0), (v(0.0, 74.0), 30.0, 9.0), (v(84.0, 40.0), 28.0, 8.0), (v(0.0, -58.0), 22.0, 5.0)],
            ..Default::default()
        }));
        // The campus: a main block and four wings, each at its own angle on the hillside.
        let main = Pose { from: v(0.0, 0.0), to: v(0.0, -8.0), yaw: 0.12 };
        let ward = Pose { from: v(-24.0, -12.0), to: v(-51.0, -26.0), yaw: -0.38 };
        let morgue = Pose { from: v(-24.0, 12.0), to: v(-43.0, 25.0), yaw: 0.32 };
        let er = Pose { from: v(24.0, -12.0), to: v(49.0, -30.0), yaw: 0.42 };
        let boiler = Pose { from: v(24.0, 12.0), to: v(46.0, 23.0), yaw: -0.24 };
        let slab = |w: &mut World, rects: &[(f32, f32, f32, f32)], y: f32| {
            for &(x0, x1, z0, z1) in rects {
                w.solid(Aabb::span(Vec3::new(x0, y - 0.25, z0), Vec3::new(x1, y, z1)), Paint::Concrete);
            }
        };
        let shell = Paint::Concrete;
        let plaster = Paint::Cream;

        // ---- The main block: reception with the chapel over it, and the grand staircase.
        let rect = (-12.0, 12.0, -24.0, 24.0);
        let m = self.mark(&lay);
        self.flat(-12.0, 12.0, -24.0, -8.0, g + 0.002, Paint::Tile);
        self.flat(-12.0, 12.0, -8.0, 24.0, g + 0.002, Paint::Tile);
        self.walls(&mut lay, rect, UP, Sides {
            south: &[Window(-9.0, 0, 0.0), Window(-3.0, 0, 0.0), Window(3.0, 0, 0.0), Window(9.0, 0, 0.0)],
            north: &[Window(-8.0, 5, 0.0), Door(0.0, 2.4), Window(8.0, 5, 0.0)],
            west: &[Door(-16.0, 2.4), Door(12.0, 2.4)],
            east: &[Door(-16.0, 2.4), Door(12.0, 2.4)],
            ..Default::default()
        }, shell);
        self.zline(&mut lay, v(-12.0, -8.0), v(12.0, -8.0), CEILING, &[Door(0.0, 2.4)], plaster);
        self.on_floor(&mut lay, f2, |w, lay| {
            w.walls(lay, rect, ROOF - UP, Sides { west: &[Door(-16.0, 2.4), Pass(21.0, 2.4)], east: &[Door(-16.0, 2.4), Pass(21.0, 2.4)], ..Default::default() }, shell);
            w.zline(lay, v(-12.0, -8.0), v(12.0, -8.0), CEILING, &[], plaster);
        });
        self.on_floor(&mut lay, roof, |w, lay| w.walls(lay, rect, 1.6, Sides { west: &[Pass(14.0, 2.4)], east: &[Pass(14.0, 2.4)], ..Default::default() }, shell));
        self.hospital_facade(rect, g);
        self.hospital_entrance(g);
        slab(self, &[(-12.0, 12.0, -24.0, -8.0), (-12.0, 12.0, 18.0, 24.0)], f2);
        slab(self, &[rect], roof);
        self.flat(-12.0, 12.0, -24.0, -8.0, f2 + 0.002, Paint::Carpet);
        self.flat(-12.0, 12.0, 18.0, 24.0, f2 + 0.002, Paint::Planks);
        self.flat(-11.8, 11.8, -23.8, 23.8, roof + 0.002, Paint::Dark);
        for x in [-8.0, -4.0, 4.0, 8.0] {
            self.decor(Aabb::span(Vec3::new(x - 0.6, f2 + 0.9, -8.23), Vec3::new(x + 0.6, f2 + 3.1, -7.77)), if x < 0.0 { Paint::Violet } else { Paint::Red });
            self.decor(Aabb::span(Vec3::new(x - 0.7, f2 + 3.1, -8.25), Vec3::new(x + 0.7, f2 + 3.25, -7.75)), Paint::Dark);
        }
        // The grand stair to the landing, its balustrade and the newel lamps.
        self.steps_z(-3.0, 3.0, 18.0, -1.0, g, f2, (Paint::Slate, Paint::Carpet), Paint::Gold);
        for (x0, x1) in [(-11.8, -3.0), (3.0, 11.8)] {
            self.solid(Aabb::span(Vec3::new(x0, f2, 17.96), Vec3::new(x1, f2 + 1.0, 18.04)), Paint::Wood);
            self.decor(Aabb::span(Vec3::new(x0, f2 + 0.95, 17.9), Vec3::new(x1, f2 + 1.05, 18.1)), Paint::Dark);
        }
        for x in [-3.2, 3.2] {
            self.solid(Aabb::span(Vec3::new(x - 0.2, g, 12.4), Vec3::new(x + 0.2, g + 1.3, 12.8)), Paint::Wood);
            self.decor(Aabb::new(Vec3::new(x, g + 1.45, 12.6), Vec3::splat(0.14)), Paint::Glow);
        }
        for (at, along_x, zones, price, debris, floor) in [
            (v(-12.0, -16.0), false, (0, 12), 750, false, g),
            (v(12.0, -16.0), false, (0, 13), 750, true, g),
            (v(0.0, -8.0), true, (0, 5), 1000, false, g),
            (v(-12.0, 12.0), false, (12, 5), 1250, false, g),
            (v(12.0, 12.0), false, (13, 5), 1250, true, g),
            (v(0.0, 24.0), true, (5, 15), 1250, false, g),
            (v(-12.0, -16.0), false, (6, 10), 2000, false, f2),
            (v(12.0, -16.0), false, (7, 10), 2000, true, f2),
        ] {
            self.on_floor(&mut lay, floor, |w, lay| w.buy_door(lay, at, along_x, 2.4, zones, price, debris));
        }
        self.hospital_reception(&mut lay);
        Self::wall_buy(&mut lay, v(-11.8, -11.5), Vec2::X, gun::PISTOL, 0, 0);
        self.hospital_hall(&mut lay);
        self.hospital_chapel(&mut lay, f2);
        // The Lazarus Engine comes together on the chapel altar.
        lay.altar = Some(self.machine_on(&mut lay, v(0.0, -8.2), Vec2::NEG_Y, 10, 0, 0.0, f2));
        self.hospital_skylight(roof);
        self.set_down(&mut lay, m, main);
        for (zone, rect) in [(0, (-12.0, 12.0, -24.0, -8.0)), (5, (-12.0, 12.0, -8.0, 24.0)), (10, (-12.0, 12.0, -24.0, -8.0)), (11, rect)] {
            lay.zones[zone].rooms.push((rect, main));
        }
        // ---- The west ward, with surgery upstairs: no stair of its own, only the bridges.
        let rect = (-36.0, -12.0, -24.0, 0.0);
        let m = self.mark(&lay);
        self.flat(-36.0, -12.0, -24.0, 0.0, g + 0.002, Paint::Lino);
        self.walls(&mut lay, rect, UP, Sides {
            south: &[Window(-32.0, 1, 0.0), Window(-24.0, 1, 0.0), Window(-16.0, 1, 0.0)],
            west: &[Window(-20.0, 1, 0.0), Window(-12.0, 1, 0.0), Window(-4.0, 1, 0.0)],
            north: &[Door(-24.0, 2.4)],
            east: &[Door(-16.0, 2.4)],
            ..Default::default()
        }, shell);
        self.on_floor(&mut lay, f2, |w, lay| w.walls(lay, rect, ROOF - UP + 1.1, Sides { north: &[Door(-24.0, 2.4)], east: &[Pass(-16.0, 2.4)], ..Default::default() }, shell));
        self.hospital_facade(rect, g);
        slab(self, &[rect], f2);
        slab(self, &[rect], roof);
        self.flat(-36.0, -12.0, -24.0, 0.0, f2 + 0.002, Paint::Lino);
        self.flat(-35.8, -12.2, -23.8, -0.2, roof + 0.002, Paint::Dark);
        for (at, along_x, zones, price, debris, floor) in [(v(-12.0, -16.0), false, (12, 1), 1000, false, g), (v(-24.0, 0.0), true, (12, 1), 1000, true, g), (v(-24.0, 0.0), true, (8, 6), 1500, true, f2)] {
            self.on_floor(&mut lay, floor, |w, lay| w.buy_door(lay, at, along_x, 2.4, zones, price, debris));
        }
        self.hospital_ward(&mut lay, rng);
        self.hospital_surgery(&mut lay, f2);
        self.hospital_helipad(roof);
        self.erect(&mut lay, m, &[1, 6], rect, ward);

        // ---- Emergency, with the children's ward upstairs: the same.
        let rect = (12.0, 36.0, -24.0, 0.0);
        let m = self.mark(&lay);
        self.flat(12.0, 36.0, -24.0, 0.0, g + 0.002, Paint::Tile);
        self.walls(&mut lay, rect, UP, Sides {
            south: &[Window(24.0, 2, 0.0), Window(32.0, 2, 0.0)],
            east: &[Window(-20.0, 2, 0.0), Window(-12.0, 2, 0.0), Window(-4.0, 2, 0.0)],
            north: &[Door(24.0, 2.4)],
            west: &[Door(-16.0, 2.4)],
            ..Default::default()
        }, shell);
        self.on_floor(&mut lay, f2, |w, lay| w.walls(lay, rect, ROOF - UP + 1.1, Sides { north: &[Door(24.0, 2.4)], west: &[Pass(-16.0, 2.4)], ..Default::default() }, shell));
        self.hospital_facade(rect, g);
        slab(self, &[rect], f2);
        slab(self, &[rect], roof);
        self.flat(12.0, 36.0, -24.0, 0.0, f2 + 0.002, Paint::Tile);
        self.flat(12.2, 35.8, -23.8, -0.2, roof + 0.002, Paint::Dark);
        for (at, along_x, zones, price, debris, floor) in [(v(12.0, -16.0), false, (13, 2), 1000, false, g), (v(24.0, 0.0), true, (13, 2), 1000, true, g), (v(24.0, 0.0), true, (9, 7), 1500, false, f2)] {
            self.on_floor(&mut lay, floor, |w, lay| w.buy_door(lay, at, along_x, 2.4, zones, price, debris));
        }
        self.hospital_emergency(&mut lay, rng);
        self.hospital_children(&mut lay, f2, rng);
        self.hospital_water_tower(roof);
        self.erect(&mut lay, m, &[2, 7], rect, er);

        // ---- The two north wings: the morgue under isolation, the boiler house under records;
        // each with a stair up behind a door, and a caged one on up to the roof.
        for side in [-1.0f32, 1.0] {
            let west = side < 0.0;
            let rect = if west { (-36.0, -12.0, 0.0, 24.0) } else { (12.0, 36.0, 0.0, 24.0) };
            let x = |a: f32, b: f32| if west { (-b, -a) } else { (a, b) };
            let (low, high, pose) = if west { (3u8, 8u8, morgue) } else { (4, 9, boiler) };
            let m = self.mark(&lay);
            self.flat(rect.0, rect.1, 0.0, 24.0, g + 0.002, if west { Paint::Slate } else { Paint::Concrete });
            let out = [Window(4.0, low, 0.0), Window(9.0, low, 0.0), Window(21.0, low, 0.0)];
            let inner = [Door(12.0, 2.4)];
            let sides = if west {
                Sides { south: &[Door(-24.0, 2.4)], north: &[Window(-33.0, 3, 0.0), Door(-28.0, 2.4), Window(-15.5, 3, 0.0)], west: &out, east: &inner, ..Default::default() }
            } else {
                Sides { south: &[Door(24.0, 2.4)], north: &[Window(15.5, 4, 0.0), Door(20.0, 2.4), Window(33.0, 4, 0.0)], west: &inner, east: &out, ..Default::default() }
            };
            self.walls(&mut lay, rect, UP, sides, shell);
            let (bridge, over) = ([Door(21.0, 2.4)], [Pass(18.0, 2.4)]);
            self.on_floor(&mut lay, f2, |w, lay| {
                let sides = if west { Sides { south: &[Pass(-24.0, 2.4)], east: &bridge, ..Default::default() } } else { Sides { south: &[Pass(24.0, 2.4)], west: &bridge, ..Default::default() } };
                w.walls(lay, rect, ROOF - UP, sides, shell);
            });
            self.on_floor(&mut lay, roof, |w, lay| {
                let sides = if west { Sides { east: &over, ..Default::default() } } else { Sides { west: &over, ..Default::default() } };
                w.walls(lay, rect, 1.6, sides, shell);
            });
            self.hospital_facade(rect, g);
            // The floors, with the stairwells left out.
            let r = |a: f32, b: f32, z0: f32, z1: f32| {
                let (x0, x1) = x(a, b);
                (x0, x1, z0, z1)
            };
            slab(self, &[r(12.0, 36.0, 0.0, 12.0), r(12.0, 33.0, 12.0, 18.0), r(35.4, 36.0, 12.0, 18.0), r(12.0, 36.0, 18.0, 24.0)], f2);
            slab(self, &[r(12.0, 13.6, 0.0, 24.0), r(16.8, 36.0, 0.0, 24.0), r(13.6, 16.8, 0.0, 6.0), r(13.6, 16.8, 11.6, 24.0)], roof);
            let floor = if west { Paint::Lino } else { Paint::Tile };
            for (x0, x1, z0, z1) in [r(12.0, 36.0, 0.0, 12.0), r(12.0, 33.0, 12.0, 18.0), r(12.0, 36.0, 18.0, 24.0)] {
                self.flat(x0, x1, z0, z1, f2 + 0.002, floor);
            }
            for (x0, x1, z0, z1) in [r(12.2, 13.6, 0.2, 23.8), r(16.8, 35.8, 0.2, 23.8), r(13.6, 16.8, 0.2, 6.0), r(13.6, 16.8, 11.6, 23.8)] {
                self.flat(x0, x1, z0, z1, roof + 0.002, Paint::Dark);
            }
            let (x0, x1) = x(33.0, 35.4);
            self.stairs_z(x0, x1, 12.0, 1.0, g, f2);
            let (x0, x1) = x(14.0, 16.4);
            self.stairs_z(x0, x1, 6.0, 1.0, f2, roof);
            self.hospital_stairwells(side, g, f2, roof);
            let doors = if west {
                [(v(-24.0, 0.0), true, (12, 3), 1000, true, g), (v(-12.0, 12.0), false, (3, 15), 1250, false, g), (v(-28.0, 24.0), true, (3, 14), 1000, false, g), (v(-12.0, 21.0), false, (5, 8), 1250, false, f2), (v(-34.2, 18.0), true, (3, 8), 1500, false, g), (v(-15.2, 11.8), true, (8, 11), 2500, false, f2)]
            } else {
                [(v(24.0, 0.0), true, (13, 4), 1000, false, g), (v(12.0, 12.0), false, (13, 4), 1250, true, g), (v(20.0, 24.0), true, (4, 15), 1250, false, g), (v(12.0, 21.0), false, (5, 9), 1250, false, f2), (v(34.2, 18.0), true, (4, 9), 1500, false, g), (v(15.2, 11.8), true, (9, 11), 2500, false, f2)]
            };
            for (at, along_x, zones, price, debris, floor) in doors {
                self.on_floor(&mut lay, floor, |w, lay| w.buy_door(lay, at, along_x, 2.4, zones, price, debris));
            }
            if west {
                self.hospital_morgue(&mut lay);
                self.hospital_isolation(&mut lay, f2);
                // The reforge, humming by the north parapet.
                lay.forge = Some(self.machine_on(&mut lay, v(-20.0, 23.8), Vec2::NEG_Y, 11, 0, 1.6, roof));
            } else {
                self.hospital_boiler(&mut lay);
                self.hospital_records(&mut lay, f2, rng);
                Self::wall_buy_on(&mut lay, v(17.0, 9.0), Vec2::X, gun::ROTARY, 3000, 11, roof);
                let c = self.machine_on(&mut lay, v(35.8, 6.0), Vec2::NEG_X, 11, 0, 0.0, roof);
                lay.crates.push(c);
            }
            for z in [3.0, 15.0] {
                let c = Vec3::new(side * 25.0, roof, z);
                self.solid(Aabb::span(c - Vec3::new(0.9, 0.0, 0.9), c + Vec3::new(0.9, 1.2, 0.9)), Paint::Steel);
                self.decor(Aabb::span(c + Vec3::new(-0.6, 1.2, -0.6), c + Vec3::new(0.6, 1.3, 0.6)), Paint::Dark);
            }
            self.erect(&mut lay, m, &[low, high, 11], rect, pose);
        }
        if let Some(land) = &mut self.land {
            land.sites.push(((-12.0, 12.0, -24.0, 24.0), main));
        }

        // ---- Bridges: from storey to storey, and over the roofs.
        // (Where a doorway comes out of a building, and which way it faces.)
        let gate = |pose: Pose, x: f32, z: f32, out: Vec2| (pose.world(v(x, z) + out * 0.2), crate::collide::turned(out, pose.yaw));
        let (n, s, w, e) = (Vec2::Y, Vec2::NEG_Y, Vec2::NEG_X, Vec2::X);
        for (zone, a, b, y, look) in [
            (8, gate(ward, -24.0, 0.0, n), gate(morgue, -24.0, 0.0, s), f2, Bridge::Covered),
            (6, gate(ward, -12.0, -16.0, e), gate(main, -12.0, -16.0, w), f2, Bridge::Covered),
            (7, gate(er, 12.0, -16.0, w), gate(main, 12.0, -16.0, e), f2, Bridge::Covered),
            (9, gate(er, 24.0, 0.0, n), gate(boiler, 24.0, 0.0, s), f2, Bridge::Covered),
            (5, gate(main, -12.0, 21.0, w), gate(morgue, -12.0, 21.0, e), f2, Bridge::Covered),
            (5, gate(main, 12.0, 21.0, e), gate(boiler, 12.0, 21.0, w), f2, Bridge::Covered),
            (11, gate(main, -12.0, 14.0, w), gate(morgue, -12.0, 18.0, e), roof, Bridge::Open),
            (11, gate(main, 12.0, 14.0, e), gate(boiler, 12.0, 18.0, w), roof, Bridge::Open),
        ] {
            self.skybridge(&mut lay, zone, a, b, y, look);
        }

        // ---- The grounds.
        self.hospital_lawns(&mut lay, rng);
        self.clearing(&mut lay, 12, &[(-24.0, -23.0, 8.5), (-27.0, -9.0, 9.5), (-28.0, 1.0, 8.5)]);
        self.clearing(&mut lay, 13, &[(22.0, -27.0, 9.0), (26.0, -9.0, 11.0), (29.0, 4.0, 9.0)]);
        self.clearing(&mut lay, 14, &[(-60.0, 57.0, 12.0), (-42.0, 61.0, 13.0)]);
        self.clearing(&mut lay, 15, &[(-15.0, 45.0, 9.0), (2.0, 38.0, 8.0), (20.0, 47.0, 10.0)]);
        self.trail(&mut lay, 12, &[main.world(v(-12.5, -16.0)), v(-20.0, -23.0), ward.world(v(-11.5, -16.0))], 2.8);
        self.trail(&mut lay, 12, &[ward.world(v(-24.0, 0.5)), v(-55.0, -7.0), v(-46.0, -1.0), v(-34.0, -1.0)], 2.8);
        self.trail(&mut lay, 12, &[morgue.world(v(-24.0, -0.5)), v(-43.0, 6.0), v(-33.0, 1.0)], 2.8);
        self.trail(&mut lay, 12, &[main.world(v(-12.5, 12.0)), v(-17.0, 4.0), v(-24.0, -4.0)], 2.8);
        self.trail(&mut lay, 13, &[main.world(v(12.5, -16.0)), v(20.0, -26.0), er.world(v(11.5, -16.0))], 2.8);
        self.trail(&mut lay, 13, &[er.world(v(24.0, 0.5)), v(52.0, -11.0), v(44.0, -5.0), v(33.0, -4.0)], 2.8);
        self.trail(&mut lay, 13, &[boiler.world(v(24.0, -0.5)), v(46.0, 4.0), v(36.0, 1.0)], 2.8);
        self.trail(&mut lay, 13, &[boiler.world(v(11.5, 12.0)), v(28.0, 15.0), v(28.0, 7.0)], 2.8);
        self.trail(&mut lay, 13, &[main.world(v(12.5, 12.0)), v(19.0, 1.0), v(25.0, -4.0)], 2.8);
        self.trail(&mut lay, 14, &[morgue.world(v(-28.0, 24.5)), v(-41.0, 43.0), v(-46.0, 52.0)], 2.8);
        self.trail(&mut lay, 15, &[morgue.world(v(-11.5, 12.0)), v(-24.0, 25.0), v(-21.0, 34.0), v(-16.0, 42.0)], 2.8);
        self.trail(&mut lay, 15, &[main.world(v(0.0, 24.5)), v(4.0, 23.0), v(-1.0, 29.0), v(2.0, 36.0)], 2.8);
        self.trail(&mut lay, 15, &[boiler.world(v(20.0, 24.5)), v(37.0, 41.0), v(28.0, 48.0), v(22.0, 47.0)], 2.8);
        self.gated(&mut lay, &[v(-50.0, -3.0), v(-61.0, -1.0), v(-68.0, 10.0), v(-72.0, 24.0), v(-66.0, 38.0), v(-62.0, 48.0)], 2.8, 2, (12, 14), 1000, true, Paint::Slate);
        self.gated(&mut lay, &[v(-34.0, 63.0), v(-31.0, 63.0), v(-23.0, 55.0), v(-18.0, 48.0)], 2.8, 1, (14, 15), 1000, false, Paint::Slate);
        for (zone, from, to) in [
            (12, v(-25.0, -25.0), v(-27.0, -41.0)),
            (13, v(22.0, -30.0), v(21.0, -45.0)),
            (14, v(-62.0, 58.0), v(-78.0, 63.0)),
            (14, v(-54.0, 61.0), v(-57.0, 78.0)),
            (14, v(-40.0, 64.0), v(-36.0, 81.0)),
            (15, v(-4.0, 43.0), v(-3.0, 57.0)),
            (15, v(22.0, 49.0), v(29.0, 63.0)),
        ] {
            self.breach(&mut lay, zone, from, to, Paint::Slate);
        }

        self.spawn = main.world(v(0.0, -19.0));
        // The Lazarus Engine: its parts are in the morgue, the children's ward and the isolation cells.
        self.wonder_parts(&mut lay, [(morgue.world(v(-24.0, 14.0)), 3), (er.world(v(24.0, -14.0)), 7), (morgue.world(v(-24.0, 10.0)), 8)]);
        self.finish_horde(lay);
        self.wilds(rng, &[(PropKind::Tree, 3.0, 5.0), (PropKind::Tree, 2.4, 4.0), (PropKind::Bush, 0.9, 1.7), (PropKind::Rock, 1.0, 2.4)], 430, 34);
    }

    /// The cages round a north wing's two stairs (`side` -1 for the morgue's, 1 for the boiler
    /// house's), and the hut over the one onto the roof.
    fn hospital_stairwells(&mut self, side: f32, g: f32, f2: f32, roof: f32) {
        let plaster = Paint::Cream;
        // A cage wall on the room side and a door at the foot; on the floor above, a tall guard
        // round the hole (too tall to vault: you take the stairs).
        let cage = side * 32.8;
        self.solid(Aabb::span(Vec3::new(cage - T * 0.5, g, 12.0), Vec3::new(cage + T * 0.5, g + CEILING, 18.2)), plaster);
        self.solid(Aabb::span(Vec3::new(side * 35.8 - if side < 0.0 { 0.0 } else { 0.4 }, g, 17.8), Vec3::new(side * 35.8 + if side < 0.0 { 0.4 } else { 0.0 }, g + CEILING, 18.2)), plaster);
        self.solid(Aabb::span(Vec3::new(side * 35.4 - if side < 0.0 { 0.0 } else { 2.4 }, g + DOORWAY, 17.8), Vec3::new(side * 35.4 + if side < 0.0 { 2.4 } else { 0.0 }, g + CEILING, 18.2)), plaster);
        self.solid(Aabb::span(Vec3::new(cage - 0.05, f2, 12.0), Vec3::new(cage + 0.05, f2 + 1.6, 18.0)), Paint::Steel);
        self.solid(Aabb::span(Vec3::new(side.min(0.0) * 35.8 + side.max(0.0) * 33.0, f2, 17.95), Vec3::new(side.min(0.0) * 33.0 + side.max(0.0) * 35.8, f2 + 1.6, 18.05)), Paint::Steel);
        let (a, b) = (side * 13.6, side * 16.8);
        let (lo, hi) = (a.min(b), a.max(b));
        for x in [lo, hi] {
            self.solid(Aabb::span(Vec3::new(x - T * 0.5, f2, 5.8), Vec3::new(x + T * 0.5, f2 + CEILING, 11.8)), plaster);
            self.solid(Aabb::span(Vec3::new(x - T * 0.5, roof, 5.8), Vec3::new(x + T * 0.5, roof + 2.9, 11.8)), Paint::Brick);
        }
        self.solid(Aabb::span(Vec3::new(lo - 0.2, f2, 5.6), Vec3::new(hi + 0.2, f2 + CEILING, 6.0)), plaster);
        self.solid(Aabb::span(Vec3::new(lo - 0.2, roof, 11.6), Vec3::new(hi + 0.2, roof + 2.9, 12.0)), Paint::Brick);
        self.decor(Aabb::span(Vec3::new(lo - 0.4, roof + 2.9, 5.6), Vec3::new(hi + 0.4, roof + 3.15, 12.2)), Paint::Dark);
        self.solid(Aabb::span(Vec3::new(lo + 0.2, f2 + DOORWAY, 11.6), Vec3::new(hi - 0.2, f2 + CEILING, 12.0)), plaster);
        self.decor(Aabb::new(Vec3::new(side * 15.2, roof + 2.6, 5.75), Vec3::new(0.35, 0.12, 0.05)), Paint::Green);
    }

    /// What stands about in the grounds: a dry fountain and benches on the lawns, wrecked
    /// ambulances in the court, rows of leaning headstones, and stumps along the pine walk.
    fn hospital_lawns(&mut self, lay: &mut HordeLayout, rng: &mut Rng) {
        let g = lay.ground;
        // The fountain, long dry, with its broken figure.
        for k in 0..8 {
            let a = k as f32 * std::f32::consts::FRAC_PI_4;
            let mut kerb = Aabb::new(Vec3::new(-28.0 + a.sin() * 2.1, g + 0.3, -9.0 + a.cos() * 2.1), Vec3::new(0.95, 0.3, 0.2));
            kerb.yaw = a;
            self.solid(kerb, Paint::Slate);
        }
        self.solid(Aabb::new(Vec3::new(-28.0, g + 0.6, -9.0), Vec3::new(0.4, 0.6, 0.4)), Paint::Concrete);
        self.decor(Aabb::new(Vec3::new(-28.0, g + 1.7, -9.0), Vec3::new(0.22, 0.6, 0.18)), Paint::Bone);
        for (x, z, yaw) in [(-22.5f32, -13.0f32, 1.3f32), (-31.0, -15.5, -0.8), (-24.0, -29.0, 0.2), (-33.0, 4.5, 2.2)] {
            let mut seat = Aabb::new(Vec3::new(x, g + 0.24, z), Vec3::new(1.0, 0.24, 0.3));
            seat.yaw = yaw;
            self.solid(seat, Paint::Wood);
        }
        // Ambulances, one on its side.
        for (x, z, yaw, over) in [(24.0f32, -13.0f32, 0.5f32, false), (31.0, 0.0, -0.9, false), (19.5, -33.0, 1.2, true)] {
            let spin = |p: Vec3| Vec3::new(x, g, z) + glam::Quat::from_rotation_y(yaw) * p;
            let part = |w: &mut World, c: Vec3, half: Vec3, paint: Paint, solid: bool| {
                let mut b = Aabb::new(spin(c), half);
                b.yaw = yaw;
                if solid { w.solid(b, paint) } else { w.decor(b, paint) }
            };
            let h = if over { 1.0 } else { 1.2 };
            part(self, Vec3::new(0.0, h, 0.0), Vec3::new(1.1, h, 2.0), Paint::Cream, true);
            part(self, Vec3::new(0.0, 0.8, 2.6), Vec3::new(1.05, 0.8, 0.7), Paint::Cream, true);
            part(self, Vec3::new(0.0, 1.2, 0.0), Vec3::new(1.12, 0.16, 2.02), Paint::Red, false);
            part(self, Vec3::new(0.0, 1.25, 3.1), Vec3::new(0.9, 0.3, 0.22), Paint::Screen, false);
            part(self, Vec3::new(0.0, h * 2.0 + 0.08, 0.6), Vec3::new(0.5, 0.09, 0.22), Paint::Blue, false);
            for (wx, wz) in [(-1.1f32, -1.3f32), (1.1, -1.3), (-1.1, 2.4), (1.1, 2.4)] {
                part(self, Vec3::new(wx, 0.35, wz), Vec3::new(0.12, 0.35, 0.35), Paint::Dark, false);
            }
        }
        self.lights.push(crate::worldgen::MapLight { at: Vec3::new(24.0, g + 3.0, -13.0), paint: Paint::Blue, intensity: 26_000.0, range: 13.0, ..Default::default() });
        // The cemetery: rows that have slumped every way, a path left between them.
        for row in 0..5 {
            for k in 0..9 {
                let p = Vec2::new(-68.0 + k as f32 * 4.1 + row as f32 * 0.9 + rng.range(-0.5, 0.5), 50.5 + row as f32 * 3.7 + k as f32 * 0.4 + rng.range(-0.5, 0.5));
                if rng.below(6) == 0 || (row == 2) || p.distance(Vec2::new(-46.0, 52.0)) < 3.5 || p.distance(Vec2::new(-62.0, 48.0)) < 4.0 {
                    continue;
                }
                let h = rng.range(0.35, 0.6);
                let mut stone = Aabb::new(Vec3::new(p.x, g + h, p.y), Vec3::new(0.38, h, 0.11));
                stone.yaw = rng.range(-0.35, 0.35);
                self.solid(stone, if rng.below(3) == 0 { Paint::Concrete } else { Paint::Slate });
            }
        }
        // A mausoleum at its heart.
        let mut tomb = Aabb::new(Vec3::new(-51.0, g + 1.5, 60.0), Vec3::new(2.4, 1.5, 1.8));
        tomb.yaw = 0.4;
        self.solid(tomb, Paint::Slate);
        let mut cap = Aabb::new(Vec3::new(-51.0, g + 3.2, 60.0), Vec3::new(2.7, 0.22, 2.1));
        cap.yaw = 0.4;
        self.decor(cap, Paint::Dark);
        self.lights.push(crate::worldgen::MapLight { at: Vec3::new(-51.0, g + 2.5, 55.5), paint: Paint::Green, intensity: 16_000.0, range: 13.0, ..Default::default() });
        // Fallen logs along the pine walk.
        for (x, z, yaw) in [(-15.0f32, 49.0f32, 0.5f32), (6.0, 41.0, -0.4), (22.0, 42.0, 1.1)] {
            let mut log = Aabb::new(Vec3::new(x, g + 0.35, z), Vec3::new(1.9, 0.35, 0.35));
            log.yaw = yaw;
            self.solid(log, Paint::Wood);
        }
        for p in [(-20.0, -17.0), (-33.5, -5.0), (19.0, -21.0), (33.0, -12.0), (-39.0, 52.0), (-66.0, 52.0), (-10.0, 41.0), (14.0, 44.0)] {
            self.lamp(Vec2::from(p));
        }
    }

    /// The outside of a building's shell: a plinth, floor bands and dark upstairs windows (a few
    /// lit) on the walls that have no bridge through them.
    fn hospital_facade(&mut self, rect: (f32, f32, f32, f32), g: f32) {
        let (x0, x1, z0, z1) = rect;
        let ring = |w: &mut World, y0: f32, y1: f32, out: f32, paint: Paint| w.ring(x0 - 0.2, x1 + 0.2, z0 - 0.2, z1 + 0.2, y0, y1, out, paint, [false; 4]);
        ring(self, g + UP - 0.35, g + UP - 0.05, 0.1, Paint::Cream);
        ring(self, g + ROOF + 0.7, g + ROOF + 0.95, 0.12, Paint::Cream);
        let mut k = (x0 + z0) as i32 / 6;
        let mut pane = |w: &mut World, c: Vec3, along_x: bool| {
            k += 1;
            let glass = if k.rem_euclid(5) == 2 { Paint::Glow } else { Paint::Screen };
            let (half, frame) = if along_x { (Vec3::new(0.75, 0.75, 0.06), Vec3::new(0.85, 0.85, 0.03)) } else { (Vec3::new(0.06, 0.75, 0.75), Vec3::new(0.03, 0.85, 0.85)) };
            w.decor(Aabb::new(c, frame), Paint::Dark);
            w.decor(Aabb::new(c, half), glass);
        };
        let y = g + UP + 1.6;
        let out = T * 0.5 + 0.03;
        let mut x = x0 + 3.0;
        while x < x1 {
            for (z, s) in [(z0, -1.0), (z1, 1.0)] {
                // (Clear of the doorways in the middle of the walls.)
                if (x - (x0 + x1) * 0.5).abs() > 2.4 || z.abs() > 20.0 {
                    pane(self, Vec3::new(x, y, z + s * out), true);
                }
            }
            x += 6.0;
        }
        let mut z = z0 + 6.0;
        while z < z1 - 2.0 {
            for (x, s) in [(x0, -1.0), (x1, 1.0)] {
                if (z + 16.0).abs() > 2.3 && (z - 21.0).abs() > 2.3 {
                    pane(self, Vec3::new(x + s * out, y, z), false);
                }
            }
            z += 6.0;
        }
    }

    /// The red cross over the front doors, and the canopy.
    fn hospital_entrance(&mut self, g: f32) {
        let face = -24.0 - T * 0.5 - 0.06;
        self.decor(Aabb::new(Vec3::new(0.0, g + 6.0, face), Vec3::new(1.4, 0.4, 0.05)), Paint::Red);
        self.decor(Aabb::new(Vec3::new(0.0, g + 6.0, face), Vec3::new(0.4, 1.4, 0.05)), Paint::Red);
        self.decor(Aabb::new(Vec3::new(0.0, g + 6.0, face + 0.02), Vec3::new(1.7, 1.7, 0.03)), Paint::Dark);
        self.decor(Aabb::span(Vec3::new(-11.0, g + 3.1, -27.0), Vec3::new(11.0, g + 3.35, -24.2)), Paint::Steel);
        self.lights.push(crate::worldgen::MapLight { at: Vec3::new(0.0, g + 6.5, -26.0), paint: Paint::Red, intensity: 40_000.0, range: 12.0, ..Default::default() });
    }

    /// A hospital bed: a frame, a stained mattress and a pillow, along x or z.
    fn hospital_bed(&mut self, c: Vec2, along_x: bool, floor: f32, sheet: Paint) {
        let (hx, hz) = if along_x { (1.0, 0.45) } else { (0.45, 1.0) };
        self.solid(Aabb::span(Vec3::new(c.x - hx, floor, c.y - hz), Vec3::new(c.x + hx, floor + 0.6, c.y + hz)), Paint::Steel);
        self.decor(Aabb::span(Vec3::new(c.x - hx + 0.05, floor + 0.6, c.y - hz + 0.05), Vec3::new(c.x + hx - 0.05, floor + 0.72, c.y + hz - 0.05)), sheet);
        let head = if along_x { Vec2::new(c.x - hx + 0.25, c.y) } else { Vec2::new(c.x, c.y - hz + 0.25) };
        self.decor(Aabb::new(Vec3::new(head.x, floor + 0.78, head.y), Vec3::new(if along_x { 0.15 } else { 0.3 }, 0.06, if along_x { 0.3 } else { 0.15 })), Paint::Cream);
        // The head rail, starting from the head-end corner either way.
        let rail = Vec3::new(c.x - hx, floor, c.y - hz);
        self.decor(Aabb::span(rail, rail + if along_x { Vec3::new(0.06, 1.0, hz * 2.0) } else { Vec3::new(hx * 2.0, 1.0, 0.06) }), Paint::Steel);
    }

    /// A drip stand: a pole on a foot with a bag hanging off it.
    fn drip(&mut self, p: Vec2, floor: f32) {
        self.decor(Aabb::span(Vec3::new(p.x - 0.03, floor, p.y - 0.03), Vec3::new(p.x + 0.03, floor + 1.9, p.y + 0.03)), Paint::Steel);
        self.decor(Aabb::span(Vec3::new(p.x - 0.25, floor, p.y - 0.25), Vec3::new(p.x + 0.25, floor + 0.04, p.y + 0.25)), Paint::Dark);
        self.decor(Aabb::new(Vec3::new(p.x + 0.12, floor + 1.7, p.y), Vec3::new(0.07, 0.12, 0.03)), Paint::Red);
    }

    /// A strip light on a ceiling at `y`, some dead and some lit.
    fn tube(&mut self, p: Vec2, y: f32, lit: bool) {
        self.decor(Aabb::span(Vec3::new(p.x - 0.7, y - 0.1, p.y - 0.12), Vec3::new(p.x + 0.7, y, p.y + 0.12)), Paint::Steel);
        self.decor(Aabb::span(Vec3::new(p.x - 0.62, y - 0.13, p.y - 0.06), Vec3::new(p.x + 0.62, y - 0.1, p.y + 0.06)), if lit { Paint::White } else { Paint::Dark });
    }

    /// A row of curtain rails and drawn curtains (half-open privacy screens) between beds.
    fn curtain(&mut self, a: Vec2, b: Vec2, floor: f32, paint: Paint) {
        let lo = a.min(b) - Vec2::splat(0.02);
        let hi = a.max(b) + Vec2::splat(0.02);
        self.decor(Aabb::span(Vec3::new(lo.x, floor + 2.4, lo.y), Vec3::new(hi.x, floor + 2.45, hi.y)), Paint::Steel);
        self.decor(Aabb::span(Vec3::new(lo.x, floor + 0.35, lo.y), Vec3::new(hi.x, floor + 2.35, hi.y)), paint);
    }

    fn hospital_reception(&mut self, lay: &mut HordeLayout) {
        let g = lay.ground;
        // The front desk, a waiting area of chairs, a dead plant, a vending machine.
        self.solid(Aabb::span(Vec3::new(-4.0, g, -13.8), Vec3::new(4.0, g + 1.1, -12.8)), Paint::Wood);
        self.decor(Aabb::span(Vec3::new(-4.1, g + 1.1, -13.9), Vec3::new(4.1, g + 1.16, -12.7)), Paint::Cream);
        self.decor(Aabb::span(Vec3::new(-2.6, g + 1.16, -13.4), Vec3::new(-1.8, g + 1.7, -13.0)), Paint::Screen);
        self.decor(Aabb::span(Vec3::new(1.5, g + 1.16, -13.5), Vec3::new(2.3, g + 1.22, -13.0)), Paint::Bone);
        self.decor(Aabb::span(Vec3::new(-4.0, g + 2.5, -13.4), Vec3::new(4.0, g + 2.9, -13.3)), Paint::Navy);
        for row in 0..2 {
            let z = -20.5 + row as f32 * 2.2;
            for k in 0..6 {
                let x = -10.0 + k as f32 * 0.75;
                self.decor(Aabb::span(Vec3::new(x - 0.3, g + 0.42, z - 0.3), Vec3::new(x + 0.3, g + 0.5, z + 0.3)), Paint::Teal);
                self.decor(Aabb::span(Vec3::new(x - 0.3, g + 0.5, z + 0.22), Vec3::new(x + 0.3, g + 1.0, z + 0.3)), Paint::Teal);
            }
            self.solid(Aabb::span(Vec3::new(-10.35, g, z - 0.3), Vec3::new(-5.85, g + 0.42, z + 0.3)), Paint::Steel);
        }
        self.decor(Aabb::span(Vec3::new(9.0, g, -22.6), Vec3::new(9.6, g + 0.6, -22.0)), Paint::Rust);
        self.decor(Aabb::span(Vec3::new(9.1, g + 0.6, -22.5), Vec3::new(9.5, g + 1.3, -22.1)), Paint::Dark);
        for (x, lit) in [(-6.0, true), (0.0, false), (6.0, true)] {
            self.tube(Vec2::new(x, -16.0), g + CEILING, lit);
        }
        self.lights.push(crate::worldgen::MapLight { at: Vec3::new(0.0, g + 3.3, -16.0), paint: Paint::White, intensity: 26_000.0, range: 10.0, ..Default::default() });
        Self::wall_buy(lay, Vec2::new(-11.8, -20.0), Vec2::X, gun::MACHINE_PISTOL, 600, 0);
        Self::wall_buy(lay, Vec2::new(11.8, -12.0), Vec2::NEG_X, gun::DMR, 500, 0);
        let m = self.machine(lay, Vec2::new(11.8, -20.5), Vec2::NEG_X, 0, perk_id::PATCH_UP, 2.2);
        lay.perks.push(m);
        lay.bench = Some(self.machine(lay, Vec2::new(-6.5, -8.2), Vec2::NEG_Y, 0, 0, 1.0));
        lay.mod_bench = Some(self.machine(lay, Vec2::new(6.5, -8.2), Vec2::NEG_Y, 0, 0, 1.0));
    }

    fn hospital_ward(&mut self, lay: &mut HordeLayout, rng: &mut Rng) {
        let g = lay.ground;
        // Two rows of beds facing each other down the ward, curtains between, drip stands.
        for k in 0..5 {
            let x = -32.0 + k as f32 * 3.6;
            if (x + 24.0).abs() < 1.5 {
                continue;
            }
            let sheet = if rng.below(4) == 0 { Paint::Coral } else { Paint::Cream };
            self.hospital_bed(Vec2::new(x, -21.5), false, g, sheet);
            if x < -20.0 {
                self.hospital_bed(Vec2::new(x, -3.0), false, g, Paint::Cream);
            }
            self.drip(Vec2::new(x + 0.9, -22.3), g);
            if k % 2 == 0 {
                self.curtain(Vec2::new(x + 1.6, -23.6), Vec2::new(x + 1.6, -19.8), g, Paint::Teal);
            }
        }
        for (x, lit) in [(-30.0, false), (-24.0, true), (-18.0, false)] {
            self.tube(Vec2::new(x, -12.0), g + CEILING, lit);
        }
        self.lights.push(crate::worldgen::MapLight { at: Vec3::new(-24.0, g + 3.3, -12.0), paint: Paint::White, intensity: 18_000.0, range: 9.0, ..Default::default() });
        self.horde_trap(lay, (-25.0, -15.0, -14.0, -9.5), Vec2::new(-12.2, -6.0), Vec2::NEG_X, 1);
        Self::wall_buy(lay, Vec2::new(-33.0, -0.2), Vec2::NEG_Y, gun::SMG, 1000, 1);
        Self::wall_buy(lay, Vec2::new(-35.8, -8.0), Vec2::X, gun::BREACHER, 1500, 1);
        let m = self.machine(lay, Vec2::new(-12.2, -2.0), Vec2::NEG_X, 1, perk_id::QUICKFIX, 2.2);
        lay.perks.push(m);
        let c = self.machine(lay, Vec2::new(-18.0, -0.2), Vec2::NEG_Y, 1, 0, 0.0);
        lay.crates.push(c);
    }

    fn hospital_emergency(&mut self, lay: &mut HordeLayout, rng: &mut Rng) {
        let g = lay.ground;
        // Triage bays behind curtains, gurneys left where they stood, a crash cart, the
        // nurses' station.
        for k in 0..4 {
            let z = -21.0 + k as f32 * 4.5;
            self.hospital_bed(Vec2::new(30.5, z), true, g, if k == 2 { Paint::Coral } else { Paint::Cream });
            self.curtain(Vec2::new(28.4, z - 2.0), Vec2::new(32.6, z - 2.0), g, Paint::Lino);
        }
        for (x, z) in [(20.0, -18.0), (25.0, -9.0)] {
            let gx = x + rng.range(-0.5, 0.5);
            self.solid(Aabb::span(Vec3::new(gx - 1.0, g, z - 0.35), Vec3::new(gx + 1.0, g + 0.85, z + 0.35)), Paint::Steel);
            self.decor(Aabb::span(Vec3::new(gx - 0.95, g + 0.85, z - 0.32), Vec3::new(gx + 0.95, g + 0.95, z + 0.32)), Paint::Coral);
        }
        // A supply crate dumped in the middle of the bay, red cross stencilled on its lid.
        self.solid(Aabb::span(Vec3::new(20.9, g, -14.6), Vec3::new(22.1, g + 1.0, -13.4)), Paint::Wood);
        self.decor(Aabb::span(Vec3::new(21.3, g + 1.0, -14.1), Vec3::new(21.7, g + 1.02, -13.9)), Paint::Red);
        self.decor(Aabb::span(Vec3::new(21.4, g + 1.0, -14.3), Vec3::new(21.6, g + 1.02, -13.7)), Paint::Red);
        self.solid(Aabb::span(Vec3::new(14.0, g, -6.5), Vec3::new(20.0, g + 1.1, -5.5)), Paint::Cream);
        self.decor(Aabb::span(Vec3::new(15.0, g + 1.1, -6.2), Vec3::new(15.8, g + 1.6, -5.8)), Paint::Screen);
        self.decor(Aabb::span(Vec3::new(22.5, g, -2.2), Vec3::new(23.3, g + 1.0, -1.4)), Paint::Red);
        self.decor(Aabb::span(Vec3::new(22.6, g + 1.0, -2.1), Vec3::new(23.2, g + 1.25, -1.5)), Paint::Screen);
        for (x, lit) in [(18.0, true), (24.0, false), (30.0, true)] {
            self.tube(Vec2::new(x, -12.0), g + CEILING, lit);
        }
        self.lights.push(crate::worldgen::MapLight { at: Vec3::new(24.0, g + 3.3, -12.0), paint: Paint::Red, intensity: 16_000.0, range: 10.0, ..Default::default() });
        Self::wall_buy(lay, Vec2::new(30.0, -0.2), Vec2::NEG_Y, gun::CARBINE, 1200, 2);
        Self::wall_buy(lay, Vec2::new(35.8, -8.0), Vec2::NEG_X, gun::BURST, 1100, 2);
        let m = self.machine(lay, Vec2::new(12.2, -3.0), Vec2::X, 2, perk_id::HAIR_TRIGGER, 2.2);
        lay.perks.push(m);
        let c = self.machine(lay, Vec2::new(18.0, -23.8), Vec2::Y, 2, 0, 0.0);
        lay.crates.push(c);
    }

    fn hospital_morgue(&mut self, lay: &mut HordeLayout) {
        let g = lay.ground;
        // A wall of cold drawers (a few hanging open), steel tables with sheeted shapes, a
        // floor drain and green light.
        for col in 0..8 {
            for row in 0..3 {
                let x = -35.0 + col as f32 * 0.95;
                let y = g + 0.3 + row as f32 * 0.85;
                let open = (col * 3 + row) % 7 == 3;
                self.decor(Aabb::span(Vec3::new(x, y, 0.2), Vec3::new(x + 0.9, y + 0.8, if open { 1.3 } else { 0.45 })), Paint::Steel);
                self.decor(Aabb::span(Vec3::new(x + 0.35, y + 0.35, if open { 1.3 } else { 0.45 }), Vec3::new(x + 0.55, y + 0.45, if open { 1.36 } else { 0.5 })), Paint::Dark);
            }
        }
        self.solid(Aabb::span(Vec3::new(-35.1, g, 0.2), Vec3::new(-27.3, g + 0.3, 0.5)), Paint::Steel);
        for (x, z) in [(-28.0, 8.0), (-22.0, 8.0), (-28.0, 16.0)] {
            self.solid(Aabb::span(Vec3::new(x - 1.1, g, z - 0.5), Vec3::new(x + 1.1, g + 0.9, z + 0.5)), Paint::Steel);
            self.decor(Aabb::span(Vec3::new(x - 0.9, g + 0.9, z - 0.32), Vec3::new(x + 0.9, g + 1.12, z + 0.32)), Paint::Cream);
            self.decor(Aabb::new(Vec3::new(x - 0.75, g + 1.18, z), Vec3::new(0.16, 0.1, 0.2)), Paint::Cream);
        }
        self.flat(-26.0, -24.0, 11.0, 13.0, g + 0.006, Paint::Dark);
        self.tube(Vec2::new(-24.0, 8.0), g + CEILING, true);
        self.tube(Vec2::new(-24.0, 18.0), g + CEILING, false);
        self.lights.push(crate::worldgen::MapLight { at: Vec3::new(-24.0, g + 3.3, 10.0), paint: Paint::Green, intensity: 16_000.0, range: 10.0, ..Default::default() });
        Self::wall_buy(lay, Vec2::new(-12.2, 4.0), Vec2::NEG_X, gun::LEVER, 1000, 3);
        let m = self.machine(lay, Vec2::new(-20.0, 23.8), Vec2::NEG_Y, 3, perk_id::FLEETFOOT, 2.2);
        lay.perks.push(m);
        let c = self.machine(lay, Vec2::new(-16.0, 0.2), Vec2::Y, 3, 0, 0.0);
        lay.crates.push(c);
        self.relay(lay, Vec2::new(-12.2, 7.5), Vec2::NEG_X, 3, g);
    }

    fn hospital_boiler(&mut self, lay: &mut HordeLayout) {
        let g = lay.ground;
        // Two big boilers with their flues, pipe runs under the ceiling, laundry machines.
        for (x, z) in [(26.0, 18.0), (20.0, 18.0)] {
            self.solid(Aabb::span(Vec3::new(x - 1.3, g, z - 1.3), Vec3::new(x + 1.3, g + 2.6, z + 1.3)), Paint::Rust);
            self.decor(Aabb::span(Vec3::new(x - 1.35, g + 0.6, z - 1.35), Vec3::new(x + 1.35, g + 0.75, z + 1.35)), Paint::Copper);
            self.decor(Aabb::span(Vec3::new(x - 0.35, g + 2.6, z - 0.35), Vec3::new(x + 0.35, g + CEILING, z + 0.35)), Paint::Dark);
            self.decor(Aabb::span(Vec3::new(x - 0.4, g + 0.35, z - 1.36), Vec3::new(x + 0.4, g + 0.75, z - 1.3)), Paint::Glow);
        }
        for z in [3.0, 6.0] {
            self.decor(Aabb::span(Vec3::new(12.2, g + 3.2, z - 0.15), Vec3::new(35.8, g + 3.5, z + 0.15)), Paint::Copper);
        }
        for k in 0..4 {
            let z = 15.0 + k as f32 * 1.4;
            self.solid(Aabb::span(Vec3::new(12.2, g, z - 0.6), Vec3::new(13.4, g + 1.1, z + 0.6)), Paint::Cream);
            self.decor(Aabb::new(Vec3::new(13.42, g + 0.62, z), Vec3::new(0.02, 0.3, 0.3)), Paint::Screen);
        }
        self.flames.push(Vec3::new(26.0, g + 0.55, 16.6));
        self.lights.push(crate::worldgen::MapLight { at: Vec3::new(23.0, g + 2.0, 15.0), paint: Paint::Glow, intensity: 40_000.0, range: 12.0, ..Default::default() });
        self.horde_trap(lay, (16.0, 24.0, 7.0, 12.0), Vec2::new(12.2, 9.5), Vec2::X, 4);
        Self::wall_buy(lay, Vec2::new(12.2, 4.0), Vec2::X, gun::SHOTGUN, 900, 4);
        let m = self.machine(lay, Vec2::new(28.0, 23.8), Vec2::NEG_Y, 4, perk_id::SCRAP_MAGNET, 2.2);
        lay.perks.push(m);
        let c = self.machine(lay, Vec2::new(18.0, 0.2), Vec2::Y, 4, 0, 0.0);
        lay.crates.push(c);
        lay.power = Some(self.machine(lay, Vec2::new(30.0, 0.2), Vec2::Y, 4, 0, 1.6));
    }

    fn hospital_hall(&mut self, lay: &mut HordeLayout) {
        let g = lay.ground;
        // The double-height hall: a fallen chandelier, a weeping statue on a plinth, benches
        // along the walls, and a skylight's cold light.
        self.solid(Aabb::span(Vec3::new(-1.4, g, 3.6), Vec3::new(1.4, g + 0.35, 6.4)), Paint::Gold);
        for k in 0..6 {
            let a = k as f32 * std::f32::consts::TAU / 6.0;
            self.decor(Aabb::new(Vec3::new(a.cos() * 1.2, g + 0.5, 5.0 + a.sin() * 1.2), Vec3::new(0.08, 0.2, 0.08)), Paint::White);
        }
        self.solid(Aabb::span(Vec3::new(-0.8, g, -3.8), Vec3::new(0.8, g + 1.0, -2.2)), Paint::Slate);
        self.decor(Aabb::span(Vec3::new(-0.3, g + 1.0, -3.3), Vec3::new(0.3, g + 2.3, -2.7)), Paint::Bone);
        self.decor(Aabb::span(Vec3::new(-0.22, g + 2.3, -3.25), Vec3::new(0.22, g + 2.7, -2.85)), Paint::Bone);
        self.decor(Aabb::span(Vec3::new(-0.9, g + 1.7, -3.2), Vec3::new(-0.3, g + 2.4, -3.0)), Paint::Bone);
        self.decor(Aabb::span(Vec3::new(0.3, g + 1.7, -3.2), Vec3::new(0.9, g + 2.4, -3.0)), Paint::Bone);
        for (x, z) in [(-10.5, 3.5), (10.5, 3.0), (-10.5, 9.0), (10.5, 9.5)] {
            self.solid(Aabb::span(Vec3::new(x - 0.35, g, z - 1.0), Vec3::new(x + 0.35, g + 0.45, z + 1.0)), Paint::Wood);
        }
        self.decor(Aabb::span(Vec3::new(-6.0, g + ROOF - 0.3, 2.0), Vec3::new(6.0, g + ROOF - 0.26, 14.0)), Paint::Screen);
        self.lights.push(crate::worldgen::MapLight { at: Vec3::new(0.0, g + 6.5, 6.0), paint: Paint::Aether, intensity: 50_000.0, range: 16.0, ..Default::default() });
        Self::wall_buy(lay, Vec2::new(-11.8, 0.0), Vec2::X, gun::BULLPUP, 1500, 5);
        Self::wall_buy(lay, Vec2::new(11.8, 6.0), Vec2::NEG_X, gun::CQB, 1300, 5);
        let m = self.machine(lay, Vec2::new(11.8, 0.0), Vec2::NEG_X, 5, perk_id::IRON_HIDE, 2.2);
        lay.perks.push(m);
        let f2 = lay.ground + UP;
        let c = self.machine_on(lay, Vec2::new(-7.0, 23.8), Vec2::NEG_Y, 5, 0, 0.0, f2);
        lay.crates.push(c);
    }

    fn hospital_surgery(&mut self, lay: &mut HordeLayout, f: f32) {
        // Operating tables under big theatre lamps, instrument trolleys, a viewing window.
        for (x, z) in [(-30.0, -14.0), (-20.0, -14.0)] {
            self.solid(Aabb::span(Vec3::new(x - 1.0, f, z - 0.4), Vec3::new(x + 1.0, f + 0.95, z + 0.4)), Paint::Steel);
            self.decor(Aabb::span(Vec3::new(x - 0.9, f + 0.95, z - 0.35), Vec3::new(x + 0.9, f + 1.05, z + 0.35)), Paint::Teal);
            self.decor(Aabb::span(Vec3::new(x - 0.05, f + 2.3, z - 0.05), Vec3::new(x + 0.05, f + CEILING, z + 0.05)), Paint::Steel);
            self.decor(Aabb::span(Vec3::new(x - 0.6, f + 2.2, z - 0.6), Vec3::new(x + 0.6, f + 2.35, z + 0.6)), Paint::Steel);
            self.decor(Aabb::span(Vec3::new(x - 0.5, f + 2.17, z - 0.5), Vec3::new(x + 0.5, f + 2.2, z + 0.5)), Paint::White);
            self.decor(Aabb::span(Vec3::new(x + 1.3, f, z + 0.6), Vec3::new(x + 2.0, f + 0.9, z + 1.1)), Paint::Steel);
            self.decor(Aabb::span(Vec3::new(x + 1.35, f + 0.9, z + 0.65), Vec3::new(x + 1.95, f + 0.93, z + 1.05)), Paint::Red);
        }
        self.lights.push(crate::worldgen::MapLight { at: Vec3::new(-25.0, f + 2.0, -14.0), paint: Paint::White, intensity: 30_000.0, range: 10.0, ..Default::default() });
        Self::wall_buy_on(lay, Vec2::new(-35.8, -6.0), Vec2::X, gun::BATTLE_RIFLE, 1700, 6, f);
        let m = self.machine_on(lay, Vec2::new(-24.0, -23.8), Vec2::Y, 6, perk_id::SPARE_SOCKET, 2.2, f);
        lay.perks.push(m);
        let c = self.machine_on(lay, Vec2::new(-12.2, -6.0), Vec2::NEG_X, 6, 0, 0.0, f);
        lay.crates.push(c);
        self.relay(lay, Vec2::new(-35.8, -16.0), Vec2::X, 6, f);
    }

    fn hospital_children(&mut self, lay: &mut HordeLayout, f: f32, rng: &mut Rng) {
        // Little beds in a row, toy blocks scattered, a rocking horse, faded murals.
        for k in 0..6 {
            let x = 15.0 + k as f32 * 3.4;
            self.solid(Aabb::span(Vec3::new(x - 0.4, f, -23.6), Vec3::new(x + 0.4, f + 0.45, -22.0)), Paint::Steel);
            self.decor(Aabb::span(Vec3::new(x - 0.35, f + 0.45, -23.5), Vec3::new(x + 0.35, f + 0.55, -22.1)), [Paint::Coral, Paint::Mustard, Paint::Teal][k % 3]);
        }
        for _ in 0..14 {
            let p = Vec2::new(rng.range(15.0, 33.0), rng.range(-19.0, -6.0));
            let s = rng.range(0.08, 0.16);
            self.decor(Aabb::new(Vec3::new(p.x, f + s, p.y), Vec3::splat(s)), [Paint::Red, Paint::Blue, Paint::Mustard, Paint::Green][rng.below(4)]);
        }
        self.decor(Aabb::span(Vec3::new(28.0, f, -12.3), Vec3::new(29.4, f + 0.1, -11.7)), Paint::Wood);
        self.decor(Aabb::span(Vec3::new(28.2, f + 0.1, -12.15), Vec3::new(29.2, f + 0.75, -11.85)), Paint::Coral);
        self.decor(Aabb::span(Vec3::new(29.0, f + 0.75, -12.1), Vec3::new(29.4, f + 1.05, -11.9)), Paint::Coral);
        for (x, paint) in [(18.0, Paint::Mustard), (24.0, Paint::Teal), (30.0, Paint::Coral)] {
            self.decor(Aabb::span(Vec3::new(x - 1.5, f + 1.0, -0.25), Vec3::new(x + 1.5, f + 2.6, -0.22)), paint);
        }
        self.lights.push(crate::worldgen::MapLight { at: Vec3::new(24.0, f + 2.8, -12.0), paint: Paint::Violet, intensity: 14_000.0, range: 10.0, ..Default::default() });
        Self::wall_buy_on(lay, Vec2::new(35.8, -12.0), Vec2::NEG_X, gun::PDW, 1200, 7, f);
        self.relay(lay, Vec2::new(18.0, -0.2), Vec2::NEG_Y, 7, f);
    }

    fn hospital_isolation(&mut self, lay: &mut HordeLayout, f: f32) {
        // Padded cells along the west wall, their doors hanging open, a corridor of flickering
        // light, scratch marks.
        for k in 0..4 {
            let z = 3.0 + k as f32 * 4.4;
            if z > 11.0 && z < 19.0 {
                continue;
            }
            self.solid(Aabb::span(Vec3::new(-31.5, f, z - 0.1), Vec3::new(-27.0, f + 2.6, z + 0.1)), Paint::Cream);
            self.solid(Aabb::span(Vec3::new(-31.5, f, z + 3.0), Vec3::new(-27.0, f + 2.6, z + 3.2)), Paint::Cream);
            self.decor(Aabb::span(Vec3::new(-35.7, f + 0.1, z + 0.15), Vec3::new(-35.6, f + 2.4, z + 2.95)), Paint::Bone);
            self.decor(Aabb::span(Vec3::new(-27.0, f, z + 0.1), Vec3::new(-26.9, f + 2.4, z + 1.2)), Paint::Steel);
        }
        self.decor(Aabb::span(Vec3::new(-35.75, f + 1.2, 4.0), Vec3::new(-35.7, f + 1.9, 5.4)), Paint::Red);
        self.tube(Vec2::new(-24.0, 6.0), f + CEILING, true);
        self.tube(Vec2::new(-24.0, 20.0), f + CEILING, false);
        self.lights.push(crate::worldgen::MapLight { at: Vec3::new(-22.0, f + 3.0, 10.0), paint: Paint::Aether, intensity: 14_000.0, range: 10.0, ..Default::default() });
        Self::wall_buy_on(lay, Vec2::new(-12.2, 16.0), Vec2::NEG_X, gun::DRUM_SMG, 1500, 8, f);
    }

    fn hospital_records(&mut self, lay: &mut HordeLayout, f: f32, rng: &mut Rng) {
        // Rows of tall filing cabinets, drawers pulled out, paper everywhere, a desk with a
        // typewriter and a lamp still on.
        for row in 0..3 {
            let z = 14.0 + row as f32 * 3.0;
            self.solid(Aabb::span(Vec3::new(19.0, f, z - 0.35), Vec3::new(30.0, f + 2.1, z + 0.35)), Paint::Steel);
            for k in 0..10 {
                if rng.below(3) == 0 {
                    let x = 19.5 + k as f32 * 1.1;
                    self.decor(Aabb::span(Vec3::new(x - 0.35, f + 0.9, z + 0.35), Vec3::new(x + 0.35, f + 1.3, z + 0.9)), Paint::Steel);
                }
            }
        }
        for _ in 0..20 {
            let p = Vec2::new(rng.range(17.0, 34.0), rng.range(2.0, 10.0));
            self.decor(Aabb::new(Vec3::new(p.x, f + 0.008, p.y), Vec3::new(0.15, 0.004, 0.2)), Paint::Cream);
        }
        self.solid(Aabb::span(Vec3::new(30.0, f, 3.0), Vec3::new(33.0, f + 0.8, 4.4)), Paint::Wood);
        self.decor(Aabb::span(Vec3::new(30.4, f + 0.8, 3.5), Vec3::new(31.2, f + 1.0, 4.0)), Paint::Dark);
        self.decor(Aabb::span(Vec3::new(32.2, f + 0.8, 3.4), Vec3::new(32.5, f + 1.3, 3.7)), Paint::Glow);
        self.lights.push(crate::worldgen::MapLight { at: Vec3::new(32.4, f + 1.5, 3.6), paint: Paint::Glow, intensity: 8_000.0, range: 6.0, ..Default::default() });
        Self::wall_buy_on(lay, Vec2::new(35.8, 8.0), Vec2::NEG_X, gun::SNIPER, 1500, 9, f);
        self.relay(lay, Vec2::new(26.0, 23.8), Vec2::NEG_Y, 9, f);
    }

    fn hospital_chapel(&mut self, lay: &mut HordeLayout, f: f32) {
        // Pews facing the altar, stained glass on the outer wall, candles burning.
        for row in 0..4 {
            let z = -20.5 + row as f32 * 2.2;
            for (x0, x1) in [(-9.0, -2.0), (2.0, 9.0)] {
                self.solid(Aabb::span(Vec3::new(x0, f, z - 0.3), Vec3::new(x1, f + 0.45, z + 0.3)), Paint::Wood);
                self.decor(Aabb::span(Vec3::new(x0, f + 0.45, z - 0.3), Vec3::new(x1, f + 1.0, z - 0.22)), Paint::Wood);
            }
        }
        for x in [-9.0, -5.0, 5.0, 9.0] {
            self.decor(Aabb::span(Vec3::new(x - 0.6, f + 1.0, -23.77), Vec3::new(x + 0.6, f + 3.0, -23.74)), [Paint::Blue, Paint::Red, Paint::Violet, Paint::Green][((x + 9.0) as i32 / 4) as usize % 4]);
        }
        for (x, z) in [(-2.5, -9.4), (2.5, -9.4), (-4.0, -9.0), (4.0, -9.0)] {
            self.decor(Aabb::span(Vec3::new(x - 0.06, f, z - 0.06), Vec3::new(x + 0.06, f + 1.1, z + 0.06)), Paint::Gold);
            self.flames.push(Vec3::new(x, f + 1.2, z));
        }
        self.lights.push(crate::worldgen::MapLight { at: Vec3::new(0.0, f + 2.0, -10.0), paint: Paint::Glow, intensity: 18_000.0, range: 10.0, ..Default::default() });
        Self::wall_buy_on(lay, Vec2::new(-11.8, -11.0), Vec2::X, gun::HAND_CANNON, 1400, 10, f);
    }

    /// The helipad on the ward's roof, with a wrecked helicopter burning on it.
    fn hospital_helipad(&mut self, r: f32) {
        self.flat(-30.0, -18.0, -20.0, -8.0, r + 0.006, Paint::Concrete);
        self.flat(-25.0, -24.4, -17.0, -11.0, r + 0.01, Paint::Mustard);
        self.flat(-23.6, -23.0, -17.0, -11.0, r + 0.01, Paint::Mustard);
        self.flat(-24.4, -23.6, -14.3, -13.7, r + 0.01, Paint::Mustard);
        self.solid(Aabb::span(Vec3::new(-28.0, r, -15.5), Vec3::new(-23.0, r + 1.7, -12.5)), Paint::Navy);
        self.decor(Aabb::span(Vec3::new(-27.6, r + 0.9, -15.55), Vec3::new(-25.8, r + 1.6, -12.45)), Paint::Screen);
        self.decor(Aabb::span(Vec3::new(-23.0, r + 0.9, -14.4), Vec3::new(-17.0, r + 1.3, -13.6)), Paint::Navy);
        self.decor(Aabb::span(Vec3::new(-17.4, r + 0.9, -14.2), Vec3::new(-17.1, r + 2.0, -13.8)), Paint::Navy);
        self.decor(Aabb::span(Vec3::new(-29.5, r + 1.85, -14.15), Vec3::new(-21.5, r + 1.95, -13.85)), Paint::Dark);
        self.decor(Aabb::span(Vec3::new(-25.65, r + 1.85, -18.0), Vec3::new(-25.35, r + 1.95, -10.0)), Paint::Dark);
        self.decor(Aabb::span(Vec3::new(-28.2, r, -15.8), Vec3::new(-22.8, r + 0.12, -15.6)), Paint::Steel);
        self.decor(Aabb::span(Vec3::new(-28.2, r, -12.4), Vec3::new(-22.8, r + 0.12, -12.2)), Paint::Steel);
        self.flames.push(Vec3::new(-23.5, r + 1.9, -14.0));
        self.lights.push(crate::worldgen::MapLight { at: Vec3::new(-24.0, r + 3.0, -14.0), paint: Paint::Glow, intensity: 30_000.0, range: 12.0, ..Default::default() });
    }

    /// A water tower on legs on the roof of emergency.
    fn hospital_water_tower(&mut self, r: f32) {
        for (x, z) in [(26.0, -18.0), (30.0, -18.0), (26.0, -14.0), (30.0, -14.0)] {
            self.solid(Aabb::span(Vec3::new(x - 0.15, r, z - 0.15), Vec3::new(x + 0.15, r + 3.0, z + 0.15)), Paint::Rust);
        }
        self.decor(Aabb::span(Vec3::new(25.6, r + 3.0, -18.4), Vec3::new(30.4, r + 6.0, -13.6)), Paint::Wood);
        self.decor(Aabb::span(Vec3::new(25.4, r + 6.0, -18.6), Vec3::new(30.6, r + 6.4, -13.4)), Paint::Dark);
    }

    /// The main block's roof: vents, and the skylight over the hall, glowing faintly from below.
    fn hospital_skylight(&mut self, r: f32) {
        for (x, z) in [(-8.0, -18.0), (6.0, -20.0)] {
            self.solid(Aabb::span(Vec3::new(x - 0.9, r, z - 0.9), Vec3::new(x + 0.9, r + 1.2, z + 0.9)), Paint::Steel);
            self.decor(Aabb::span(Vec3::new(x - 0.6, r + 1.2, z - 0.6), Vec3::new(x + 0.6, r + 1.3, z + 0.6)), Paint::Dark);
        }
        self.solid(Aabb::span(Vec3::new(-6.2, r, 1.8), Vec3::new(6.2, r + 1.1, 14.2)), Paint::Steel);
        self.decor(Aabb::span(Vec3::new(-6.0, r + 1.1, 2.0), Vec3::new(6.0, r + 1.16, 14.0)), Paint::Aether);
    }
}
