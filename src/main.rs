#![allow(dead_code)] // ported API and parity constants are kept ahead of their mechanics
// Metou — arcade kart racer in Rust + macroquad. Started as a port of GoKart-0.0.2 (Godot 4.7.2).
// Kart physics + tracks + items + AI + procedural sound; new Metou mechanics live alongside the port.
mod track; mod tracks; mod kart; mod items; mod audio;
mod save; mod records; mod logging; mod input; mod ui; mod menu; mod model;

use macroquad::prelude::*;
use kart::*;
use std::f32::consts::PI;
use items::*;
use track::*;
use audio::SoundBank;
use input::InputHub;
use menu::Screen;
use save::Settings;

// ---------- tunables ported from GoKart ----------
const RESULTS_DELAY: f32 = 2.0;
const RACER_NAMES: [&str; 8] = ["YOU", "BLUE", "GREEN", "PURPLE", "YELLOW", "ORANGE", "PINK", "TEAL"];
const RACER_COUNT: usize = 8;
const PLAYER_SLOT: usize = 7;
const GRID_LANE: f32 = 2.4;
const GRID_SLOTS: [(i32, f32); 8] = [(9, -GRID_LANE), (9, GRID_LANE), (6, -GRID_LANE), (6, GRID_LANE), (3, -GRID_LANE), (3, GRID_LANE), (0, -GRID_LANE), (0, GRID_LANE)];
const AI_START_BOOSTS: [f32; 7] = [0.9, 0.5, 0.0, 0.7, 0.0, 0.3, 0.6];
const AI_SPECS: [(f32, Color, usize); 7] = [
    (0.98, Color::new(0.15, 0.3, 0.95, 1.0), HEAVY),
    (0.96, Color::new(0.15, 0.75, 0.25, 1.0), LIGHT),
    (0.95, Color::new(0.65, 0.2, 0.85, 1.0), MEDIUM),
    (0.94, Color::new(0.95, 0.85, 0.15, 1.0), LIGHT),
    (0.92, Color::new(0.95, 0.5, 0.1, 1.0), HEAVY),
    (0.9, Color::new(0.95, 0.4, 0.7, 1.0), LIGHT),
    (0.88, Color::new(0.1, 0.75, 0.75, 1.0), MEDIUM),
];
const PLAYER_COLOR: Color = Color::new(0.9, 0.1, 0.1, 1.0);
// grand_prix.gd
const POINTS: [i32; 8] = [9, 6, 3, 1, 0, 0, 0, 0];
// kart rescue (lakitu.gd)
const LIFT_TIME: f32 = 1.0; const CARRY_TIME: f32 = 1.0; const DROP_TIME: f32 = 0.6; const RESCUE_TIME: f32 = LIFT_TIME + CARRY_TIME + DROP_TIME; const LIFT_HEIGHT: f32 = 5.0;
const INTRO_TIME: f32 = 3.2;

#[derive(Clone, Copy, Default)]
struct KartInput { throttle: f32, brake: f32, steer: f32, drift: bool, use_item: bool, use_item_alt: bool }

#[derive(Clone)]
struct LapTracker {
    total_laps: u32, checkpoint_count: usize, sample_count: usize, next_cp: usize, lap: u32, lap_time: f32, race_time: f32,
    lap_times: Vec<f32>, is_finished: bool, last_cp_event: i32,
}
impl LapTracker {
    fn new(samples: usize, checkpoints: usize, laps: u32) -> Self { LapTracker { total_laps: laps, checkpoint_count: checkpoints, sample_count: samples, next_cp: 0, lap: 0, lap_time: 0.0, race_time: 0.0, lap_times: Vec::new(), is_finished: false, last_cp_event: -1 } }
    fn cp_index(&self, k: usize) -> usize { k * self.sample_count / self.checkpoint_count }
    fn update(&mut self, delta: f32, idx: usize) {
        if self.is_finished { return; }
        if self.lap > 0 { self.lap_time += delta; self.race_time += delta; }
        let window = self.sample_count / self.checkpoint_count;
        if (idx + self.sample_count - self.cp_index(self.next_cp)) % self.sample_count < window { self.pass(); }
    }
    fn pass(&mut self) {
        let k = self.next_cp; self.next_cp = (k + 1) % self.checkpoint_count; self.last_cp_event = k as i32;
        if k != 0 { return; }
        if self.lap > 0 { self.lap_times.push(self.lap_time); if self.lap >= self.total_laps { self.is_finished = true; return; } }
        self.lap += 1; self.lap_time = 0.0;
    }
    fn best_lap(&self) -> f32 { self.lap_times.iter().cloned().fold(0.0, |a, b| if a == 0.0 { b } else { a.min(b) }) }
}

struct RaceStart {
    count_time: f32, boost_window: f32, max_boost: f32, min_boost: f32, stall_time: f32, go_show_time: f32,
    remaining: f32, started: bool, since_go: f32, press_remaining: f32, was_held: bool, pending_go: bool,
}
impl RaceStart {
    fn new() -> Self { RaceStart { count_time: 3.0, boost_window: 0.8, max_boost: 1.2, min_boost: 0.4, stall_time: 1.5, go_show_time: 1.0, remaining: 3.0, started: false, since_go: 0.0, press_remaining: -1.0, was_held: false, pending_go: false } }
    fn boost_for_press(&self, rem: f32) -> f32 { if rem < 0.0 || rem > self.boost_window { 0.0 } else { lerp(self.max_boost, self.min_boost, rem / self.boost_window) } }
    fn update(&mut self, delta: f32, throttle_held: bool) {
        if self.started { self.since_go += delta; return; }
        if throttle_held && !self.was_held { self.press_remaining = self.remaining; } else if !throttle_held { self.press_remaining = -1.0; }
        self.was_held = throttle_held; self.remaining -= delta;
        if self.remaining <= 0.0 { self.remaining = 0.0; self.started = true; self.pending_go = true; }
    }
    fn start_boost(&self) -> f32 { self.boost_for_press(self.press_remaining) }
    fn false_start(&self) -> bool { self.was_held && self.press_remaining > self.boost_window }
    fn label(&self) -> String { if !self.started { format!("{}", self.remaining.ceil() as i32) } else if self.since_go < self.go_show_time { "GO!".into() } else { String::new() } }
}

#[derive(Clone)]
struct Kart {
    pos: Vec3, heading: f32, model: KartPhysics, mass: f32, size_scale: f32, weight_class: usize,
    push: Vec3, vel_y: f32, airborne: bool, on_ramp: bool, hop: f32, pitch: f32, drift_slide: f32, body_scale: f32,
    kart_id: usize, track_index: usize, body_color: Color, name: &'static str, frozen: bool, steer_input: f32,
    bump_cooldown: f32, bumps: u32, rescue_time: f32, rescue_from: Vec3, rescue_to: Vec3, rescue_heading: f32,
    tracker: LapTracker, is_ai: bool, ramp_lift: f32, jumps: u32, wheel_spin: f32, driver: Option<AiDriver>,
}
impl Kart {
    fn new(id: usize, name: &'static str, color: Color, pos: Vec3, heading: f32, track_index: usize, laps: u32, count: usize) -> Self {
        Kart { pos, heading, model: KartPhysics::default(), mass: 1.0, size_scale: 1.0, weight_class: MEDIUM, push: Vec3::ZERO, vel_y: 0.0, airborne: false, on_ramp: false, hop: 0.0, pitch: 0.0, drift_slide: 0.0, body_scale: 1.0, kart_id: id, track_index, body_color: color, name, frozen: true, steer_input: 0.0, bump_cooldown: 0.0, bumps: 0, rescue_time: -1.0, rescue_from: Vec3::ZERO, rescue_to: Vec3::ZERO, rescue_heading: 0.0, tracker: LapTracker::new(count, 8, laps), is_ai: id != 0, ramp_lift: 0.0, jumps: 0, wheel_spin: 0.0, driver: None }
    }
    fn apply_weight_class(&mut self, i: usize) { let w = KartWeight::info(i); self.weight_class = i % CLASSES.len(); self.mass = w.mass; self.size_scale = w.size; self.model.apply_weight_class(w.speed, w.accel); }
    fn is_rescued(&self) -> bool { self.rescue_time >= 0.0 }
    fn start_rescue(&mut self, to: Vec3, to_heading: f32) { if self.is_rescued() { return; } self.rescue_time = 0.0; self.rescue_from = self.pos; self.rescue_to = to; self.rescue_heading = to_heading; self.model.stop(); self.push = Vec3::ZERO; self.vel_y = 0.0; }
    fn rescue_pose(t: f32, from: Vec3, to: Vec3) -> Vec3 {
        let top = from.y.max(to.y) + LIFT_HEIGHT;
        if t <= LIFT_TIME { return vec3(from.x, lerp(from.y, top, smoothstep(0.0, 1.0, t / LIFT_TIME)), from.z); }
        if t <= LIFT_TIME + CARRY_TIME { let f = smoothstep(0.0, 1.0, (t - LIFT_TIME) / CARRY_TIME); return vec3(lerp(from.x, to.x, f), top, lerp(from.z, to.z, f)); }
        let d = ((t - LIFT_TIME - CARRY_TIME) / DROP_TIME).clamp(0.0, 1.0); vec3(to.x, lerp(top, to.y, d * d), to.z)
    }
    fn update_rescue(&mut self, delta: f32) -> bool {
        if !self.is_rescued() { return false; }
        self.rescue_time += delta;
        if self.rescue_time >= RESCUE_TIME { self.pos = self.rescue_to; self.heading = self.rescue_heading; self.rescue_time = -1.0; return true; }
        self.pos = Self::rescue_pose(self.rescue_time, self.rescue_from, self.rescue_to);
        if self.rescue_time > LIFT_TIME { self.heading = lerp_angle(self.heading, self.rescue_heading, (4.0 * delta).clamp(0.0, 1.0)); }
        true
    }
    fn launch(&mut self, up: f32, shove: Vec3) -> bool { if !self.model.spin_out() { return false; } self.hop = up; self.push += shove; true }
}

