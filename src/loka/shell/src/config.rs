use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use serde::{Deserialize, Serialize};

pub static SOUNDS: AtomicBool = AtomicBool::new(true);
pub static SANS: AtomicBool = AtomicBool::new(true);
pub static LOUD: AtomicBool = AtomicBool::new(true);

pub fn max_volume() -> f32 {
    if LOUD.load(Ordering::Relaxed) { 1.5 } else { 1.0 }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Config {
    pub clock24: bool,
    pub seconds: bool,
    pub sounds: bool,
    pub toast_secs: u64,
    pub dnd: bool,
    pub sans: bool,
    pub term_opacity: u8,
    /// Night light: on/off, the daily window (hours) and the warmth in kelvin.
    pub night_light: bool,
    pub night_from: u8,
    pub night_to: u8,
    pub night_k: u32,
    pub loud: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self { clock24: true, seconds: false, sounds: true, toast_secs: 5, dnd: false, sans: true, term_opacity: 90, night_light: false, night_from: 20, night_to: 7, night_k: 3400, loud: true }
    }
}

pub fn home() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
}

pub fn assets() -> PathBuf {
    home().join("dotfiles/src/loka")
}

fn path() -> PathBuf {
    home().join(".config/loka/shell.json")
}

impl Config {
    pub fn load() -> Self {
        let c: Config = std::fs::read_to_string(path()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        SOUNDS.store(c.sounds, Ordering::Relaxed);
        SANS.store(c.sans, Ordering::Relaxed);
        LOUD.store(c.loud, Ordering::Relaxed);
        c
    }

    pub fn save(&self) {
        SOUNDS.store(self.sounds, Ordering::Relaxed);
        SANS.store(self.sans, Ordering::Relaxed);
        LOUD.store(self.loud, Ordering::Relaxed);
        let p = path();
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        if let Ok(s) = serde_json::to_string_pretty(self) {
            let tmp = p.with_extension("json.tmp");
            if std::fs::write(&tmp, s).is_ok() {
                let _ = std::fs::rename(tmp, p);
            }
        }
    }
}
