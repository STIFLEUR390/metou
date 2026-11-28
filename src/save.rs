// Settings and user-data paths. I/O errors stay at this boundary; the frame loop is infallible.
use serde::{Deserialize, Serialize};
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RaceMode { Single, GrandPrix, TimeTrial, Battle, Online }

impl RaceMode {
    pub const ALL: [RaceMode; 5] = [RaceMode::Single, RaceMode::GrandPrix, RaceMode::TimeTrial, RaceMode::Battle, RaceMode::Online];
    pub fn label(self) -> &'static str {
        match self { RaceMode::Single => "SINGLE RACE", RaceMode::GrandPrix => "GRAND PRIX", RaceMode::TimeTrial => "TIME TRIAL", RaceMode::Battle => "BATTLE", RaceMode::Online => "ONLINE" }
    }
    pub fn available(self) -> bool { matches!(self, RaceMode::Single | RaceMode::GrandPrix | RaceMode::TimeTrial) }
    pub fn time_trial(self) -> bool { self == RaceMode::TimeTrial }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct KeyMap {
    pub accelerate: String,
    pub brake: String,
    pub left: String,
    pub right: String,
    pub drift: String,
    pub item: String,
    pub item_alt: String,
}

impl Default for KeyMap {
    fn default() -> Self {
        KeyMap {
            accelerate: "W".into(), brake: "S".into(), left: "A".into(), right: "D".into(),
            drift: "Space".into(), item: "E".into(), item_alt: "Q".into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    pub version: u32,
    pub player_name: String,
    pub track: usize,
    pub engine: usize,
    pub difficulty: usize,
    pub laps: u32,
    pub weight: usize,
    pub mode: RaceMode,
    pub master_volume: f32,
    pub music_volume: f32,
    pub sfx_volume: f32,
    pub keys: KeyMap,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            version: 1,
            player_name: "YOU".into(),
            track: 0,
            engine: 2,
            difficulty: 1,
            laps: 3,
            weight: 1,
            mode: RaceMode::Single,
            master_volume: 1.0,
            music_volume: 0.8,
            sfx_volume: 1.0,
            keys: KeyMap::default(),
        }
    }
}

impl Settings {
    pub fn normalized(mut self) -> Self {
        self.track %= 4;
        self.engine %= 4;
        self.difficulty %= 3;
        self.weight %= 3;
        self.laps = self.laps.clamp(1, 7);
        self.master_volume = self.master_volume.clamp(0.0, 1.0);
        self.music_volume = self.music_volume.clamp(0.0, 1.0);
        self.sfx_volume = self.sfx_volume.clamp(0.0, 1.0);
        self.player_name = self.player_name.trim().chars().take(12).collect();
        if self.player_name.is_empty() { self.player_name = "YOU".into(); }
        self
    }
}

#[derive(Debug)]
pub enum SaveError {
    Io(io::Error),
    Json(serde_json::Error),
    NoDir,
}

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SaveError::Io(e) => write!(f, "I/O error: {e}"),
            SaveError::Json(e) => write!(f, "settings JSON error: {e}"),
            SaveError::NoDir => write!(f, "no platform config directory"),
        }
    }
}
impl std::error::Error for SaveError {}
impl From<io::Error> for SaveError { fn from(e: io::Error) -> Self { SaveError::Io(e) } }
impl From<serde_json::Error> for SaveError { fn from(e: serde_json::Error) -> Self { SaveError::Json(e) } }

pub fn config_dir() -> Result<PathBuf, SaveError> {
    let dirs = directories::ProjectDirs::from("games", "STIFLEUR390", "Metou").ok_or(SaveError::NoDir)?;
    Ok(dirs.config_dir().to_path_buf())
}

pub fn settings_path() -> Result<PathBuf, SaveError> { Ok(config_dir()?.join("settings.json")) }

pub fn load() -> Settings {
    let path = match settings_path() { Ok(p) => p, Err(e) => { crate::logging::warn(format!("settings path unavailable: {e}")); return Settings::default(); } };
    match load_from(&path) {
        Ok(s) => { crate::logging::info(format!("loaded settings from {}", path.display())); s.normalized() }
        Err(e) => { crate::logging::warn(format!("using default settings ({}: {e})", path.display())); Settings::default() }
    }
}

pub fn load_from(path: &Path) -> Result<Settings, SaveError> {
    let text = std::fs::read_to_string(path)?;
    Ok(serde_json::from_str::<Settings>(&text)?.normalized())
}

pub fn save(settings: &Settings) -> Result<PathBuf, SaveError> {
    let path = settings_path()?;
    save_to(settings, &path)?;
    Ok(path)
}

pub fn save_to(settings: &Settings, path: &Path) -> Result<(), SaveError> {
    if let Some(parent) = path.parent() { std::fs::create_dir_all(parent)?; }
    let text = serde_json::to_string_pretty(settings)?;
    std::fs::write(path, text)?;
    Ok(())
}

pub fn roundtrip_ok() -> bool {
    let s = Settings::default();
    serde_json::to_string(&s).ok().and_then(|t| serde_json::from_str::<Settings>(&t).ok()).map(|b| b == s).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_roundtrip_and_clamp() {
        let mut s = Settings::default();
        s.track = 9; s.engine = 8; s.difficulty = 7; s.weight = 6; s.laps = 99;
        s.player_name = "  a very long name  ".into();
        let s = s.normalized();
        assert_eq!(s.track, 1);
        assert_eq!(s.engine, 0);
        assert_eq!(s.difficulty, 1);
        assert_eq!(s.weight, 0);
        assert_eq!(s.laps, 7);
        assert!(s.player_name.len() <= 12 && !s.player_name.is_empty());
        let text = serde_json::to_string(&s).unwrap();
        let back: Settings = serde_json::from_str(&text).unwrap();
        assert_eq!(s, back);
        assert!(roundtrip_ok());
    }

    #[test]
    fn file_roundtrip() {
        let path = std::env::temp_dir().join(format!("metou-settings-{}.json", std::process::id()));
        let s = Settings { player_name: "TEST".into(), ..Default::default() };
        save_to(&s, &path).unwrap();
        assert_eq!(load_from(&path).unwrap(), s);
        let _ = std::fs::remove_file(path);
    }
}
