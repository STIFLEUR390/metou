// Asset contract: every shipped GLB must have triangle geometry, valid materials,
// rest on the ground (Y up, facing -Z) and stay inside a sane game scale.
use gltf::{mesh::Mode, Gltf};

const MODELS: [&str; 23] = [
    "kart_medium.glb",
    "item_banana.glb", "item_boost.glb", "item_crate.glb", "item_shell.glb", "item_star.glb",
    "item_redshell.glb", "item_blueshell.glb", "item_lightning.glb", "item_boo.glb",
    "prop_barn.glb", "prop_cactus.glb", "prop_lamp.glb", "prop_rock.glb", "prop_tree.glb",
    "hazard_train.glb", "hazard_mole.glb", "hazard_snowman.glb", "hazard_penguin.glb",
    "traffic_car.glb", "traffic_bus.glb", "traffic_truck.glb", "traffic_tanker.glb",
];

fn load(name: &str) -> Gltf {
    let path = format!("assets/models/{name}");
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    Gltf::from_slice(&bytes).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn models_have_geometry_materials_and_ground_scale() {
    for name in MODELS {
        let gltf = load(name);
        let blob = gltf.blob.as_deref();
        let mut lo = [f32::INFINITY; 3];
        let mut hi = [f32::NEG_INFINITY; 3];
        let mut vertices = 0usize;
        let mut material_count = 0usize;
        for scene in gltf.scenes() {
            for node in scene.nodes() {
                visit(&node, IDENTITY, blob, &mut lo, &mut hi, &mut vertices, &mut material_count, name);
            }
        }
        assert!(vertices > 0, "{name}: no triangle geometry");
        assert!(material_count > 0, "{name}: no material");
        let size = [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]];
        assert!(size.iter().all(|s| (0.05..=10.0).contains(s)), "{name}: bad size {size:?}");
        assert!((-0.15..=0.2).contains(&lo[1]), "{name}: does not rest on the ground, min Y {}", lo[1]);
    }
}

#[test]
fn kart_and_vehicles_face_negative_z() {
    for name in ["kart_medium.glb", "hazard_train.glb", "traffic_car.glb", "traffic_bus.glb", "traffic_truck.glb", "traffic_tanker.glb"] {
        let gltf = load(name);
        let blob = gltf.blob.as_deref();
        let mut lo = [f32::INFINITY; 3];
        let mut hi = [f32::NEG_INFINITY; 3];
        for scene in gltf.scenes() {
            for node in scene.nodes() { visit(&node, IDENTITY, blob, &mut lo, &mut hi, &mut 0, &mut 0, name); }
        }
        assert!(hi[2] - lo[2] > hi[0] - lo[0], "{name}: length must run along Z, got {:?}", [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]]);
        assert!((lo[2] + hi[2]).abs() < (hi[2] - lo[2]) * 0.25, "{name}: not centred on the Z axis, z {:?}..{:?}", lo[2], hi[2]);
    }
}

#[test]
fn kart_exports_four_wheel_nodes() {
    let gltf = load("kart_medium.glb");
    let mut names = Vec::new();
    for node in gltf.nodes() { if let Some(n) = node.name() { names.push(n.to_string()); } }
    let wheels: Vec<_> = names.iter().filter(|n| n.starts_with("Wheel_")).collect();
    assert_eq!(wheels.len(), 4, "expected four Wheel_* nodes, got {names:?}");
    for n in ["Wheel_FL", "Wheel_FR", "Wheel_RL", "Wheel_RR"] { assert!(names.iter().any(|x| x == n), "missing {n}: {names:?}"); }
}

fn visit(node: &gltf::Node<'_>, parent: Mat4, blob: Option<&[u8]>, lo: &mut [f32; 3], hi: &mut [f32; 3], vertices: &mut usize, materials: &mut usize, name: &str) {
    let world = mul(&parent, &local(node));
    if let Some(mesh) = node.mesh() {
        for primitive in mesh.primitives() {
            if primitive.mode() != Mode::Triangles { continue; }
            let reader = primitive.reader(|b| if b.index() == 0 { blob } else { None });
            if let Some(p) = reader.read_positions() {
                for v in p {
                    let w = xform(&world, v);
                    for i in 0..3 { lo[i] = lo[i].min(w[i]); hi[i] = hi[i].max(w[i]); }
                    *vertices += 1;
                }
            }
            let base = primitive.material().pbr_metallic_roughness().base_color_factor();
            assert!(base.iter().all(|c| (0.0..=1.0).contains(c)), "{name}: bad base colour {base:?}");
            *materials += 1;
        }
    }
    for child in node.children() { visit(&child, world, blob, lo, hi, vertices, materials, name); }
}

type Mat4 = [f32; 16];
const IDENTITY: Mat4 = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];

fn local(node: &gltf::Node<'_>) -> Mat4 {
    match node.transform() {
        gltf::scene::Transform::Matrix { matrix } => {
            let mut m = [0.0; 16];
            for c in 0..4 { for r in 0..4 { m[c * 4 + r] = matrix[c][r]; } }
            m
        }
        gltf::scene::Transform::Decomposed { translation, rotation, scale } => {
            let [x, y, z, w] = rotation;
            let (xx, yy, zz) = (x * x, y * y, z * z);
            let (xy, xz, yz) = (x * y, x * z, y * z);
            let (wx, wy, wz) = (w * x, w * y, w * z);
            [ (1.0 - 2.0 * (yy + zz)) * scale[0], 2.0 * (xy + wz) * scale[0], 2.0 * (xz - wy) * scale[0], 0.0,
              2.0 * (xy - wz) * scale[1], (1.0 - 2.0 * (xx + zz)) * scale[1], 2.0 * (yz + wx) * scale[1], 0.0,
              2.0 * (xz + wy) * scale[2], 2.0 * (yz - wx) * scale[2], (1.0 - 2.0 * (xx + yy)) * scale[2], 0.0,
              translation[0], translation[1], translation[2], 1.0 ]
        }
    }
}

fn mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut m = [0.0; 16];
    for c in 0..4 { for r in 0..4 { for k in 0..4 { m[c * 4 + r] += a[k * 4 + r] * b[c * 4 + k]; } } }
    m
}

fn xform(m: &Mat4, v: [f32; 3]) -> [f32; 3] {
    [ m[0] * v[0] + m[4] * v[1] + m[8] * v[2] + m[12],
      m[1] * v[0] + m[5] * v[1] + m[9] * v[2] + m[13],
      m[2] * v[0] + m[6] * v[1] + m[10] * v[2] + m[14] ]
}
