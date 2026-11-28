// Track generation, ported from GoKart's track_data.gd (Catmull-Rom + resample).
use macroquad::prelude::*;

pub const JUMP_LENGTH: f32 = 12.0;
pub const JUMP_HEIGHT: f32 = 2.4;
pub const WATER_EDGE: f32 = 3.1;
pub const WATER_WIDTH: f32 = 18.0;
pub const CROSSING_HALF_GAP: i32 = 2;

#[derive(Clone, Copy)]
pub struct BoostPad {
    pub center: Vec3,
    pub forward: Vec3,
    pub length: f32,
    pub width: f32,
    pub index: usize,
}
impl BoostPad {
    pub fn contains(&self, p: Vec3) -> bool {
        let d = vec3(p.x - self.center.x, 0.0, p.z - self.center.z);
        let along = d.dot(self.forward);
        let side = d.dot(vec3(-self.forward.z, 0.0, self.forward.x));
        along.abs() <= self.length * 0.5 && side.abs() <= self.width * 0.5
    }
}

#[derive(Clone)]
pub struct WaterSpan { pub start: usize, pub end: usize, pub side: i32 }
#[derive(Clone)]
pub struct IceSpan { pub start: usize, pub end: usize }
#[derive(Clone)]
pub struct Jump { pub start: usize, pub lip: usize }

#[derive(Clone)]
pub struct TrackData {
    pub width: f32,
    pub spacing: f32,
    pub points: Vec<Vec3>,
    pub tangents: Vec<Vec3>,
    pub count: usize,
    pub length: f32,
    pub pads: Vec<BoostPad>,
    pub item_box_positions: Vec<Vec3>,
    pub hazard_positions: Vec<Vec3>,
    pub water: Vec<WaterSpan>,
    pub ice: Vec<IceSpan>,
    pub jumps: Vec<Jump>,
    pub mirrored: bool,
}

fn catmull(p0: Vec2, p1: Vec2, p2: Vec2, p3: Vec2, t: f32) -> Vec2 {
    let t2 = t * t;
    let t3 = t2 * t;
    0.5 * ((p1 * 2.0) + (-p0 + p2) * t + (p0 * 2.0 - p1 * 5.0 + p2 * 4.0 - p3) * t2 + (-p0 + p1 * 3.0 - p2 * 3.0 + p3) * t3)
}

pub fn resample_loop(ctrl: &[Vec2], step: f32) -> (Vec<Vec3>, f32) {
    let n = ctrl.len();
    let mut dense: Vec<Vec2> = Vec::new();
    for i in 0..n {
        for s in 0..40 {
            dense.push(catmull(
                ctrl[(i + n - 1) % n], ctrl[i], ctrl[(i + 1) % n], ctrl[(i + 2) % n], s as f32 / 40.0,
            ));
        }
    }
    let mut cum = vec![0.0f32; dense.len() + 1];
    for i in 0..dense.len() {
        let next = dense[(i + 1) % dense.len()];
        cum[i + 1] = cum[i] + dense[i].distance(next);
    }
    let total = cum[dense.len()];
    let cnt = ((total / step).round() as usize).max(1);
    let mut pts = vec![Vec3::ZERO; cnt];
    let mut j = 0usize;
    for k in 0..cnt {
        let target = total * k as f32 / cnt as f32;
        while cum[j + 1] < target { j += 1; }
        let seg = cum[j + 1] - cum[j];
        let f = if seg > 0.0 { (target - cum[j]) / seg } else { 0.0 };
        let p = dense[j].lerp(dense[(j + 1) % dense.len()], f);
        pts[k] = vec3(p.x, 0.0, p.y);
    }
    (pts, total)
}

pub fn mirror_control(ctrl: &[Vec2]) -> Vec<Vec2> { ctrl.iter().map(|v| vec2(-v.x, v.y)).collect() }
fn mirror_specs(specs: &[[f32; 2]]) -> Vec<[f32; 2]> { specs.iter().map(|s| [s[0], -s[1]]).collect() }

