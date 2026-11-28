// Title, select, controls and pause overlays. The race itself stays in main.rs.
use macroquad::prelude::*;

use crate::input::{self, Controls};
use crate::kart::{CLASSES, DIFFICULTIES, ENGINE_CLASSES};
use crate::save::Settings;
use crate::tracks;
use crate::ui;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen { Title, Select, Controls, Intro, Race, Paused, Cup }

pub const SELECT_ROWS: usize = 8;
pub const PAUSE_ROWS: [&str; 4] = ["CONTINUE", "RETRY", "COURSE CHANGE", "QUIT"];

pub fn draw_title(t: f32) {
    let s = ui::scale();
    ui::dim(0.45);
    ui::text_center("METOU", screen_height() * 0.34, 96.0 * s, Color::new(0.95, 0.72, 0.18, 1.0));
    ui::text_center("ARCADE KART RACER", screen_height() * 0.34 + 38.0 * s, 24.0 * s, Color::new(0.92, 0.92, 0.85, 1.0));
    if (t * 2.0).sin() > -0.15 { ui::text_center("PRESS ENTER", screen_height() * 0.62, 30.0 * s, WHITE); }
    ui::text_center("arrows / WASD select   Enter confirm   Esc back", screen_height() - 78.0 * s, 18.0 * s, Color::new(1.0, 1.0, 1.0, 0.65));
    ui::text_center("A Rust + macroquad kart racer — originally ported from GoKart", screen_height() - 32.0 * s, 16.0 * s, Color::new(1.0, 1.0, 1.0, 0.45));
}

pub fn draw_select(settings: &Settings, row: usize, message: &str) {
    let s = ui::scale();
    ui::dim(0.55);
    let panel = Rect::new(40.0 * s, 40.0 * s, 540.0 * s, 640.0 * s);
    ui::panel(panel, Color::new(0.04, 0.07, 0.14, 0.94), Color::new(0.85, 0.65, 0.15, 1.0));
    draw_text("SELECT COURSE", panel.x + 24.0 * s, panel.y + 36.0 * s, 24.0 * s, Color::new(0.95, 0.75, 0.2, 1.0));
    draw_text(&format!("PLAYER {}", settings.player_name), panel.x + 24.0 * s, panel.y + 62.0 * s, 16.0 * s, Color::new(1.0, 1.0, 1.0, 0.6));

    let info = tracks::info(settings.track);
    let values = [
        info.name.to_string(),
        settings.laps.to_string(),
        DIFFICULTIES[settings.difficulty % DIFFICULTIES.len()].name.to_string(),
        ENGINE_CLASSES[settings.engine % ENGINE_CLASSES.len()].name.to_string(),
        CLASSES[settings.weight % CLASSES.len()].name.to_string(),
        settings.mode.label().to_string(),
        "CONFIGURE".to_string(),
        "START RACE".to_string(),
    ];
    let labels = ["COURSE", "LAPS", "CPU", "ENGINE", "KART", "MODE", "CONTROLS", ""];
    let first_y = panel.y + 100.0 * s;
    for i in 0..SELECT_ROWS {
        let y = first_y + i as f32 * 48.0 * s;
        let r = Rect::new(panel.x + 16.0 * s, y - 28.0 * s, panel.w - 32.0 * s, 40.0 * s);
        if i == row { ui::row_highlight(r, Color::new(0.85, 0.65, 0.15, 0.18)); }
        let color = if i == row { Color::new(0.98, 0.8, 0.25, 1.0) } else { Color::new(0.92, 0.92, 0.88, 1.0) };
        if i == 7 { ui::text_center("START RACE", y, 24.0 * s, color); }
        else {
            draw_text(labels[i], panel.x + 28.0 * s, y, 20.0 * s, color);
            let w = measure_text(&values[i], None, (20.0 * s) as u16, 1.0).width;
            draw_text(&values[i], panel.x + panel.w - 28.0 * s - w, y, 20.0 * s, color);
        }
    }
    draw_text(&info.blurb, panel.x + 24.0 * s, panel.y + 520.0 * s, 16.0 * s, Color::new(0.8, 0.85, 0.9, 0.8));
    if settings.mode.available() { draw_text("Enter: race   Esc: title", panel.x + 24.0 * s, panel.y + 600.0 * s, 16.0 * s, Color::new(1.0, 1.0, 1.0, 0.55)); }
    else { draw_text("This mode is not available yet", panel.x + 24.0 * s, panel.y + 600.0 * s, 16.0 * s, Color::new(1.0, 0.55, 0.4, 0.9)); }

    let map_panel = Rect::new(610.0 * s, 90.0 * s, 630.0 * s, 430.0 * s);
    ui::panel(map_panel, Color::new(0.04, 0.07, 0.14, 0.9), Color::new(0.4, 0.5, 0.65, 0.8));
    ui::map_preview(info.control, map_panel, Color::new(1.0, 0.9, 0.55, 1.0));
    draw_text(&format!("{}  ·  {} LAPS", info.name, settings.laps), map_panel.x + 18.0 * s, map_panel.y + map_panel.h - 18.0 * s, 18.0 * s, Color::new(1.0, 1.0, 1.0, 0.75));

    if !message.is_empty() { ui::text_center(message, screen_height() - 58.0 * s, 22.0 * s, Color::new(1.0, 0.65, 0.45, 1.0)); }
}

