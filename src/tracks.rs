// Track library, ported from GoKart's track_library.gd.
use macroquad::prelude::*;
use crate::track::{TrackData, TrackLayout};

pub struct TrackInfo {
    pub name: &'static str, pub blurb: &'static str, pub width: f32,
    pub control: &'static [(f32, f32)], pub layout: fn(bool) -> TrackLayout,
    pub ground: Color, pub sky_top: Color, pub sky_horizon: Color, pub scenery: &'static str,
}

const DEFAULT_CONTROL: &[(f32, f32)] = &[
    (0.0, 40.0), (0.0, -40.0), (30.0, -90.0), (80.0, -100.0),
    (120.0, -70.0), (110.0, -20.0), (70.0, 10.0), (80.0, 50.0),
    (120.0, 80.0), (100.0, 130.0), (40.0, 130.0), (0.0, 100.0),
];
const SUNSET_CONTROL: &[(f32, f32)] = &[
    (0.0, 60.0), (0.0, -60.0), (25.0, -115.0), (80.0, -130.0),
    (130.0, -110.0), (150.0, -60.0), (190.0, -40.0), (235.0, -55.0),
    (255.0, -10.0), (230.0, 35.0), (185.0, 30.0), (160.0, 70.0),
    (175.0, 120.0), (140.0, 165.0), (85.0, 165.0), (35.0, 150.0), (0.0, 115.0),
];
const FROSTY_CONTROL: &[(f32, f32)] = &[
    (0.0, 60.0), (0.0, -50.0), (-20.0, -95.0), (-60.0, -115.0),
    (-100.0, -90.0), (-90.0, -45.0), (-120.0, -10.0), (-170.0, -15.0),
    (-200.0, 25.0), (-175.0, 70.0), (-130.0, 60.0), (-100.0, 95.0),
    (-115.0, 145.0), (-70.0, 175.0), (-25.0, 150.0), (-5.0, 110.0),
];
const DUSTY_CONTROL: &[(f32, f32)] = &[
    (0.0, 70.0), (0.0, -70.0), (-30.0, -130.0), (-90.0, -150.0),
    (-150.0, -130.0), (-180.0, -80.0), (-160.0, -30.0), (-110.0, -10.0),
    (-80.0, 30.0), (-110.0, 80.0), (-170.0, 100.0), (-200.0, 150.0),
    (-170.0, 200.0), (-110.0, 205.0), (-60.0, 180.0), (-20.0, 150.0), (0.0, 125.0),
];

fn green_hills_layout(mirror: bool) -> TrackLayout {
    TrackLayout { pads: vec![[0.2, 0.0], [0.45, -3.0], [0.7, 3.0], [0.9, 0.0]], box_rows: vec![0.1, 0.33, 0.58, 0.8],
        hazards: vec![[0.27, 2.0], [0.52, -2.5]], water: vec![[0.13, 0.21, -1.0], [0.62, 0.69, -1.0]], ice: vec![], jumps: vec![], mirror }
}
fn sunset_layout(mirror: bool) -> TrackLayout {
    TrackLayout { pads: vec![[0.15, 0.0], [0.38, 3.0], [0.62, -3.0], [0.85, 0.0]], box_rows: vec![0.08, 0.3, 0.55, 0.78],
        hazards: vec![[0.22, -2.5], [0.47, 2.0], [0.7, 0.0]], water: vec![[0.18, 0.26, -1.0], [0.62, 0.69, 1.0]], ice: vec![], jumps: vec![], mirror }
}
fn frosty_layout(mirror: bool) -> TrackLayout {
    TrackLayout { pads: vec![[0.12, 0.0], [0.36, -3.0], [0.6, 3.0], [0.83, 0.0]], box_rows: vec![0.06, 0.28, 0.5, 0.74],
        hazards: vec![[0.2, 2.5], [0.45, -2.0], [0.68, 0.0]], water: vec![[0.15, 0.22, 1.0], [0.62, 0.69, -1.0]], ice: vec![[0.3, 0.355], [0.84, 0.895]], jumps: vec![], mirror }
}
fn dusty_layout(mirror: bool) -> TrackLayout {
    TrackLayout { pads: vec![[0.14, 0.0], [0.4, 3.0], [0.58, -3.0], [0.8, 0.0]], box_rows: vec![0.05, 0.3, 0.52, 0.76],
        hazards: vec![[0.17, -2.5], [0.46, 2.0], [0.7, -2.0]], water: vec![[0.21, 0.28, 1.0], [0.5, 0.56, -1.0]], ice: vec![], jumps: vec![0.04], mirror }
}

pub const TRACKS: &[TrackInfo] = &[
    TrackInfo { name: "Green Hills", blurb: "Flowing bends and wide curves", width: 16.0, control: DEFAULT_CONTROL, layout: green_hills_layout,
        ground: Color::new(0.25, 0.6, 0.25, 1.0), sky_top: Color::new(0.38, 0.65, 0.92, 1.0), sky_horizon: Color::new(0.72, 0.84, 0.95, 1.0), scenery: "farm" },
    TrackInfo { name: "Sunset Speedway", blurb: "Long straights, a hairpin and a chicane", width: 16.0, control: SUNSET_CONTROL, layout: sunset_layout,
        ground: Color::new(0.78, 0.6, 0.34, 1.0), sky_top: Color::new(0.35, 0.3, 0.6, 1.0), sky_horizon: Color::new(1.0, 0.62, 0.35, 1.0), scenery: "highway" },
    TrackInfo { name: "Frosty Peaks", blurb: "Tight snowy esses and a long icy sweeper", width: 16.0, control: FROSTY_CONTROL, layout: frosty_layout,
        ground: Color::new(0.9, 0.93, 0.98, 1.0), sky_top: Color::new(0.12, 0.15, 0.32, 1.0), sky_horizon: Color::new(0.6, 0.72, 0.9, 1.0), scenery: "snow" },
    TrackInfo { name: "Dusty Canyon", blurb: "Sun-baked desert sweepers, a hairpin and an oasis", width: 16.0, control: DUSTY_CONTROL, layout: dusty_layout,
        ground: Color::new(0.86, 0.7, 0.44, 1.0), sky_top: Color::new(0.4, 0.58, 0.9, 1.0), sky_horizon: Color::new(0.98, 0.86, 0.62, 1.0), scenery: "desert" },
];

pub fn count() -> usize { TRACKS.len() }
pub fn info(i: usize) -> &'static TrackInfo { &TRACKS[i % TRACKS.len()] }
pub fn make_data(i: usize, mirror: bool) -> TrackData {
    let d = info(i);
    let ctrl: Vec<Vec2> = d.control.iter().map(|c| vec2(c.0, c.1)).collect();
    let layout = (d.layout)(mirror);
    TrackData::new(&ctrl, d.width, &layout)
}
