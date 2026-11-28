// Keyboard + gamepad input, with persisted primary bindings.
use gilrs::{Axis, Button, Gilrs};
use macroquad::prelude::*;
use std::collections::HashSet;

use crate::KartInput;
use crate::save::KeyMap;

pub const ACTIONS: [&str; 7] = ["Accelerate", "Brake", "Steer left", "Steer right", "Drift", "Item", "Item backwards"];

#[derive(Clone, Debug)]
pub struct Controls {
    pub accelerate: KeyCode,
    pub brake: KeyCode,
    pub left: KeyCode,
    pub right: KeyCode,
    pub drift: KeyCode,
    pub item: KeyCode,
    pub item_alt: KeyCode,
}

impl Default for Controls {
    fn default() -> Self {
        Controls { accelerate: KeyCode::W, brake: KeyCode::S, left: KeyCode::A, right: KeyCode::D, drift: KeyCode::Space, item: KeyCode::E, item_alt: KeyCode::Q }
    }
}

impl Controls {
    pub fn from_keymap(map: &KeyMap) -> Self {
        let d = Controls::default();
        Controls {
            accelerate: parse_key(&map.accelerate, d.accelerate),
            brake: parse_key(&map.brake, d.brake),
            left: parse_key(&map.left, d.left),
            right: parse_key(&map.right, d.right),
            drift: parse_key(&map.drift, d.drift),
            item: parse_key(&map.item, d.item),
            item_alt: parse_key(&map.item_alt, d.item_alt),
        }
    }

    pub fn keymap(&self) -> KeyMap {
        KeyMap {
            accelerate: key_name(self.accelerate), brake: key_name(self.brake),
            left: key_name(self.left), right: key_name(self.right),
            drift: key_name(self.drift), item: key_name(self.item), item_alt: key_name(self.item_alt),
        }
    }

    pub fn get(&self, action: usize) -> KeyCode {
        match action {
            0 => self.accelerate, 1 => self.brake, 2 => self.left, 3 => self.right,
            4 => self.drift, 5 => self.item, _ => self.item_alt,
        }
    }

    pub fn set(&mut self, action: usize, key: KeyCode) {
        match action {
            0 => self.accelerate = key, 1 => self.brake = key, 2 => self.left = key,
            3 => self.right = key, 4 => self.drift = key, 5 => self.item = key, _ => self.item_alt = key,
        }
    }
}

pub fn key_name(key: KeyCode) -> String { format!("{key:?}") }

pub fn parse_key(name: &str, fallback: KeyCode) -> KeyCode {
    match name {
        "A" => KeyCode::A, "B" => KeyCode::B, "C" => KeyCode::C, "D" => KeyCode::D, "E" => KeyCode::E,
        "F" => KeyCode::F, "G" => KeyCode::G, "H" => KeyCode::H, "I" => KeyCode::I, "J" => KeyCode::J,
        "K" => KeyCode::K, "L" => KeyCode::L, "M" => KeyCode::M, "N" => KeyCode::N, "O" => KeyCode::O,
        "P" => KeyCode::P, "Q" => KeyCode::Q, "R" => KeyCode::R, "S" => KeyCode::S, "T" => KeyCode::T,
        "U" => KeyCode::U, "V" => KeyCode::V, "W" => KeyCode::W, "X" => KeyCode::X, "Y" => KeyCode::Y,
        "Z" => KeyCode::Z, "0" => KeyCode::Key0, "1" => KeyCode::Key1, "2" => KeyCode::Key2,
        "3" => KeyCode::Key3, "4" => KeyCode::Key4, "5" => KeyCode::Key5, "6" => KeyCode::Key6,
        "7" => KeyCode::Key7, "8" => KeyCode::Key8, "9" => KeyCode::Key9,
        "Space" => KeyCode::Space, "LeftShift" => KeyCode::LeftShift, "RightShift" => KeyCode::RightShift,
        "LeftControl" => KeyCode::LeftControl, "RightControl" => KeyCode::RightControl,
        "Enter" => KeyCode::Enter, "KpEnter" => KeyCode::KpEnter, "Backspace" => KeyCode::Backspace,
        "Tab" => KeyCode::Tab, "Up" => KeyCode::Up, "Down" => KeyCode::Down, "Left" => KeyCode::Left,
        "Right" => KeyCode::Right, "Escape" => KeyCode::Escape,
        _ => { crate::logging::warn(format!("unknown key name '{name}', using fallback")); fallback }
    }
}

#[derive(Clone, Copy, Default)]
pub struct MenuInput {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub confirm: bool,
    pub back: bool,
    pub pause: bool,
    pub delete: bool,
}

