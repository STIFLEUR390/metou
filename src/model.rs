// Minimal glTF/GLB mesh loader for macroquad. Static meshes only; materials become vertex colours.
use gltf::{mesh::Mode, Gltf};
use macroquad::prelude::*;
use std::path::Path;

pub struct Model {
    pub mesh: Mesh,
    pub path: String,
}

impl Model {
    pub fn load(path: impl AsRef<Path>) -> Result<Model, String> {
        let path = path.as_ref();
        let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let gltf = Gltf::from_slice(&bytes).map_err(|e| format!("{}: {e}", path.display()))?;
        let blob = gltf.blob.as_deref();
        let mut vertices = Vec::new();
        let mut indices = Vec::new();
        for scene in gltf.scenes() {
            for node in scene.nodes() { visit_node(&node, Mat4::IDENTITY, blob, &mut vertices, &mut indices)?; }
        }
        if vertices.is_empty() { return Err(format!("{}: no triangle geometry", path.display())); }
        Ok(Model { mesh: Mesh { vertices, indices, texture: None }, path: path.display().to_string() })
    }

    /// Draw the model in world space. The model is expected to face -Z at heading 0.
    pub fn draw_at(&self, pos: Vec3, heading: f32, scale: f32, tint: Color) {
        let (sin, cos) = heading.sin_cos();
        let mut vertices = Vec::with_capacity(self.mesh.vertices.len());
        for v in &self.mesh.vertices {
            let p = v.position * scale;
            let n = v.normal;
            let nv = Vec3::new(n.x * cos + n.z * sin, n.y, -n.x * sin + n.z * cos);
            vertices.push(Vertex {
                position: vec3(pos.x + p.x * cos + p.z * sin, pos.y + p.y, pos.z - p.x * sin + p.z * cos),
                uv: v.uv,
                color: { let c = Color::from_rgba(v.color[0], v.color[1], v.color[2], v.color[3]); Color::new(c.r * tint.r, c.g * tint.g, c.b * tint.b, c.a * tint.a).into() },
                normal: vec4(nv.x, nv.y, nv.z, 0.0),
            });
        }
        let mesh = Mesh { vertices, indices: self.mesh.indices.clone(), texture: None };
        draw_mesh(&mesh);
    }
}

fn visit_node(node: &gltf::Node<'_>, parent: Mat4, blob: Option<&[u8]>, vertices: &mut Vec<Vertex>, indices: &mut Vec<u16>) -> Result<(), String> {
    let local = local_matrix(node);
    let world = parent * local;
    let normal_mat = Mat3::from_mat4(world).inverse().transpose();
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
    for child in node.children() { visit_node(&child, world, blob, vertices, indices)?; }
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
