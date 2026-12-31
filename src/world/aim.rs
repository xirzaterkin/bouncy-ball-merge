//! Picking up a waiting ball, aiming and launching it.

use super::{Body, World};
use crate::config::*;
use crate::input::Pointer;
use macroquad::prelude::Vec2;

/// A drag in progress.
#[derive(Clone, Copy)]
pub struct Aim {
    /// Index of the held ball in `World::balls`.
    pub ball: usize,
    start: Vec2,
    now: Vec2,
}

impl Aim {
    /// Power from 0 to 1. None if the drag is too short to launch.
    pub fn power(&self) -> Option<f32> {
        let length = self.start.distance(self.now);
        (length >= DRAG_MIN).then(|| (length / DRAG_MAX).min(1.0))
    }

    /// The ball flies opposite to the drag, like with a slingshot.
    fn velocity(&self) -> Option<Vec2> {
        let direction = (self.start - self.now).normalize_or_zero();
        self.power().map(|power| direction * power * SPEED_MAX)
    }
}

impl World {
    /// Handles a pointer event, in world coordinates.
    pub fn pointer(&mut self, event: Pointer) {
        match event {
            Pointer::Press(p) => self.aim = self.pick(p).map(|ball| Aim { ball, start: p, now: p }),
            Pointer::Move(p) => {
                if let Some(aim) = &mut self.aim {
                    aim.now = p;
                }
            }
            Pointer::Release(p) => {
                if let Some(aim) = self.aim.take() {
                    if let Some(velocity) = (Aim { now: p, ..aim }).velocity() {
                        let ball = &mut self.balls[aim.ball];
                        ball.launch(velocity);
                        ball.quiet = BUMP_REST; // launching makes no sound
                    }
                }
            }
            Pointer::Cancel => self.aim = None,
        }
    }

    /// The waiting ball at or close to `p`.
    fn pick(&self, p: Vec2) -> Option<usize> {
        (0..self.balls.len())
            .filter(|&i| self.balls[i].waiting)
            .map(|i| (i, self.balls[i].distance_to(p)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .filter(|&(_, distance)| distance <= PICK_MARGIN)
            .map(|(i, _)| i)
    }

    /// Points along the path the held ball would take in the next 0.6 seconds,
    /// or sooner in faster difficulties.
    /// Uses the real physics in an empty world: walls count, other balls do not.
    pub fn preview(&self) -> Vec<Vec2> {
        const DOTS: usize = 12;
        const STEPS_PER_DOT: usize = 12;
        let Some((aim, velocity)) = self.aim.and_then(|a| Some((a, a.velocity()?))) else {
            return Vec::new();
        };
        let held = &self.balls[aim.ball];
        let mut ghost = World::new(0);
        ghost.difficulty = self.difficulty;
        ghost.balls.push(Body::waiting(held.center(), held.level));
        ghost.balls[0].launch(velocity);
        (0..DOTS)
            .map(|_| {
                for _ in 0..STEPS_PER_DOT {
                    ghost.physics_step();
                }
                ghost.balls[0].center()
            })
            .collect()
    }
}
