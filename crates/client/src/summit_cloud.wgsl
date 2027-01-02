#import bevy_pbr::{forward_io::VertexOutput, mesh_view_bindings::view}

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> sun: vec4<f32>;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    // The interpolated unit-sphere coordinates give a point on the ray
    // in the puff's local space. Undo its vertical squash on the ray too.
    let p = in.world_normal;
    let eye = view.world_position.xyz - in.world_position.xyz;
    let ray = normalize(vec3(eye.x, eye.y / in.color.x, eye.z));
    let closest = p - ray * dot(p, ray);
    // Keep density inside the inscribed sphere of the proxy mesh.
    let chord2 = max(0.0, 1.0 - dot(closest, closest) / 0.86);
    let alpha = 1.0 - exp(-1.65 * in.color.z * chord2 * sqrt(chord2));
    // Shade the visible side of the ellipsoid, including the depth towards
    // the eye. The chord midpoint alone cannot distinguish front and back.
    let surface = closest + ray * sqrt(0.86 * chord2);
    let normal = normalize(vec3(surface.x, surface.y / in.color.x, surface.z));
    let incidence = dot(normal, sun.xyz);
    // Thin edges scatter a little sunlight through a backlit bank.
    let rim = max(0.0, -dot(normalize(eye), sun.xyz)) * pow(1.0 - chord2, 2.0);
    let direct = min(1.0, smoothstep(-0.15, 0.86, incidence) + 0.72 * rim) * in.color.y;
    let skylight = smoothstep(-0.65, 0.96, normal.y);
    let shade = mix(vec3(0.14, 0.20, 0.38), vec3(0.57, 0.69, 0.91), skylight);
    let rgb = mix(shade, vec3(1.0, 0.97, 0.84), direct);
    return vec4(rgb, alpha);
}
