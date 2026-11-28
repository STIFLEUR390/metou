// Item system, ported from GoKart's items.gd + item_holder.gd + item_manager.gd + item_projectile.gd + item_box.gd.
use macroquad::prelude::*;

pub const MUSHROOM_BOOST_TIME: f32 = 1.5;
pub const KART_RADIUS: f32 = 1.1;
pub const STAR_HIT_RADIUS: f32 = 2.2;
pub const PAD_BOOST_LEVEL: i32 = 1;

// item_projectile.gd
pub const SHELL_SPEED: f32 = 55.0;
pub const SHELL_LIFE: f32 = 10.0;
pub const SHELL_MAX_BOUNCES: i32 = 6;
pub const RED_SHELL_SPEED: f32 = 50.0;
pub const RED_TURN_RATE: f32 = 3.5;
pub const RED_LOCK_RANGE: f32 = 28.0;
pub const RED_LOOKAHEAD: usize = 5;
pub const BLUE_SPEED: f32 = 75.0;
pub const BLUE_LIFE: f32 = 30.0;
pub const BLUE_TURN_RATE: f32 = 6.0;
pub const BLUE_LOCK_RANGE: f32 = 40.0;
pub const BLUE_LOOKAHEAD: usize = 8;
pub const BLUE_BLAST_RADIUS: f32 = 7.0;
pub const BLUE_HEIGHT: f32 = 1.6;
pub const OWNER_GRACE: f32 = 0.6;
pub const SHIELD_RADIUS: f32 = 0.9;
pub const ORBIT_RADIUS: f32 = 1.5;
pub const ORBIT_SHIELD: f32 = 1.9;
pub const TOSS_SPEED: f32 = 16.0;
pub const TOSS_UP: f32 = 6.0;
pub const TOSS_GRAVITY: f32 = 16.0;
pub const TOSS_OWNER_GRACE: f32 = 2.5;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ItemType {
    None = 0, Mushroom, Banana, Shell, RedShell, Star, Lightning, TripleShell, BlueShell, TripleMushroom, GoldenMushroom, FakeItemBox, BananaBunch, Boo, TripleRedShell,
}
impl ItemType {
    pub fn from_i(i: i32) -> ItemType {
        use ItemType::*;
        [None, Mushroom, Banana, Shell, RedShell, Star, Lightning, TripleShell, BlueShell, TripleMushroom, GoldenMushroom, FakeItemBox, BananaBunch, Boo, TripleRedShell][(i.max(0) as usize) % 15]
    }
    pub fn to_i(self) -> i32 { self as i32 }
}
pub const NAMES: [&str; 15] = ["", "MUSHROOM", "BANANA", "GREEN SHELL", "RED SHELL", "STAR", "LIGHTNING", "TRIPLE SHELLS", "BLUE SHELL", "TRIPLE MUSHROOMS", "GOLDEN MUSHROOM", "FAKE ITEM BOX", "BANANA BUNCH", "BOO", "TRIPLE RED SHELLS"];
pub const GOLDEN_DURATION: f32 = 7.5;
pub const TRIPLE_CHARGES: i32 = 3;
pub const BUNCH_CHARGES: i32 = 5;

pub fn name_of(t: ItemType) -> &'static str { NAMES[t.to_i() as usize] }
pub fn is_mushroom(t: ItemType) -> bool { matches!(t, ItemType::Mushroom | ItemType::TripleMushroom | ItemType::GoldenMushroom) }
pub fn is_triple(t: ItemType) -> bool { matches!(t, ItemType::TripleShell | ItemType::TripleRedShell | ItemType::TripleMushroom) }
pub fn is_orbiting(t: ItemType) -> bool { matches!(t, ItemType::TripleShell | ItemType::TripleRedShell) }
pub fn charges_for(t: ItemType) -> i32 {
    if is_triple(t) { TRIPLE_CHARGES } else if t == ItemType::BananaBunch { BUNCH_CHARGES } else { 0 }
}
pub fn is_dropped(t: ItemType) -> bool { matches!(t, ItemType::Banana | ItemType::FakeItemBox) }
pub fn can_reverse(t: ItemType) -> bool { matches!(t, ItemType::Shell | ItemType::RedShell) || is_dropped(t) }
pub fn is_blockable_shell(t: ItemType) -> bool { matches!(t, ItemType::Shell | ItemType::RedShell) }

const BATTLE_EXCLUDED: [ItemType; 4] = [ItemType::BlueShell, ItemType::Lightning, ItemType::GoldenMushroom, ItemType::TripleMushroom];

