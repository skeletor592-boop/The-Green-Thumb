// The sky over the open maps and the sea round them (see `sky.rs`).
//
// Both are worked out from where the eye is, not painted once: clouds hang at a height and slide
// past when you fly, the sea goes on to the horizon, and everything far off ends in the very haze
// that hides the far land, so there is no edge to be seen from any height.

import bevy_pbr::render::{
    forward_io::VertexOutput,
    mesh_view_bindings::{view, globals, lights},
};
@if(DISTANCE_FOG) import bevy_pbr::render::mesh_view_bindings::fog;
@if(TONEMAP_IN_SHADER) import bevy_core_pipeline::tonemapping::tone_mapping;

struct Heavens {
    zenith: vec4<f32>,   // rgb; w: how much of the sky is cloud, 0..1
    horizon: vec4<f32>,  // the warm band over the haze; w: daylight, 0..1
    water: vec4<f32>,    // rgb of deep water; w: how high it stands
    light: vec4<f32>,    // the lit side of a cloud; w: how grey the weather is, 0..1
    shade: vec4<f32>,    // its underside; w: half the side of the map
    sun: vec4<f32>,      // the way to the sun or moon; w: clouds' height
};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> h: Heavens;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var clouds: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var clouds_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var depths: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var depths_sampler: sampler;

const WIND: vec2<f32> = vec2<f32>(5.0, 1.6);

// What the distance fades to, looking along `d`: the same sum as the fog on everything else.
@if(DISTANCE_FOG)
fn haze(d: vec3<f32>) -> vec3<f32> {
    var glow = vec3<f32>(0.0);
    for (var i = 0u; i < lights.n_directional_lights; i = i + 1u) {
        let sun = lights.directional_lights[i];
        glow += pow(max(dot(d, sun.direction_to_light), 0.0), fog.directional_light_exponent) * sun.color.rgb * view.exposure;
    }
    return fog.base_color.rgb + glow * fog.directional_light_color.rgb * fog.directional_light_color.a;
}

@if(DISTANCE_FOG)
fn fogged(at: f32) -> f32 {
    return clamp((at - fog.be.x) / (fog.be.y - fog.be.x), 0.0, 1.0);
}

// (For a camera without fog.)
@if(!DISTANCE_FOG)
fn haze(d: vec3<f32>) -> vec3<f32> {
    return h.horizon.rgb;
}

@if(!DISTANCE_FOG)
fn fogged(at: f32) -> f32 {
    return clamp(at / 1500.0, 0.0, 1.0);
}

// How thick the cloud is over `p`: big heaps, frayed by smaller ones.
// (`k`: how far up through it. The small ones differ from floor to floor, or they would stand
// like pillars.)
fn heap(p: vec2<f32>, fine: f32) -> f32 {
    return textureSampleLevel(clouds, clouds_sampler, p * 0.00068, fine).r;
}

// The same with the small lumps on it.
fn thick(big: f32, p: vec2<f32>, k: f32, fine: f32) -> f32 {
    let small = textureSampleLevel(clouds, clouds_sampler, p * 0.0026 + vec2<f32>(0.37, 0.11) + vec2<f32>(0.19, -0.13) * k, fine + 0.6).g;
    return big + (small - 0.5) * 0.30;
}

fn hash2(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453);
}

