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

pub fn world_map(points: &[Vec3], rect: Rect, route: Color, player: Vec3, hazards: &[Vec3]) {
    if points.is_empty() { return; }
    let (mut min_x, mut max_x, mut min_z, mut max_z) = (f32::INFINITY, f32::NEG_INFINITY, f32::INFINITY, f32::NEG_INFINITY);
    for p in points { min_x = min_x.min(p.x); max_x = max_x.max(p.x); min_z = min_z.min(p.z); max_z = max_z.max(p.z); }
    let span_x = (max_x - min_x).max(1.0);
    let span_z = (max_z - min_z).max(1.0);
    let pad = 10.0;
    let s = ((rect.w - pad * 2.0) / span_x).min((rect.h - pad * 2.0) / span_z);
    let ox = rect.x + (rect.w - span_x * s) * 0.5;
    let oz = rect.y + (rect.h - span_z * s) * 0.5;
    let pt = |p: Vec3| vec2(ox + (p.x - min_x) * s, oz + (p.z - min_z) * s);
    for i in 0..points.len() {
        let a = pt(points[i]); let b = pt(points[(i + 1) % points.len()]);
        draw_line(a.x, a.y, b.x, b.y, 2.0 * scale(), route);
    }
    let start = pt(points[0]);
    draw_line(start.x - 4.0, start.y, start.x + 4.0, start.y, 2.0, Color::new(1.0, 0.85, 0.2, 1.0));
    for h in hazards { let p = pt(*h); draw_circle(p.x, p.y, 2.0 * scale(), Color::new(0.9, 0.35, 0.2, 0.9)); }
    let p = pt(player); draw_circle(p.x, p.y, 4.0 * scale(), Color::new(1.0, 0.85, 0.2, 1.0));
}

pub fn item_icon(item: crate::items::ItemType, c: Vec2, r: f32) {
    use crate::items::ItemType::*;
    match item {
        None => {}
        Mushroom | TripleMushroom | GoldenMushroom => {
            let col = if item == GoldenMushroom { Color::new(1.0, 0.75, 0.1, 1.0) } else { Color::new(0.9, 0.15, 0.15, 1.0) };
            draw_circle(c.x, c.y, r, col);
            draw_circle(c.x - r * 0.35, c.y - r * 0.2, r * 0.22, WHITE);
            draw_circle(c.x + r * 0.35, c.y - r * 0.2, r * 0.22, WHITE);
            draw_circle(c.x, c.y + r * 0.45, r * 0.18, WHITE);
            draw_rectangle(c.x - r * 0.28, c.y + r * 0.55, r * 0.56, r * 0.55, Color::new(0.95, 0.9, 0.75, 1.0));
        }
        Banana | BananaBunch => { draw_circle(c.x, c.y, r, Color::new(1.0, 0.85, 0.1, 1.0)); draw_circle(c.x + r * 0.25, c.y - r * 0.25, r * 0.8, Color::new(0.02, 0.03, 0.08, 1.0)); }
        Shell | TripleShell => { draw_circle(c.x, c.y, r, Color::new(0.15, 0.75, 0.25, 1.0)); draw_circle(c.x, c.y, r * 0.6, Color::new(0.85, 0.95, 0.75, 1.0)); }
        RedShell | TripleRedShell => { draw_circle(c.x, c.y, r, Color::new(0.9, 0.15, 0.15, 1.0)); draw_circle(c.x, c.y, r * 0.6, Color::new(1.0, 0.85, 0.75, 1.0)); }
        BlueShell => { draw_circle(c.x, c.y, r, Color::new(0.2, 0.4, 0.95, 1.0)); draw_circle(c.x, c.y, r * 0.6, Color::new(0.75, 0.85, 1.0, 1.0)); }
        Star => { draw_poly(c.x, c.y, 5, r, -std::f32::consts::FRAC_PI_2, Color::new(1.0, 0.9, 0.2, 1.0)); }
        Lightning => { draw_line(c.x - r * 0.5, c.y - r * 0.8, c.x + r * 0.2, c.y - r * 0.1, r * 0.35, Color::new(1.0, 0.9, 0.2, 1.0)); draw_line(c.x + r * 0.2, c.y - r * 0.1, c.x - r * 0.1, c.y + r * 0.8, r * 0.28, Color::new(1.0, 0.9, 0.2, 1.0)); }
        FakeItemBox => { draw_rectangle(c.x - r, c.y - r, r * 2.0, r * 2.0, Color::new(0.95, 0.6, 0.1, 1.0)); draw_text("?", c.x - r * 0.3, c.y + r * 0.45, r * 1.6, Color::new(0.1, 0.05, 0.02, 1.0)); }
        Boo => { draw_circle(c.x, c.y, r, Color::new(0.92, 0.95, 1.0, 1.0)); draw_circle(c.x - r * 0.3, c.y - r * 0.15, r * 0.18, Color::new(0.05, 0.05, 0.08, 1.0)); draw_circle(c.x + r * 0.3, c.y - r * 0.15, r * 0.18, Color::new(0.05, 0.05, 0.08, 1.0)); }
    }
}
