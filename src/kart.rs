// Kart physics, ported from GoKart's kart_physics.gd + kart.gd + kart_weight.gd.
use macroquad::prelude::*;

pub const ICE_GRIP: f32 = 0.45;
pub const MAX_SLIDE: f32 = 0.8;
pub const ICE_SETTLE: f32 = 1.5;
pub const TARMAC_SETTLE: f32 = 8.0;
pub const SLIDE_SPEED: f32 = 12.0;
pub const AIR_STEER: f32 = 0.25;
pub const TOGGLE_STEER: f32 = 0.3;

pub const SHRUNK_SCALE: f32 = 0.5;
pub const GHOST_ALPHA: f32 = 0.35;
pub const DRIFT_HOP: f32 = 4.0;
pub const AIR_PITCH: f32 = 0.6;
pub const PITCH_RATE: f32 = 8.0;
pub const OFFROAD_SCALE: f32 = 0.5;
pub const PAD_BOOST_TIME: f32 = 1.2;

// kart_weight.gd
pub const LIGHT: usize = 0;
pub const MEDIUM: usize = 1;
pub const HEAVY: usize = 2;
pub struct WeightInfo { pub name: &'static str, pub blurb: &'static str, pub speed: f32, pub accel: f32, pub mass: f32, pub size: f32 }
pub const CLASSES: [WeightInfo; 3] = [
    WeightInfo { name: "Light", blurb: "quick off the line, bumped easily", speed: 0.97, accel: 1.18, mass: 0.8, size: 0.9 },
    WeightInfo { name: "Medium", blurb: "balanced", speed: 1.0, accel: 1.0, mass: 1.0, size: 1.0 },
    WeightInfo { name: "Heavy", blurb: "top speed, shoves others aside", speed: 1.03, accel: 0.85, mass: 1.3, size: 1.1 },
];
pub const BUMP_BASE: f32 = 3.0;
pub const BUMP_CLOSING_SHARE: f32 = 0.3;
pub const BUMP_MAX: f32 = 14.0;
pub const BUMP_COOLDOWN: f32 = 0.35;
pub const PUSH_DECAY: f32 = 14.0;
pub fn shove(my_mass: f32, other_mass: f32, closing_speed: f32) -> f32 {
    let base = BUMP_BASE + BUMP_CLOSING_SHARE * closing_speed.max(0.0);
    let ratio = other_mass / my_mass.max(0.01);
    (base * ratio * ratio).min(BUMP_MAX)
}
pub fn speed_keep(my_mass: f32, other_mass: f32) -> f32 { (0.85 * my_mass / other_mass.max(0.01)).clamp(0.6, 1.0) }

#[derive(Clone)]
pub struct KartPhysics {
    pub max_speed: f32, pub reverse_max_speed: f32, pub acceleration: f32, pub brake_force: f32,
    pub friction: f32, pub turn_rate: f32, pub high_speed_turn_scale: f32, pub min_drift_speed: f32,
    pub drift_charge_thresholds: [f32; 2], pub boost_durations: [f32; 2],
    pub boost_speed_factor: f32, pub boost_acceleration: f32, pub surface_scale: f32,
    pub speed: f32, pub drifting: bool, pub drift_direction: i32, pub drift_charge: f32, pub drift_level: i32,
    pub drift_outward: bool, pub boost_time: f32, pub boost_level: i32, pub boost_from_drift: bool,
    pub spin_duration: f32, pub hit_immunity_time: f32, pub spin_time: f32, pub immunity_time: f32,
    pub star_duration: f32, pub star_speed_factor: f32, pub star_time: f32,
    pub shrink_duration: f32, pub shrink_speed_factor: f32, pub shrink_time: f32,
    pub ghost_duration: f32, pub ghost_time: f32, pub stall_duration: f32, pub stall_time: f32,
    pub draft_charge_time: f32, pub draft_boost_duration: f32, pub draft_speed_factor: f32, pub draft_time: f32, pub draft_boost_time: f32,
    pub grip: f32, pub slide: f32, pub airborne: bool,
    // event flags (consumed each frame)
    pub ev_drift_started: i32, pub ev_drift_level_changed: i32, pub ev_boost_started: i32, pub ev_boost_ended: bool,
    pub ev_spin_started: bool, pub ev_spin_ended: bool, pub ev_star_started: bool, pub ev_star_ended: bool,
    pub ev_shrink_started: bool, pub ev_shrink_ended: bool, pub ev_ghost_started: bool, pub ev_ghost_ended: bool,
    pub ev_stall_started: bool, pub ev_stall_ended: bool, pub ev_draft_started: bool, pub ev_draft_ended: bool,
}

