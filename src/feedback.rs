//! Decides which sound and vibration belongs to each event in the world.
//! Playing them is done by the Android app; the desktop version is silent.

use crate::android;
use crate::config::*;
use crate::world::{charge_time, grade, show_time, Bump, Event};

#[derive(Default)]
pub struct Feedback {
    /// Time since the last hit sound.
    since_bump: f32,
}

impl Feedback {
    /// Plays the events of one frame, `dt` seconds after the last one.
    pub fn play(&mut self, events: &[Event], dt: f32, sound: bool, vibrate: bool) {
        for event in events {
            if let Event::Merge { level, combo } = *event {
                play_merge(level, combo, sound, vibrate);
            }
        }
        // After the merges: a new vibration replaces the old one, and the blast matters more.
        for event in events {
            match *event {
                Event::FinaleCharge { level } => play_finale(level, false, sound, vibrate),
                Event::FinaleBlast { level } => play_finale(level, true, sound, vibrate),
                Event::Merge { .. } | Event::Bump(_) => {}
            }
        }
        self.play_loudest_bump(events, dt, sound);
    }

    /// Many balls can hit each other at once. Only the loudest hit is played, and not too often.
    fn play_loudest_bump(&mut self, events: &[Event], dt: f32, sound: bool) {
        self.since_bump += dt;
        let bumps = events.iter().filter_map(|e| if let Event::Bump(b) = e { Some(b) } else { None });
        let Some(bump) = bumps.max_by(|a, b| a.strength.total_cmp(&b.strength)) else {
            return;
        };
        if bump.strength < BUMP_SILENT || self.since_bump < BUMP_GAP {
            return;
        }
        self.since_bump = 0.0;
        if sound {
            let s = bump_sound(bump);
            android::bump(bump.wall, s.heavy, s.pitch, s.volume);
        }
    }

    pub fn music(&self, on: bool) {
        android::music(if on { MUSIC_VOLUME } else { 0 });
    }

    /// Stops the long sound and vibration of the big blast.
    pub fn hush(&self) {
        android::hush();
    }
}

fn play_merge(level: u32, combo: u32, sound: bool, vibrate: bool) {
    let m = merge_feedback(level, combo);
    let volume = if sound { m.volume } else { 0 };
    let shake_power = if vibrate { m.shake_power } else { 0 };
    android::merge(m.sound, m.pitch, volume, m.shake_ms, shake_power);
}

fn play_finale(level: u32, blast: bool, sound: bool, vibrate: bool) {
    // Smaller numbers are shorter and higher. The charge sound is as long as the longest
    // charge and is sped up to fit shorter ones; the blast sound only gets a little higher.
    let (pitch, seconds) = if blast {
        (1.3 - 0.3 * grade(level), 0.35 * show_time(level))
    } else {
        (FINALE_CHARGE[1] / charge_time(level), charge_time(level))
    };
    let volume = if sound { 100 } else { 0 };
    android::finale(blast, (pitch * 100.0) as i32, volume, (1000.0 * seconds) as i32, vibrate);
}

#[derive(Debug, PartialEq)]
struct MergeFeedback {
    /// Which merge sound: 0 for making a 2, up to 10 for 2048 and above.
    sound: i32,
    /// Playing speed in percent; faster is higher. Android allows 50 to 200.
    pitch: i32,
    /// In percent.
    volume: i32,
    shake_ms: i32,
    /// 1 to 255.
    shake_power: i32,
}

/// Bigger numbers and longer combos are louder and shake more; combos also sound higher.
fn merge_feedback(level: u32, combo: u32) -> MergeFeedback {
    let level = level.min(12) as i32;
    let extra = combo.clamp(1, 11) as i32 - 1; // combos after the first merge
    let note = COMBO_NOTES[(extra as usize).min(COMBO_NOTES.len() - 1)];
    let [volume, volume_level, volume_combo] = MERGE_VOLUME;
    let [ms, ms_level, ms_combo, ms_max] = MERGE_SHAKE_MS;
    let [power, power_level, power_combo] = MERGE_SHAKE_POWER;
    MergeFeedback {
        sound: (level - 1).min(10),
        pitch: (100.0 * 2f32.powf(note as f32 / 12.0)).round() as i32,
        volume: (volume + volume_level * level + volume_combo * extra).min(100),
        shake_ms: (ms + ms_level * level + ms_combo * extra).min(ms_max),
        shake_power: (power + power_level * level + power_combo * extra).min(255),
    }
}

struct BumpSound {
    /// Use the recording of a heavy hit.
    heavy: bool,
    /// Playing speed in percent. Bigger balls sound lower.
    pitch: i32,
    /// In thousandths: these sounds are so soft that percent would be too coarse.
    volume: i32,
}

fn bump_sound(bump: &Bump) -> BumpSound {
    let [light_max, heavy_max] = if bump.wall { WALL_BUMP_VOLUME } else { BALL_BUMP_VOLUME };
    let s = bump.strength;
    let heavy = s >= BUMP_HEAVY;
    // Weaker hits are up to 5 (light) or 6 (heavy) decibels below the loudest one.
    let (max, below) = if heavy {
        (heavy_max, 6.0 * (1.0 - s) / (1.0 - BUMP_HEAVY))
    } else {
        (light_max, 5.0 * (BUMP_HEAVY - s) / BUMP_HEAVY)
    };
    BumpSound {
        heavy,
        pitch: (115.0 * 0.95f32.powi(bump.level.min(TOP_LEVEL) as i32)).round() as i32,
        volume: (1000.0 * max * 10f32.powf(-below / 20.0)).round() as i32,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grows_with_combo_and_number_within_limits() {
        for level in 1..15 {
            for combo in 1..15 {
                let f = merge_feedback(level, combo);
                assert!((50..=200).contains(&f.pitch) && f.volume <= 100 && f.shake_power <= 255);
                let (more, bigger) = (merge_feedback(level, combo + 1), merge_feedback(level + 1, combo));
                assert!(more.pitch >= f.pitch && more.shake_power >= f.shake_power);
                assert!(bigger.shake_power >= f.shake_power && bigger.shake_ms >= f.shake_ms);
            }
        }
        assert!(merge_feedback(1, 3).pitch > merge_feedback(1, 2).pitch);
        assert_eq!([1, 4, 11, 13].map(|l| merge_feedback(l, 1).sound), [0, 3, 10, 10]);
    }

    #[test]
    fn bumps_are_much_quieter_than_merges_and_grow_with_impact() {
        for wall in [false, true] {
            let volume = |s: f32| bump_sound(&Bump { strength: s, level: 2, wall }).volume;
            assert!((1..20).all(|i| volume(i as f32 / 20.0) <= volume((i + 1) as f32 / 20.0)));
            assert!(volume(0.06) > 0 && volume(1.0) < 10 * merge_feedback(1, 1).volume / 2);
        }
    }
}
