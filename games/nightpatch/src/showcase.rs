//! A corner of a studio for the shelf with all the games: the real models, patched up, with
//! their lights running. Nothing is heard there, so the lights only pretend.

use crate::{
    ink::{hash, hex},
    panel::{self, Part, Plates, Stores},
    reach,
    shape::{GLOW_STEPS, Looks},
    sound,
    stage::{self, Stage},
    starts::Setup,
    studio::{Room, Studio},
    things::find,
};
use bevy::prelude::*;
use oz_rack::face::Spot;

/// Knobs as they are set in the corner, for the lights and pointers to follow.
#[derive(Resource)]
pub struct Corner(Studio);

/// Everything the corner needs, before it can be built.
pub fn install(app: &mut App) {
    app.init_resource::<Stage>().init_resource::<Plates>().insert_resource(Corner(corner())).add_systems(Update, glimmer);
}

fn corner() -> Studio {
    let mut s = Setup::new("CORNER", Room::default(), 110.0);
    s.put("rug_round", [0.1, 0.0, 0.5], 0.0);
    let rack = s.put("rack_studio", [0.0, 0.0, -0.75], 0.0);
    let [trig, seq, quant, lfo] = s.row(rack, 0, ["trig16", "seq8", "quant", "lfo"]);
    let [twin, swarm, fm, scope] = s.row(rack, 1, ["twin", "swarm", "fm2", "scope"]);
    let [acid, env, vca, echo, lights] = s.row(rack, 2, ["acid", "adsr", "vca", "tapeecho", "lights"]);
    for n in [0, 3, 6, 8, 11, 14, 20, 28, 34, 38, 42, 46] {
        s.nth(trig, n, 1.0);
    }
    for (n, v) in [-12.0, 0.0, 3.0, 7.0, -5.0, 10.0, 7.0, 12.0].into_iter().enumerate() {
        s.nth(seq, n, v);
    }
    s.plug(trig, seq, "A > CLOCK", 9);
    s.plug(seq, twin, "PITCH > PITCH", 3);
    s.plug(seq, fm, "PITCH > PITCH", 5);
    s.plug(twin, acid, "MIX > IN", 0);
    s.plug(trig, acid, "B > GATE", 4);
    s.plug(acid, vca, "OUT > IN", 1);
    s.plug(vca, echo, "OUT > LEFT", 8);
    s.plug(trig, env, "A > GATE", 2);
    let _ = (quant, lfo, swarm, scope, lights);
    s.put("neon_wave", [0.0, 2.05, -1.0], 0.0);
    s.put("monitor", [-0.62, 1.16, -0.86], 12.0);
    s.put("monitor", [0.62, 1.16, -0.86], -12.0);
    let table = s.put("table_low", [0.85, 0.0, 0.95], -24.0);
    s.on("lamp_lava", table, 0.42, -0.1, 0.0);
    s.on("mug", table, -0.4, 0.12, 0.0);
    s.on("cat", table, 0.0, 0.0, 20.0);
    s.put("plant_palm", [-1.75, 0.0, -0.65], 0.0);
    s.put("lamp_tube", [1.65, 0.0, -0.85], 0.0);
    s.put("stand_guitar", [1.35, 0.0, -0.45], -25.0);
    s.done()
}

/// Builds it under `root`, facing its +Z.
pub fn build(commands: &mut Commands, stage: &mut Stage, plates: &mut Plates, looks: &Looks, stores: Stores, root: Entity) {
    let (meshes, materials, images) = stores;
    let studio = corner();
    plates.relight(0.8, materials);
    for (id, thing) in &studio.things {
        let (Some(item), Some(at)) = (find(&thing.key), reach::place(&studio, *id)) else { continue };
        let e = stage::spawn(commands, stage, plates, looks, (&mut *meshes, &mut *materials, &mut *images), *id, item, thing.color, at);
        commands.entity(e).insert(ChildOf(root));
    }
    for (to, cable) in &studio.cables {
        let (Some(a), Some(b)) = (reach::jack(&studio, cable.from.0, Spot::Out(cable.from.1 as usize)), reach::jack(&studio, to.0, Spot::In(to.1 as usize))) else { continue };
        let mesh = panel::cable(a, b, &crate::cords::hang(a, b, 0.03), &[], hex(panel::CABLES[cable.color as usize % panel::CABLES.len()]));
        let cord = stage.cord(cable.color, 3, materials);
        commands.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(cord), Transform::IDENTITY, ChildOf(root)));
    }
}