impl Default for KartPhysics {
    fn default() -> Self {
        KartPhysics {
            max_speed: 30.0, reverse_max_speed: 10.0, acceleration: 16.0, brake_force: 40.0, friction: 8.0,
            turn_rate: 2.3, high_speed_turn_scale: 0.75, min_drift_speed: 10.0,
            drift_charge_thresholds: [1.0, 2.0], boost_durations: [0.0, 1.3],
            boost_speed_factor: 1.4, boost_acceleration: 45.0, surface_scale: 1.0,
            speed: 0.0, drifting: false, drift_direction: 0, drift_charge: 0.0, drift_level: 0, drift_outward: false,
            boost_time: 0.0, boost_level: 0, boost_from_drift: false,
            spin_duration: 1.2, hit_immunity_time: 1.5, spin_time: 0.0, immunity_time: 0.0,
            star_duration: 7.0, star_speed_factor: 1.2, star_time: 0.0,
            shrink_duration: 7.0, shrink_speed_factor: 0.7, shrink_time: 0.0,
            ghost_duration: 5.0, ghost_time: 0.0, stall_duration: 1.5, stall_time: 0.0,
            draft_charge_time: 2.0, draft_boost_duration: 1.5, draft_speed_factor: 1.15, draft_time: 0.0, draft_boost_time: 0.0,
            grip: 1.0, slide: 0.0, airborne: false,
            ev_drift_started: 0, ev_drift_level_changed: -99, ev_boost_started: 0, ev_boost_ended: false,
            ev_spin_started: false, ev_spin_ended: false, ev_star_started: false, ev_star_ended: false,
            ev_shrink_started: false, ev_shrink_ended: false, ev_ghost_started: false, ev_ghost_ended: false,
            ev_stall_started: false, ev_stall_ended: false, ev_draft_started: false, ev_draft_ended: false,
        }
    }
}

impl KartPhysics {
    pub fn is_boosting(&self) -> bool { self.boost_time > 0.0 }
    pub fn is_drafting(&self) -> bool { self.draft_time > 0.0 }
    pub fn is_draft_boosting(&self) -> bool { self.draft_boost_time > 0.0 }
    pub fn is_stalled(&self) -> bool { self.stall_time > 0.0 }
    pub fn is_star(&self) -> bool { self.star_time > 0.0 }
    pub fn is_shrunk(&self) -> bool { self.shrink_time > 0.0 }
    pub fn is_ghost(&self) -> bool { self.ghost_time > 0.0 }
    pub fn is_spinning(&self) -> bool { self.spin_time > 0.0 }
    pub fn spin_progress(&self) -> f32 { if self.is_spinning() { 1.0 - self.spin_time / self.spin_duration } else { 0.0 } }
    pub fn travel_offset(&self) -> f32 { self.slide }

    pub fn current_max_speed(&self) -> f32 {
        if self.is_boosting() { return self.max_speed * self.boost_speed_factor; }
        if self.is_star() { return self.max_speed * self.star_speed_factor; }
        if self.is_draft_boosting() { return self.max_speed * self.draft_speed_factor * self.surface_scale; }
        if self.is_shrunk() { return self.max_speed * self.shrink_speed_factor * self.surface_scale; }
        self.max_speed * self.surface_scale
    }

