// Deep water at night: three layers of waves, each with light on its crest, and rays from above.
import bevy_ui_render::ui_vertex_output::UiVertexOutput;

@group(1) @binding(0) var<uniform> how: vec4<f32>;

fn crest(x: f32, t: f32, n: f32) -> f32 {
    return sin(x * 3.1 + t * 0.9 + n * 2.1) * 0.5 + sin(x * 7.3 - t * 1.3 + n * 4.7) * 0.28 + sin(x * 13.0 + t * 2.1 + n) * 0.12;
}

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {
    let x = in.uv.x * how.w;
    let y = 1.0 - in.uv.y;
    let t = how.x;
    let rough = 0.010 + 0.016 * clamp(how.z, 0.0, 1.0);
    // The dark above, a little lighter toward the water and where the light comes from.
    let lamp = 1.0 - smoothstep(0.0, 1.1, distance(vec2<f32>(x, y), vec2<f32>(how.w * 0.22, 1.12)));
    var color = mix(vec3<f32>(0.0022, 0.0045, 0.0105), vec3<f32>(0.0035, 0.0085, 0.0190), 1.0 - y);
    color += vec3<f32>(0.004, 0.012, 0.022) * lamp * lamp;
    let level = how.y;
    for (var i = 0; i < 3; i = i + 1) {
        let n = f32(i);
        let top = level + 0.030 * (2.0 - n) * step(0.001, level) + rough * crest(x * (1.0 + 0.23 * n), t * (1.0 + 0.35 * n), n);
        let under = top - y;
        let inside = smoothstep(0.0, 0.0018, under);
        let deep = exp(-max(under, 0.0) * (5.0 - n));
        let tint = mix(vec3<f32>(0.002, 0.018, 0.034), vec3<f32>(0.006, 0.085, 0.098), deep);
        color = mix(color, tint, inside * (0.42 + 0.12 * n));
        // Light on the edge, brighter the more is going on.
        let line = exp(-abs(under) * 420.0);
        color += vec3<f32>(0.05, 0.42, 0.38) * line * (0.16 + 0.12 * n + 0.35 * how.z) * step(0.001, level);
        // Rays that move with it.
        let ray = pow(0.5 + 0.5 * sin(x * (5.0 + n * 3.0) + under * 2.2 + t * 0.35 + n), 6.0);
        color += vec3<f32>(0.0, 0.020, 0.024) * ray * deep * inside;
    }
    // (Finer than a screen can show: no steps in the dark.)
    let grain = fract(sin(dot(in.position.xy, vec2<f32>(12.9898, 78.233))) * 43758.547) - 0.5;
    return vec4<f32>(max(color + grain * 0.0006, vec3<f32>(0.0)), 1.0);
}