// weights
fn base_weights(t: ItemType) -> f32 {
    use ItemType::*;
    match t {
        Mushroom => 5.0, Banana => 3.0, Shell => 3.0, RedShell => 2.5, Star => 1.5, Lightning => 1.0, TripleShell => 2.0, BlueShell => 1.0,
        TripleMushroom => 2.0, GoldenMushroom => 1.0, FakeItemBox => 2.0, BananaBunch => 1.5, Boo => 1.0, TripleRedShell => 1.5, None => 0.0,
    }
}
const ORDER: [ItemType; 14] = [
    ItemType::Mushroom, ItemType::Banana, ItemType::Shell, ItemType::RedShell, ItemType::Star, ItemType::Lightning, ItemType::TripleShell, ItemType::BlueShell,
    ItemType::TripleMushroom, ItemType::GoldenMushroom, ItemType::FakeItemBox, ItemType::BananaBunch, ItemType::Boo, ItemType::TripleRedShell,
];
pub fn roll(r: f32, rank: usize, racers: usize, battle: bool) -> ItemType {
    // rank: 0 = leader. mult adjusted by f = (rank-1)/(racers-1)
    let mut total = 0.0;
    let mut entries: Vec<(ItemType, f32)> = Vec::new();
    let f = if rank == 0 || racers < 2 { 0.0 } else { ((rank - 1) as f32 / (racers - 1) as f32).clamp(0.0, 1.0) };
    let scale = |t: ItemType, m: f32| base_weights(t) * if rank == 0 || racers < 2 { 1.0 } else { m };
    for t in ORDER {
        let w = if rank == 0 || racers < 2 { base_weights(t) } else {
            use ItemType::*;
            let m = match t {
                Mushroom => 0.6 + 0.8 * f, Banana => 2.0 - 1.6 * f, Shell => 2.0 - 1.4 * f, TripleShell => 1.6 - 0.8 * f, RedShell => 0.6 + 1.0 * f,
                Star => 0.2 + 2.0 * f, Lightning => if rank == 1 { 0.0 } else { 2.0 * f }, BlueShell => if rank == 1 { 0.0 } else { 2.5 * f },
                TripleMushroom => 0.4 + 1.2 * f, GoldenMushroom => if rank == 1 { 0.0 } else { 2.5 * f }, FakeItemBox => 2.2 - 2.0 * f, BananaBunch => 1.6 - 1.2 * f,
                Boo => if rank == 1 { 0.0 } else { 0.5 + 1.5 * f }, TripleRedShell => if rank == 1 { 0.0 } else { 0.6 + 1.4 * f }, None => 1.0,
            };
            scale(t, m)
        };
        let w = if battle && BATTLE_EXCLUDED.contains(&t) { 0.0 } else { w };
        if w > 0.0 { total += w; entries.push((t, w)); }
    }
    let mut acc = 0.0;
    let mut last = ItemType::Mushroom;
    for (t, w) in &entries { last = *t; acc += w / total; if r < acc { return *t; } }
    last
}

// item_holder.gd
pub struct ItemHolder {
    pub held: ItemType, pub roulette_time: f32, pub roulette_duration: f32, pub rank: usize, pub racers: usize, pub charges: i32,
    pub golden_time: f32, pub locked: bool, pub battle: bool, pub rng_state: u64,
}
impl ItemHolder {
    pub fn new(seed: u64) -> Self { ItemHolder { held: ItemType::None, roulette_time: 0.0, roulette_duration: 1.5, rank: 0, racers: 0, charges: 0, golden_time: 0.0, locked: false, battle: false, rng_state: seed.wrapping_add(0x9E3779B97F4A7C15) } }
    pub fn randf(&mut self) -> f32 { // xorshift
        let mut x = self.rng_state; x ^= x << 13; x ^= x >> 7; x ^= x << 17; self.rng_state = x; ((x >> 11) as f64 / (1u64 << 53) as f64) as f32
    }
    pub fn is_rolling(&self) -> bool { self.roulette_time > 0.0 }
    pub fn is_golden_active(&self) -> bool { self.golden_time > 0.0 }
    pub fn pickup(&mut self, at_rank: usize, field_size: usize) -> bool {
        if self.held != ItemType::None || self.is_rolling() || self.locked { return false; }
        self.rank = at_rank; self.racers = field_size; self.roulette_time = self.roulette_duration; true
    }
    pub fn update(&mut self, delta: f32, out_ready: &mut bool) {
        if self.golden_time > 0.0 { self.golden_time -= delta; if self.golden_time <= 0.0 { self.golden_time = 0.0; if self.held == ItemType::GoldenMushroom { self.held = ItemType::None; } } }
        if self.roulette_time > 0.0 { self.roulette_time -= delta; if self.roulette_time <= 0.0 { self.roulette_time = 0.0; self.held = roll(self.randf(), self.rank, self.racers, self.battle); self.charges = charges_for(self.held); *out_ready = true; } }
    }
    pub fn use_item(&mut self) -> ItemType {
        let t = self.held;
        if t == ItemType::GoldenMushroom { if self.golden_time <= 0.0 { self.golden_time = GOLDEN_DURATION; } return t; }
        if self.charges > 1 { self.charges -= 1; return t; }
        self.held = ItemType::None; self.charges = 0; t
    }
    pub fn clear(&mut self) { self.held = ItemType::None; self.charges = 0; self.golden_time = 0.0; self.roulette_time = 0.0; }
    pub fn receive(&mut self, item: ItemType, item_charges: i32) { self.locked = false; if item == ItemType::None || self.held != ItemType::None || self.is_rolling() { return; } self.held = item; self.charges = item_charges; self.golden_time = 0.0; }
    pub fn display_item(&self, time: f32) -> ItemType { if self.is_rolling() { ItemType::from_i(1 + ((time * 12.0) as i32) % 14) } else { self.held } }
}