    pub fn apply_engine_class(&mut self, speed_scale: f32, accel_scale: f32) {
        self.max_speed *= speed_scale; self.reverse_max_speed *= speed_scale;
        self.acceleration *= accel_scale; self.boost_acceleration *= accel_scale;
    }
    pub fn apply_weight_class(&mut self, speed_scale: f32, accel_scale: f32) { self.apply_engine_class(speed_scale, accel_scale); }

    pub fn apply_boost(&mut self, duration: f32, level: i32, from_drift: bool) {
        let was = self.is_boosting();
        self.boost_time = self.boost_time.max(duration);
        self.boost_level = self.boost_level.max(level);
        if from_drift || !was { self.boost_from_drift = from_drift; }
        if !was || from_drift { self.ev_boost_started = self.boost_level; }
    }
    pub fn apply_star(&mut self, duration: f32) {
        let was = self.is_star(); self.star_time = self.star_time.max(if duration < 0.0 { self.star_duration } else { duration });
        if !was { self.ev_star_started = true; }
    }
    pub fn apply_ghost(&mut self, duration: f32) {
        let was = self.is_ghost(); self.ghost_time = self.ghost_time.max(if duration < 0.0 { self.ghost_duration } else { duration });
        if !was { self.ev_ghost_started = true; }
    }
    pub fn apply_shrink(&mut self, duration: f32) -> bool {
        if self.is_star() || self.is_ghost() { return false; }
        let was = self.is_shrunk(); self.shrink_time = self.shrink_time.max(if duration < 0.0 { self.shrink_duration } else { duration });
        if !was { self.ev_shrink_started = true; } true
    }
    pub fn stall(&mut self, duration: f32) {
        let was = self.is_stalled(); self.stall_time = self.stall_time.max(if duration < 0.0 { self.stall_duration } else { duration });
        self.speed = 0.0; if !was { self.ev_stall_started = true; }
    }
    pub fn spin_out(&mut self) -> bool {
        if self.is_spinning() || self.immunity_time > 0.0 || self.is_star() || self.is_ghost() { return false; }
        self.spin_time = self.spin_duration; self.boost_time = 0.0; self.boost_level = 0; self.boost_from_drift = false;
        self.end_draft(); self.speed *= 0.5;
        if self.drifting { self.drifting = false; self.drift_direction = 0; self.drift_charge = 0.0; if self.drift_level != 0 { self.drift_level = 0; self.ev_drift_level_changed = 0; } }
        self.ev_spin_started = true; true
    }
    pub fn stop(&mut self) {
        self.speed = 0.0; self.slide = 0.0;
        if self.boost_time > 0.0 { self.boost_time = 0.0; self.boost_level = 0; self.boost_from_drift = false; self.ev_boost_ended = true; }
        self.end_draft(); self.drifting = false; self.drift_direction = 0; self.drift_charge = 0.0;
        if self.drift_level != 0 { self.drift_level = 0; self.ev_drift_level_changed = 0; }
    }
    fn end_draft(&mut self) { self.draft_time = 0.0; if self.draft_boost_time > 0.0 { self.draft_boost_time = 0.0; self.ev_draft_ended = true; } }
    pub fn update_draft(&mut self, delta: f32, in_wake: bool) -> bool {
        if !in_wake || self.is_spinning() || self.is_stalled() { self.draft_time = 0.0; return false; }
        self.draft_time += delta;
        if self.draft_time < self.draft_charge_time { return false; }
        self.draft_time = 0.0; let was = self.is_draft_boosting(); self.draft_boost_time = self.draft_boost_duration;
        if !was { self.ev_draft_started = true; } true
    }

