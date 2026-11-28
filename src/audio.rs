// Procedural sound synthesis, ported from GoKart's sound_synth.gd + a freellmapi-generated "GO!" clip.
use macroquad::audio::{load_sound_from_bytes, play_sound, Sound, PlaySoundParams};

pub const MIX_RATE: u32 = 22050;
const TAU: f32 = std::f32::consts::TAU;

fn sample_count(duration: f32) -> usize { ((duration * MIX_RATE as f32).round() as usize).max(1) }
fn envelope(t: f32, duration: f32, attack: f32) -> f32 {
    if t < 0.0 || t >= duration { return 0.0; }
    let a = (t / attack).min(1.0); let d = 1.0 - t / duration; a * d * d
}
fn sweep(f0: f32, f1: f32, duration: f32, volume: f32) -> Vec<f32> {
    let n = sample_count(duration); let mut out = vec![0.0; n]; let mut phase = 0.0;
    for i in 0..n { let t = i as f32 / MIX_RATE as f32; let f = lerp(f0, f1, i as f32 / n as f32); phase += TAU * f / MIX_RATE as f32;
        out[i] = (phase.sin() + (phase * 3.0).sin() / 3.0 + (phase * 5.0).sin() / 5.0) * 0.75 * volume * envelope(t, duration, 0.01); }
    out
}
fn tone(freq: f32, duration: f32, volume: f32) -> Vec<f32> { sweep(freq, freq, duration, volume) }
fn arpeggio(freqs: &[f32], note_duration: f32, volume: f32) -> Vec<f32> { let mut out = Vec::new(); for f in freqs { out.extend(tone(*f, note_duration, volume)); } out }
fn noise_burst(duration: f32, smoothing: f32, volume: f32, seed_value: u64) -> Vec<f32> {
    let n = sample_count(duration); let mut out = vec![0.0; n]; let mut lp = 0.0; let mut rng = Rng::new(seed_value);
    for i in 0..n { let x = rng.randf_range(-1.0, 1.0); lp = lerp(x, lp, smoothing); out[i] = lp * volume * envelope(i as f32 / MIX_RATE as f32, duration, 0.02) * (1.0 + smoothing); }
    out
}
fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }

struct Rng { s: u64 }
impl Rng { fn new(seed: u64) -> Self { Rng { s: seed.wrapping_add(0x9E3779B97F4A7C15) } } fn randf_range(&mut self, a: f32, b: f32) -> f32 { let mut x = self.s; x ^= x << 13; x ^= x >> 7; x ^= x << 17; self.s = x; let f = (x >> 11) as f64 / (1u64 << 53) as f64; (a + (b - a) * f as f32) } }

pub fn to_wav(samples: &[f32]) -> Vec<u8> {
    let mut data = Vec::with_capacity(samples.len() * 2);
    for s in samples { let v = (s.clamp(-1.0, 1.0) * 32767.0) as i16; data.extend_from_slice(&v.to_le_bytes()); }
    let mut wav = Vec::new();
    let byte_rate = MIX_RATE * 2; let block_align = 2u16;
    wav.extend_from_slice(b"RIFF"); wav.extend_from_slice(&((36 + data.len()) as u32).to_le_bytes()); wav.extend_from_slice(b"WAVE");
    wav.extend_from_slice(b"fmt "); wav.extend_from_slice(&16u32.to_le_bytes()); wav.extend_from_slice(&1u16.to_le_bytes()); wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&MIX_RATE.to_le_bytes()); wav.extend_from_slice(&byte_rate.to_le_bytes()); wav.extend_from_slice(&block_align.to_le_bytes()); wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data"); wav.extend_from_slice(&(data.len() as u32).to_le_bytes()); wav.extend_from_slice(&data); wav
}

pub struct SoundBank { sounds: std::collections::HashMap<String, Sound> }
impl SoundBank {
    pub async fn load(with_audio: bool) -> SoundBank {
        let mut sounds = std::collections::HashMap::new();
        if !with_audio { return SoundBank { sounds }; }
        let lib = effect_library();
        for (name, samples) in lib { if let Ok(s) = load_sound_from_bytes(&to_wav(&samples)).await { sounds.insert(name, s); } }
        // freellmapi-generated spoken "GO!" clip, if present
        if let Ok(bytes) = std::fs::read("assets/go.wav") { if let Ok(s) = load_sound_from_bytes(&bytes).await { sounds.insert("go_voice".to_string(), s); } }
        SoundBank { sounds }
    }
    pub fn play(&self, name: &str) { if let Some(s) = self.sounds.get(name) { play_sound(s, PlaySoundParams { volume: 0.8, looped: false }); } }
    pub fn play_vol(&self, name: &str, vol: f32) { if let Some(s) = self.sounds.get(name) { play_sound(s, PlaySoundParams { volume: vol, looped: false }); } }
}

pub fn effect_library() -> Vec<(String, Vec<f32>)> {
    let mut v: Vec<(String, Vec<f32>)> = Vec::new();
    let mut add = |name: &str, s: Vec<f32>| v.push((name.to_string(), s));
    add("beep", tone(440.0, 0.18, 0.5));
    add("go", tone(880.0, 0.6, 0.55));
    add("boost", noise_burst(0.7, 0.55, 0.7, 3));
    add("draft", noise_burst(0.45, 0.8, 0.5, 31));
    add("drift_start", sweep(260.0, 560.0, 0.12, 0.4));
    add("mini_turbo", arpeggio(&[660.0, 880.0], 0.07, 0.45));
    add("pickup", arpeggio(&[523.0, 659.0, 784.0, 1047.0], 0.06, 0.45));
    add("item_ready", arpeggio(&[784.0, 1047.0], 0.09, 0.5));
    add("hit", sweep(500.0, 90.0, 0.55, 0.65));
    add("explosion", noise_burst(0.8, 0.8, 1.0, 11));
    add("lightning", noise_burst(0.5, 0.05, 0.8, 13));
    add("star", arpeggio(&[784.0, 988.0, 1175.0, 1568.0, 1175.0, 988.0], 0.07, 0.4));
    add("boo", sweep(520.0, 180.0, 0.7, 0.4));
    add("throw", sweep(300.0, 700.0, 0.15, 0.4));
    add("splash", noise_burst(0.5, 0.75, 0.7, 17));
    add("pop", noise_burst(0.12, 0.1, 0.8, 19));
    add("crash", noise_burst(0.7, 0.65, 0.9, 29));
    add("jump", sweep(320.0, 760.0, 0.3, 0.4));
    add("thud", noise_burst(0.18, 0.7, 0.6, 37));
    add("finish", arpeggio(&[523.0, 659.0, 784.0, 659.0, 784.0, 1047.0], 0.12, 0.5));
    add("final_lap", arpeggio(&[523.0, 659.0, 784.0, 1047.0, 784.0, 1047.0, 1319.0], 0.075, 0.5));
    add("pickup_item", arpeggio(&[523.0, 659.0, 784.0, 1047.0], 0.06, 0.45));
    v
}