// item box
pub const BOX_RADIUS: f32 = 1.6;
pub const BOX_COOLDOWN: f32 = 3.0;

// projectiles
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ProjKind { Banana, FakeItemBox, Shell, RedShell, BlueShell }

#[derive(Clone)]
pub struct Projectile {
    pub kind: ProjKind, pub pos: Vec3, pub vel: Vec3, pub radius: f32, pub age: f32, pub owner_id: i32, pub bounces: i32,
    pub alive: bool, pub target_id: i32, pub homing: bool, pub rest_y: f32, pub owner_grace: f32, pub hint: i32,
}
impl Projectile {
    pub fn make_banana(pos: Vec3, owner: i32) -> Projectile { Projectile { kind: ProjKind::Banana, pos, vel: Vec3::ZERO, radius: 0.8, age: 0.0, owner_id: owner, bounces: 0, alive: true, target_id: -1, homing: true, rest_y: pos.y, owner_grace: OWNER_GRACE, hint: -1 } }
    pub fn make_fake_box(pos: Vec3, owner: i32) -> Projectile { let mut p = Self::make_banana(pos, owner); p.kind = ProjKind::FakeItemBox; p.radius = 0.8; p }
    pub fn make_shell(pos: Vec3, heading: f32, owner: i32) -> Projectile {
        Projectile { kind: ProjKind::Shell, pos, vel: vec3(-heading.sin(), 0.0, -heading.cos()) * SHELL_SPEED, radius: 0.8, age: 0.0, owner_id: owner, bounces: 0, alive: true, target_id: -1, homing: true, rest_y: pos.y, owner_grace: OWNER_GRACE, hint: -1 }
    }
    pub fn make_red_shell(pos: Vec3, heading: f32, owner: i32, homing: bool) -> Projectile {
        Projectile { kind: ProjKind::RedShell, pos, vel: vec3(-heading.sin(), 0.0, -heading.cos()) * RED_SHELL_SPEED, radius: 0.8, age: 0.0, owner_id: owner, bounces: 0, alive: true, target_id: -1, homing, rest_y: pos.y, owner_grace: OWNER_GRACE, hint: -1 }
    }
    pub fn make_blue_shell(pos: Vec3, heading: f32, owner: i32, target: i32) -> Projectile {
        Projectile { kind: ProjKind::BlueShell, pos, vel: vec3(-heading.sin(), 0.0, -heading.cos()) * BLUE_SPEED, radius: 0.9, age: 0.0, owner_id: owner, bounces: 0, alive: true, target_id: target, homing: true, rest_y: pos.y, owner_grace: OWNER_GRACE, hint: -1 }
    }
    pub fn toss(&mut self, heading: f32, kart_speed: f32) {
        self.rest_y = self.pos.y; self.owner_grace = TOSS_OWNER_GRACE;
        self.vel = vec3(-heading.sin(), 0.0, -heading.cos()) * (kart_speed.max(0.0) + TOSS_SPEED) + vec3(0.0, TOSS_UP, 0.0);
    }
    pub fn is_shell(&self) -> bool { matches!(self.kind, ProjKind::Shell | ProjKind::RedShell | ProjKind::BlueShell) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn item_ids_cycle_and_charges() {
        assert_eq!(ItemType::from_i(0), ItemType::None);
        assert_eq!(ItemType::from_i(15), ItemType::None);
        assert_eq!(ItemType::from_i(1), ItemType::Mushroom);
        assert_eq!(charges_for(ItemType::TripleShell), TRIPLE_CHARGES);
        assert_eq!(charges_for(ItemType::BananaBunch), BUNCH_CHARGES);
    }

    #[test]
    fn roll_stays_in_range() {
        for i in 0..100 {
            let t = roll((i as f32) / 100.0, 1 + i % 8, 8, false);
            assert!(t != ItemType::None);
        }
    }
}
