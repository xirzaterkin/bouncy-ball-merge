//! The rules of the game: new balls, launching, merging, scoring and losing.
//!
//! This part knows nothing about drawing, sound or the phone. Whatever happens is
//! reported as a list of `Event`s, and the other parts decide what to show or play.
//!
//! - `body`: one soft ball
//! - `physics`: one step of movement for all balls, walls and collisions
//! - `aim`: picking up, aiming and launching a ball
//! - `merge`: merging, combos and points
//! - `finale`: the big blast
//! - `save_text`: turning a world into text and back

mod aim;
mod body;
mod finale;
mod merge;
mod physics;
mod save_text;
#[cfg(test)]
mod tests;

pub use aim::Aim;
pub use body::Body;
pub use finale::{charge_time, grade, show_time, Finale};
pub use merge::{Burst, BurstKind};
pub use physics::Bump;

use crate::config::*;
use macroquad::prelude::{vec2, Vec2};

/// Something that just happened. To add a sound or an effect for something new,
/// add an event here and handle it in `feedback.rs`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Event {
    /// Two balls became one of this level.
    Merge { level: u32, combo: u32 },
    /// A ball hit something.
    Bump(Bump),
    /// A ball of this level starts to charge up...
    FinaleCharge { level: u32 },
    /// ...and goes off.
    FinaleBlast { level: u32 },
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Loss {
    /// The pile below went over the dashed line.
    PiledUp,
    /// A part of a waiting ball was outside the top.
    PushedOut,
}

pub struct World {
    pub balls: Vec<Body>,
    /// Merge effects being shown. They do not change the game.
    pub bursts: Vec<Burst>,
    pub aim: Option<Aim>,
    pub finale: Option<Finale>,
    pub score: u64,
    /// Merges in a row, time since the last one, and where it was.
    pub combo: u32,
    pub combo_age: f32,
    pub combo_at: Vec2,
    pub loss: Option<Loss>,
    /// Current height of the dashed line. It moves slowly, so that it does not throw balls around.
    pub line: f32,
    /// A ball that reaches this level sets off the big blast. BLAST_OFF means never.
    pub blast_level: u32,
    /// The blast setting this game's score counts for: the lowest one used so far,
    /// because lower numbers make it easier to keep playing.
    pub record_level: u32,
    /// Index in DIFFICULTIES, and the one this game's score counts for: the easiest used so far.
    pub difficulty: usize,
    pub record_difficulty: usize,
    events: Vec<Event>,
    /// Time until the next new ball, and the current time between balls. The difficulty
    /// makes the second one shorter.
    spawn_in: f32,
    spawn_gap: f32,
    random_state: u64,
    /// Time that was too short for a full physics step, kept for the next frame.
    leftover: f32,
}

impl World {
    pub fn new(seed: u64) -> Self {
        Self {
            balls: Vec::new(),
            bursts: Vec::new(),
            aim: None,
            finale: None,
            score: 0,
            combo: 0,
            combo_age: f32::MAX,
            combo_at: Vec2::ZERO,
            loss: None,
            line: LINE,
            blast_level: TOP_LEVEL,
            record_level: TOP_LEVEL,
            difficulty: 0,
            record_difficulty: 0,
            events: Vec::new(),
            spawn_in: SPAWN_FIRST,
            spawn_gap: SPAWN_START,
            random_state: seed | 1, // must not be 0, or every random number would be 0
            leftover: 0.0,
        }
    }

    /// Moves the game forward by `dt` seconds. The physics always uses the same small
    /// step, so the game plays the same at any frame rate.
    pub fn update(&mut self, dt: f32) {
        for burst in &mut self.bursts {
            burst.age += dt;
        }
        self.bursts.retain(|b| b.age < b.time());
        // After a long freeze, catch up on 0.1 seconds at most.
        self.leftover += dt.min(0.1);
        while self.leftover >= STEP {
            self.leftover -= STEP;
            if self.loss.is_none() {
                self.tick();
            }
        }
    }

    /// Works at once, also in the middle of a game. Only the dashed line takes a moment to move.
    pub fn set_difficulty(&mut self, difficulty: usize) {
        self.difficulty = difficulty;
        self.place_line();
        // Without any points yet, it is as if the game had started with this setting.
        self.record_difficulty =
            if self.score == 0 { difficulty } else { self.record_difficulty.min(difficulty) };
    }

    /// Where the dashed line should be. It rises together with the speed of the new balls.
    fn line_target(&self) -> f32 {
        let [start, end] = DIFFICULTIES[self.difficulty].line;
        let progress = (SPAWN_START - self.spawn_gap) / (SPAWN_START - SPAWN_MIN);
        start + (end - start) * progress
    }