pub struct FrameInput {
    pub kart: KartInput,
    pub menu: MenuInput,
    pub any_key: Option<KeyCode>,
}

pub struct InputHub {
    pub controls: Controls,
    gilrs: Option<Gilrs>,
    prev_buttons: HashSet<Button>,
}

impl InputHub {
    pub fn new(keys: &KeyMap) -> Self {
        let gilrs = Gilrs::new().ok();
        if let Some(g) = gilrs.as_ref() { crate::logging::info(format!("gamepad subsystem ready ({} device(s))", g.gamepads().count())); }
        InputHub { controls: Controls::from_keymap(keys), gilrs, prev_buttons: HashSet::new() }
    }

    pub fn poll(&mut self) -> FrameInput {
        let keys = get_keys_pressed();
        let any_key = keys.iter().next().copied();
        let mut pad = PadState::default();
        if let Some(g) = self.gilrs.as_mut() {
            while g.next_event().is_some() {}
            for (_, gp) in g.gamepads() {
                let x = gp.value(Axis::LeftStickX);
                if x.abs() > 0.15 { pad.steer += x; }
                let y = gp.value(Axis::LeftStickY);
                if y < -0.2 { pad.throttle = pad.throttle.max(-y); }
                if y > 0.2 { pad.brake = pad.brake.max(y); }
                pad.throttle = pad.throttle.max(gp.value(Axis::RightZ).max(0.0));
                pad.brake = pad.brake.max(gp.value(Axis::LeftZ).max(0.0));
                if gp.is_pressed(Button::East) { pad.drift = true; }
                if gp.is_pressed(Button::RightTrigger) || gp.is_pressed(Button::RightTrigger2) { pad.throttle = pad.throttle.max(1.0); }
                if gp.is_pressed(Button::LeftTrigger) || gp.is_pressed(Button::LeftTrigger2) { pad.brake = pad.brake.max(1.0); }
            }
        }
        let now: HashSet<Button> = if let Some(g) = self.gilrs.as_ref() {
            g.gamepads().flat_map(|(_, gp)| [Button::South, Button::East, Button::West, Button::Start, Button::DPadUp, Button::DPadDown, Button::DPadLeft, Button::DPadRight].into_iter().filter(move |b| gp.is_pressed(*b))).collect()
        } else { HashSet::new() };
        let prev = std::mem::take(&mut self.prev_buttons);
        let edge_south = now.contains(&Button::South) && !prev.contains(&Button::South);
        let edge_west = now.contains(&Button::West) && !prev.contains(&Button::West);
        let edge_east = now.contains(&Button::East) && !prev.contains(&Button::East);
        let edge_start = now.contains(&Button::Start) && !prev.contains(&Button::Start);
        let edge_up = now.contains(&Button::DPadUp) && !prev.contains(&Button::DPadUp);
        let edge_down = now.contains(&Button::DPadDown) && !prev.contains(&Button::DPadDown);
        let edge_left = now.contains(&Button::DPadLeft) && !prev.contains(&Button::DPadLeft);
        let edge_right = now.contains(&Button::DPadRight) && !prev.contains(&Button::DPadRight);
        self.prev_buttons = now;

        let c = &self.controls;
        let throttle: f32 = if is_key_down(c.accelerate) || is_key_down(KeyCode::Up) { 1.0 } else { 0.0 };
        let brake: f32 = if is_key_down(c.brake) || is_key_down(KeyCode::Down) { 1.0 } else { 0.0 };
        let steer = (is_key_down(c.right) as i32 - is_key_down(c.left) as i32) as f32 + pad.steer.clamp(-1.0, 1.0);
        let drift = is_key_down(c.drift) || is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift) || pad.drift;
        let use_item = is_key_pressed(c.item) || is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) || edge_south;
        let use_item_alt = is_key_pressed(c.item_alt) || is_key_pressed(KeyCode::Backspace) || edge_west;
        let menu = MenuInput {
            up: is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) || edge_up,
            down: is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) || edge_down,
            left: is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) || edge_left,
            right: is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) || edge_right,
            confirm: is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) || edge_south || edge_start,
            back: is_key_pressed(KeyCode::Escape) || edge_east,
            pause: is_key_pressed(KeyCode::Escape) || edge_start,
            delete: is_key_pressed(KeyCode::Backspace),
        };
        FrameInput {
            kart: KartInput { throttle: throttle.max(pad.throttle), brake: brake.max(pad.brake), steer: steer.clamp(-1.0, 1.0), drift, use_item, use_item_alt },
            menu,
            any_key,
        }
    }
}

#[derive(Default)]
struct PadState {
    throttle: f32,
    brake: f32,
    steer: f32,
    drift: bool,
}
