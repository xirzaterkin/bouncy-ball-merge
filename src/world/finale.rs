//! The big blast: a ball that reaches the chosen number charges up, blows up,
//! disappears and pushes the others away. Only rules and times; see `draw/finale.rs`
//! for the picture.

use super::{number, Body, Event, World};
use crate::config::*;
use macroquad::prelude::{vec2, Vec2};

pub struct Finale {
    /// Center and size of the ball. They follow it while it charges and stay put afterwards.
    pub center: Vec2,
    pub radius: f32,
    pub level: u32,
    /// Time since the charge began.
    pub age: f32,
}

/// How big the show is: 0 for 128, 1 for 2048 and above.
pub fn grade(level: u32) -> f32 {
    let smallest = BLAST_LEVELS[1] as f32;
    ((level as f32 - smallest) / (TOP_LEVEL as f32 - smallest)).clamp(0.0, 1.0)
}

/// Seconds a ball of this level charges up.
pub fn charge_time(level: u32) -> f32 {
    FINALE_CHARGE[0] + (FINALE_CHARGE[1] - FINALE_CHARGE[0]) * grade(level)
}

/// Seconds the effect lasts after the blast.
pub fn show_time(level: u32) -> f32 {
    FINALE_SHOW[0] + (FINALE_SHOW[1] - FINALE_SHOW[0]) * grade(level)
}

impl Finale {
    pub fn is_charging(&self) -> bool {
        self.age < charge_time(self.level)
    }

    pub fn bonus(&self) -> u64 {
        FINALE_BONUS * number(self.level)
    }
}

impl World {
    /// Changes the number that sets off the blast. Works at once: balls that are
    /// already big enough go off one after another.
    pub fn set_blast_level(&mut self, level: u32) {
        self.blast_level = level;
        // Without any points yet, it is as if the game had started with this setting.
        self.record_level = if self.score == 0 { level } else { self.record_level.min(level) };
        // A ball that is still charging is judged again; a blast that has begun plays to its end.
        if self.finale.as_ref().is_some_and(|f| f.is_charging()) {
            self.finale = None;
        }
    }

    /// Starts, runs and ends the blast. It only looks for a big enough ball, so nothing about
    /// it has to be saved: when a saved game is opened again, the ball simply starts to charge anew.
    pub(super) fn update_finale(&mut self) {
        let big_ball = self.balls.iter().position(|b| b.level >= self.blast_level);
        let Some(finale) = &mut self.finale else {
            if let Some(i) = big_ball {
                let ball = &self.balls[i];
                let (center, radius, level) = (ball.center(), ball.radius(), ball.level);
                self.finale = Some(Finale { center, radius, level, age: 0.0 });
                self.events.push(Event::FinaleCharge { level });
            }
            return;
        };
        let was_charging = finale.is_charging();
        finale.age += STEP;
        if let (true, Some(i)) = (was_charging, big_ball) {
            finale.center = self.balls[i].center();
            finale.radius = self.balls[i].radius();
            if !finale.is_charging() {
                self.blow_up(i);
            }
        } else if finale.age >= charge_time(finale.level) + show_time(finale.level) {
            self.finale = None;
        }
    }

    fn blow_up(&mut self, i: usize) {
        let Some(finale) = &self.finale else { return };
        let (center, level) = (finale.center, finale.level);
        self.score = self.score.saturating_add(finale.bonus());
        let gone = self.balls.remove(i);
        // The balls after it moved up by one place; keep aiming at the same ball.
        self.aim = self.aim.filter(|a| a.ball != i);
        if let Some(aim) = self.aim.as_mut().filter(|a| a.ball > i) {
            aim.ball -= 1;
        }
        // Waiting balls are neither pushed nor push others: they could leave the screen.
        if !gone.waiting {
            let speed = FINALE_PUSH * (0.6 + 0.4 * grade(level));
            for ball in self.balls.iter_mut().filter(|b| !b.waiting) {
                ball.push((ball.center() - center).normalize_or_zero() * speed);
            }
        }
        self.events.push(Event::FinaleBlast { level });
    }

    /// A small scene for trying out the blast: two balls are about to meet and
    /// become a ball of `blast_level`.
    pub fn demo(blast_level: u32) -> Self {
        let mut world = Self::new(1);
        world.spawn_in = f32::MAX;
        world.blast_level = blast_level;
        let half = blast_level - 1;
        let r = radius(half);
        for (x, y, level) in [
            (270.0 - 0.37 * r, BOTTOM - r, half),
            (270.0 + 0.35 * r, BOTTOM - 3.05 * r, half),
            (90.0, 480.0, 5),
            (450.0, 600.0, 3),
            (480.0, 860.0, 1),
        ] {
            world.balls.push(Body::new(vec2(x, y), level));
        }
        for (x, level) in [(120.0, 2), (330.0, 3), (430.0, 0)] {
            let y = LINE - radius(level) * WAITING_SIZE;
            world.balls.push(Body::waiting(vec2(x, y), level));
        }
        world
    }
}