// The open sky without its clouds.
fn clear_sky(d: vec3<f32>, far: vec3<f32>) -> vec3<f32> {
    let up = max(d.y, 0.0);
    let day = h.horizon.w;
    var c = mix(far, h.horizon.rgb, smoothstep(0.0, 0.10, up) * 0.75);
    c = mix(c, h.zenith.rgb, 1.0 - exp(-up * 3.4));
    let near = dot(d, h.sun.xyz);
    let clear = 1.0 - h.light.w;
    if (day > 0.5) {
        c += vec3<f32>(1.0, 0.72, 0.42) * (pow(max(near, 0.0), 24.0) * 0.22 + pow(max(near, 0.0), 220.0) * 0.6) * clear;
        c += vec3<f32>(6.0, 4.9, 3.4) * smoothstep(0.99925, 0.99955, near) * clear;
    } else {
        c += vec3<f32>(0.10, 0.14, 0.22) * pow(max(near, 0.0), 40.0) * clear;
        // The moon: a disc with its darker seas.
        let disc = smoothstep(0.99925, 0.9995, near);
        let q = (d - h.sun.xyz * near) * 40.0;
        let seas = textureSampleLevel(clouds, clouds_sampler, vec2<f32>(q.x + q.z, q.y) * 0.16 + vec2<f32>(0.2), 2.0).r;
        c = mix(c, vec3<f32>(1.5, 1.62, 1.8) * (0.62 + 0.5 * smoothstep(0.35, 0.65, seas)), disc * clear);
        // Stars, one here and there on a lattice over each side of a cube round the eye.
        let a = abs(d);
        let m = max(a.x, max(a.y, a.z));
        var f = vec3<f32>(d.y, d.z, 1.0);
        if (a.y == m) { f = vec3<f32>(d.x, d.z, 2.0); }
        if (a.z == m) { f = vec3<f32>(d.x, d.y, 3.0); }
        let g = f.xy / m * 60.0;
        let cell = floor(g);
        let lucky = hash2(cell + f.z * 17.0 + select(0.0, 5.0, d.x + d.z > 0.0));
        if (lucky > 0.90) {
            let at = vec2<f32>(hash2(cell + 3.1), hash2(cell + 7.7)) * 0.6 + 0.2;
            let r = length(fract(g) - at);
            let twinkle = 0.75 + 0.25 * sin(globals.time * (1.0 + lucky * 3.0) + lucky * 700.0);
            c += vec3<f32>(0.8, 0.9, 1.1) * smoothstep(0.13, 0.03, r) * ((lucky - 0.90) * 9.0 + 0.1) * twinkle * smoothstep(0.02, 0.2, up) * (1.0 - day * 2.0) * clear;
        }
    }
    return c;
}

// The clouds along `d` from `eye`, over `behind`. `steps`: how many cuts are made through them.
fn overcast(eye: vec3<f32>, d: vec3<f32>, behind: vec3<f32>, far: vec3<f32>, steps: i32, jitter: f32) -> vec3<f32> {
    if (d.y < 0.012) { return behind; }
    var c = behind;
    let wind = WIND * globals.time;
    // High thin streaks, far above everything.
    let high = eye.xz + d.xz * (1500.0 / (d.y + 0.05)) + wind * 2.0;
    let veil = textureSampleLevel(clouds, clouds_sampler, high * vec2<f32>(0.00009, 0.00026), 0.0).b;
    c = mix(c, h.light.rgb, smoothstep(0.48, 0.85, veil) * 0.24 * smoothstep(0.03, 0.3, d.y) * (1.0 - h.light.w * 0.6));
    // The heaps: cut through from their flat undersides up.
    let start = (h.sun.w - eye.y) / d.y;
    // (Seen from the side the cuts lie closer together, or they would show.)
    let deep = 105.0 * clamp(d.y * 2.2, 0.16, 1.0);
    let gone = exp(-start * 0.00032);
    if (gone < 0.02) { return c; }
    let fine = clamp(log2(start * 0.0009), 0.0, 4.0);
    // (Cover: grey weather closes the gaps.)
    let least = mix(0.80, 0.18, h.zenith.w);
    let slant = d.xz / d.y;
    var clear = 1.0;
    var light = 0.0;
    var sum = 0.0;
    for (var i = 0; i < steps; i = i + 1) {
        let k = (f32(i) + 0.3 + 0.4 * jitter) / f32(steps);
        let p = eye.xz + slant * min(h.sun.w - eye.y + deep * k, 5000.0) + wind;
        // Broad at the foot, narrowing to the top.
        let round = least + 0.30 * k * k + 0.05 * (1.0 - smoothstep(0.0, 0.12, k));
        // (Open sky needs only the one look: the small lumps never make up for more than this.)
        let big = heap(p, fine);
        if (big + 0.15 < round) { continue; }
        let t = thick(big, p, k, fine);
        let here = clamp((t - round) * 7.0, 0.0, 1.0);
        if (here > 0.01) {
            // Thinner toward the sun: lit from there. The top is bright, the foot in shade.
            let sunward = p + h.sun.xz * 80.0;
            let toward = thick(heap(sunward, fine + 1.0), sunward, k, fine + 1.0);
            let lit = clamp(0.42 + (t - toward) * 2.6 + k * 0.60 - (t - round) * 0.5, 0.0, 1.0);
            let a = here * clear * (1.0 - exp2(-7.0 * here / f32(steps) * 2.0));
            light += lit * a;
            sum += a;
            clear -= a;
            if (clear < 0.03) { break; }
        }
    }
    if (sum < 0.002) { return c; }
    var cloud = mix(h.shade.rgb, h.light.rgb, light / sum);
    // Thin edges glow with the sun behind them.
    let near = max(dot(d, h.sun.xyz), 0.0);
    cloud += h.light.rgb * pow(near, 9.0) * (1.0 - min(sum * 1.2, 1.0)) * 0.7 * (1.0 - h.light.w);
    return mix(c, mix(far, cloud, gone), min(sum * 1.08, 1.0) * smoothstep(0.012, 0.06, d.y));
}

