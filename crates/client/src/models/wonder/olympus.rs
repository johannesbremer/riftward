use super::{Batch, Part, sample, tint};
use bevy::prelude::*;

// Packed by scripts/build-statues.py. Centimetres in the sculpt correspond
// to one tenth of a local terrace unit. The last component is baked light.
fn statue(p: &mut Part, data: &[u8], sole: i16) {
    let count = u32::from_le_bytes(data[..4].try_into().unwrap()) as usize;
    let (vertices, triangles) = data[4..].split_at(count * 8);
    let marble = Vec4::from(tint(0x38456c, 1.));
    let sun = Vec4::from(tint(0xfff6df, 1.));
    let points = vertices.as_chunks::<8>().0.iter().map(|b| {
        let [x, y, z, light] = std::array::from_fn(|i| i16::from_le_bytes([b[i * 2], b[i * 2 + 1]]) as f32);
        let point = p.pos + p.rot * vec3(x, y, z) * (p.scale / 1000.);
        let shade = marble.lerp(sun, (light / 10000.).powi(2));
        (point, shade.to_array())
    });
    // Skip the plinth triangles in the three casts that include them.
    let indices = triangles
        .as_chunks::<6>()
        .0
        .iter()
        .map(|t| [0, 2, 4].map(|i| u16::from_le_bytes([t[i], t[i + 1]])))
        .filter(|face| {
            face.iter().all(|&index| {
                let y = index as usize * 8 + 2;
                i16::from_le_bytes([vertices[y], vertices[y + 1]]) >= sole
            })
        })
        .flatten();
    p.mesh.unlit_mesh(points, indices);
}

pub(super) fn grove(p: &mut Part) {
    for (x, z, h) in [(-2., -1., 10.), (1., 1., 7.), (3., -2., 5.)] {
        p.add(vec3(x, 1., z), vec3(0.7, 2., 0.7), 0x926342);
        for j in 0..4 {
            let w = 2.6 - j as f32 * 0.53;
            p.add(
                vec3(x, 1.5 + h * (0.14 + j as f32 * 0.25), z),
                vec3(w, h * 0.3, w),
                [0x19685e, 0x298269, 0x51a569, 0x8ac566][j],
            );
        }
    }
}

struct Cloud {
    center: Vec3,
    radii: Vec3,
    light: f32,
    density: f32,
}

fn clouds(mist: &mut Batch, mut banks: Vec<Cloud>) {
    let sphere = Sphere::new(1.).mesh().ico(1).unwrap();
    let points = sphere.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
    let indices = sphere.indices().unwrap();
    banks.sort_by(|a, b| a.center.y.total_cmp(&b.center.y));
    for cloud in banks {
        // The shader uses the unit sphere coordinates to measure ray depth.
        let parameters = [cloud.radii.y / cloud.radii.x, cloud.light, cloud.density, 1.];
        let vertices = points.iter().map(|&v| {
            let unit = Vec3::from(v);
            (cloud.center + unit * cloud.radii, unit, parameters)
        });
        mist.mesh_with_normals(vertices, indices.iter().map(|i| i as u16));
    }
}

fn cloud(banks: &mut Vec<Cloud>, top: Vec3, facing: Quat, seed: u32) {
    for i in 0..55 {
        let k = seed + i * 13;
        let a = i as f32 * 2.4;
        let r = (i as f32 / 55.).sqrt();
        let size = (19. + 14. * sample(k)) * (1. - 0.62 * r);
        let h = size * (0.49 + 0.32 * sample(k + 1));
        let y = 2.5 - h * 0.8 + (sample(k + 2) - 0.58) * 10. - r * 5.;
        banks.push(Cloud {
            center: top + facing * vec3(a.cos() * r * 47., y, a.sin() * r * 23.),
            radii: vec3(size, h, size),
            light: (1.12 + y * 0.017).clamp(0., 1.),
            density: 1. - r * 0.34,
        });
    }
}

const SCALE: f32 = 3.7;

fn statues() -> impl Iterator<Item = (Vec3, Quat, i16, &'static [u8])> {
    // The Artemision scan ends at the soles. The other casts include a marble base.
    [
        (228., -148., 1060, include_bytes!("../../../../../assets/olympus/discus.bin").as_slice()),
        (228., 148., 0, include_bytes!("../../../../../assets/olympus/artemision.bin").as_slice()),
        (-228., 148., 1190, include_bytes!("../../../../../assets/olympus/doryphoros.bin").as_slice()),
        (-228., -148., 1290, include_bytes!("../../../../../assets/olympus/apollo.bin").as_slice()),
    ]
    .into_iter()
    .map(|(x, z, sole, model)| {
        let pos = vec3(x, 23., z);
        let facing = Quat::from_rotation_y((-pos.x).atan2(-pos.z));

        let top = pos + Vec3::Y * 1.3 * SCALE;
        (top, facing, sole, model)
    })
}

pub(super) fn landscape(stone: &mut Batch) {
    for (top, facing, sole, model) in statues() {
        statue(&mut Part::new(stone, top, facing, SCALE), model, sole);
    }
}

pub fn statue_clouds() -> Mesh {
    let mut mist = Batch::default();
    let mut banks = Vec::new();
    for (top, facing, sole, _) in statues() {
        cloud(
            &mut banks,
            top + Vec3::Y * (sole as f32 * SCALE / 1000. + 1.5),
            facing,
            (top.x + 2. * top.z + 600.) as u32,
        );
    }
    clouds(&mut mist, banks);
    mist.finish()
}
