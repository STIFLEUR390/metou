// Small immediate-mode UI helpers shared by the title, select, controls and pause screens.
use macroquad::prelude::*;

pub fn scale() -> f32 { (screen_width() / 1280.0).min(screen_height() / 720.0).clamp(0.55, 2.0) }

pub fn text_center(text: &str, y: f32, size: f32, color: Color) {
    let w = measure_text(text, None, size as u16, 1.0).width;
    draw_text(text, screen_width() * 0.5 - w * 0.5, y, size, color);
}

pub fn panel(rect: Rect, fill: Color, border: Color) {
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, fill);
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 2.0, border);
}

pub fn dim(alpha: f32) { draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.02, 0.03, 0.08, alpha)); }

pub fn row_highlight(rect: Rect, color: Color) { draw_rectangle(rect.x, rect.y, rect.w, rect.h, color); }

pub fn map_preview(control: &[(f32, f32)], rect: Rect, route: Color) {
    if control.is_empty() { return; }
    let (mut min_x, mut max_x, mut min_y, mut max_y) = (f32::INFINITY, f32::NEG_INFINITY, f32::INFINITY, f32::NEG_INFINITY);
    for (x, y) in control { min_x = min_x.min(*x); max_x = max_x.max(*x); min_y = min_y.min(*y); max_y = max_y.max(*y); }
    let span_x = (max_x - min_x).max(1.0);
    let span_y = (max_y - min_y).max(1.0);
    let pad = 18.0;
    let sx = (rect.w - pad * 2.0) / span_x;
    let sy = (rect.h - pad * 2.0) / span_y;
    let s = sx.min(sy);
    let ox = rect.x + (rect.w - span_x * s) * 0.5;
    let oy = rect.y + (rect.h - span_y * s) * 0.5;
    let pt = |x: f32, y: f32| vec2(ox + (x - min_x) * s, oy + (y - min_y) * s);
    for i in 0..control.len() {
        let a = pt(control[i].0, control[i].1);
        let b = pt(control[(i + 1) % control.len()].0, control[(i + 1) % control.len()].1);
        draw_line(a.x, a.y, b.x, b.y, 4.0 * scale(), route);
    }
    let start = pt(control[0].0, control[0].1);
    draw_circle(start.x, start.y, 5.0 * scale(), Color::new(1.0, 0.85, 0.2, 1.0));
}
