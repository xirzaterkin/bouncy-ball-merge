//! One step of movement for all balls, and what they hit.

use super::body::{collide, Body};
use super::{Event, World};
use crate::config::*;
use macroquad::prelude::{vec2, Vec2};

/// A flat wall. `normal` points into the container and has length 1.
/// A point is on the inside when `normal.dot(point) >= offset`.
pub struct Wall {
    pub normal: Vec2,
    pub offset: f32,
}

fn wall(normal: Vec2, offset: f32) -> Wall {
    Wall { normal, offset }
}

/// Waiting balls stay between the sides and above the dashed line. There is no wall
/// at the top: with too many balls, some are pushed out.
fn waiting_walls() -> [Wall; 3] {
    [wall(vec2(1.0, 0.0), LEFT), wall(vec2(-1.0, 0.0), -RIGHT), wall(vec2(0.0, -1.0), -LINE)]
}

/// Launched balls use the whole container, with its two slanted corners.
pub fn container_walls() -> [Wall; 6] {
    let s = std::f32::consts::FRAC_1_SQRT_2;
    let (bottom_left, bottom_right) = (vec2(s, -s), vec2(-s, -s));
    [
        wall(vec2(1.0, 0.0), LEFT),
        wall(vec2(-1.0, 0.0), -RIGHT),
        wall(vec2(0.0, 1.0), TOP),
        wall(vec2(0.0, -1.0), -BOTTOM),
        wall(bottom_left, bottom_left.dot(vec2(LEFT + BEVEL, BOTTOM))),
        wall(bottom_right, bottom_right.dot(vec2(RIGHT - BEVEL, BOTTOM))),
    ]
}

/// A ball hit a wall or another ball.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Bump {
    /// How hard, 0 to 1.
    pub strength: f32,
    /// Level of the smaller ball.
    pub level: u32,
    /// It hit a wall or the floor, not a ball.
    pub wall: bool,
}

impl World {
    /// Moves the balls, corrects their positions a few times (shape, other balls, walls),
    /// works out the new speeds, then merges equal balls that touched.
    pub(super) fn physics_step(&mut self) {
        let (container, waiting_area) = (container_walls(), waiting_walls());
        let gravity = GRAVITY * DIFFICULTIES[self.difficulty].gravity;
        let mut pairs = Vec::new();
        for ball in &mut self.balls {
            ball.cooldown = (ball.cooldown - STEP).max(0.0);
            ball.quiet = (ball.quiet - STEP).max(0.0);
            ball.predict(gravity);
        }
        // Speeds before anything is corrected tell how hard the balls hit.
        let speeds: Vec<Vec2> = self.balls.iter().map(Body::velocity).collect();
        for round in 0..ITERATIONS {
            let first_round = round == 0;
            for ball in &mut self.balls {
                ball.solve_shape();
            }
            self.solve_ball_contacts(first_round, &speeds, &mut pairs);
            for (ball, &velocity) in self.balls.iter_mut().zip(&speeds) {
                let walls: &[Wall] = if ball.waiting { &waiting_area } else { &container };
                if first_round && ball.quiet == 0.0 && velocity.length() > BUMP_MIN {
                    if let Some(strength) = bump_strength(ball.wall_speed(velocity, walls)) {
                        self.events.push(Event::Bump(Bump { strength, level: ball.level, wall: true }));
                        ball.quiet = BUMP_REST;
                    }
                }
                ball.solve_walls(walls);
            }
        }
        for ball in &mut self.balls {
            ball.finish();
        }
        self.merge(&pairs);
    }

    /// Checks every pair of balls: pushes overlapping ones apart, adds equal ones to
    /// `pairs` for merging, and reports hits.
    fn solve_ball_contacts(&mut self, first_round: bool, speeds: &[Vec2], pairs: &mut Vec<(usize, usize)>) {
        // Comparing the boxes around the balls is quick and rules out most pairs.
        // Balls move a little during the corrections, so leave some room.
        const ROOM: f32 = 3.0;
        let boxes: Vec<(Vec2, Vec2)> = self.balls.iter().map(Body::bounds).collect();
        for i in 1..self.balls.len() {
            let (before, rest) = self.balls.split_at_mut(i);
            let b = &mut rest[0];
            for (j, a) in before.iter_mut().enumerate() {
                let ((a_min, a_max), (b_min, b_max)) = (boxes[j], boxes[i]);
                if a_min.cmpgt(b_max + ROOM).any() || b_min.cmpgt(a_max + ROOM).any() {
                    continue;
                }
                let touching = if a.waiting == b.waiting {
                    collide(a, b)
                } else {
                    // Launched balls fly past waiting ones, but equal numbers still merge.
                    first_round
                        && a.level == b.level
                        && a.center().distance(b.center()) < 0.85 * (a.radius() + b.radius())
                };
                if !touching {
                    continue;
                }
                let can_merge = a.level == b.level
                    && a.level < self.blast_level.min(MAX_LEVEL)
                    && a.cooldown + b.cooldown == 0.0;
                if can_merge {
                    pairs.push((j, i));
                } else if first_round && a.quiet == 0.0 && b.quiet == 0.0 {
                    // Balls resting against each other have almost no speed towards each other.
                    let towards = (b.center() - a.center()).normalize_or_zero();
                    let speed = (speeds[j] - speeds[i]).dot(towards);
                    if let Some(strength) = bump_strength(speed) {
                        let level = a.level.min(b.level);
                        self.events.push(Event::Bump(Bump { strength, level, wall: false }));
                        (a.quiet, b.quiet) = (BUMP_REST, BUMP_REST);
                    }
                }
            }
        }
    }
}

/// From 0 to 1, or None if the hit is too slow to count.
fn bump_strength(speed: f32) -> Option<f32> {
    (speed > BUMP_MIN).then(|| ((speed - BUMP_MIN) / (BUMP_MAX - BUMP_MIN)).min(1.0))
}
