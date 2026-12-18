//! The Deezer station's volume, adjustable from the radio wheel: hold d-pad left (the wheel) and press d-pad up / down
//! (pad.rs; on the keyboard hold the left arrow and press up / down), 0 to 150 % in 5 % steps. 100 % plays as loud as
//! the game's own stations (inject.rs raises the blocks by the carrier's headroom; Deezer normalizes to -14 LUFS, the
//! game's stations' target). Above 100 % the station is turned up past the game's stations: louder, and a song mastered
//! hot can clip. link.rs shows the level in the wheel in place of the song title while it changes.
//!
//! inject.rs ramps our audio to gain() so a step does not click. The level is kept in vi_radio_volume.txt next to the
//! DLL, so it carries over game starts; `volume = 80` in vi_radio.toml sets the starting point each launch instead
//! (and wins over the kept level).
use crate::log;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

pub const MIN: i32 = 0;
pub const MAX: i32 = 150;
pub const DEFAULT: i32 = 100;
pub const STEP: i32 = 5;

/// Percent (0..=MAX).
static PERCENT: AtomicU32 = AtomicU32::new(DEFAULT as u32);
/// PERCENT / 100, read by inject.rs's mixer block.
static GAIN: AtomicU32 = AtomicU32::new(0x3f80_0000);

pub fn percent() -> i32 { PERCENT.load(Ordering::Relaxed) as i32 }
pub fn gain() -> f32 { f32::from_bits(GAIN.load(Ordering::Relaxed)) }

/// A step from `cur` by `delta` percent, clamped to MIN..=MAX.
pub fn stepped(cur: i32, delta: i32) -> i32 { cur.saturating_add(delta).clamp(MIN, MAX) }

fn store(p: i32) -> i32 {
    let p = p.clamp(MIN, MAX);
    PERCENT.store(p as u32, Ordering::Relaxed);
    GAIN.store((p as f32 / 100.0).to_bits(), Ordering::Relaxed);
    p
}

fn file() -> PathBuf { crate::our_dir().join("vi_radio_volume.txt") }

fn parse(t: &str) -> Option<i32> { t.split_whitespace().next()?.parse::<i32>().ok().map(|p| p.clamp(MIN, MAX)) }

/// Start of the link thread: vi_radio.toml `volume` if set, else the kept level, else 100 %.
pub fn load(toml: Option<f64>) {
    let from_toml = toml.map(|v| v.round() as i32);
    let kept = std::fs::read_to_string(file()).ok().and_then(|t| parse(&t));
    let p = store(from_toml.or(kept).unwrap_or(DEFAULT));
    let how = if from_toml.is_some() { " (vi_radio.toml)" } else if kept.is_some() { " (kept)" } else { "" };
    log(&format!("volume: {p} %{how}"));
}

fn save(p: i32) {
    if let Err(e) = std::fs::write(file(), format!("{p}\n")) { log(&format!("volume: cannot save {p} % ({e})")); }
}

/// Up (`delta` > 0) or down from the wheel, clamped to 0..150 %, saved. Returns the new percent.
pub fn adjust(delta: i32) -> i32 {
    let p = store(stepped(percent(), delta));
    save(p);
    log(&format!("volume: {p} %"));
    p
}

/// What the wheel shows while the level changes: "Volume 85 %".
pub fn label(p: i32) -> String { format!("Volume {p} %") }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_stay_in_range() {
        assert_eq!(stepped(100, STEP), 105);
        assert_eq!(stepped(100, -STEP), 95);
        assert_eq!(stepped(MAX, STEP), MAX);
        assert_eq!(stepped(MIN, -STEP), MIN);
        assert_eq!(stepped(148, STEP), MAX);
        assert_eq!(stepped(2, -STEP), MIN);
    }

    #[test]
    fn file_parsing() {
        assert_eq!(parse("80\n"), Some(80));
        assert_eq!(parse("  85 "), Some(85));
        assert_eq!(parse("999"), Some(MAX));
        assert_eq!(parse("-20"), Some(MIN));
        assert_eq!(parse("loud"), None);
        assert_eq!(parse(""), None);
    }

    #[test]
    fn label_text() {
        assert_eq!(label(0), "Volume 0 %");
        assert_eq!(label(85), "Volume 85 %");
        assert_eq!(label(150), "Volume 150 %");
    }

    #[test]
    fn gain_follows_percent() {
        let old = percent();
        store(50);
        assert!((gain() - 0.5).abs() < 1e-6);
        store(150);
        assert!((gain() - 1.5).abs() < 1e-6);
        store(0);
        assert_eq!(gain(), 0.0);
        store(old);
    }
}
