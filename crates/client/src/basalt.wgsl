#import bevy_pbr::forward_io::VertexOutput

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> clock: vec4<f32>;

// Four corners of one lattice slice. Interpolate through the rock in 3D
// so layers wrap continuously from the walls onto the arch undersides.
fn corners(n: f32) -> vec4<f32> {
    let h = fract((n + vec4(0., 1., 157., 158.)) * 0.1031);
    return fract(h * (h + 33.33) * (h + h));
}

fn noise(p: vec3<f32>) -> f32 {
    let n = dot(floor(p), vec3(1., 157., 113.));
    let f = fract(p);
    let s = f * f * (3. - 2. * f);
    let c = mix(corners(n), corners(n + 113.), s.z);
    let row = mix(c.xz, c.yw, s.x);
    return mix(row.x, row.y, s.y);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let p = in.world_position.xyz;
    let face = normalize(cross(dpdy(p), dpdx(p)));
    let grain = noise(p * 3.7);
    let fault = noise(p * vec3(0.33, 0.14, 0.33));
    let seam = noise(p * vec3(0.51, 1.65, 0.51) + 1.7 * fault);
    let vein = abs(seam + 0.27 * grain - 0.63);
    let fissure = smoothstep(0.0, 0.065, vein);
    let relief = 0.86 - 0.33 * face.y;
    let stone = relief * (0.32 + grain * 0.86 + fault * 0.52) * (0.32 + 0.68 * fissure);
    // Preserve the hottest cores of the molten streams.
    let molten = smoothstep(0.32, 0.94, in.color.r);
    let heat = 0.65 + 0.65 * grain + 0.32 * seam;
    // Let smoke collect above the arena without obscuring the lake shore.
    let haze = smoothstep(25., 144., p.y + (fault - 0.5) * 9.);
    // Measure from the build rectangle, so the haze stays put as players
    // cross the arena. Allow more room for the deeper north and south bays.
    let outside = max(abs(p.xz) - vec2(120., 40.), vec2(0.));
    let distance_to_map = length(outside / vec2(65., 106.));
    let wall_haze = 0.82 * smoothstep(0., 1., distance_to_map) * (1. - 0.72 * molten);
    let transmission = (1. - wall_haze) * (1. - 0.96 * haze);
    var light = in.color.rgb * mix(stone, heat, molten);
    if in.color.a < 0.5 {
        // Two stretched noise fields advect down the fall at different speeds.
        let q = vec3(p.x, p.y + clock.x * 13., p.z);
        let broad = noise(q * vec3(0.61, 0.095, 0.61));
        let fine = noise(p * vec3(2.4, 0.28, 2.4) + vec3(0., clock.x * 4.7, 0.));
        let flow = smoothstep(0.24, 0.84, broad * 0.68 + fine * 0.32);
        light = vec3(1., 0.065 + 0.67 * flow * flow, 0.004 + 0.16 * flow * flow * flow);
    }
    return vec4(mix(vec3(0.0015, 0.001, 0.002), light, transmission), 1.);
}