    /// Puts the line in its place at once if no waiting ball is in the way. Otherwise it starts
    /// just below the balls and moves up from there.
    pub fn place_line(&mut self) {
        let waiting = self.balls.iter().filter(|b| b.waiting);
        let lowest = waiting.map(|b| b.bounds().1.y).fold(self.line_target(), f32::max);
        self.line = lowest.min(LINE);
    }

    fn move_line(&mut self) {
        let way = LINE_SPEED * STEP;
        self.line += (self.line_target() - self.line).clamp(-way, way);
    }

    /// Hands over everything that happened since the last call.
    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    /// One step of the game.
    fn tick(&mut self) {
        self.combo_age += STEP;
        for _ in 0..DIFFICULTIES[self.difficulty].speed {
            self.physics_step();
        }
        self.update_finale();
        // The blast hides the balls, so meanwhile nothing new appears and nobody loses.
        if self.finale.is_none() {
            self.move_line();
            self.update_spawning();
            self.check_loss();
        }
    }

    fn update_spawning(&mut self) {
        self.spawn_in -= STEP;
        if self.spawn_in <= 0.0 {
            self.spawn();
            self.spawn_in = self.spawn_gap * DIFFICULTIES[self.difficulty].spawn_time;
            self.spawn_gap = (self.spawn_gap * SPAWN_SPEEDUP).max(SPAWN_MIN);
        }
    }

    /// Puts a random new ball just above the container and lets it fall in. Out of a few random
    /// places it takes the one with the most room, so that it does not land on top of others
    /// and stick out while there is still space next to them.
    fn spawn(&mut self) {
        let level = (self.random() * START_LEVELS as f32) as u32;
        let r = radius(level) * WAITING_SIZE;
        // How far a ball could fall at each place before it meets another one.
        let mut best = (0.0, f32::MIN);
        for _ in 0..SPAWN_PLACES {
            let x = LEFT + r + self.random() * (RIGHT - LEFT - 2.0 * r);
            let boxes = self.balls.iter().filter(|b| b.waiting).map(Body::bounds);
            let in_the_way = boxes.filter(|(min, max)| min.x < x + r && max.x > x - r);
            let floor = in_the_way.map(|(min, _)| min.y).fold(self.line, f32::min);
            if floor > best.1 {
                best = (x, floor);
            }
        }
        // If other balls are in the way, start above them, so that balls never overlap.
        let (x, floor) = best;
        self.balls.push(Body::waiting(vec2(x, floor.min(TOP) - r), level));
    }

    fn check_loss(&mut self) {
        let line = self.line;
        for ball in &mut self.balls {
            let limit = if ball.waiting { TOP } else { line };
            let is_over = ball.bounds().0.y < limit;
            let pushed_out = is_over && ball.waiting && ball.entered;
            ball.entered |= !is_over;
            ball.over = if is_over { ball.over + STEP } else { 0.0 };
            if pushed_out || ball.over >= over_time(ball) {
                self.aim = None;
                self.loss = Some(if ball.waiting { Loss::PushedOut } else { Loss::PiledUp });
            }
        }
    }

    /// How close the worst ball is to losing the game, 0 to 1: (pile below, waiting balls).
    /// Waiting balls count from half their time on, because every new ball starts outside.
    pub fn danger(&self) -> (f32, f32) {
        let worst = |waiting| {
            let balls = self.balls.iter().filter(|b| b.waiting == waiting);
            balls.map(|b| b.over / over_time(b)).fold(0.0, f32::max)
        };
        (worst(false), (worst(true) * 2.0 - 1.0).max(0.0))
    }

    /// A random number from 0 to 1 (the "xorshift" method). Its state is saved with the
    /// game, so closing and opening the app does not change which balls come next.
    fn random(&mut self) -> f32 {
        self.random_state ^= self.random_state << 13;
        self.random_state ^= self.random_state >> 7;
        self.random_state ^= self.random_state << 17;
        (self.random_state >> 40) as f32 / (1u64 << 24) as f32
    }
}

/// How long a ball may stay over its limit: the top of the container for waiting balls,
/// the dashed line for all others.
fn over_time(ball: &Body) -> f32 {
    if ball.waiting {
        ENTER_TIME
    } else {
        OVER_TIME
    }
}

/// The number shown on a ball: 1, 2, 4, 8...
pub fn number(level: u32) -> u64 {
    1 << level
}