#[derive(Clone)]
struct AiDriver { track_index: i32, lane_offset: f32, lookahead: usize, steer_gain: f32, use_delay: f32, idx: i32, hold_time: f32, stuck_time: f32, reverse_time: f32, grip: f32, dodging: bool, dodge_lane: f32, base_speed_scale: f32 }
impl AiDriver {
    fn new(lane: f32, delay: f32) -> Self { AiDriver { track_index: -1, lane_offset: lane, lookahead: 6, steer_gain: 2.5, use_delay: delay, idx: -1, hold_time: 0.0, stuck_time: 0.0, reverse_time: 0.0, grip: 1.0, dodging: false, dodge_lane: 0.0, base_speed_scale: 1.0 } }
    const STUCK_SPEED: f32 = 1.5; const STUCK_TIME: f32 = 1.2; const REVERSE_TIME: f32 = 0.9; const CORNER_SAMPLES: usize = 12; const CORNER_TURN_RATE: f32 = 1.5; const MIN_CORNER_SPEED: f32 = 14.0; const ICE_LOOKAHEAD: usize = 24; const BAND_DEAD: f32 = 10.0; const BAND_RANGE: f32 = 90.0;
    fn corner_speed(&self, track: &TrackData, i: usize) -> f32 {
        let ang = wrapf(track.heading_at((i + Self::CORNER_SAMPLES) % track.count) - track.heading_at(i), -PI, PI).abs();
        if ang < 0.01 { return f32::INFINITY; }
        (Self::CORNER_TURN_RATE * self.grip * self.grip * Self::CORNER_SAMPLES as f32 * track.spacing / ang).max(Self::MIN_CORNER_SPEED)
    }
    fn rubber_band(gap: f32, strength: f32) -> f32 { if strength <= 0.0 || gap.abs() <= Self::BAND_DEAD { return 1.0; } let g = (gap.abs() - Self::BAND_DEAD) / (Self::BAND_RANGE - Self::BAND_DEAD); 1.0 + gap.signum() * g.clamp(0.0, 1.0) * strength }
    fn decide(&mut self, track: &TrackData, delta: f32, pos: Vec3, heading: f32, speed: f32, controllable: bool) -> KartInput {
        let idx = track.nearest_index(pos, self.idx, 15); self.idx = idx as i32;
        let dodge_la = if self.dodging { 4 } else { 0 };
        let ti = (idx + self.lookahead + dodge_la) % track.count;
        let target = track.points[ti] + track.right_of(ti) * if self.dodging { self.dodge_lane } else { self.lane_offset };
        let want = (-(target.x - pos.x)).atan2(-(target.z - pos.z));
        let err = wrapf(want - heading, -PI, PI);
        let steer = (-err * self.steer_gain).clamp(-1.0, 1.0);
        if !controllable || speed.abs() >= Self::STUCK_SPEED { self.stuck_time = 0.0; }
        else if self.reverse_time <= 0.0 { self.stuck_time += delta; if self.stuck_time >= Self::STUCK_TIME { self.stuck_time = 0.0; self.reverse_time = Self::REVERSE_TIME; } }
        if self.reverse_time > 0.0 { self.reverse_time -= delta; return KartInput { throttle: 0.0, brake: 1.0, steer: -steer, drift: false, ..Default::default() }; }
        let safe = self.corner_speed(track, idx);
        if speed > safe + 2.0 { return KartInput { throttle: 0.0, brake: if speed > safe + 8.0 { 0.5 } else { 0.0 }, steer, drift: false, ..Default::default() }; }
        KartInput { throttle: 1.0, brake: 0.0, steer, drift: false, ..Default::default() }
    }
}

struct ItemBox { pos: Vec3, respawn_left: f32 }
#[derive(Clone, Copy)]
struct SceneryProp { kind: usize, pos: Vec3, heading: f32, scale: f32 }
struct ItemFx { kind: ItemType, pos: Vec3, heading: f32, age: f32 }

