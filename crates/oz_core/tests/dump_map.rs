//! Writes a map's layout as plain text for drawing a top-down overview:
//! `OZ_MAP_DUMP=file [OZ_MAP=CinderWorks] cargo test -p oz_core --test dump_map -- --ignored`.
//! `file.ppm` beside it is the lie of the land from straight above, four metres to the dot.
use oz_core::worldgen::{Biome, Layout, Weather, World, WorldRecipe};
use std::fmt::Write;

#[test]
#[ignore]
fn dump_map() {
    let Ok(path) = std::env::var("OZ_MAP_DUMP") else { return };
    let name = std::env::var("OZ_MAP").unwrap_or_else(|_| "Mountainside".into());
    let layout = Layout::HORDE.into_iter().chain([Layout::Mountainside, Layout::Crossroads, Layout::Dockyard, Layout::Shipyard, Layout::TrainStation, Layout::Battlefield, Layout::BrokenCoast]).find(|l| format!("{l:?}") == name).expect("no such layout");
    let w = World::generate(if layout.is_horde() { WorldRecipe::horde(layout) } else if Layout::WAR.contains(&layout) { WorldRecipe::war(layout, Biome::IronShoals, Weather::Clear) } else { WorldRecipe::preset(layout, Biome::IronShoals, Weather::Clear) });
    let n = (w.recipe.half_extent / 2.0) as usize;
    let mut picture = format!("P6 {n} {n} 255\n").into_bytes();
    for i in 0..n * n {
        let at = |k: usize| k as f32 * 4.0 + 2.0 - w.recipe.half_extent;
        let (x, z) = (at(i % n), at(i / n));
        let y = w.height(x, z) - w.water;
        let lit = ((y - w.height(x - 3.0, z - 3.0) + w.water) * 14.0).clamp(-45.0, 45.0);
        picture.extend(if y < 0.0 { [20.0, 120.0 + y * 7.0, 140.0 + y * 5.0] } else if y < 1.6 { [205.0, 185.0, 135.0] } else { [92.0 + y * 2.0 + lit, 120.0 + y + lit, 60.0 + y * 2.0 + lit] }.map(|c: f32| c.clamp(0.0, 255.0) as u8));
    }
    std::fs::write(format!("{path}.ppm"), picture).unwrap();
    let mut out = String::new();
    for (paint, t) in &w.paving {
        let _ = writeln!(out, "pave {:?} {} {} {} {} {} {}", paint, t[0].x, t[0].z, t[1].x, t[1].z, t[2].x, t[2].z);
    }
    for b in w.blocks.iter().filter(|b| b.solid) {
        let g = w.height(b.aabb.center.x, b.aabb.center.z);
        let _ = writeln!(out, "block {:?} {} {} {} {} {} {} {}", b.paint, b.aabb.center.x, b.aabb.center.z, b.aabb.half.x, b.aabb.half.z, b.aabb.yaw, b.aabb.bottom() - g, b.aabb.top() - g);
    }
    for c in &w.clutter {
        let h = c.half();
        let _ = writeln!(out, "clutter {:?} {} {} {} {}", c.kind, c.pos.x, c.pos.z, h.x, h.z);
    }
    for p in &w.props {
        let _ = writeln!(out, "prop {:?} {} {} {}", p.kind, p.pos.x, p.pos.z, p.scale);
    }
    for d in &w.doors {
        let _ = writeln!(out, "door {} {} {}", d.center.x, d.center.z, d.along_x);
    }
    for h in &w.roofs {
        let _ = write!(out, "roof {:?} {}", h.paint, h.points.iter().map(|p| p.y).fold(f32::MIN, f32::max));
        for p in &h.points {
            let _ = write!(out, " {} {}", p.x, p.z);
        }
        out.push('\n');
    }
    for lay in w.horde.iter() {
        for (i, z) in lay.zones.iter().enumerate() {
            let m = z.point(0.5, 0.5);
            let _ = writeln!(out, "zone {i} {} {} {}", m.x, m.y, z.name);
        }
        for d in &lay.doors {
            let _ = writeln!(out, "hdoor {} {}", d.aabb.center.x, d.aabb.center.z);
        }
        for h in &lay.windows {
            let _ = writeln!(out, "hwindow {} {} {} {}", h.center.x, h.center.z, h.spawn.x, h.spawn.z);
        }
        for m in lay.machines() {
            let _ = writeln!(out, "machine {} {} {} {}", m.pos.x, m.pos.z, m.facing.x, m.facing.y);
        }
    }
    let n = std::env::var("OZ_MAP_FINE").ok().and_then(|n| n.parse().ok()).unwrap_or(160);
    for i in 0..n * n {
        let at = |k: usize| (k as f32 / (n - 1) as f32 * 2.0 - 1.0) * w.recipe.half_extent;
        let _ = writeln!(out, "h {}", w.height(at(i % n), at(i / n)));
    }
    let _ = writeln!(out, "water {}", w.water);
    for l in &w.ladders {
        let _ = writeln!(out, "ladder {} {}", l.foot.x, l.foot.z);
    }
    for (team, spawns) in w.team_spawns.iter().enumerate() {
        for s in spawns {
            let _ = writeln!(out, "spawn {team} {} {}", s.x, s.y);
        }
    }
    let _ = writeln!(out, "extent {} {}", w.recipe.half_extent, w.arena);
    std::fs::write(path, out).unwrap();
}