// Isles far out, standing in the haze: the world goes on.
fn far_isles(d: vec3<f32>, far: vec3<f32>, c: vec3<f32>) -> vec3<f32> {
    let flat = normalize(d.xz);
    let tall = d.y / max(length(d.xz), 0.001);
    if (tall > 0.09 || tall < 0.0) { return c; }
    let round = atan2(flat.y, flat.x) / 6.2831853;
    var out = c;
    for (var i = 0; i < 2; i = i + 1) {
        let k = f32(i);
        let wide = textureSampleLevel(clouds, clouds_sampler, vec2<f32>(round * 1.0, 0.13 + k * 0.41), 3.0).r;
        let ragged = textureSampleLevel(clouds, clouds_sampler, vec2<f32>(round * 6.0, 0.71 + k * 0.2), 1.0).g;
        let ridge = max(wide - 0.60 - k * 0.03, 0.0) * mix(0.20, 0.15, k) * (0.55 + 0.9 * ragged);
        let there = smoothstep(ridge, ridge - 0.0025, tall) * step(0.001, ridge);
        out = mix(out, mix(far, h.zenith.rgb * 0.75, mix(0.14, 0.24, k)), there * smoothstep(0.0, 0.022, tall + 0.004 * ragged));
    }
    return out;
}

// The sea at `p`, seen along `d` from `at` metres off. Shallow is the depth under it.
fn sea(p: vec2<f32>, d: vec3<f32>, at: f32, far: vec3<f32>) -> vec3<f32> {
    let t = globals.time;
    let near = clamp(1.0 - at / 420.0, 0.0, 1.0);
    let fine = clamp(log2(at * 0.006), 0.0, 6.0);
    // Two swells crossing, and ripples where they can still be told apart.
    let a = textureSampleLevel(clouds, clouds_sampler, p * 0.011 + vec2<f32>(t * 0.010, t * 0.004), fine).ba;
    let b = textureSampleLevel(clouds, clouds_sampler, p.yx * 0.027 - vec2<f32>(t * 0.013, t * 0.009), fine + 1.0).ba;
    let bump = (a + b - 1.0) * mix(0.10, 0.42, near);
    let n = normalize(vec3<f32>(bump.x, 1.0, bump.y));
    // How deep it is here (beyond the map: deep).
    let half = h.shade.w;
    let uv = p / (2.0 * half) + 0.5;
    var deep = 1.0;
    // (Rivers and lakes have no surf, nor has a harbour.)
    var open = 1.0;
    if (all(uv > vec2<f32>(0.0)) && all(uv < vec2<f32>(1.0))) {
        let here = textureSampleLevel(depths, depths_sampler, uv, 0.0).rg;
        // (Out to the edge of what is known it always gets deep, or the edge would show.)
        let rim = max(abs(uv.x - 0.5), abs(uv.y - 0.5));
        deep = max(here.r, smoothstep(0.43, 0.495, rim));
        open = here.g;
    }
    // Sand shows through where it is shallow, then green water, then blue.
    let day = 0.12 + 0.88 * h.horizon.w;
    let green = h.water.rgb * vec3<f32>(1.1, 1.75, 1.5) + vec3<f32>(0.0, 0.035, 0.03) * day;
    let sand = vec3<f32>(0.42, 0.40, 0.27) * day;
    var body = mix(green, h.water.rgb * 0.62, smoothstep(0.10, 0.75, deep));
    body = mix(mix(sand, green, 0.35), body, smoothstep(0.0, 0.16, deep));
    body = mix(h.water.rgb * vec3<f32>(0.75, 0.95, 0.80) + vec3<f32>(0.012, 0.018, 0.008) * day, body, open);
    // Slow broad patches, so it is not one colour from the air.
    let broad = textureSampleLevel(clouds, clouds_sampler, p * 0.0016 + vec2<f32>(t * 0.0006), fine * 0.3).r;
    body *= 0.86 + 0.32 * broad;
    // The sky in it, more the flatter it is looked at.
    let facing = max(dot(n, -d), 0.0);
    let mirror = 0.03 + 0.62 * pow(1.0 - facing, 5.0);
    let r = reflect(d, n);
    let above = mix(far, h.zenith.rgb, 0.25 + 0.6 * clamp(r.y, 0.0, 1.0));
    var c = mix(body, above, mirror);
    // The sun glittering on it.
    let glint = pow(max(dot(r, h.sun.xyz), 0.0), mix(120.0, 340.0, near)) * smoothstep(0.35, 0.75, b.y) * (1.0 - h.light.w);
    c += mix(vec3<f32>(0.30, 0.36, 0.5), vec3<f32>(1.0, 0.82, 0.56), h.horizon.w) * glint * mix(0.3, 1.3, near) * mix(0.3, 1.0, h.horizon.w);
    // Surf: lines of foam that run up the shore, and a torn white edge where it breaks.
    if (deep < 0.30) {
        let torn = textureSampleLevel(clouds, clouds_sampler, p * 0.05 + vec2<f32>(t * 0.012, -t * 0.008), max(fine - 1.0, 0.0)).g;
        let run = deep * 13.0 + t * 0.30 + broad * 5.0;
        let line = smoothstep(0.80, 0.98, 1.0 - abs(fract(run) - 0.5) * 2.0 + (torn - 0.5) * 0.5) * smoothstep(0.28, 0.06, deep);
        let edge = smoothstep(0.055 + 0.02 * sin(t * 0.8 + broad * 20.0), 0.0, deep) * smoothstep(0.30, 0.55, torn + 0.12);
        c = mix(c, vec3<f32>(0.86, 0.90, 0.90) * day, clamp(line * 0.45 + edge * 0.85, 0.0, 0.9) * smoothstep(0.7, 1.0, open));
    } else {
        // White horses far out.
        let crest = smoothstep(0.76, 0.86, a.x * 0.6 + b.x * 0.4) * near * open;
        c = mix(c, vec3<f32>(0.8, 0.85, 0.86) * day, crest * 0.35);
    }
    return mix(c, far, fogged(at));
}