    fn update_level(&mut self) {
        let mut lvl = 0;
        for i in 0..self.drift_charge_thresholds.len() { if self.drift_charge >= self.drift_charge_thresholds[i] { lvl = i as i32 + 1; } }
        if lvl != self.drift_level { self.drift_level = lvl; self.ev_drift_level_changed = lvl; }
    }
    fn start_drift(&mut self, steer: f32) {
        self.drifting = true; self.drift_direction = if steer > 0.0 { 1 } else { -1 }; self.drift_charge = 0.0; self.drift_level = 0; self.drift_outward = false;
        self.ev_drift_started = self.drift_direction;
    }
    fn end_drift(&mut self) {
        if self.drift_level > 0 && self.boost_durations[(self.drift_level - 1) as usize] > 0.0 {
            let d = self.boost_durations[(self.drift_level - 1) as usize]; let l = self.drift_level;
            self.apply_boost(d, l, true);
        }
        self.drifting = false; self.drift_direction = 0; self.drift_charge = 0.0;
        if self.drift_level != 0 { self.drift_level = 0; self.ev_drift_level_changed = 0; }
    }

    pub fn smooth_steer(current: f32, target: f32, delta: f32) -> f32 {
        let mut rate = 7.0;
        if target.abs() < 0.01 { rate = 10.0; }
        else if target.signum() != current.signum() && current.abs() > 0.01 { rate = 14.0; }
        move_toward(current, target, rate * delta)
    }

    pub fn step(&mut self, delta: f32, mut throttle: f32, mut brake: f32, mut steer: f32, drift_held: bool) -> f32 {
        if self.boost_time > 0.0 { self.boost_time -= delta; if self.boost_time <= 0.0 { self.boost_time = 0.0; self.boost_level = 0; self.boost_from_drift = false; self.ev_boost_ended = true; } }
        if self.draft_boost_time > 0.0 { self.draft_boost_time -= delta; if self.draft_boost_time <= 0.0 { self.draft_boost_time = 0.0; self.ev_draft_ended = true; } }
        if self.star_time > 0.0 { self.star_time -= delta; if self.star_time <= 0.0 { self.star_time = 0.0; self.ev_star_ended = true; } }
        if self.shrink_time > 0.0 { self.shrink_time -= delta; if self.shrink_time <= 0.0 { self.shrink_time = 0.0; self.ev_shrink_ended = true; } }
        if self.ghost_time > 0.0 { self.ghost_time -= delta; if self.ghost_time <= 0.0 { self.ghost_time = 0.0; self.ev_ghost_ended = true; } }
        if self.immunity_time > 0.0 { self.immunity_time = (self.immunity_time - delta).max(0.0); }
        if self.spin_time > 0.0 {
            self.spin_time -= delta; self.speed = move_toward(self.speed, 0.0, self.friction * 3.0 * delta);
            if self.spin_time <= 0.0 { self.spin_time = 0.0; self.immunity_time = self.hit_immunity_time; self.ev_spin_ended = true; }
            return 0.0;
        }
        if self.stall_time > 0.0 {
            self.stall_time -= delta; self.speed = 0.0;
            if self.stall_time <= 0.0 { self.stall_time = 0.0; self.ev_stall_ended = true; }
            return 0.0;
        }
        if self.airborne { throttle = 0.0; brake = 0.0; steer *= AIR_STEER; }

        if drift_held && !self.drifting && self.speed >= self.min_drift_speed && steer.abs() > 0.3 { self.start_drift(steer); }
        else if self.drifting && (!drift_held || self.speed < self.min_drift_speed * 0.5) { self.end_drift(); }

        let top = self.current_max_speed();
        if throttle > 0.0 {
            let a = if self.is_boosting() || self.is_draft_boosting() { self.boost_acceleration } else { self.acceleration };
            self.speed = if self.speed < top { (self.speed + a * throttle * delta).min(top) } else { (self.speed - self.friction * delta).max(top) };
        } else if brake > 0.0 {
            if self.speed > 0.0 { self.speed = (self.speed - self.brake_force * self.grip * brake * delta).max(0.0); }
            else { self.speed = (self.speed - self.acceleration * brake * delta).max(-self.reverse_max_speed); }
        } else if !self.airborne { self.speed = move_toward(self.speed, 0.0, self.friction * self.grip * delta); }
        if self.speed > top { self.speed = (self.speed - self.friction * delta).max(top); }

        let mut yaw = 0.0;
        let mut speed_factor = (self.speed.abs() / 4.0).clamp(0.0, 1.0);
        if throttle > 0.0 || brake > 0.0 { speed_factor = speed_factor.max(0.45); }
        let dir_sign = if self.speed != 0.0 { self.speed.signum() } else { 1.0 };
        if self.drifting {
            let arc = 0.9 + 0.5 * steer * self.drift_direction as f32;
            yaw = -(self.drift_direction as f32) * self.turn_rate * arc * delta;
            let inward = steer * self.drift_direction as f32;
            if inward < -TOGGLE_STEER { self.drift_outward = true; }
            else if inward > TOGGLE_STEER && self.drift_outward {
                self.drift_outward = false;
                if self.drift_charge < self.drift_charge_thresholds[self.drift_charge_thresholds.len() - 1] { self.drift_charge += 1.0; self.update_level(); }
            }
        } else {
            let stability = lerp(1.0, self.high_speed_turn_scale, (self.speed.abs() / self.max_speed).clamp(0.0, 1.0));
            yaw = -steer * self.turn_rate * stability * speed_factor * dir_sign * delta;
        }
        if self.grip < 1.0 {
            self.slide = (self.slide - yaw * (1.0 - self.grip) * (self.speed.abs() / SLIDE_SPEED).clamp(0.0, 1.0)).clamp(-MAX_SLIDE, MAX_SLIDE);
            self.slide *= (-ICE_SETTLE * delta).exp();
        } else { self.slide = move_toward(self.slide, 0.0, TARMAC_SETTLE * delta); }
        yaw
    }
}

