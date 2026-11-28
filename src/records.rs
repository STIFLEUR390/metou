// Time-trial records and ghost samples, persisted next to settings.
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TrackRecord { pub times: Vec<f32>, pub best_lap: f32 }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Records { pub version: u32, pub tracks: Vec<TrackRecord> }

impl Default for Records {
    fn default() -> Self { Records { version: 1, tracks: vec![TrackRecord::default(); 4] } }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct GhostSample { pub t: f32, pub x: f32, pub y: f32, pub z: f32, pub h: f32 }

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Ghost { pub version: u32, pub time: f32, pub samples: Vec<GhostSample> }

fn path(name: &str) -> Option<PathBuf> { crate::save::config_dir().ok().map(|d| d.join(name)) }
fn records_path() -> Option<PathBuf> { path("time_trials.json") }
fn ghost_path(track: usize) -> Option<PathBuf> { path(&format!("ghost_{track}.json")) }

pub fn load() -> Records {
    let Some(p) = records_path() else { return Records::default(); };
    match std::fs::read_to_string(&p).ok().and_then(|t| serde_json::from_str::<Records>(&t).ok()) {
        Some(mut r) => { r.tracks.resize(4, TrackRecord::default()); r }
        None => Records::default(),
    }
}

pub fn save(records: &Records) -> Result<(), String> {
    let p = records_path().ok_or("no config directory")?;
    if let Some(parent) = p.parent() { std::fs::create_dir_all(parent).map_err(|e| e.to_string())?; }
    let text = serde_json::to_string_pretty(records).map_err(|e| e.to_string())?;
    std::fs::write(p, text).map_err(|e| e.to_string())
}

impl Records {
    pub fn best_time(&self, track: usize) -> f32 { self.tracks.get(track).and_then(|t| t.times.first().copied()).unwrap_or(0.0) }
    pub fn best_lap(&self, track: usize) -> f32 { self.tracks.get(track).map(|t| t.best_lap).unwrap_or(0.0) }
    /// Returns true when the run enters the top five (or sets a best lap).
    pub fn submit(&mut self, track: usize, time: f32, lap: f32) -> bool {
        self.tracks.resize(4, TrackRecord::default());
        let t = &mut self.tracks[track % 4];
        let before = t.times.len();
        t.times.push(time);
        t.times.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        t.times.truncate(5);
        let entered = t.times.len() > before || t.times.iter().any(|x| (*x - time).abs() < 0.0001);
        if lap > 0.0 && (t.best_lap <= 0.0 || lap < t.best_lap) { t.best_lap = lap; }
        entered
    }
}

pub fn load_ghost(track: usize) -> Option<Ghost> {
    let p = ghost_path(track)?;
    let text = std::fs::read_to_string(p).ok()?;
    serde_json::from_str::<Ghost>(&text).ok().filter(|g| !g.samples.is_empty())
}

pub fn save_ghost(track: usize, ghost: &Ghost) -> Result<(), String> {
    let p = ghost_path(track).ok_or("no config directory")?;
    if let Some(parent) = p.parent() { std::fs::create_dir_all(parent).map_err(|e| e.to_string())?; }
    let text = serde_json::to_string(ghost).map_err(|e| e.to_string())?;
    std::fs::write(p, text).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn submit_keeps_top_five_and_best_lap() {
        let mut r = Records::default();
        for t in [10.0, 8.0, 12.0, 9.0, 11.0, 7.5] { assert!(r.submit(0, t, 2.0)); }
        assert_eq!(r.tracks[0].times, vec![7.5, 8.0, 9.0, 10.0, 11.0]);
        assert_eq!(r.best_time(0), 7.5);
        assert_eq!(r.best_lap(0), 2.0);
        r.submit(0, 20.0, 1.5); // not top five, but the lap still counts
        assert_eq!(r.best_lap(0), 1.5);
    }

    #[test]
    fn ghost_json_roundtrip() {
        let g = Ghost { version: 1, time: 12.5, samples: vec![GhostSample { t: 0.0, x: 1.0, y: 0.0, z: 2.0, h: 0.5 }] };
        let text = serde_json::to_string(&g).unwrap();
        assert_eq!(serde_json::from_str::<Ghost>(&text).unwrap(), g);
    }
}
