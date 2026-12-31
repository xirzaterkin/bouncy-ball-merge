//! Turns a running game into text and back. `save.rs` puts it into the save file.
//!
//! Format: one line for the game, then one line for each ball, numbers separated by
//! spaces. Players have files in this format: when you change it, old files must still load.

use super::{Body, World};
use crate::config::*;
use macroquad::prelude::{vec2, Vec2};

/// Real games stay far below this. More balls than this mean that the file is damaged, and
/// they would make the physics so slow that the game freezes.
const MAX_BALLS: usize = 100;

impl World {
    pub fn to_text(&self) -> String {
        let mut text = format!(
            "{} {} {} {} {} {}\n",
            self.score,
            self.spawn_in,
            self.spawn_gap,
            self.random_state,
            self.record_level,
            self.record_difficulty
        );
        for ball in &self.balls {
            text += &ball.to_text();
            text.push('\n');
        }
        text
    }

    /// Reads the result of `to_text`. Returns None if anything in it is wrong.
    pub fn from_text(text: &str) -> Option<Self> {
        let mut lines = text.lines();
        let head: Vec<&str> = lines.next()?.split(' ').collect();
        let [score, spawn_in, spawn_gap, random_state, ref records @ ..] = head[..] else {
            return None;
        };
        if text.lines().count() > 1 + MAX_BALLS {
            return None;
        }
        let mut world = Self::new(0);
        world.random_state = random_state.parse().ok().filter(|&r| r != 0)?;
        world.score = score.parse().ok()?;
        // Older files do not have these numbers. Back then the blast was always at 2048,
        // and there was only the easiest difficulty.
        world.record_level = records.first().map_or(Some(TOP_LEVEL), |r| r.parse().ok())?;
        let known = |d: &usize| *d < DIFFICULTIES.len();
        world.record_difficulty = records.get(1).map_or(Some(0), |r| r.parse().ok().filter(known))?;
        world.spawn_in = spawn_in.parse().ok().filter(|t| (0.0..=SPAWN_START).contains(t))?;
        world.spawn_gap = spawn_gap.parse().ok().filter(|t| (SPAWN_MIN..=SPAWN_START).contains(t))?;
        world.balls = lines.map(Body::from_text).collect::<Option<_>>()?;
        Some(world)
    }
}

/// Numbers at the start of a ball's line, before its points.
const BALL_HEAD: usize = 4;

impl Body {
    /// Level, waiting (0 or 1), cooldown and over; then position and speed of every point.
    fn to_text(&self) -> String {
        let mut text = format!("{} {} {:.3} {:.3}", self.level, self.waiting as u8, self.cooldown, self.over);
        for p in &self.points {
            text += &format!(" {:.2} {:.2} {:.1} {:.1}", p.pos.x, p.pos.y, p.vel.x, p.vel.y);
        }
        text
    }

    fn from_text(line: &str) -> Option<Self> {
        let v: Vec<f32> = line.split(' ').map(|w| w.parse().ok()).collect::<Option<_>>()?;
        if v.len() < BALL_HEAD || v.iter().any(|x| !x.is_finite() || x.abs() > 1e5) {
            return None;
        }
        if v[0] < 0.0 || v[0] as u32 > MAX_LEVEL {
            return None;
        }
        let mut body = Self::new(Vec2::ZERO, v[0] as u32);
        if v.len() != BALL_HEAD + body.points.len() * 4 {
            return None;
        }
        body.waiting = v[1] != 0.0;
        // Out of range, these would make a ball that never merges or never loses.
        body.cooldown = v[2].clamp(0.0, MERGE_PAUSE);
        body.over = v[3].clamp(0.0, OVER_TIME);
        body.size = if body.waiting { WAITING_SIZE } else { 1.0 };
        for (p, w) in body.points.iter_mut().zip(v[BALL_HEAD..].chunks_exact(4)) {
            p.pos = vec2(w[0], w[1]);
            p.prev = p.pos;
            p.vel = vec2(w[2], w[3]);
        }
        Some(body)
    }

    /// For files from before the dashed line moved up: the area for waiting balls was
    /// twice as high then, so squeeze these balls into the smaller one.
    pub fn fit_old_waiting_area(&mut self) {
        const OLD_LINE: f32 = 250.0;
        if self.waiting {
            for p in &mut self.points {
                p.pos.y = LINE - (OLD_LINE - p.pos.y) * (LINE - TOP) / (OLD_LINE - TOP);
                p.prev = p.pos;
                p.vel = Vec2::ZERO;
            }
        }
    }
}
