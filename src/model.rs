// Minimal glTF/GLB mesh loader for macroquad. Static meshes only; materials become vertex colours.
// One part per glTF node so named nodes (Wheel_*) can spin and steer at draw time.
use gltf::{mesh::Mode, Gltf};
use macroquad::prelude::*;
use std::path::Path;

pub struct ModelPart {
    pub name: String,
    pub mesh: Mesh,
    pub pivot: Vec3,
}
pub struct Model {
    pub parts: Vec<ModelPart>,
    pub path: String,
}

impl Model {
    pub fn load(path: impl AsRef<Path>) -> Result<Model, String> {
        let path = path.as_ref();
        let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let gltf = Gltf::from_slice(&bytes).map_err(|e| format!("{}: {e}", path.display()))?;
        let blob = gltf.blob.as_deref();
        let mut parts = Vec::new();
        for scene in gltf.scenes() {
            for node in scene.nodes() { visit_node(&node, Mat4::IDENTITY, blob, &mut parts)?; }
        }
        if parts.is_empty() { return Err(format!("{}: no triangle geometry", path.display())); }
        Ok(Model { parts, path: path.display().to_string() })
    }

    pub fn vertex_count(&self) -> usize { self.parts.iter().map(|p| p.mesh.vertices.len()).sum() }
    pub fn index_count(&self) -> usize { self.parts.iter().map(|p| p.mesh.indices.len()).sum() }
    pub fn bounds(&self) -> (Vec3, Vec3) {
        let mut lo = vec3(f32::INFINITY, f32::INFINITY, f32::INFINITY); let mut hi = vec3(f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
        for p in &self.parts { for v in &p.mesh.vertices { lo = lo.min(v.position); hi = hi.max(v.position); } }
        (lo, hi)
    }

    /// Draw the model in world space. The model is expected to face -Z at heading 0.
    pub fn draw_at(&self, pos: Vec3, heading: f32, scale: f32, tint: Color) { self.draw_animated(pos, heading, scale, tint, 0.0, 0.0); }

    /// Same as `draw_at`, with wheel spin (radians) and front-wheel steer (radians).
    pub fn draw_animated(&self, pos: Vec3, heading: f32, scale: f32, tint: Color, spin: f32, steer: f32) {
        let (sin, cos) = heading.sin_cos();
        let (ws, wc) = spin.sin_cos();
        let (ss, sc) = steer.sin_cos();
        for part in &self.parts {
            let wheel = part.name.starts_with("Wheel_"); let front = part.name.starts_with("Wheel_F");
            let mut vertices = Vec::with_capacity(part.mesh.vertices.len());
            for v in &part.mesh.vertices {
                let (mut p, mut n) = (v.position, vec3(v.normal.x, v.normal.y, v.normal.z));
                if wheel {
                    let r = p - part.pivot;
                    // Roll around the local X axis, then steer front hubs around Y.
                    let mut r = vec3(r.x, r.y * wc - r.z * ws, r.y * ws + r.z * wc);
                    n = vec3(n.x, n.y * wc - n.z * ws, n.y * ws + n.z * wc);
                    if front {
                        let x = r.x * sc + r.z * ss;
                        r = vec3(x, r.y, -r.x * ss + r.z * sc);
                        n = vec3(n.x * sc + n.z * ss, n.y, -n.x * ss + n.z * sc);
                    }
                    p = part.pivot + r;
                }
                let q = p * scale;
                let nv = Vec3::new(n.x * cos + n.z * sin, n.y, -n.x * sin + n.z * cos);
                vertices.push(Vertex {
                    position: vec3(pos.x + q.x * cos + q.z * sin, pos.y + q.y, pos.z - q.x * sin + q.z * cos),
                    uv: v.uv,
                    color: { let c = Color::from_rgba(v.color[0], v.color[1], v.color[2], v.color[3]); Color::new(c.r * tint.r, c.g * tint.g, c.b * tint.b, c.a * tint.a).into() },
                    normal: vec4(nv.x, nv.y, nv.z, 0.0),
                });
            }
            let mesh = Mesh { vertices, indices: part.mesh.indices.clone(), texture: None };
            draw_mesh(&mesh);
        }
    }
}

fn visit_node(node: &gltf::Node<'_>, parent: Mat4, blob: Option<&[u8]>, parts: &mut Vec<ModelPart>) -> Result<(), String> {
    let local = local_matrix(node);
    let world = parent * local;
    let normal_mat = Mat3::from_mat4(world).inverse().transpose();
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    if let Some(mesh) = node.mesh() {
        for primitive in mesh.primitives() {
            if primitive.mode() != Mode::Triangles { continue; }
            let reader = primitive.reader(|b| if b.index() == 0 { blob } else { None });
            let positions: Vec<[f32; 3]> = match reader.read_positions() { Some(p) => p.collect(), None => continue };
            let normals: Vec<[f32; 3]> = reader.read_normals().map(|n| n.collect()).unwrap_or_default();
            let uvs: Vec<[f32; 2]> = reader.read_tex_coords(0).map(|t| t.into_f32().collect()).unwrap_or_default();
            let base = primitive.material().pbr_metallic_roughness().base_color_factor();
            let color = Color::new(base[0], base[1], base[2], base[3]);
            let offset = vertices.len() as u32;
            if offset > u16::MAX as u32 { return Err("model has more than 65535 vertices".into()); }
            for (i, p) in positions.iter().enumerate() {
                let wp = world.transform_point3(Vec3::from(*p));
                let n = normals.get(i).map(|n| (normal_mat * Vec3::from(*n)).normalize_or_zero()).unwrap_or(Vec3::Y);
                let uv = uvs.get(i).map(|u| vec2(u[0], u[1])).unwrap_or(Vec2::ZERO);
                vertices.push(Vertex { position: wp, uv, color: color.into(), normal: vec4(n.x, n.y, n.z, 0.0) });
            }
            if let Some(ri) = reader.read_indices() {
                for i in ri.into_u32() {
                    let idx = offset + i;
                    if idx <= u16::MAX as u32 { indices.push(idx as u16); }
                }
            } else {
                for i in 0..positions.len() { let idx = offset + i as u32; if idx <= u16::MAX as u32 { indices.push(idx as u16); } }
            }
        }
    }
    if !vertices.is_empty() {
        parts.push(ModelPart { name: node.name().unwrap_or("part").to_string(), mesh: Mesh { vertices, indices, texture: None }, pivot: world.transform_point3(Vec3::ZERO) });
    }
    for child in node.children() { visit_node(&child, world, blob, parts)?; }
    Ok(())
}

fn local_matrix(node: &gltf::Node<'_>) -> Mat4 {
    match node.transform() {
        gltf::scene::Transform::Matrix { matrix } => Mat4::from_cols_array_2d(&matrix),
        gltf::scene::Transform::Decomposed { translation, rotation, scale } => Mat4::from_scale_rotation_translation(
            Vec3::from(scale), Quat::from_array(rotation), Vec3::from(translation),
        ),
    }
}