impl TrackData {
    pub fn new(ctrl: &[Vec2], road_width: f32, layout: &TrackLayout) -> TrackData {
        let spacing = 3.0;
        let mut control = ctrl.to_vec();
        let mut pad_specs = layout.pads.clone();
        let mut hazard_specs = layout.hazards.clone();
        let mut water_specs = layout.water.clone();
        let mut ice_specs = layout.ice.clone();
        if layout.mirror {
            control = mirror_control(&control);
            pad_specs = mirror_specs(&pad_specs);
            hazard_specs = mirror_specs(&hazard_specs);
            for w in water_specs.iter_mut() { w[2] = -w[2]; }
            ice_specs = ice_specs.clone();
        }
        let (points, length) = resample_loop(&control, spacing);
        let count = points.len();
        let mut tangents = vec![Vec3::ZERO; count];
        for k in 0..count {
            tangents[k] = (points[(k + 1) % count] - points[(k + count - 1) % count]).normalize_or_zero();
        }
        let mut pads = Vec::new();
        for spec in &pad_specs {
            let idx = ((spec[0] * count as f32) as usize) % count;
            pads.push(BoostPad {
                forward: tangents[idx],
                center: points[idx] + Self::right_of_static(&tangents, idx) * spec[1],
                index: idx, length: 7.0, width: 5.0,
            });
        }
        let box_offsets = [-4.5f32, -1.5, 1.5, 4.5];
        let mut item_box_positions = Vec::new();
        for f in &layout.box_rows {
            let bi = ((*f * count as f32) as usize) % count;
            let right = Self::right_of_static(&tangents, bi);
            for off in box_offsets { item_box_positions.push(points[bi] + right * off); }
        }
        let mut hazard_positions = Vec::new();
        for spec in &hazard_specs {
            let hi = ((spec[0] * count as f32) as usize) % count;
            hazard_positions.push(points[hi] + Self::right_of_static(&tangents, hi) * spec[1]);
        }
        let mut water = Vec::new();
        for spec in &water_specs {
            water.push(WaterSpan {
                start: ((spec[0] * count as f32) as usize) % count,
                end: ((spec[1] * count as f32) as usize) % count,
                side: if spec[2] >= 0.0 { 1 } else { -1 },
            });
        }
        let mut ice = Vec::new();
        for spec in &ice_specs {
            ice.push(IceSpan { start: ((spec[0] * count as f32) as usize) % count, end: ((spec[1] * count as f32) as usize) % count });
        }
        let ramp_samples = ((JUMP_LENGTH / spacing).round() as usize).max(1);
        let mut jumps = Vec::new();
        for f in &layout.jumps {
            let lip = ((*f * count as f32) as usize) % count;
            let start = (lip + count - ramp_samples % count) % count;
            jumps.push(Jump { start, lip });
        }
        TrackData { width: road_width, spacing, points, tangents, count, length, pads, item_box_positions, hazard_positions, water, ice, jumps, mirrored: layout.mirror }
    }

    fn right_of_static(tangents: &[Vec3], i: usize) -> Vec3 {
        let t = tangents[i % tangents.len()];
        vec3(-t.z, 0.0, t.x)
    }
    pub fn right_of(&self, i: usize) -> Vec3 { Self::right_of_static(&self.tangents, i) }
    pub fn heading_at(&self, i: usize) -> f32 {
        let t = self.tangents[i % self.count];
        (-t.x).atan2(-t.z)
    }
    pub fn jump_slope() -> f32 { JUMP_HEIGHT / JUMP_LENGTH }
    pub fn ramp_samples(&self) -> usize { ((JUMP_LENGTH / self.spacing).round() as usize).max(1) }

    pub fn jump_at(&self, i: usize) -> Option<&Jump> {
        let k = i % self.count;
        let rs = self.ramp_samples();
        self.jumps.iter().find(|j| (k + self.count - j.start) % self.count <= rs)
    }
    pub fn ramp_height(&self, pos: Vec3, idx: usize) -> f32 {
        match self.jump_at(idx) {
            None => 0.0,
            Some(j) => {
                let foot = self.points[j.start];
                let along = (pos - foot).dot(self.tangents[j.start]);
                if along <= 0.0 || along > JUMP_LENGTH { 0.0 } else { along / JUMP_LENGTH * JUMP_HEIGHT }
            }
        }
    }
    pub fn ice_at(&self, i: usize) -> Option<&IceSpan> {
        let k = i % self.count;
        self.ice.iter().find(|s| k >= s.start && k <= s.end)
    }
    pub fn ice_ahead(&self, i: usize, n: usize) -> bool {
        (0..=n).any(|o| self.ice_at(i + o).is_some())
    }
    pub fn on_ice(&self, pos: Vec3, idx: usize) -> bool { self.ice_at(idx).is_some() && self.is_on_road(pos, idx as i32) }