pub fn draw_controls(controls: &Controls, row: usize, rebinding: bool) {
    let s = ui::scale();
    ui::dim(0.6);
    let panel = Rect::new(300.0 * s, 110.0 * s, 680.0 * s, 500.0 * s);
    ui::panel(panel, Color::new(0.04, 0.07, 0.14, 0.95), Color::new(0.85, 0.65, 0.15, 1.0));
    ui::text_center("CONTROLS", panel.y + 42.0 * s, 28.0 * s, Color::new(0.95, 0.75, 0.2, 1.0));
    for (i, name) in input::ACTIONS.iter().enumerate() {
        let y = panel.y + 110.0 * s + i as f32 * 48.0 * s;
        let r = Rect::new(panel.x + 24.0 * s, y - 28.0 * s, panel.w - 48.0 * s, 40.0 * s);
        if i == row { ui::row_highlight(r, Color::new(0.85, 0.65, 0.15, 0.18)); }
        let color = if i == row { Color::new(0.98, 0.8, 0.25, 1.0) } else { Color::new(0.92, 0.92, 0.88, 1.0) };
        draw_text(name, panel.x + 34.0 * s, y, 20.0 * s, color);
        let key = input::key_name(controls.get(i));
        let w = measure_text(&key, None, (20.0 * s) as u16, 1.0).width;
        draw_text(&key, panel.x + panel.w - 34.0 * s - w, y, 20.0 * s, color);
    }
    let hint = if rebinding { "Press a key... (Esc cancels)" } else { "Enter: rebind   Esc: back" };
    ui::text_center(hint, panel.y + panel.h - 28.0 * s, 18.0 * s, Color::new(1.0, 1.0, 1.0, 0.7));
}

pub fn draw_pause(row: usize) {
    let s = ui::scale();
    ui::dim(0.55);
    let panel = Rect::new(screen_width() * 0.5 - 190.0 * s, screen_height() * 0.5 - 170.0 * s, 380.0 * s, 340.0 * s);
    ui::panel(panel, Color::new(0.04, 0.07, 0.14, 0.96), Color::new(0.85, 0.65, 0.15, 1.0));
    ui::text_center("PAUSED", panel.y + 52.0 * s, 32.0 * s, Color::new(0.95, 0.75, 0.2, 1.0));
    for (i, name) in PAUSE_ROWS.iter().enumerate() {
        let y = panel.y + 120.0 * s + i as f32 * 48.0 * s;
        let color = if i == row { Color::new(0.98, 0.8, 0.25, 1.0) } else { Color::new(0.92, 0.92, 0.88, 1.0) };
        if i == row { ui::row_highlight(Rect::new(panel.x + 18.0 * s, y - 28.0 * s, panel.w - 36.0 * s, 40.0 * s), Color::new(0.85, 0.65, 0.15, 0.18)); }
        ui::text_center(name, y, 22.0 * s, color);
    }
    ui::text_center("Esc: resume", panel.y + panel.h - 24.0 * s, 16.0 * s, Color::new(1.0, 1.0, 1.0, 0.6));
}


pub fn draw_cup(names: &[&str], totals: &[i32], player_place: usize) {
    let s = ui::scale();
    ui::dim(0.55);
    let panel = Rect::new(screen_width() * 0.5 - 330.0 * s, screen_height() * 0.12, 660.0 * s, 560.0 * s);
    ui::panel(panel, Color::new(0.03, 0.05, 0.1, 0.96), Color::new(0.85, 0.65, 0.15, 1.0));
    ui::text_center("CUP COMPLETE", panel.y + 52.0 * s, 34.0 * s, Color::new(0.95, 0.75, 0.2, 1.0));
    let mut order: Vec<usize> = (0..names.len()).collect();
    order.sort_by(|a, b| totals[*b].cmp(&totals[*a]));
    for (row, id) in order.iter().enumerate() {
        let y = panel.y + 110.0 * s + row as f32 * 42.0 * s;
        let highlight = row + 1 == player_place;
        if highlight { ui::row_highlight(Rect::new(panel.x + 18.0 * s, y - 26.0 * s, panel.w - 36.0 * s, 36.0 * s), Color::new(0.85, 0.65, 0.15, 0.18)); }
        let color = if highlight { Color::new(1.0, 0.85, 0.3, 1.0) } else { Color::new(0.92, 0.92, 0.88, 1.0) };
        draw_text(&format!("{}", row + 1), panel.x + 30.0 * s, y, 20.0 * s, color);
        draw_text(names[*id], panel.x + 70.0 * s, y, 20.0 * s, color);
        let pts = format!("{} pts", totals[*id]);
        let w = measure_text(&pts, None, (20.0 * s) as u16, 1.0).width;
        draw_text(&pts, panel.x + panel.w - 30.0 * s - w, y, 20.0 * s, color);
    }
    // Simple trophy mark.
    let tx = panel.x + panel.w * 0.5; let ty = panel.y + panel.h - 110.0 * s;
    draw_rectangle(tx - 26.0 * s, ty - 28.0 * s, 52.0 * s, 34.0 * s, Color::new(0.95, 0.75, 0.2, 1.0));
    draw_rectangle(tx - 16.0 * s, ty + 6.0 * s, 32.0 * s, 10.0 * s, Color::new(0.75, 0.55, 0.12, 1.0));
    draw_rectangle(tx - 34.0 * s, ty + 16.0 * s, 68.0 * s, 8.0 * s, Color::new(0.95, 0.75, 0.2, 1.0));
    ui::text_center("Enter: select course    Esc: title", panel.y + panel.h - 18.0 * s, 17.0 * s, Color::new(1.0, 1.0, 1.0, 0.7));
}