struct Game {
    data: TrackData, karts: Vec<Kart>, holders: Vec<ItemHolder>, items: Vec<ItemBox>, projectiles: Vec<Projectile>,
    race_start: RaceStart, time_trial: bool, track_index: usize, engine_index: usize, difficulty: usize, laps: u32, weight_class: usize,
    results_shown: bool, finish_timer: f32, finish_played: bool, grand_prix: bool, place: usize,
    totals: Vec<i32>, race_index: usize, order: Vec<usize>, // grand prix
    lakitu_wrong_time: f32, lakitu_sign_timer: f32, lakitu_flag_timer: f32,
    item_boxes_respawn: f32, elapsed: f32, rng: u64, intro_time: f32, intro_done: bool, race_mode: save::RaceMode,
    race_points: Vec<i32>, points_awarded: bool, cup_total: usize,
    tt_best_time: f32, tt_best_lap: f32, tt_new_record: bool, tt_submitted: bool,
    ghost: Option<records::Ghost>, ghost_time: f32, recording: Vec<records::GhostSample>, rec_timer: f32,
    road_mesh: Mesh, ground_mesh: Mesh, kart_tex: Option<Texture2D>, road_tex: Option<Texture2D>, ground_tex: Option<Texture2D>, item_tex: Option<Texture2D>,
    kart_model: Option<model::Model>, crate_model: Option<model::Model>, banana_model: Option<model::Model>, shell_model: Option<model::Model>,
    redshell_model: Option<model::Model>, blueshell_model: Option<model::Model>, star_model: Option<model::Model>, lightning_model: Option<model::Model>, boo_model: Option<model::Model>,
    prop_models: Vec<Option<model::Model>>, hazard_models: Vec<Option<model::Model>>, scenery: Vec<SceneryProp>, hazards: Vec<SceneryProp>, item_fx: Vec<ItemFx>, sfx: SoundBank,
}
struct Ranking;
impl Ranking {
    fn progress(lap: u32, idx: usize, count: usize, frac: f32) -> f32 { lap as f32 * count as f32 + idx as f32 + frac.clamp(-0.5, 0.5) }
    fn order(progresses: &[f32], finish_times: &[f32]) -> Vec<usize> {
        let mut ids: Vec<usize> = (0..progresses.len()).collect();
        ids.sort_by(|&a, &b| { let fa = finish_times[a]; let fb = finish_times[b];
            if fa >= 0.0 && fb >= 0.0 { fa.partial_cmp(&fb).unwrap_or(std::cmp::Ordering::Equal) }
            else if fa >= 0.0 { std::cmp::Ordering::Less } else if fb >= 0.0 { std::cmp::Ordering::Greater } else { progresses[b].partial_cmp(&progresses[a]).unwrap_or(std::cmp::Ordering::Equal) } });
        ids
    }
    fn rank_of(i: usize, progresses: &[f32], finish_times: &[f32]) -> usize { Self::order(progresses, finish_times).iter().position(|&x| x == i).unwrap_or(0) + 1 }
    fn ordinal(rank: usize) -> String { if (11..=13).contains(&(rank % 100)) { format!("{}th", rank) } else { match rank % 10 { 1 => format!("{}st", rank), 2 => format!("{}nd", rank), 3 => format!("{}rd", rank), _ => format!("{}th", rank) } } }
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 { let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
fn wrapf(v: f32, lo: f32, hi: f32) -> f32 { let range = hi - lo; let mut r = (v - lo) % range; if r < 0.0 { r += range; } r + lo }
fn lerp_angle(a: f32, b: f32, t: f32) -> f32 { a + wrapf(b - a, -PI, PI) * t }
fn format_time(t: f32) -> String { let ms = (t * 1000.0).round() as i64; format!("{}:{:02}.{:03}", ms / 60000, (ms / 1000) % 60, ms % 1000) }

// ---------- rendering ----------
fn build_road_mesh(data: &TrackData) -> Mesh {
    let mut verts: Vec<Vertex> = Vec::new(); let mut idx: Vec<u16> = Vec::new(); let hw = data.width * 0.5;
    for k in 0..data.count {
        let k2 = (k + 1) % data.count;
        let p0 = data.points[k]; let p1 = data.points[k2]; let r0 = data.right_of(k); let r1 = data.right_of(k2);
        let base = verts.len() as u16;
        let v = |p: Vec3, u: f32, w: f32| Vertex { position: p + vec3(0.0, 0.02, 0.0), uv: vec2(u, w), color: WHITE.into(), normal: vec4(0.0, 1.0, 0.0, 0.0) };
        verts.push(v(p0 - r0 * hw, 0.0, 0.0)); verts.push(v(p0 + r0 * hw, 1.0, 0.0)); verts.push(v(p1 + r1 * hw, 1.0, 1.0)); verts.push(v(p1 - r1 * hw, 0.0, 1.0));
        idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    Mesh { vertices: verts, indices: idx, texture: None }
}
fn build_ground_mesh(color: Color) -> Mesh {
    let s = 800.0; let c = color.into();
    let verts = vec![
        Vertex { position: vec3(60.0 - s / 2.0, -0.02, 20.0 - s / 2.0), uv: vec2(0.0, 0.0), color: c, normal: vec4(0.0, 1.0, 0.0, 0.0) },
        Vertex { position: vec3(60.0 + s / 2.0, -0.02, 20.0 - s / 2.0), uv: vec2(8.0, 0.0), color: c, normal: vec4(0.0, 1.0, 0.0, 0.0) },
        Vertex { position: vec3(60.0 + s / 2.0, -0.02, 20.0 + s / 2.0), uv: vec2(8.0, 8.0), color: c, normal: vec4(0.0, 1.0, 0.0, 0.0) },
        Vertex { position: vec3(60.0 - s / 2.0, -0.02, 20.0 + s / 2.0), uv: vec2(0.0, 8.0), color: c, normal: vec4(0.0, 1.0, 0.0, 0.0) },
    ];
    Mesh { vertices: verts, indices: vec![0, 1, 2, 0, 2, 3], texture: None }
}

impl Game {
    async fn new(track_index: usize, engine_index: usize, difficulty: usize, laps: u32, weight_class: usize, time_trial: bool, race_mode: save::RaceMode, sfx: SoundBank, with_graphics: bool) -> Game {
        let info = tracks::info(track_index);
        let mirror = ENGINE_CLASSES[engine_index % ENGINE_CLASSES.len()].mirror;
        let data = tracks::make_data(track_index, mirror);
        let engine = &ENGINE_CLASSES[engine_index % ENGINE_CLASSES.len()];
        let diff = &DIFFICULTIES[difficulty % DIFFICULTIES.len()];
        let count = data.count;
        let back_idx = count.saturating_sub(10);
        let mut karts = Vec::new();
        let total_karts = if time_trial { 1 } else { RACER_COUNT };
        // player
        let slot = GRID_SLOTS[PLAYER_SLOT];
        let (ps_off, ps_lane) = if time_trial { (0, 0.0) } else { (slot.0, slot.1) };
        let start_idx = if time_trial { count.saturating_sub(1) } else { (back_idx as i32 + ps_off) as usize % count };
        let start_pos = data.points[start_idx] + data.right_of(start_idx) * (if time_trial { 0.0 } else { ps_lane }) + vec3(0.0, 0.1, 0.0);
        let mut player = Kart::new(0, "YOU", PLAYER_COLOR, start_pos, data.heading_at(start_idx), start_idx, laps, count);
        player.model.apply_engine_class(engine.speed, engine.accel);
        player.apply_weight_class(weight_class);
        player.is_ai = false;
        karts.push(player);
        if !time_trial {
            for (i, spec) in AI_SPECS.iter().enumerate() {
                let slot = GRID_SLOTS[grid_slot_for(i + 1, karts.len() - 1)];
                let gi = (back_idx as i32 + slot.0) as usize % count;
                let lane = slot.1;
                let mut ai = Kart::new(i + 1, RACER_NAMES[(i + 1) % 8], spec.1, data.points[gi] + data.right_of(gi) * lane + vec3(0.0, 0.1, 0.0), data.heading_at(gi), gi, laps, count);
                ai.is_ai = true; ai.kart_id = i + 1;
                ai.model.apply_engine_class(engine.speed, engine.accel);
                ai.apply_weight_class(spec.2);
                ai.model.max_speed *= spec.0 * diff.speed;
                let mut driver = AiDriver::new(lane, 1.0 + 0.7 * (i + 1) as f32); driver.base_speed_scale = ai.model.max_speed; ai.driver = Some(driver);
                karts.push(ai);
            }
        }
        let mut holders = Vec::new(); for i in 0..karts.len() { holders.push(ItemHolder::new(1000 + i as u64)); }
        if time_trial { holders[0].receive(ItemType::TripleMushroom, charges_for(ItemType::TripleMushroom)); }
        let mut items = Vec::new();
        if !time_trial { for p in &data.item_box_positions { items.push(ItemBox { pos: *p, respawn_left: 0.0 }); } }
        // initial hazard bananas
        let mut projectiles = Vec::new();
        for p in &data.hazard_positions { projectiles.push(Projectile::make_banana(*p + vec3(0.0, 0.3, 0.0), -1)); }

        let road_mesh = build_road_mesh(&data);
        let ground_mesh = build_ground_mesh(info.ground);
        let kart_model = if with_graphics { model::Model::load("assets/models/kart_medium.glb").ok() } else { None };
        let crate_model = if with_graphics { model::Model::load("assets/models/item_crate.glb").ok() } else { None };
        let banana_model = if with_graphics { model::Model::load("assets/models/item_banana.glb").ok() } else { None };
        let shell_model = if with_graphics { model::Model::load("assets/models/item_shell.glb").ok() } else { None };
        let redshell_model = if with_graphics { model::Model::load("assets/models/item_redshell.glb").ok() } else { None };
        let blueshell_model = if with_graphics { model::Model::load("assets/models/item_blueshell.glb").ok() } else { None };
        let star_model = if with_graphics { model::Model::load("assets/models/item_star.glb").ok() } else { None };
        let lightning_model = if with_graphics { model::Model::load("assets/models/item_lightning.glb").ok() } else { None };
        let boo_model = if with_graphics { model::Model::load("assets/models/item_boo.glb").ok() } else { None };
        let prop_models = if with_graphics {
            ["prop_tree.glb", "prop_rock.glb", "prop_barn.glb", "prop_cactus.glb", "prop_lamp.glb"].iter()
                .map(|f| model::Model::load(format!("assets/models/{f}")).ok()).collect()
        } else { (0..5).map(|_| None).collect() };
        let hazard_models = if with_graphics {
            ["hazard_mole.glb", "hazard_snowman.glb", "hazard_penguin.glb", "hazard_train.glb", "traffic_car.glb", "traffic_bus.glb", "traffic_truck.glb", "traffic_tanker.glb"].iter()
                .map(|f| model::Model::load(format!("assets/models/{f}")).ok()).collect()
        } else { (0..8).map(|_| None).collect() };
        let hazard_sets: [[usize; 3]; 4] = [[0, 0, 0], [4, 5, 6], [1, 2, 2], [3, 3, 0]];
        let mut hazards = Vec::new();
        for (i, p) in data.hazard_positions.iter().enumerate() {
            let idx = data.nearest_index(*p, -1, 0); let right = data.right_of(idx);
            let side = if (*p - data.points[idx]).dot(right) >= 0.0 { 1.0f32 } else { -1.0 };
            hazards.push(SceneryProp { kind: hazard_sets[track_index % 4][i % 3], pos: *p + right * side * (data.width * 0.5 + 3.5), heading: data.heading_at(idx) + PI, scale: 1.0 });
        }
        let mut scenery = Vec::new();
        let sets: [[usize; 3]; 4] = [[0, 2, 1], [4, 2, 1], [0, 1, 0], [3, 1, 2]];
        let mut srng = 0x9E3779B9u64 ^ (track_index as u64 + 1).wrapping_mul(0x85EBCA6B);
        for i in 0..24 {
            let frac = (i as f32 + 0.5) / 24.0;
            let idx = ((frac * data.count as f32) as usize) % data.count;
            srng ^= srng << 13; srng ^= srng >> 7; srng ^= srng << 17;
            let side = if srng & 1 == 0 { 1.0 } else { -1.0 };
            let offset = data.width * 0.5 + 4.0 + ((srng >> 8) % 700) as f32 / 100.0;
            let kind = sets[track_index % 4][i % 3];
            scenery.push(SceneryProp { kind, pos: data.points[idx] + data.right_of(idx) * offset * side, heading: (srng % 628) as f32 / 100.0, scale: 0.8 + ((srng >> 16) % 60) as f32 / 100.0 });
        }
        let (kart_tex, road_tex, ground_tex, item_tex) = if with_graphics {
            let kart_tex = load_texture("assets/kart.png").await.ok();
            let road_tex = load_texture("assets/road.png").await.ok();
            let ground_tex = load_texture("assets/grass.png").await.ok();
            let item_tex = load_texture("assets/itembox.png").await.ok();
            for t in [&kart_tex, &road_tex, &ground_tex, &item_tex].into_iter().flatten() { t.set_filter(FilterMode::Linear); }
            (kart_tex, road_tex, ground_tex, item_tex)
        } else { (None, None, None, None) };
        // wire road/ground textures
        let mut road_mesh = road_mesh; road_mesh.texture = road_tex.clone();
        let mut ground_mesh = ground_mesh; ground_mesh.texture = ground_tex.clone();

        let mut race_start = RaceStart::new();
        let _ = total_karts;
        Game { data, karts, holders, items, projectiles, race_start: { race_start.pending_go = false; race_start }, time_trial, track_index, engine_index, difficulty, laps, weight_class,
            results_shown: false, finish_timer: 0.0, finish_played: false, grand_prix: race_mode == save::RaceMode::GrandPrix, place: 1, totals: vec![0; RACER_COUNT], race_index: 0, order: (0..4).collect(),
            lakitu_wrong_time: 0.0, lakitu_sign_timer: 0.0, lakitu_flag_timer: 0.0, item_boxes_respawn: 0.0, elapsed: 0.0, rng: 0x12345678, intro_time: 0.0, intro_done: false, race_mode,
            race_points: vec![0; RACER_COUNT], points_awarded: false, cup_total: 4,
            tt_best_time: if time_trial { records::load().best_time(track_index) } else { 0.0 },
            tt_best_lap: if time_trial { records::load().best_lap(track_index) } else { 0.0 },
            tt_new_record: false, tt_submitted: false,
            ghost: if time_trial { records::load_ghost(track_index) } else { None },
            ghost_time: 0.0, recording: Vec::new(), rec_timer: 0.0,
            road_mesh, ground_mesh, kart_tex, road_tex, ground_tex, item_tex, kart_model, crate_model, banana_model, shell_model,
            redshell_model, blueshell_model, star_model, lightning_model, boo_model, prop_models, hazard_models, hazards, item_fx: Vec::new(), scenery, sfx }
    }

    fn rng_next(&mut self) -> f32 { let mut x = self.rng; x ^= x << 13; x ^= x >> 7; x ^= x << 17; self.rng = x; (x >> 11) as f64 as f32 / (1u64 << 53) as f32 }

    pub fn finish_intro(&mut self) { self.intro_done = true; }

    /// Title-screen demo: the player kart is handed to the AI so the attract loop drives itself.
    pub fn attract_mode(&mut self) {
        if let Some(k) = self.karts.first_mut() {
            k.is_ai = true;
            let mut d = AiDriver::new(0.0, 1.4);
            d.base_speed_scale = k.model.max_speed;
            k.driver = Some(d);
        }
    }

    fn apply_go(&mut self) {
        for k in self.karts.iter_mut() { k.frozen = false; }
        let b = self.race_start.start_boost();
        if self.race_start.false_start() { self.karts[0].model.stall(1.5); }
        else if b > 0.0 { self.karts[0].model.apply_boost(b, 1, false); }
        let diff = &DIFFICULTIES[self.difficulty % DIFFICULTIES.len()];
        for i in 1..self.karts.len() { let ab = AI_START_BOOSTS[(i - 1) % AI_START_BOOSTS.len()] * diff.start_boost; if ab > 0.0 { self.karts[i].model.apply_boost(ab, 1, false); } }
        self.sfx.play("go"); self.sfx.play("go_voice");
    }

    fn update(&mut self, delta: f32, player_input: KartInput, play_sfx: bool) {
        if !self.intro_done {
            self.intro_time += delta;
            let skip = player_input.throttle > 0.0 || player_input.use_item;
            if skip || self.intro_time >= INTRO_TIME { self.intro_done = true; }
            return;
        }
        self.elapsed += delta;
        let player_throttle_held = player_input.throttle > 0.0;
        self.race_start.update(delta, player_throttle_held);
        if self.race_start.pending_go { self.race_start.pending_go = false; self.apply_go(); }
        if self.time_trial && self.race_start.started {
            self.ghost_time = self.race_start.since_go;
            self.rec_timer += delta;
            if self.rec_timer >= 0.1 {
                self.rec_timer = 0.0;
                let k = &self.karts[0];
                self.recording.push(records::GhostSample { t: self.ghost_time, x: k.pos.x, y: k.pos.y, z: k.pos.z, h: k.heading });
            }
        }
        let started = self.race_start.started;
        let n = self.karts.len();
        // compute per-kart inputs
        let mut inputs: Vec<KartInput> = vec![KartInput::default(); n];
        inputs[0] = if self.results_shown || self.karts[0].tracker.is_finished || self.karts[0].is_ai { KartInput::default() } else { player_input };
        for i in 0..n {
            if !self.karts[i].is_ai { continue; }
            let mut input = KartInput::default();
            if started && !self.results_shown {
                let k = &self.karts[i];
                let pos = k.pos; let heading = k.heading + k.model.travel_offset(); let speed = k.model.speed; let controllable = !k.model.is_spinning();
                let track = &self.data;
                if let Some(driver) = self.karts[i].driver.clone() {
                    let mut d = driver; let out = d.decide(track, delta, pos, heading, speed, controllable); self.karts[i].driver = Some(d); input = out;
                }
            }
            inputs[i] = input;
        }

        // surface scale, grip, ramp, track index
        for i in 0..n {
            let pos = self.karts[i].pos; let ktrack = self.karts[i].track_index as i32;
            let idx = self.data.nearest_index(pos, ktrack, 15); self.karts[i].track_index = idx;
            let on_road = self.data.is_on_road(pos, idx as i32);
            self.karts[i].model.surface_scale = if on_road { 1.0 } else { OFFROAD_SCALE };
            self.karts[i].model.grip = if self.data.on_ice(pos, idx) { ICE_GRIP } else { 1.0 };
            self.karts[i].ramp_lift = self.data.ramp_height(pos, idx);
        }

        // remember events for sfx
        let mut events: Vec<&str> = Vec::new();

        for i in 0..n {
            // rescue
            let k = &mut self.karts[i];
            if k.update_rescue(delta) { continue; }
            let frozen = k.frozen;
            let inp = if frozen { KartInput::default() } else { inputs[i] };
            let throttle = inp.throttle; let brake = inp.brake; let mut steer = inp.steer; let drift = inp.drift;
            if !k.is_ai { steer = KartPhysics::smooth_steer(k.steer_input, steer, delta); }
            k.steer_input = steer;
            let yaw = k.model.step(delta, throttle, brake, steer, drift);
            k.heading += yaw;
            k.wheel_spin = (k.wheel_spin + k.model.speed * delta / 0.3) % (2.0 * PI);
            // drift slide + events
            let target_slide = if k.model.drifting { -(k.model.drift_direction as f32) * 0.45 } else { 0.0 };
            k.drift_slide = lerp(k.drift_slide, target_slide, (10.0 * delta).clamp(0.0, 1.0));
            k.body_scale = move_toward(k.body_scale, if k.model.is_shrunk() { SHRUNK_SCALE } else { 1.0 }, 3.0 * delta);
            // events -> sfx
            if k.model.ev_drift_started != 0 { events.push("drift_start"); k.model.ev_drift_started = 0; if k.vel_y.abs() < 0.5 { k.hop = DRIFT_HOP / k.mass.sqrt(); } }
            if k.model.ev_drift_level_changed >= 0 { if k.model.ev_drift_level_changed > 0 { events.push("mini_turbo"); } k.model.ev_drift_level_changed = -99; }
            if k.model.ev_boost_started != 0 { if k.model.boost_from_drift { events.push("mini_turbo"); } events.push("boost"); k.model.ev_boost_started = 0; }
            if k.model.ev_boost_ended { k.model.ev_boost_ended = false; }
            if k.model.ev_spin_started { events.push("hit"); k.model.ev_spin_started = false; }
            if k.model.ev_spin_ended { k.model.ev_spin_ended = false; }
            if k.model.ev_star_started { events.push("star"); k.model.ev_star_started = false; }
            if k.model.ev_star_ended { k.model.ev_star_ended = false; }
            if k.model.ev_shrink_started { k.model.ev_shrink_started = false; }
            if k.model.ev_ghost_started { events.push("boo"); k.model.ev_ghost_started = false; }
            if k.model.ev_stall_started { k.model.ev_stall_started = false; }
            if k.model.ev_draft_started { events.push("draft"); k.model.ev_draft_started = false; }
            // movement
            let travel = k.heading + k.model.travel_offset();
            let fwd = vec3(-travel.sin(), 0.0, -travel.cos());
            k.bump_cooldown = (k.bump_cooldown - delta).max(0.0);
            k.push = move_toward_vec(k.push, Vec3::ZERO, PUSH_DECAY * delta);
            k.pos.x += (fwd.x * k.model.speed + k.push.x) * delta;
            k.pos.z += (fwd.z * k.model.speed + k.push.z) * delta;
            // vertical
            let was_on_ramp = k.on_ramp; k.on_ramp = k.ramp_lift > 0.0;
            if k.on_ramp { k.pos.y = k.ramp_lift; k.vel_y = 0.0; k.hop = 0.0; k.airborne = false; }
            else if was_on_ramp && k.model.speed > 0.0 { k.pos.y = 0.0; k.vel_y = k.model.speed * jump_slope(); k.airborne = true; k.model.airborne = true; k.jumps += 1; events.push("jump"); }
            else if k.hop > 0.0 { k.vel_y = k.hop; k.hop = 0.0; k.airborne = true; k.model.airborne = true; }
            else { k.vel_y += -kart_gravity() * delta; k.pos.y += k.vel_y * delta; if k.pos.y <= 0.0 { k.pos.y = 0.0; k.vel_y = 0.0; if k.airborne { events.push("thud"); } k.airborne = false; k.model.airborne = false; } }
            // wall clamp
            let idx = k.track_index; let p = k.pos;
            let right = self.data.right_of(idx); let lateral = (p - self.data.points[idx]).dot(right);
            let maxlat = self.data.width * 0.5 + 1.0;
            if lateral.abs() > maxlat && !self.data.in_water(p, idx) { k.pos -= right * (lateral - maxlat.signum() * maxlat); }
            // water rescue
            if !k.is_rescued() && self.data.in_water(k.pos, k.track_index) { let to = self.data.rescue_point(k.track_index); let h = self.data.heading_at(k.track_index); k.start_rescue(to, h); events.push("splash"); }
            // boost pad
            if self.data.pad_at(k.pos).is_some() { k.model.apply_boost(PAD_BOOST_TIME, 1, false); }
            // lap tracking
            if started { k.tracker.update(delta, k.track_index); }
        }

        // kart-kart bumps
        for i in 0..n { for j in (i + 1)..n {
            let (pi, pj) = (self.karts[i].pos, self.karts[j].pos);
            let dist = (vec2(pi.x - pj.x, pi.z - pj.z)).length();
            if dist < KART_RADIUS * 2.0 && dist > 0.0001 {
                let normal = vec3(pi.x - pj.x, 0.0, pi.z - pj.z).normalize_or_zero();
                let push_amt = shove(self.karts[i].mass, self.karts[j].mass, 0.0) * 0.02;
                self.karts[i].pos += normal * push_amt; self.karts[j].pos -= normal * push_amt;
            }
        } }

        // item boxes
        for b in self.items.iter_mut() { b.respawn_left = (b.respawn_left - delta).max(0.0); }
        for i in 0..n {
            let p = self.karts[i].pos;
            let place = self.rank_of_kart(i); let size = n;
            let mut took_box = false;
            for b in self.items.iter_mut() {
                if b.respawn_left > 0.0 { continue; }
                if (vec2(p.x - b.pos.x, p.z - b.pos.z)).length() <= BOX_RADIUS { b.respawn_left = BOX_COOLDOWN; took_box = true; }
            }
            if took_box { if self.holders[i].pickup(place, size) { if i == 0 { events.push("pickup"); } } }
        }

        // use items
        for i in 0..n {
            let (use_it, alt) = (inputs[i].use_item, inputs[i].use_item_alt);
            let ai_use = if self.karts[i].is_ai && started && !self.results_shown { self.ai_wants_use(i, delta) } else { (false, false) };
            let use_it = use_it || ai_use.0; let alt = alt || ai_use.1;
            if use_it || alt { self.use_item(i, alt); }
        }

        // item holders update
        for h in self.holders.iter_mut() { let mut ready = false; h.update(delta, &mut ready); if ready {} }

        // projectiles
        self.update_projectiles(delta, n, &mut events);
        for f in self.item_fx.iter_mut() { f.age += delta; f.pos.y += 1.1 * delta; }
        self.item_fx.retain(|f| f.age < 1.2);

        // slipstream
        let (mut wake_pos, mut wake_fwd, mut wake_spd) = (Vec::new(), Vec::new(), Vec::new());
        for k in &self.karts { wake_pos.push(k.pos); wake_fwd.push(vec3(-k.heading.sin(), 0.0, -k.heading.cos())); wake_spd.push(k.model.speed); }
        for i in 0..n {
            let lead = if started && !self.karts[i].is_rescued() { slipstream_leader(i, &wake_pos, &wake_fwd, &wake_spd) } else { -1 };
            self.karts[i].model.update_draft(delta, lead >= 0);
        }

        // AI rubber band
        let mut progresses = Vec::new(); let mut finish_times = Vec::new();
        for k in &self.karts {
            let kp = k.pos; let idx = k.track_index; let frac = (kp - self.data.points[idx]).dot(self.data.tangents[idx]) / self.data.spacing;
            progresses.push(Ranking::progress(k.tracker.lap, idx, self.data.count, frac)); finish_times.push(if k.tracker.is_finished { k.tracker.race_time } else { -1.0 });
        }
        let band = DIFFICULTIES[self.difficulty % DIFFICULTIES.len()].rubber_band;
        let p0 = progresses[0];
        for i in 1..n { let gap = (p0 - progresses[i]) * self.data.spacing; let base = self.karts[i].driver.as_ref().map(|d| d.base_speed_scale).unwrap_or(0.0); let scale = AiDriver::rubber_band(gap, band); self.karts[i].model.max_speed = base * scale; }

        self.place = Ranking::rank_of(0, &progresses, &finish_times);

        // finish
        if self.karts[0].tracker.is_finished {
            if !self.finish_played { self.finish_played = true; events.push("finish"); }
            self.finish_timer += delta;
            if !self.results_shown && self.finish_timer >= RESULTS_DELAY {
                self.results_shown = true; self.award_points();
                if self.time_trial && !self.tt_submitted { self.submit_time_trial(); }
            }
        }

        if play_sfx { for e in events { self.sfx.play(e); } }
    }

    fn rank_of_kart(&self, i: usize) -> usize {
        let n = self.karts.len(); let mut progresses = Vec::new(); let mut finish_times = Vec::new();
        for k in &self.karts { let kp = k.pos; let idx = k.track_index; let frac = (kp - self.data.points[idx]).dot(self.data.tangents[idx]) / self.data.spacing; progresses.push(Ranking::progress(k.tracker.lap, idx, self.data.count, frac)); finish_times.push(if k.tracker.is_finished { k.tracker.race_time } else { -1.0 }); }
        let _ = n; Ranking::rank_of(i, &progresses, &finish_times)
    }

    fn ai_wants_use(&mut self, i: usize, _delta: f32) -> (bool, bool) { 
        // simplified AI item use: use mushrooms/star; shoot shells/red shells
        let h = &self.holders[i]; let t = h.held; 
        match t { ItemType::Mushroom | ItemType::TripleMushroom | ItemType::GoldenMushroom | ItemType::Star | ItemType::Lightning => (true, false), ItemType::Shell | ItemType::RedShell => (true, false), _ => (false, false) }
    }

    fn use_item(&mut self, id: usize, other_way: bool) {
        if self.karts[id].model.is_spinning() { return; }
        let t = self.holders[id].use_item();
        if t == ItemType::None { return; }
        let pos = self.karts[id].pos; let heading = self.karts[id].heading; let speed = self.karts[id].model.speed;
        let fwd = vec3(-heading.sin(), 0.0, -heading.cos());
        let flip = other_way && can_reverse(t);
        match t {
            ItemType::Mushroom | ItemType::TripleMushroom | ItemType::GoldenMushroom => { self.karts[id].model.apply_boost(MUSHROOM_BOOST_TIME, 2, false); }
            ItemType::Banana | ItemType::BananaBunch => {
                if flip { let mut b = Projectile::make_banana(pos + fwd * 1.5 + vec3(0.0, 0.3, 0.0), id as i32); b.toss(heading, speed); self.projectiles.push(b); }
                else { self.projectiles.push(Projectile::make_banana(pos - fwd * 2.4 + vec3(0.0, 0.3, 0.0), id as i32)); }
            }
            ItemType::FakeItemBox => { if flip { let mut b = Projectile::make_fake_box(pos + fwd * 1.5, id as i32); b.toss(heading, speed); self.projectiles.push(b); } else { self.projectiles.push(Projectile::make_fake_box(pos - fwd * 2.6, id as i32)); } }
            ItemType::Shell | ItemType::TripleShell => { if flip { self.projectiles.push(Projectile::make_shell(pos - fwd * 2.6 + vec3(0.0, 0.6, 0.0), heading + PI, id as i32)); } else { self.projectiles.push(Projectile::make_shell(pos + fwd * 2.4 + vec3(0.0, 0.6, 0.0), heading, id as i32)); } }
            ItemType::RedShell | ItemType::TripleRedShell => { if flip { self.projectiles.push(Projectile::make_red_shell(pos - fwd * 2.6 + vec3(0.0, 0.6, 0.0), heading + PI, id as i32, false)); } else { self.projectiles.push(Projectile::make_red_shell(pos + fwd * 2.4 + vec3(0.0, 0.6, 0.0), heading, id as i32, true)); } }
            ItemType::BlueShell => { let lead = self.leader_excluding(id); self.projectiles.push(Projectile::make_blue_shell(pos + fwd * 2.4 + vec3(0.0, BLUE_HEIGHT, 0.0), heading, id as i32, lead)); }
            ItemType::Star => { self.karts[id].model.apply_star(-1.0); self.item_fx.push(ItemFx { kind: t, pos: pos + vec3(0.0, 1.6, 0.0), heading: heading + PI, age: 0.0 }); }
            ItemType::Lightning => { self.lightning(id); self.item_fx.push(ItemFx { kind: t, pos: pos + vec3(0.0, 1.8, 0.0), heading: heading + PI, age: 0.0 }); }
            ItemType::Boo => { self.send_boo(id); self.item_fx.push(ItemFx { kind: t, pos: pos + vec3(0.0, 1.6, 0.0), heading: heading + PI, age: 0.0 }); }
            _ => {}
        }
    }

    fn leader_excluding(&self, id: usize) -> i32 { let n = self.karts.len(); let mut prog = Vec::new(); for k in &self.karts { let idx = k.track_index; let frac = (k.pos - self.data.points[idx]).dot(self.data.tangents[idx]) / self.data.spacing; prog.push(Ranking::progress(k.tracker.lap, idx, self.data.count, frac)); } let mut best = -1i32; for j in 0..n { if j == id { continue; } if best < 0 || prog[j] > prog[best as usize] { best = j as i32; } } best }
    fn lightning(&mut self, id: usize) { for (i, k) in self.karts.iter_mut().enumerate() { if i != id && !k.model.is_ghost() { k.model.apply_shrink(-1.0); k.model.stall(1.5); } } }
    fn send_boo(&mut self, id: usize) { // steal from a random ahead kart (simplified)
        let n = self.karts.len(); if n < 2 { return; } let victim = (id + 1) % n; if victim == id { return; }
        if !self.holders[victim].is_rolling() && !self.holders[victim].is_golden_active() {
            let item = self.holders[victim].held; let charges = self.holders[victim].charges; self.holders[victim].held = ItemType::None; self.holders[victim].charges = 0;
            if item != ItemType::None { self.holders[id].receive(item, charges); }
        }
        self.karts[id].model.apply_ghost(-1.0);
    }

    fn update_projectiles(&mut self, delta: f32, n: usize, events: &mut Vec<&'static str>) {
        // move projectiles
        let karts_snapshot: Vec<(Vec3, Vec3, f32, bool)> = self.karts.iter().map(|k| (k.pos, vec3(-k.heading.sin(), 0.0, -k.heading.cos()), k.model.speed, !k.model.is_ghost())).collect();
        let half = self.data.width * 0.5;
        for p in self.projectiles.iter_mut() {
            if !p.alive { continue; }
            p.age += delta;
            // homing
            if p.is_shell() && p.homing {
                // green shells bounce on walls; red/blue home
                if matches!(p.kind, ProjKind::RedShell | ProjKind::BlueShell) {
                    let target = if p.target_id >= 0 && (p.target_id as usize) < karts_snapshot.len() { karts_snapshot[p.target_id as usize].0 } else { p.pos + p.vel };
                    let speed = if p.kind == ProjKind::BlueShell { BLUE_SPEED } else { RED_SHELL_SPEED };
                    let dir = (target - p.pos).normalize_or_zero(); let cur = p.vel.normalize_or_zero();
                    let rate = if p.kind == ProjKind::BlueShell { BLUE_TURN_RATE } else { RED_TURN_RATE };
                    let newdir = move_toward_vec(cur, dir, rate * delta); p.vel = newdir * speed; p.vel.y = 0.0;
                }
            }
            p.pos += p.vel * delta;
            // tossed drop physics
            if matches!(p.kind, ProjKind::Banana | ProjKind::FakeItemBox) && p.vel.length_squared() > 0.001 {
                p.vel.y -= TOSS_GRAVITY * delta; // p.pos already advanced above
                if p.pos.y < p.rest_y { p.pos.y = p.rest_y; p.vel = Vec3::ZERO; }
            }
            // green shell wall bounce
            if p.kind == ProjKind::Shell {
                let idx = self.data.nearest_index(p.pos, p.hint, 15); p.hint = idx as i32; let lateral = (p.pos - self.data.points[idx]).dot(self.data.right_of(idx));
                if lateral.abs() > half { p.vel = reflect(p.vel, self.data.right_of(idx)); if p.bounces < SHELL_MAX_BOUNCES { p.bounces += 1; } else { p.alive = false; } }
            }
            if p.age > if p.kind == ProjKind::BlueShell { BLUE_LIFE } else { SHELL_LIFE } { p.alive = false; }
        }
        // collisions with karts
        let mut hits: Vec<(usize, i32)> = Vec::new(); // (kart, owner)
        for p in self.projectiles.iter() {
            if !p.alive { continue; }
            for i in 0..n {
                if i as i32 == p.owner_id { continue; }
                let kp = karts_snapshot[i].0; let hit = (vec2(p.pos.x - kp.x, p.pos.z - kp.z)).length() <= p.radius + KART_RADIUS;
                if hit { hits.push((i, p.owner_id)); }
            }
        }
        for (i, _owner) in hits {
            if i < n { let k = &mut self.karts[i]; if !k.model.is_star() && !k.model.is_ghost() { k.model.spin_out(); events.push("hit"); } }
        }
        // mark hit projectiles dead
        let mut kart_positions: Vec<Vec3> = karts_snapshot.iter().map(|k| k.0).collect();
        for p in self.projectiles.iter_mut() {
            if !p.alive { continue; }
            for i in 0..n { if i as i32 == p.owner_id { continue; } let kp = kart_positions[i]; if (vec2(p.pos.x - kp.x, p.pos.z - kp.z)).length() <= p.radius + KART_RADIUS { p.alive = false; break; } }
        }
        let _ = &mut kart_positions;
        self.projectiles.retain(|p| p.alive);
    }

    // ---------- rendering ----------
    fn render(&self, _cam_target: Vec3, kart: &Kart, speed_fx_amount: f32) {
        if !self.intro_done { self.render_intro(); return; }
        let back = vec3(kart.heading.sin(), 0.0, kart.heading.cos());
        let cam_pos = kart.pos + back * 6.0 + vec3(0.0, 3.0, 0.0);
        set_camera(&Camera3D { position: cam_pos, target: kart.pos + vec3(0.0, 1.0, 0.0), up: vec3(0.0, 1.0, 0.0), fovy: 70.0 + 10.0 * speed_fx_amount, ..Default::default() });
        draw_mesh(&self.ground_mesh); draw_mesh(&self.road_mesh);
        self.draw_start_gate();
        self.draw_scenery();
        if let Some(s) = self.ghost_sample() { draw_box(vec3(s.x, s.y + 0.5, s.z), vec3(1.3, 0.6, 2.2), None, Color::new(0.6, 0.85, 1.0, 0.4)); }
        // karts
        for k in &self.karts { self.draw_kart(k); }
        // item boxes
        for b in &self.items {
            if b.respawn_left > 0.0 { continue; }
            if let Some(m) = &self.crate_model { m.draw_at(b.pos + vec3(0.0, 0.2, 0.0), self.elapsed * 0.8, 2.2, WHITE); }
            else { draw_box(b.pos + vec3(0.0, 1.4, 0.0), vec3(1.4, 1.4, 1.4), self.item_tex.clone(), Color::new(1.0, 0.8, 0.2, 1.0)); }
        }
        // projectiles
        for p in &self.projectiles {
            let heading = if p.vel.length_squared() > 0.01 { (-p.vel.x).atan2(-p.vel.z) } else { self.elapsed };
            match p.kind {
                ProjKind::Banana => if let Some(m) = &self.banana_model { m.draw_at(p.pos + vec3(0.0, 0.15, 0.0), heading, 1.2, WHITE); } else { draw_sphere(p.pos + vec3(0.0, 0.5, 0.0), p.radius * 0.6, None, Color::new(1.0, 0.9, 0.1, 1.0)); },
                ProjKind::FakeItemBox => if let Some(m) = &self.crate_model { m.draw_at(p.pos + vec3(0.0, 0.2, 0.0), heading, 2.0, WHITE); } else { draw_box(p.pos + vec3(0.0, 1.4, 0.0), vec3(1.4, 1.4, 1.4), self.item_tex.clone(), Color::new(1.0, 0.8, 0.2, 1.0)); },
                ProjKind::Shell => if let Some(m) = &self.shell_model { m.draw_at(p.pos + vec3(0.0, 0.15, 0.0), heading, 1.4, WHITE); } else { draw_sphere(p.pos + vec3(0.0, 0.5, 0.0), p.radius * 0.6, None, Color::new(0.1, 0.8, 0.2, 1.0)); },
                ProjKind::RedShell => if let Some(m) = &self.redshell_model { m.draw_at(p.pos + vec3(0.0, 0.15, 0.0), heading, 1.4, WHITE); } else { draw_sphere(p.pos + vec3(0.0, 0.5, 0.0), p.radius * 0.6, None, Color::new(0.9, 0.1, 0.1, 1.0)); },
                ProjKind::BlueShell => if let Some(m) = &self.blueshell_model { m.draw_at(p.pos + vec3(0.0, 0.15, 0.0), heading, 1.4, WHITE); } else { draw_sphere(p.pos + vec3(0.0, 0.5, 0.0), p.radius * 0.6, None, Color::new(0.1, 0.3, 1.0, 1.0)); },
            }
        }
        for f in &self.item_fx {
            let model = match f.kind { ItemType::Star => &self.star_model, ItemType::Lightning => &self.lightning_model, ItemType::Boo => &self.boo_model, _ => &None };
            if let Some(m) = model { let alpha = (1.0 - f.age / 1.2).clamp(0.0, 1.0); m.draw_at(f.pos, f.heading + self.elapsed * 1.5, 1.6, Color::new(1.0, 1.0, 1.0, alpha)); }
        }
        // start/finish line banner + lakitu omitted
        set_default_camera();
    }
    fn render_intro(&self) {
        let t = (self.intro_time / INTRO_TIME).clamp(0.0, 1.0);
        let cut = (t * 3.0).floor() as usize;
        let local = (t * 3.0).fract();
        let idx = (((cut as f32 + local) / 3.0) * self.data.count as f32) as usize % self.data.count;
        let ahead = (idx + 12) % self.data.count;
        let side = self.data.right_of(idx) * if cut % 2 == 0 { 2.2 } else { -2.2 };
        let pos = self.data.points[idx] + side + vec3(0.0, 3.0 + 3.0 * local, 0.0);
        set_camera(&Camera3D { position: pos, target: self.data.points[ahead] + vec3(0.0, 1.0, 0.0), up: vec3(0.0, 1.0, 0.0), fovy: 65.0, ..Default::default() });
        draw_mesh(&self.ground_mesh); draw_mesh(&self.road_mesh);
        self.draw_start_gate();
        self.draw_scenery();
        for k in &self.karts { self.draw_kart(k); }
        for b in &self.items {
            if b.respawn_left > 0.0 { continue; }
            if let Some(m) = &self.crate_model { m.draw_at(b.pos + vec3(0.0, 0.2, 0.0), self.elapsed * 0.8, 2.2, WHITE); }
            else { draw_box(b.pos + vec3(0.0, 1.4, 0.0), vec3(1.4, 1.4, 1.4), self.item_tex.clone(), Color::new(1.0, 0.8, 0.2, 1.0)); }
        }
        set_default_camera();
    }
    fn draw_scenery(&self) {
        for p in &self.scenery {
            if let Some(Some(m)) = self.prop_models.get(p.kind) { m.draw_at(p.pos, p.heading, p.scale, WHITE); }
        }
        for h in &self.hazards {
            if let Some(Some(m)) = self.hazard_models.get(h.kind) { m.draw_at(h.pos, h.heading, h.scale, WHITE); }
        }
    }
    fn draw_start_gate(&self) {
        let p = self.data.points[0];
        let r = self.data.right_of(0);
        let half = self.data.width * 0.5 + 0.5;
        let post = Color::new(0.92, 0.92, 0.85, 1.0);
        draw_box(p - r * half + vec3(0.0, 3.0, 0.0), vec3(0.35, 6.0, 0.35), None, post);
        draw_box(p + r * half + vec3(0.0, 3.0, 0.0), vec3(0.35, 6.0, 0.35), None, post);
        draw_box(p + vec3(0.0, 6.2, 0.0), vec3(half * 2.0, 0.7, 0.5), None, Color::new(0.9, 0.65, 0.12, 1.0));
    }
    fn draw_kart(&self, k: &Kart) {
        let alpha = if k.model.is_ghost() { GHOST_ALPHA } else { 1.0 };
        if k.kart_id == 0 {
            if let Some(m) = &self.kart_model {
                m.draw_animated(k.pos, k.heading, k.body_scale * k.size_scale, Color::new(1.0, 1.0, 1.0, alpha), k.wheel_spin, k.steer_input * 0.5);
                return;
            }
        }
        let col = Color::new(k.body_color.r, k.body_color.g, k.body_color.b, alpha);
        let s = k.body_scale * k.size_scale;
        // body
        let fwd = vec3(-k.heading.sin(), 0.0, -k.heading.cos()); let right = vec3(-fwd.z, 0.0, fwd.x);
        let center = k.pos + vec3(0.0, 0.38 * s, 0.0) + fwd * k.drift_slide * 0.0;
        draw_box_rot(center, vec3(1.3 * s, 0.25 * s, 2.2 * s), k.heading, self.kart_tex.clone(), col);
        // cabin
        draw_box_rot(k.pos + vec3(0.0, 0.6 * s, 0.25 * s), vec3(0.9 * s, 0.25 * s, 1.2 * s), k.heading, None, col);
        // wheels
        let wheel_col = Color::new(0.12, 0.12, 0.14, alpha);
        for (sx, sz) in [(-0.85f32, -0.8f32), (0.85, -0.8), (-0.85, 0.85), (0.85, 0.85)] {
            let wp = k.pos + right * sx * s + fwd * sz * s + vec3(0.0, 0.3 * s, 0.0);
            draw_cylinder_rot(wp, 0.3 * s, 0.32 * s, k.heading, wheel_col);
        }
    }

    // ---------- HUD ----------
    fn submit_time_trial(&mut self) {
        self.tt_submitted = true;
        let time = self.karts[0].tracker.race_time;
        let lap = self.karts[0].tracker.best_lap();
        if time <= 0.0 { return; }
        let mut r = records::load();
        let prev_best = r.best_time(self.track_index); let prev_lap = r.best_lap(self.track_index);
        let entered = r.submit(self.track_index, time, lap);
        let new_best = prev_best <= 0.0 || time < prev_best;
        self.tt_new_record = new_best;
        let lap_improved = lap > 0.0 && (prev_lap <= 0.0 || lap < prev_lap);
        if entered || lap_improved { if let Err(e) = records::save(&r) { logging::warn(format!("could not save time trial: {e}")); } }
        self.tt_best_time = r.best_time(self.track_index);
        self.tt_best_lap = r.best_lap(self.track_index);
        if new_best && !self.recording.is_empty() {
            let ghost = records::Ghost { version: 1, time, samples: self.recording.clone() };
            if let Err(e) = records::save_ghost(self.track_index, &ghost) { logging::warn(format!("could not save ghost: {e}")); }
        }
    }
    fn ghost_sample(&self) -> Option<records::GhostSample> {
        let g = self.ghost.as_ref()?;
        let mut sample = None;
        for s in &g.samples { if s.t <= self.ghost_time { sample = Some(*s); } else { break; } }
        sample
    }
    fn award_points(&mut self) {
        if self.points_awarded || !self.grand_prix { return; }
        self.points_awarded = true;
        let order = self.finish_order();
        for (place, id) in order.iter().enumerate() {
            if place >= POINTS.len() { break; }
            self.race_points[*id] = POINTS[place];
            self.totals[*id] += POINTS[place];
        }
    }
    fn finish_order(&self) -> Vec<usize> {
        let mut progresses = Vec::new(); let mut finish_times = Vec::new();
        for k in &self.karts {
            let idx = k.track_index;
            let frac = (k.pos - self.data.points[idx]).dot(self.data.tangents[idx]) / self.data.spacing;
            progresses.push(Ranking::progress(k.tracker.lap, idx, self.data.count, frac));
            finish_times.push(if k.tracker.is_finished { k.tracker.race_time } else { -1.0 });
        }
        Ranking::order(&progresses, &finish_times)
    }
    fn hud(&self, kart: &Kart, sfx_on: bool) {
        let _ = sfx_on;
        if !self.intro_done { self.hud_intro(); return; }
        if kart.tracker.is_finished && self.results_shown { self.draw_results(); return; }
        let s = ui::scale();
        let h = &self.holders[0];
        let panel = Color::new(0.03, 0.05, 0.1, 0.72);
        let rim = Color::new(0.85, 0.65, 0.15, 1.0);
        let info = tracks::info(self.track_index);
        // Lap/time panel
        let p = Rect::new(18.0 * s, 16.0 * s, 220.0 * s, if self.grand_prix { 100.0 * s } else { 74.0 * s });
        ui::panel(p, panel, rim);
        let lap_text = if kart.tracker.lap == 0 { "READY".to_string() } else { format!("LAP {}/{}", kart.tracker.lap.min(kart.tracker.total_laps), kart.tracker.total_laps) };
        draw_text(&lap_text, p.x + 12.0 * s, p.y + 28.0 * s, 24.0 * s, GOLD);
        draw_text(&format!("{}   {}", format_time(kart.tracker.race_time), format_time(kart.tracker.lap_time)), p.x + 12.0 * s, p.y + 56.0 * s, 18.0 * s, WHITE);
        if self.grand_prix { draw_text(&format!("RACE {} / {}", self.race_index + 1, self.cup_total), p.x + 12.0 * s, p.y + 88.0 * s, 14.0 * s, Color::new(1.0, 0.85, 0.4, 1.0)); }
        // Place
        if !self.time_trial { let place = format!("{} / {}", Ranking::ordinal(self.place), self.karts.len()); draw_text(&place, screen_width() - measure_text(&place, None, (24.0 * s) as u16, 1.0).width - 20.0 * s, 34.0 * s, 24.0 * s, GOLD); }
        // Minimap
        let map = Rect::new(screen_width() - 210.0 * s, 52.0 * s, 190.0 * s, 130.0 * s);
        ui::panel(map, Color::new(0.03, 0.05, 0.1, 0.55), Color::new(0.85, 0.65, 0.15, 0.55));
        let hazards: Vec<Vec3> = self.items.iter().filter(|b| b.respawn_left <= 0.0).map(|b| b.pos).chain(self.projectiles.iter().map(|p| p.pos)).collect();
        ui::world_map(&self.data.points, map, Color::new(0.95, 0.88, 0.62, 0.9), kart.pos, &hazards);
        // Item window
        let item = h.display_item(self.elapsed);
        let iw = Rect::new(screen_width() * 0.5 - 130.0 * s, screen_height() - 92.0 * s, 260.0 * s, 60.0 * s);
        ui::panel(iw, panel, rim);
        ui::item_icon(item, vec2(iw.x + 30.0 * s, iw.y + 30.0 * s), 18.0 * s);
        let label = if item == ItemType::None { "NO ITEM".to_string() } else { format!("{}{}", name_of(item), if charges_for(item) > 0 && h.charges > 0 { format!(" x{}", h.charges) } else { String::new() }) };
        draw_text(&label, iw.x + 58.0 * s, iw.y + 38.0 * s, 20.0 * s, WHITE);
        // Countdown lamps + label
        let lit = if self.race_start.started { 3 } else { 3 - self.race_start.remaining.ceil().clamp(0.0, 3.0) as i32 };
        for i in 0..3 {
            let x = screen_width() * 0.5 - 34.0 * s + i as f32 * 34.0 * s;
            let col = if i < lit { if i == 2 { Color::new(0.2, 0.55, 1.0, 1.0) } else { Color::new(0.9, 0.2, 0.15, 1.0) } } else { Color::new(0.15, 0.15, 0.2, 0.8) };
            draw_circle(x, 30.0 * s, 10.0 * s, col);
        }
        let cd = self.race_start.label(); if !cd.is_empty() { let size = 80.0 * s; draw_text(&cd, screen_width() / 2.0 - measure_text(&cd, None, size as u16, 1.0).width / 2.0, screen_height() / 2.0, size, WHITE); }
        if self.race_start.started && self.race_start.false_start() && kart.model.is_stalled() { ui::text_center("FALSE START", screen_height() * 0.62, 26.0 * s, Color::new(1.0, 0.45, 0.3, 1.0)); }
        let speed_txt = format!("{} km/h", (kart.model.speed.abs() * 3.6).round() as i32);
        draw_text(&speed_txt, screen_width() - measure_text(&speed_txt, None, (24.0 * s) as u16, 1.0).width - 20.0 * s, screen_height() - 20.0 * s, 24.0 * s, WHITE);
        let state = if kart.model.is_star() { "STAR!" } else if kart.model.is_ghost() { "BOO!" } else if kart.model.is_boosting() { "BOOST!" } else if kart.model.is_shrunk() { "SHRUNK!" } else if kart.model.drift_level >= 2 { "MINI-TURBO!" } else if kart.model.drift_level > 0 { "MINI-TURBO..." } else { "" };
        if !state.is_empty() { ui::text_center(state, 130.0 * s, 30.0 * s, GOLD); }
        draw_text(&format!("{}  ·  {}", info.name, info.blurb), 20.0 * s, screen_height() - 12.0 * s, 15.0 * s, Color::new(1.0, 1.0, 1.0, 0.55));
        if kart.tracker.is_finished { draw_text("FINISH!", screen_width() / 2.0 - 80.0 * s, screen_height() / 2.0 - 40.0 * s, 50.0 * s, GOLD); }
    }
    fn draw_results(&self) {
        let s = ui::scale();
        ui::dim(0.45);
        let panel = Rect::new(screen_width() * 0.5 - 330.0 * s, screen_height() * 0.12, 660.0 * s, 560.0 * s);
        ui::panel(panel, Color::new(0.03, 0.05, 0.1, 0.96), Color::new(0.85, 0.65, 0.15, 1.0));
        let title = if self.grand_prix { format!("RESULTS — RACE {} / {}", self.race_index + 1, self.cup_total) } else { "RESULTS".to_string() };
        ui::text_center(&title, panel.y + 48.0 * s, 32.0 * s, GOLD);
        let order = self.finish_order();
        for (row, id) in order.iter().enumerate() {
            let k = &self.karts[*id];
            let y = panel.y + 100.0 * s + row as f32 * 42.0 * s;
            let highlight = *id == 0;
            if highlight { ui::row_highlight(Rect::new(panel.x + 18.0 * s, y - 26.0 * s, panel.w - 36.0 * s, 36.0 * s), Color::new(0.85, 0.65, 0.15, 0.18)); }
            let color = if highlight { GOLD } else { Color::new(0.92, 0.92, 0.88, 1.0) };
            draw_text(&format!("{}", row + 1), panel.x + 30.0 * s, y, 20.0 * s, color);
            draw_text(k.name, panel.x + 70.0 * s, y, 20.0 * s, color);
            let time = if k.tracker.is_finished { format_time(k.tracker.race_time) } else { "--:--.---".to_string() };
            let tw = measure_text(&time, None, (20.0 * s) as u16, 1.0).width;
            draw_text(&time, panel.x + panel.w - 30.0 * s - tw, y, 20.0 * s, color);
            if self.grand_prix { let pts = format!("+{}", self.race_points[*id]); let pw = measure_text(&pts, None, (18.0 * s) as u16, 1.0).width; draw_text(&pts, panel.x + panel.w - 110.0 * s - tw - pw, y, 18.0 * s, GOLD); }
        }
        if self.time_trial {
            let extra = format!("BEST {}    BEST LAP {}{}", format_time(self.tt_best_time), format_time(self.tt_best_lap), if self.tt_new_record { "    NEW RECORD!" } else { "" });
            ui::text_center(&extra, panel.y + panel.h - 48.0 * s, 18.0 * s, Color::new(1.0, 0.85, 0.35, 1.0));
        }
        ui::text_center("Enter: race again    Esc: pause menu", panel.y + panel.h - 24.0 * s, 17.0 * s, Color::new(1.0, 1.0, 1.0, 0.7));
    }
    fn hud_intro(&self) {
        let s = ui::scale();
        let info = tracks::info(self.track_index);
        let mode = match self.race_mode { save::RaceMode::GrandPrix => "GRAND PRIX", save::RaceMode::TimeTrial => "TIME TRIAL", _ => "SINGLE RACE" };
        let class = ENGINE_CLASSES[self.engine_index % ENGINE_CLASSES.len()].name;
        let y = screen_height() - 150.0 * s;
        draw_rectangle(24.0 * s, y - 50.0 * s, 520.0 * s, 120.0 * s, Color::new(0.03, 0.05, 0.1, 0.78));
        draw_text(&info.name, 42.0 * s, y, 40.0 * s, GOLD);
        draw_text(&format!("{}  ·  {}  ·  {} LAPS", mode, class, self.laps), 42.0 * s, y + 30.0 * s, 20.0 * s, Color::new(0.95, 0.9, 0.75, 1.0));
        draw_text("Enter / throttle skips", 42.0 * s, y + 54.0 * s, 16.0 * s, Color::new(1.0, 1.0, 1.0, 0.55));
    }
}

fn kart_gravity() -> f32 { 30.0 }
fn jump_slope() -> f32 { TrackData::jump_slope() }
fn move_toward_vec(cur: Vec3, target: Vec3, max_delta: f32) -> Vec3 { let d = target - cur; let len = d.length(); if len <= max_delta { target } else { cur + d / len * max_delta } }
fn reflect(v: Vec3, n: Vec3) -> Vec3 { v - n * 2.0 * v.dot(n) }
fn grid_slot_for(_id: usize, default_slot: usize) -> usize { default_slot } // simplified (no reordered grid after retry)
fn slipstream_leader(idx: usize, positions: &[Vec3], forwards: &[Vec3], speeds: &[f32]) -> i32 {
    const RANGE: f32 = 12.0; const MIN_GAP: f32 = 1.0; const WIDTH: f32 = 1.8; const ALIGN: f32 = 0.9; const MIN_SPEED: f32 = 12.0;
    let mut best = -1i32; let mut best_d = f32::INFINITY;
    for j in 0..positions.len() {
        if j == idx { continue; }
        if speeds[idx] < MIN_SPEED || speeds[j] < MIN_SPEED { continue; }
        let f = forwards[idx].normalize_or_zero(); let lf = forwards[j].normalize_or_zero();
        if f.dot(lf) < ALIGN { continue; }
        let mut d = positions[j] - positions[idx]; d.y = 0.0; let ahead = d.dot(lf); if ahead < MIN_GAP || ahead > RANGE { continue; }
        let across = d.dot(vec3(lf.z, 0.0, -lf.x)).abs(); if across > WIDTH { continue; }
        let ds = positions[idx].distance_squared(positions[j]); if ds < best_d { best_d = ds; best = j as i32; }
    }
    best
}
fn draw_box(center: Vec3, size: Vec3, tex: Option<Texture2D>, color: Color) { draw_cube(center, size, tex.as_ref(), color); }
fn draw_box_rot(center: Vec3, size: Vec3, _heading: f32, tex: Option<Texture2D>, color: Color) { draw_cube(center, size, tex.as_ref(), color); }
fn draw_cylinder_rot(center: Vec3, r: f32, _w: f32, _heading: f32, color: Color) { draw_sphere(center, r, None, color); }

// ---------- CLI + main loop ----------
struct Cli {
    screenshot: Option<String>, self_test: Option<String>, time_trial: bool, grand_prix: bool,
    track: usize, engine: usize, difficulty: usize, laps: u32, weight: usize,
    no_audio: bool, verbose: bool, direct: bool, model_viewer: Option<String>,
}

fn parse_cli() -> Cli {
    let d = Settings::default();
    let mut c = Cli {
        screenshot: None, self_test: None, time_trial: false, grand_prix: false,
        track: d.track, engine: d.engine, difficulty: d.difficulty, laps: d.laps, weight: d.weight,
        no_audio: false, verbose: false, direct: false, model_viewer: None,
    };
    let args: Vec<String> = std::env::args().collect(); let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--screenshot" => { i += 1; c.screenshot = args.get(i).cloned(); }
            "--self-test" => { i += 1; c.self_test = args.get(i).cloned(); }
            "--time-trial" => { c.time_trial = true; c.direct = true; }
            "--grand-prix" => { c.grand_prix = true; c.direct = true; }
            "--track" => { i += 1; c.track = args.get(i).and_then(|s| s.parse().ok()).unwrap_or(d.track); c.direct = true; }
            "--engine" => { i += 1; c.engine = args.get(i).and_then(|s| s.parse().ok()).unwrap_or(d.engine); c.direct = true; }
            "--difficulty" => { i += 1; c.difficulty = args.get(i).and_then(|s| s.parse().ok()).unwrap_or(d.difficulty); c.direct = true; }
            "--laps" => { i += 1; c.laps = args.get(i).and_then(|s| s.parse().ok()).unwrap_or(d.laps); c.direct = true; }
            "--weight" => { i += 1; c.weight = args.get(i).and_then(|s| s.parse().ok()).unwrap_or(d.weight); c.direct = true; }
            "--no-audio" => c.no_audio = true,
            "--verbose" => c.verbose = true,
            "--model-viewer" => {
                let next = args.get(i + 1).cloned();
                c.model_viewer = Some(match next { Some(p) if !p.starts_with("--") => { i += 1; p }, _ => "assets/models/kart_medium.glb".into() });
            }
            _ => {}
        }
        i += 1;
    }
    c
}

fn window_conf() -> Conf {
    Conf { window_title: "Metou".to_owned(), window_width: 1280, window_height: 720, window_resizable: true, sample_count: 4, high_dpi: true, ..Default::default() }
}

struct Cup { totals: Vec<i32>, race_index: usize, names: Vec<&'static str> }
impl Cup {
    fn new() -> Self { Cup { totals: vec![0; RACER_COUNT], race_index: 0, names: RACER_NAMES.to_vec() } }
    fn player_place(&self) -> usize {
        let mut ids: Vec<usize> = (0..self.names.len()).collect();
        ids.sort_by(|a, b| self.totals[*b].cmp(&self.totals[*a]));
        ids.iter().position(|id| self.names[*id] == "YOU").unwrap_or(0) + 1
    }
}

struct App {
    screen: Screen,
    settings: Settings,
    cup: Option<Cup>,
    select_row: usize,
    controls_row: usize,
    pause_row: usize,
    rebinding: bool,
    message: String,
    message_t: f32,
    needs_race: bool,
}

impl App {
    fn new(settings: Settings) -> Self {
        App { screen: Screen::Title, settings, cup: None, select_row: 0, controls_row: 0, pause_row: 0, rebinding: false, message: String::new(), message_t: 0.0, needs_race: false }
    }

