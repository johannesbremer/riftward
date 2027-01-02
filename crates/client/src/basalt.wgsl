#import bevy_pbr::forward_io::VertexOutput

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
    let relief = 0.82 + dot(face, vec3(0.35, -0.46, 0.19));
    let stone = relief * (0.32 + grain * 0.86 + fault * 0.52) * (0.32 + 0.68 * fissure);
    // Preserve the hottest cores of the molten streams.
    let molten = smoothstep(0.32, 0.94, in.color.r);
    let heat = 0.65 + 0.65 * grain + 0.32 * seam;
    return vec4(in.color.rgb * mix(stone, heat, molten), 1.);
}