    fn water_at(&self, i: usize, side: i32) -> Option<&WaterSpan> {
        let k = i % self.count;
        self.water.iter().find(|w| w.side == side && k >= w.start && k <= w.end)
    }
    pub fn in_water(&self, pos: Vec3, idx: usize) -> bool {
        let k = idx % self.count;
        let lateral = (pos - self.points[k]).dot(self.right_of(k));
        let side = if lateral > 0.0 { 1 } else { -1 };
        if self.water_at(k, side).is_none() { return false; }
        let edge = self.width * 0.5 + WATER_EDGE;
        lateral.abs() > edge && lateral.abs() < edge + WATER_WIDTH
    }
    pub fn rescue_point(&self, idx: usize) -> Vec3 { self.points[idx % self.count] + vec3(0.0, 0.1, 0.0) }

    pub fn nearest_index(&self, pos: Vec3, hint: i32, window: usize) -> usize {
        if hint >= 0 {
            let mut best = 0usize; let mut best_d = f32::INFINITY;
            for o in 0..=(2 * window + 1) {
                let off = o as i32 - window as i32;
                let i = ((hint + off) % self.count as i32 + self.count as i32) as usize % self.count;
                let d = dist_xz(self.points[i], pos);
                if d < best_d { best_d = d; best = i; }
            }
            if best_d <= self.width { return best; }
        }
        let mut best_i = 0usize; let mut best_d = f32::INFINITY;
        for i in 0..self.count { let d = dist_xz(self.points[i], pos); if d < best_d { best_d = d; best_i = i; } }
        best_i
    }
    pub fn closest_point(&self, pos: Vec3, hint: i32) -> Vec3 {
        let idx = self.nearest_index(pos, hint, 15);
        let p = vec2(pos.x, pos.z);
        let mut best = f32::INFINITY; let mut best_pt = self.points[idx];
        for o in [-1i32, 0] {
            let a3 = self.points[((idx as i32 + o) % self.count as i32 + self.count as i32) as usize % self.count];
            let b3 = self.points[((idx as i32 + o + 1) % self.count as i32 + self.count as i32) as usize % self.count];
            let a = vec2(a3.x, a3.z); let b = vec2(b3.x, b3.z); let ab = b - a;
            let t = ((p - a).dot(ab) / ab.length_squared().max(0.0001)).clamp(0.0, 1.0);
            let d = p.distance(a + ab * t);
            if d < best { best = d; best_pt = a3.lerp(b3, t); }
        }
        best_pt
    }
    pub fn distance_to_center(&self, pos: Vec3, hint: i32) -> f32 { dist_xz(self.closest_point(pos, hint), pos) }
    pub fn is_on_road(&self, pos: Vec3, hint: i32) -> bool { self.distance_to_center(pos, hint) <= self.width * 0.5 }
    pub fn pad_at(&self, pos: Vec3) -> Option<&BoostPad> { self.pads.iter().find(|p| p.contains(pos)) }
}

pub fn dist_xz(a: Vec3, b: Vec3) -> f32 { (vec2(a.x, a.z)).distance(vec2(b.x, b.z)) }

#[derive(Clone, Default)]
pub struct TrackLayout {
    pub pads: Vec<[f32; 2]>,
    pub box_rows: Vec<f32>,
    pub hazards: Vec<[f32; 2]>,
    pub water: Vec<[f32; 3]>,
    pub ice: Vec<[f32; 2]>,
    pub jumps: Vec<f32>,
    pub mirror: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resample_closes_and_keeps_spacing() {
        let ctrl = [vec2(0.0, 0.0), vec2(60.0, 0.0), vec2(60.0, 60.0), vec2(0.0, 60.0)];
        let (points, spacing) = resample_loop(&ctrl, 3.0);
        assert!(points.len() > 8);
        assert!(spacing > 0.0);
        let first = points[0];
        let last = *points.last().unwrap();
        assert!((first - last).length() <= spacing + 0.1, "loop closes across the wrap");
    }

    #[test]
    fn nearest_index_finds_own_point() {
        let ctrl = [vec2(0.0, 0.0), vec2(60.0, 0.0), vec2(60.0, 60.0), vec2(0.0, 60.0)];
        let (points, _) = resample_loop(&ctrl, 3.0);
        let data = TrackData {
            width: 10.0, spacing: 3.0, points: points.clone(), tangents: vec![Vec3::ZERO; points.len()],
            count: points.len(), length: 0.0, pads: vec![], item_box_positions: vec![], hazard_positions: vec![],
            water: vec![], ice: vec![], jumps: vec![], mirrored: false,
        };
        let idx = data.nearest_index(points[5], 5, 2);
        assert_eq!(idx, 5);
    }
}