pub fn move_toward(current: f32, target: f32, max_delta: f32) -> f32 {
    if (target - current).abs() <= max_delta { target } else { current + (target - current).signum() * max_delta }
}
pub fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }

pub struct KartWeight;
impl KartWeight {
    pub fn info(i: usize) -> &'static WeightInfo { &CLASSES[i % CLASSES.len()] }
}

// ---- engine classes (track_library.gd) ----
pub struct EngineClass { pub name: &'static str, pub speed: f32, pub accel: f32, pub mirror: bool }
pub const ENGINE_CLASSES: [EngineClass; 4] = [
    EngineClass { name: "50cc", speed: 0.75, accel: 0.8, mirror: false },
    EngineClass { name: "100cc", speed: 0.88, accel: 0.9, mirror: false },
    EngineClass { name: "150cc", speed: 1.0, accel: 1.0, mirror: false },
    EngineClass { name: "Extra", speed: 1.0, accel: 1.0, mirror: true },
];
pub const LAP_OPTIONS: [u32; 5] = [1, 2, 3, 5, 7];
pub struct Difficulty { pub name: &'static str, pub speed: f32, pub start_boost: f32, pub rubber_band: f32 }
pub const DIFFICULTIES: [Difficulty; 3] = [
    Difficulty { name: "Easy", speed: 0.72, start_boost: 0.0, rubber_band: 0.08 },
    Difficulty { name: "Medium", speed: 0.85, start_boost: 0.5, rubber_band: 0.14 },
    Difficulty { name: "Hard", speed: 1.0, start_boost: 1.0, rubber_band: 0.2 },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boost_changes_top_speed_and_expires() {
        let mut p = KartPhysics::default();
        let base = p.current_max_speed();
        p.apply_boost(0.1, 1, false);
        assert!(p.current_max_speed() > base);
        p.step(0.2, 1.0, 0.0, 0.0, false);
        assert!(!p.is_boosting());
    }

    #[test]
    fn offroad_scales_top_speed() {
        let mut p = KartPhysics::default();
        p.surface_scale = OFFROAD_SCALE;
        assert!(p.current_max_speed() < p.max_speed);
    }
}