fn finish(c: vec3<f32>, at: vec2<f32>) -> vec4<f32> {
    var out = vec4<f32>(c, 1.0);
@if(TONEMAP_IN_SHADER) {
    out = tone_mapping(out, view.color_grading);
}
    // (A grain too small to see, so wide even colours never show steps.)
    let grain = (hash2(at) - 0.5) / 255.0;
    return vec4<f32>(max(out.rgb + grain * (0.15 + out.rgb), vec3<f32>(0.0)), 1.0);
}

struct Dome {
    @builtin(position) position: vec4<f32>,
    @location(0) clip: vec2<f32>,
};

// One triangle over the whole picture, behind everything there is.
@vertex
fn dome_vertex(@location(0) position: vec3<f32>) -> Dome {
    var out: Dome;
    out.position = vec4<f32>(position.xy, 0.0, 1.0);
    out.clip = position.xy;
    return out;
}

@fragment
fn dome_fragment(in: Dome) -> @location(0) vec4<f32> {
    let ray = view.view_from_clip * vec4<f32>(in.clip, 1.0, 1.0);
    let d = normalize((view.world_from_view * vec4<f32>(ray.xyz / ray.w, 0.0)).xyz);
    let eye = view.world_position;
    let far = haze(d);
    // Below the horizon there is always the sea, wherever the drawn piece of it ends.
    if (d.y < -0.0008 && eye.y > h.water.w) {
        let at = (h.water.w - eye.y) / d.y;
        return finish(far_isles(d, far, sea(eye.xz + d.xz * at, d, at, far)), in.position.xy);
    }
    // (Slices through the clouds start a little apart from one dot to the next.)
    let jitter = fract(52.9829189 * fract(dot(floor(in.position.xy), vec2<f32>(0.06711056, 0.00583715))));
    var c = clear_sky(d, far);
    // (Far ones are a few dots high, and want fewer slices.)
    c = overcast(eye, d, c, far, select(7, 12, d.y > 0.14), jitter);
    c = far_isles(d, far, c);
    return finish(c, in.position.xy);
}

@fragment
fn sea_fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let to = in.world_position.xyz - view.world_position;
    let at = length(to);
    let d = to / at;
    return finish(sea(in.world_position.xz, d, at, haze(d)), in.position.xy);
}