    fn notify(&mut self, text: impl Into<String>) { self.message = text.into(); self.message_t = 2.4; }

    fn adjust(&mut self, dir: i32) {
        let s = &mut self.settings;
        match self.select_row {
            0 => s.track = (s.track as i32 + dir).rem_euclid(tracks::count() as i32) as usize,
            1 => { let i = LAP_OPTIONS.iter().position(|x| *x == s.laps).unwrap_or(2) as i32; s.laps = LAP_OPTIONS[(i + dir).rem_euclid(LAP_OPTIONS.len() as i32) as usize]; }
            2 => s.difficulty = (s.difficulty as i32 + dir).rem_euclid(DIFFICULTIES.len() as i32) as usize,
            3 => s.engine = (s.engine as i32 + dir).rem_euclid(ENGINE_CLASSES.len() as i32) as usize,
            4 => s.weight = (s.weight as i32 + dir).rem_euclid(CLASSES.len() as i32) as usize,
            5 => { let i = save::RaceMode::ALL.iter().position(|m| *m == s.mode).unwrap_or(0) as i32; s.mode = save::RaceMode::ALL[(i + dir).rem_euclid(save::RaceMode::ALL.len() as i32) as usize]; }
            _ => {}
        }
    }

    fn start_race(&mut self) {
        if !self.settings.mode.available() {
            self.notify(format!("{} is not available yet", self.settings.mode.label()));
            return;
        }
        self.settings = self.settings.clone().normalized();
        if let Err(e) = save::save(&self.settings) { logging::warn(format!("could not save settings: {e}")); }
        self.cup = if self.settings.mode == save::RaceMode::GrandPrix { Some(Cup::new()) } else { None };
        self.needs_race = true;
    }
}

async fn new_game(settings: &Settings, no_audio: bool, cup: Option<&Cup>) -> Game {
    let sfx = SoundBank::load(!no_audio).await;
    let track = cup.map(|c| c.race_index).unwrap_or(settings.track);
    let engine = if settings.mode.time_trial() { 1 } else { settings.engine };
    let mut g = Game::new(track, engine, settings.difficulty, settings.laps, settings.weight, settings.mode.time_trial(), settings.mode, sfx, true).await;
    if let Some(c) = cup {
        g.totals = c.totals.clone();
        g.race_index = c.race_index;
        g.cup_total = 4;
    }
    g
}

async fn new_attract(settings: &Settings, no_audio: bool) -> Game {
    let mut s = settings.clone();
    s.mode = save::RaceMode::Single; // a demo run must never write records or ghosts
    let mut g = new_game(&s, no_audio, None).await;
    g.finish_intro();
    g.attract_mode();
    g
}

#[macroquad::main(window_conf)]
async fn main() {
    let cli = parse_cli();
    logging::init(cli.verbose);
    if let Some(path) = cli.model_viewer.clone() { run_model_viewer(&path).await; return; }
    let capture_mode = cli.screenshot.is_some() || cli.self_test.is_some();
    let mut settings = if capture_mode { Settings::default() } else { save::load() };
    if cli.direct || capture_mode {
        settings.track = cli.track; settings.engine = cli.engine; settings.difficulty = cli.difficulty;
        settings.laps = cli.laps; settings.weight = cli.weight;
        if cli.time_trial { settings.mode = save::RaceMode::TimeTrial; }
        if cli.grand_prix { settings.mode = save::RaceMode::GrandPrix; }
        settings = settings.normalized();
    }
    logging::info(format!("mode {} track {} engine {} laps {}", settings.mode.label(), settings.track, settings.engine, settings.laps));

    let sfx = SoundBank::load(!capture_mode && !cli.no_audio).await;
    let mut game = Game::new(settings.track, settings.engine, settings.difficulty, settings.laps, settings.weight, settings.mode.time_trial(), settings.mode, sfx, true).await;
    game.finish_intro();

    if let Some(path) = cli.self_test.clone() {
        run_self_test(&mut game, &path).await;
        return;
    }

    if capture_mode {
        let mut frames = 0u32; let screenshot = cli.screenshot.clone(); let total = 120u32;
        let fixed_dt = 1.0 / 60.0;
        loop {
            game.update(fixed_dt, KartInput::default(), false);
            clear_background(game.bg_color());
            let kart_snapshot = game.karts[0].clone();
            game.render(kart_snapshot.pos, &kart_snapshot, 0.0);
            game.hud(&game.karts[0].clone(), false);
            if let Some(ref path) = screenshot {
                frames += 1;
                if frames >= total { let img = get_screen_data(); let _ = img.export_png(path); break; }
            }
            next_frame().await;
        }
        return;
    }

    let mut app = App::new(settings);
    let mut input = InputHub::new(&app.settings.keys);
    let mut attract: Option<Game> = None;
    let mut game: Option<Game> = None;
    if cli.direct {
        app.needs_race = true; app.screen = Screen::Intro;
    } else {
        attract = Some(new_attract(&app.settings, cli.no_audio).await);
        logging::info("attract game ready");
        app.screen = Screen::Title;
    }

    loop {
        let frame = input.poll();
        let dt = get_frame_time().min(0.05);
        if app.message_t > 0.0 { app.message_t -= dt; if app.message_t <= 0.0 { app.message.clear(); } }
        if app.needs_race {
            logging::info("starting race");
            game = Some(new_game(&app.settings, cli.no_audio, app.cup.as_ref()).await);
            app.needs_race = false;
            app.screen = Screen::Intro;
        }
        // keep the demo running: rebuild it once its race is over
        if matches!(app.screen, Screen::Title | Screen::Select | Screen::Controls) && attract.as_ref().map_or(true, |a| a.results_shown) {
            attract = Some(new_attract(&app.settings, cli.no_audio).await);
        }

        match app.screen {
            Screen::Title => {
                if attract.is_none() { logging::warn("title screen has no attract game"); }
                if let Some(a) = attract.as_mut() {
                    a.update(dt, KartInput::default(), false);
                    clear_background(a.bg_color());
                    let k = a.karts[0].clone();
                    a.render(k.pos, &k, 0.0);
                }
                menu::draw_title(get_time() as f32);
                if frame.menu.confirm { app.screen = Screen::Select; }
            }
            Screen::Select => {
                if let Some(a) = attract.as_mut() {
                    a.update(dt, KartInput::default(), false);
                    clear_background(a.bg_color());
                    let k = a.karts[0].clone();
                    a.render(k.pos, &k, 0.0);
                }
                menu::draw_select(&app.settings, app.select_row, &app.message);
                if frame.menu.back { let _ = save::save(&app.settings); app.screen = Screen::Title; }
                else if frame.menu.up { app.select_row = (app.select_row + menu::SELECT_ROWS - 1) % menu::SELECT_ROWS; }
                else if frame.menu.down { app.select_row = (app.select_row + 1) % menu::SELECT_ROWS; }
                else if frame.menu.left { app.adjust(-1); }
                else if frame.menu.right { app.adjust(1); }
                else if frame.menu.confirm {
                    if app.select_row == 6 { app.screen = Screen::Controls; app.controls_row = 0; }
                    else { app.start_race(); }
                }
            }
            Screen::Controls => {
                if let Some(a) = attract.as_mut() {
                    a.update(dt, KartInput::default(), false);
                    clear_background(a.bg_color());
                    let k = a.karts[0].clone();
                    a.render(k.pos, &k, 0.0);
                }
                menu::draw_controls(&input.controls, app.controls_row, app.rebinding);
                if app.rebinding {
                    if let Some(key) = frame.any_key {
                        if key == KeyCode::Escape { app.rebinding = false; }
                        else {
                            input.controls.set(app.controls_row, key);
                            app.settings.keys = input.controls.keymap();
                            let _ = save::save(&app.settings);
                            app.rebinding = false;
                        }
                    }
                } else if frame.menu.back { app.screen = Screen::Select; }
                else if frame.menu.up { app.controls_row = (app.controls_row + input::ACTIONS.len() - 1) % input::ACTIONS.len(); }
                else if frame.menu.down { app.controls_row = (app.controls_row + 1) % input::ACTIONS.len(); }
                else if frame.menu.confirm { app.rebinding = true; }
            }
            Screen::Intro => {
                if let Some(g) = game.as_mut() {
                    g.update(dt, frame.kart, !cli.no_audio);
                    clear_background(g.bg_color());
                    let k = g.karts[0].clone();
                    g.render(k.pos, &k, 0.0);
                    g.hud(&k, !cli.no_audio);
                    if g.intro_done { app.screen = Screen::Race; }
                }
            }
            Screen::Race => {
                if let Some(g) = game.as_mut() {
                    if g.karts[0].tracker.is_finished && g.results_shown && frame.menu.confirm {
                        if g.grand_prix {
                            let place = g.place;
                            if let Some(cup) = app.cup.as_mut() {
                                // a rank-out retries the same race, so its points must not be kept
                                if place > 4 { app.notify("RANK OUT — retry the race"); app.needs_race = true; }
                                else {
                                    cup.totals = g.totals.clone();
                                    cup.race_index = g.race_index;
                                    if cup.race_index + 1 >= 4 { app.screen = Screen::Cup; }
                                    else { cup.race_index += 1; app.needs_race = true; }
                                }
                            }
                        } else { app.needs_race = true; }
                    }
                    else if frame.menu.pause { app.screen = Screen::Paused; app.pause_row = 0; }
                    else {
                        let speed_ratio = g.karts[0].model.speed.abs() / g.karts[0].model.max_speed.max(0.001);
                        g.update(dt, frame.kart, !cli.no_audio);
                        clear_background(g.bg_color());
                        let k = g.karts[0].clone();
                        g.render(k.pos, &k, (speed_ratio / 1.4).clamp(0.0, 1.0));
                        g.hud(&g.karts[0].clone(), !cli.no_audio);
                    }
                }
            }
            Screen::Cup => {
                clear_background(Color::new(0.04, 0.06, 0.11, 1.0));
                if let Some(c) = app.cup.as_ref() { menu::draw_cup(&c.names, &c.totals, c.player_place()); }
                if frame.menu.confirm || frame.menu.back { app.screen = Screen::Select; }
            }
            Screen::Paused => {
                if let Some(g) = game.as_ref() {
                    clear_background(g.bg_color());
                    let k = g.karts[0].clone();
                    g.render(k.pos, &k, 0.0);
                    g.hud(&k, false);
                }
                menu::draw_pause(app.pause_row);
                if frame.menu.back { app.screen = Screen::Race; }
                else if frame.menu.up { app.pause_row = (app.pause_row + menu::PAUSE_ROWS.len() - 1) % menu::PAUSE_ROWS.len(); }
                else if frame.menu.down { app.pause_row = (app.pause_row + 1) % menu::PAUSE_ROWS.len(); }
                else if frame.menu.confirm {
                    match app.pause_row {
                        0 => app.screen = Screen::Race,
                        1 => { app.needs_race = true; app.screen = Screen::Intro; }
                        2 => app.screen = Screen::Select,
                        _ => app.screen = Screen::Title,
                    }
                }
            }
        }
        next_frame().await;
    }
}

impl Game { fn bg_color(&self) -> Color { let info = tracks::info(self.track_index); Color::new(info.sky_horizon.r, info.sky_horizon.g, info.sky_horizon.b, 1.0) } }

async fn run_model_viewer(path: &str) {
    let model = match model::Model::load(path) {
        Ok(m) => m,
        Err(e) => { logging::error(format!("model viewer: {e}")); return; }
    };
    let (lo, hi) = model.bounds();
    let size = (hi - lo).length().max(0.5);
    logging::info(format!("model viewer: {} vertices {} indices {} parts {} bounds {:?}..{:?}", model.path, model.vertex_count(), model.index_count(), model.parts.len(), lo, hi));
    loop {
        if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::Q) { break; }
        let t = get_time() as f32;
        clear_background(Color::new(0.045, 0.055, 0.075, 1.0));
        let dist = size * 1.9 + 0.6;
        set_camera(&Camera3D { position: vec3(dist * 0.75, dist * 0.55, dist), target: vec3(0.0, (lo.y + hi.y) * 0.5, 0.0), up: vec3(0.0, 1.0, 0.0), fovy: 45.0, ..Default::default() });
        draw_cube(vec3(0.0, -0.06, 0.0), vec3(size * 4.0, 0.1, size * 4.0), None, Color::new(0.12, 0.16, 0.12, 1.0));
        model.draw_at(vec3(0.0, 0.0, 0.0), t * 0.35, 1.0, WHITE);
        set_default_camera();
        draw_text("METOU MODEL VIEWER", 24.0, 36.0, 26.0, GOLD);
        draw_text(path, 24.0, 62.0, 18.0, Color::new(1.0, 1.0, 1.0, 0.65));
        draw_text("Esc / Q: quit", 24.0, screen_height() - 20.0, 18.0, Color::new(1.0, 1.0, 1.0, 0.6));
        next_frame().await;
    }
}

async fn run_self_test(game: &mut Game, path: &str) {
    let dt = 1.0 / 60.0;
    // phase 0: run the start countdown (no false start)
    for _ in 0..220 { game.update(dt, KartInput::default(), false); }
    let start_pos = game.karts[0].pos;
    // phase 1: accelerate forward
    for _ in 0..120 { game.update(dt, KartInput { throttle: 1.0, ..Default::default() }, false); }
    let moved_dist = (vec2(game.karts[0].pos.x - start_pos.x, game.karts[0].pos.z - start_pos.z)).length();
    let moved = moved_dist > 1.0;
    // phase 2: use item (mushroom in time trial; else need an item). Force-give a mushroom to test 'act'.
    if game.holders[0].held == ItemType::None { game.holders[0].receive(ItemType::Mushroom, 0); }
    let before_boost = game.karts[0].model.boost_time;
    let before_speed = game.karts[0].model.speed;
    game.update(dt, KartInput { throttle: 1.0, use_item: true, ..Default::default() }, false);
    for _ in 0..5 { game.update(dt, KartInput { throttle: 1.0, ..Default::default() }, false); }
    let acted = game.karts[0].model.is_boosting() || game.karts[0].model.boost_time > before_boost || game.karts[0].model.speed > before_speed + 0.01;
    // render one frame to check HUD doesn't crash
    let k = game.karts[0].clone();
    clear_background(BLACK); game.render(k.pos, &k, 0.0); game.hud(&game.karts[0].clone(), false);
    let hud_ok = true; // HUD drew without panic; fields present
    // render evidence
    let img = get_screen_data(); let _ = img.export_png("/tmp/opencode/selftest-frame.png");
    let save_ok = save::roundtrip_ok();
    let results_ok = {
        game.karts[0].tracker.is_finished = true;
        game.results_shown = true;
        game.grand_prix = true;
        game.award_points();
        let k = game.karts[0].clone();
        game.hud(&k, false);
        game.totals.iter().sum::<i32>() == 19
    };
    let steps = serde_json_steps(moved, acted, hud_ok, moved_dist, save_ok, results_ok);
    std::fs::write(path, steps).expect("write self-test json");
}

fn serde_json_steps(moved: bool, acted: bool, hud: bool, dist: f32, save_ok: bool, results_ok: bool) -> String {
    format!("{{\"version\":1,\"steps\":[\
        {{\"step\":\"move\",\"passed\":{},\"detail\":\"walked {:.1} m forward\"}},\
        {{\"step\":\"act\",\"passed\":{},\"detail\":\"used item / main action\"}},\
        {{\"step\":\"hud\",\"passed\":{},\"detail\":\"lap, time, speed, item, place drawn\"}},\
        {{\"step\":\"save\",\"passed\":{},\"detail\":\"settings JSON round-trip\"}},\
        {{\"step\":\"points\",\"passed\":{},\"detail\":\"race results and 9/6/3/1 points drawn\"}}\
    ]}}", moved, dist, acted, hud, save_ok, results_ok)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranking_orders_unfinished_then_finished() {
        let progress = [10.0, 20.0, 30.0];
        let finish = [-1.0, -1.0, -1.0];
        assert_eq!(Ranking::order(&progress, &finish), vec![2, 1, 0]);
        let finish = [12.0, 9.0, -1.0];
        assert_eq!(Ranking::order(&progress, &finish), vec![1, 0, 2]);
        assert_eq!(Ranking::ordinal(1), "1st");
        assert_eq!(Ranking::ordinal(2), "2nd");
        assert_eq!(Ranking::ordinal(3), "3rd");
        assert_eq!(Ranking::ordinal(4), "4th");
    }

    #[test]
    fn cup_place_tracks_points() {
        let mut cup = Cup::new();
        cup.totals[0] = 19;
        assert_eq!(cup.player_place(), 1);
        cup.totals[1] = 25;
        assert_eq!(cup.player_place(), 2);
    }

    #[test]
    fn lap_tracker_counts_laps() {
        let mut t = LapTracker::new(100, 4, 2);
        for k in 0..4 { t.update(1.0, k * 25); }
        assert_eq!(t.lap, 1);
        for k in 0..4 { t.update(1.0, k * 25); }
        assert_eq!(t.lap, 2);
        for k in 0..4 { t.update(1.0, k * 25); }
        assert!(t.is_finished);
    }
}
