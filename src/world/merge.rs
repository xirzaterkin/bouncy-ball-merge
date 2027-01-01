//! Merging two equal balls into the next number, with combos and points.

use super::{number, Body, Event, World};
use crate::config::*;
use macroquad::prelude::Vec2;

/// The effect of one merge. Only for the picture.
pub struct Burst {
    pub center: Vec2,
    pub level: u32,
    pub combo: u32,
    /// Makes every burst look a little different.
    pub seed: f32,
    pub age: f32,
}

#[derive(Clone, Copy, PartialEq)]
pub enum BurstKind {
    /// Up to 8.
    Smoke,
    /// 16 to 64.
    Rays,
    /// 128 and above.
    Fire,
}

impl Burst {
    pub fn kind(&self) -> BurstKind {
        match self.level {
            0..=3 => BurstKind::Smoke,
            4..=6 => BurstKind::Rays,
            _ => BurstKind::Fire,
        }
    }

    /// How long it lasts.
    pub fn time(&self) -> f32 {
        BURST_TIME[self.kind() as usize]
    }

    /// How much bigger the combo makes it.
    pub fn scale(&self) -> f32 {
        (1.0 + COMBO_GROW * self.combo.saturating_sub(1) as f32).min(COMBO_GROW_MAX)
    }
}

impl World {
    /// Merges pairs of touching equal balls, given by their indexes.
    /// A ball takes part in one merge per step at most.
    pub(super) fn merge(&mut self, pairs: &[(usize, usize)]) {
        let held = self.aim.map(|a| a.ball);
        let mut used = vec![false; self.balls.len()];
        let mut merged = Vec::new();
        let mut held_merged = None;
        for &(i, j) in pairs {
            let holding = held == Some(i) || held == Some(j);
            // A passing ball must not take away the ball the player is aiming with.
            let steals_held_ball = holding && self.balls[i].waiting != self.balls[j].waiting;
            if used[i] || used[j] || steals_held_ball {
                continue;
            }
            used[i] = true;
            used[j] = true;
            if holding {
                held_merged = Some(merged.len());
            }
            merged.push(Body::merged(&self.balls[i], &self.balls[j]));
        }
        if merged.is_empty() {
            return;
        }

        // Used balls go away and new ones are added at the end, so the indexes change.
        // Keep aiming at the same ball, or at the new one if the held ball merged.
        let kept = used.iter().filter(|u| !**u).count();
        if let Some(aim) = &mut self.aim {
            aim.ball = match held_merged {
                Some(k) => kept + k,
                None => used[..aim.ball].iter().filter(|u| !**u).count(),
            };
        }
        let mut used = used.into_iter();
        self.balls.retain(|_| !used.next().unwrap());
        for new in &merged {
            self.push_neighbors(new);
            self.count_merge(new);
        }
        self.balls.append(&mut merged);
    }

    /// The new ball swells up and pushes the balls around it away.
    fn push_neighbors(&mut self, new: &Body) {
        let center = new.center();
        let full_size = if new.waiting { WAITING_SIZE } else { 1.0 };
        for ball in self.balls.iter_mut().filter(|b| b.waiting == new.waiting) {
            let away = ball.center() - center;
            let gap = away.length() - radius(new.level) * full_size - ball.radius();
            let strength = (1.0 - gap / MERGE_PUSH_RANGE).clamp(0.0, 1.0);
            ball.push(away.normalize_or_zero() * strength * MERGE_PUSH_SPEED);
        }
    }

    /// Combo, points and effect of one merge.
    fn count_merge(&mut self, new: &Body) {
        let (center, level) = (new.center(), new.level);
        self.combo = if self.combo_age <= COMBO_TIME { self.combo + 1 } else { 1 };
        self.combo_age = 0.0;
        self.combo_at = center;
        // A changed save file can hold the highest possible score; adding must not overflow.
        self.score = self.score.saturating_add(number(level) * self.combo as u64);
        let (combo, seed) = (self.combo, center.x + center.y);
        self.bursts.push(Burst { center, level, combo, seed, age: 0.0 });
        self.events.push(Event::Merge { level, combo });
    }
}