/// Knobs stand the way they are set, lights go along with a beat nobody hears.
fn glimmer(time: Res<Time>, corner: Res<Corner>, looks: Option<Res<Looks>>, mut last: Local<i32>, mut modules: Query<&mut panel::Module>, mut places: Query<&mut Transform>, mut skins: Query<&mut MeshMaterial3d<StandardMaterial>>, mut images: ResMut<Assets<Image>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let Some(looks) = looks else { return };
    let beat = (time.elapsed_secs() * 110.0 / 60.0 * 4.0) as i32;
    if beat == *last {
        return;
    }
    *last = beat;
    let mut set = |e: Entity, k: f32| {
        if let Ok(mut skin) = skins.get_mut(e) && skin.0 != *looks.glow_at(k) {
            skin.0 = looks.glow_at(k).clone();
        }
    };
    for mut m in &mut modules {
        let m = &mut *m;
        let Some(thing) = corner.0.things.get(&m.id) else { continue };
        let info = &reach::counts()[m.def].params;
        for k in &mut m.knobs {
            let (Some(v), Some(p)) = (thing.params.get(k.param), info.get(k.param)) else { continue };
            let t = p.turn(*v);
            match k.part {
                Part::Knob | Part::Slider(_) if k.shown == t => {}
                Part::Knob => if let Ok(mut place) = places.get_mut(k.entity) { place.rotation = Quat::from_rotation_z(panel::TURN * (1.0 - 2.0 * t)) * k.rest.rotation },
                Part::Slider(long) => if let Ok(mut place) = places.get_mut(k.entity) { place.translation = k.rest.translation + Vec3::Y * long * (t - 0.5) },
                Part::Step => set(k.entity, match (k.column as i32 == beat % 16, t > 0.5) { (true, true) => 1.0, (true, false) => 0.3, (false, true) => 0.5, _ => 0.09 }),
                Part::Button => set(k.entity, if t > 0.5 { 0.55 } else { 0.09 }),
            }
            k.shown = t;
        }
        for (n, (e, _)) in m.leds.iter().enumerate() {
            let k = hash(beat / (1 + n as i32 % 3) + n as i32 * 31, m.id as i32);
            set(*e, if k > 0.6 { k * k } else { 1.0 / GLOW_STEPS as f32 });
        }
        if let Some(s) = &m.screen && let Some(mut image) = images.get_mut(&s.image) && let Some(data) = image.data.as_mut() {
            let wave: Vec<f32> = (0..oz_rack::SCREEN).map(|n| { let t = n as f32 / oz_rack::SCREEN as f32 * 12.0; (t + beat as f32 * 0.4).sin() * 0.5 + (t * 3.1).sin() * 0.2 }).collect();
            panel::draw_screen(s, &wave, "", data);
            materials.get_mut(&s.material).map(|m| m.into_inner());
        }
    }
}

/// The sound of picking the game: a cable goes in, and a chord answers. A WAV file.
pub fn call() -> Vec<u8> {
    let rate = 44_100;
    let mut samples = sound::noise(sound::Fx::PlugIn, rate as f32);
    let chord = sound::noise(sound::Fx::Strum, rate as f32);
    let from = rate as usize / 10;
    samples.resize(samples.len().max(from + chord.len()), 0.0);
    samples[from..].iter_mut().zip(&chord).for_each(|(s, c)| *s += c * 0.8);
    let peak = samples.iter().fold(0.01f32, |a, s| a.max(s.abs()));
    samples.iter_mut().for_each(|s| *s *= 0.6 / peak);
    oz_core::synth::Clip { samples, rate, channels: 1 }.wav()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_corner_stands_and_is_patched() {
        let s = corner();
        assert_eq!(s.things.values().filter(|t| find(&t.key).is_none()).count(), 0);
        assert_eq!(s.cables.len(), 8);
        assert!(call().len() > 44_100);
    }
}
