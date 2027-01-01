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
fn waiting_walls(line: f32) -> [Wall; 3] {
    [wall(vec2(1.0, 0.0), LEFT), wall(vec2(-1.0, 0.0), -RIGHT), wall(vec2(0.0, -1.0), -line)]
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
    /// Moves the launched balls, then merges equal ones that touched. Launched balls fly past
    /// waiting ones, but merge with equal numbers on their way.
    pub(super) fn launched_step(&mut self) {
        let mut touching = self.move_balls(false, GRAVITY, STEP, &container_walls());
        for (i, b) in self.balls.iter().enumerate() {
            for (j, a) in self.balls[..i].iter().enumerate() {
                let overlap = || a.center().distance(b.center()) < 0.85 * (a.radius() + b.radius());
                if a.waiting != b.waiting && can_merge(a, b, self.blast_level) && overlap() {
                    touching.push((j, i));
                }
            }
        }
        self.merge(&touching);
    }

    /// Moves and merges the waiting balls: the harder the game, the faster they move.
    pub(super) fn waiting_step(&mut self) {
        let steps = DIFFICULTIES[self.difficulty].waiting_speed;
        for _ in 0..steps {
            let time = STEP / steps as f32;
            let touching = self.move_balls(true, WAITING_GRAVITY, time, &waiting_walls(self.line));
            self.merge(&touching);
        }
    }

    /// One physics step for either the waiting or the launched balls. The two do not push each other.
    /// Moves them, corrects their positions a few times (shape, other balls, walls) and works out
    /// the new speeds. `time` is how much their timers advance. Returns the pairs that can merge.
    fn move_balls(&mut self, waiting: bool, gravity: f32, time: f32, walls: &[Wall]) -> Vec<(usize, usize)> {
        let mut pairs = Vec::new();
        for ball in self.balls.iter_mut().filter(|b| b.waiting == waiting) {
            ball.cooldown = (ball.cooldown - time).max(0.0);
            ball.quiet = (ball.quiet - time).max(0.0);
            ball.predict(gravity);
        }
        // Speeds before anything is corrected tell how hard the balls hit.
        let speeds: Vec<Vec2> = self.balls.iter().map(Body::velocity).collect();
        for round in 0..ITERATIONS {
            let first_round = round == 0;
            for ball in self.balls.iter_mut().filter(|b| b.waiting == waiting) {
                ball.solve_shape();
            }
            self.solve_ball_contacts(waiting, first_round, &speeds, &mut pairs);
            for (ball, &velocity) in self.balls.iter_mut().zip(&speeds).filter(|(b, _)| b.waiting == waiting)
            {
                if first_round && ball.quiet == 0.0 && velocity.length() > BUMP_MIN {
                    if let Some(strength) = bump_strength(ball.wall_speed(velocity, walls)) {
                        self.events.push(Event::Bump(Bump { strength, level: ball.level, wall: true }));
                        ball.quiet = BUMP_REST;
                    }
                }
                ball.solve_walls(walls);
            }
        }
        for ball in self.balls.iter_mut().filter(|b| b.waiting == waiting) {
            ball.finish();
        }
        pairs
    }

    /// Checks every pair of waiting or launched balls: pushes overlapping ones apart, adds equal ones to
    /// `pairs` for merging, and reports hits.
    fn solve_ball_contacts(
        &mut self,
        waiting: bool,
        first_round: bool,
        speeds: &[Vec2],
        pairs: &mut Vec<(usize, usize)>,
    ) {
        // Comparing the boxes around the balls is quick and rules out most pairs.
        // Balls move a little during the corrections, so leave some room.
        const ROOM: f32 = 3.0;
        let boxes: Vec<(Vec2, Vec2)> = self.balls.iter().map(Body::bounds).collect();
        for i in 1..self.balls.len() {
            let (before, rest) = self.balls.split_at_mut(i);
            let b = &mut rest[0];
            if b.waiting != waiting {
                continue;
            }
            for (j, a) in before.iter_mut().enumerate() {
                let ((a_min, a_max), (b_min, b_max)) = (boxes[j], boxes[i]);
                if a_min.cmpgt(b_max + ROOM).any() || b_min.cmpgt(a_max + ROOM).any() {
                    continue;
                }
                // Launched balls fly past waiting ones.
                if a.waiting != b.waiting || !collide(a, b) {
                    continue;
                }
                if can_merge(a, b, self.blast_level) {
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

/// Equal numbers merge, except right after another merge or when they are about to blow up.
fn can_merge(a: &Body, b: &Body, blast_level: u32) -> bool {
    a.level == b.level && a.level < blast_level.min(MAX_LEVEL) && a.cooldown + b.cooldown == 0.0
}

/// From 0 to 1, or None if the hit is too slow to count.
fn bump_strength(speed: f32) -> Option<f32> {
    (speed > BUMP_MIN).then(|| ((speed - BUMP_MIN) / (BUMP_MAX - BUMP_MIN)).min(1.0))
}
