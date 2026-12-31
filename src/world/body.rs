//! One soft ball: a ring of points, moved with "position based dynamics" (PBD).
//!
//! Each physics step has three parts:
//! 1. `predict` moves every point by its speed and gravity.
//! 2. The `solve_...` functions correct the positions directly: keep the ball round, keep its
//!    outline and area, keep it out of walls and other balls.
//! 3. `finish` works out the new speed from how far each point really moved.
//!
//! There is no number for bounciness: a squashed ball pushes itself back into shape, and
//! that is the bounce.

use super::physics::Wall;
use crate::config::*;
use macroquad::prelude::{vec2, Vec2};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy)]
pub struct Point {
    pub pos: Vec2,
    /// Position at the start of this step.
    pub prev: Vec2,
    pub vel: Vec2,
    /// Where the point sits around the center of a round, full-size ball.
    rest: Vec2,
}

pub struct Body {
    pub level: u32,
    /// Still above the dashed line, not launched yet. Waiting and launched balls do not collide.
    pub waiting: bool,
    /// Time until it may merge.
    pub cooldown: f32,
    /// How long it has been over the limit without a break.
    pub over: f32,
    /// Time until it may make another hit sound.
    pub quiet: f32,
    /// Current size, where 1 is normal. Waiting balls are smaller.
    pub(super) size: f32,
    /// Extra weight after a hard launch, as a multiple of its own weight. Fades to 0.
    thrust: f32,
    pub(super) points: Vec<Point>,
    /// 1 / mass of one point at normal size. The mass of a ball grows with its area.
    inv_mass: f32,
    /// Distance between neighboring points, and area, at normal size.
    edge_len: f32,
    area: f32,
}

impl Body {
    pub fn new(center: Vec2, level: u32) -> Self {
        let r = radius(level);
        // About one point every 9 units, but never too few to be round or too many to be fast.
        let count = (TAU * r / 9.0).round().clamp(20.0, 48.0);
        let points: Vec<Point> = (0..count as usize)
            .map(|i| {
                let rest = Vec2::from_angle(i as f32 * TAU / count) * r;
                let pos = center + rest;
                Point { pos, prev: pos, vel: Vec2::ZERO, rest }
            })
            .collect();
        let mut body = Self {
            level,
            waiting: false,
            cooldown: 0.0,
            over: 0.0,
            quiet: 0.0,
            size: 1.0,
            thrust: 0.0,
            points,
            inv_mass: count / (PI * r * r),
            edge_len: 2.0 * r * (PI / count).sin(),
            area: 0.0,
        };
        body.area = body.current_area();
        body
    }

    /// A ball that waits above the dashed line.
    pub fn waiting(center: Vec2, level: u32) -> Self {
        let mut body = Self::new(center, level);
        body.waiting = true;
        body.size = WAITING_SIZE;
        for p in &mut body.points {
            p.pos = center + p.rest * WAITING_SIZE;
            p.prev = p.pos;
        }
        body
    }

    /// Current radius.
    pub fn radius(&self) -> f32 {
        radius(self.level) * self.size
    }

    /// 1 / mass of one point in a collision. The lighter ball moves more.
    fn push_weight(&self) -> f32 {
        self.inv_mass / (self.size * self.size * (1.0 + self.thrust))
    }

    /// The ball made from two equal ones, in the middle between them. It starts small and
    /// swells up. If one of them was launched, the new ball counts as launched and keeps its speed.
    pub fn merged(a: &Body, b: &Body) -> Self {
        let center = (a.center() + b.center()) / 2.0;
        let vel = match (a.waiting, b.waiting) {
            (true, false) => b.velocity(),
            (false, true) => a.velocity(),
            _ => (a.velocity() + b.velocity()) / 2.0,
        };
        let mut body = Self::new(center, a.level + 1);
        body.waiting = a.waiting && b.waiting;
        body.cooldown = MERGE_PAUSE;
        body.size = if body.waiting { WAITING_SIZE } else { a.size.max(b.size) };
        body.thrust = a.thrust.max(b.thrust);
        for p in &mut body.points {
            p.pos = center + p.rest * MERGE_START * body.size;
            p.prev = p.pos;
            p.vel = vel;
        }
        body
    }

    /// Shoots a waiting ball.
    pub fn launch(&mut self, vel: Vec2) {
        self.waiting = false;
        self.over = 0.0;
        self.thrust = THRUST * (vel.length() / SPEED_MAX).powi(2);
        let (center, dir, r) = (self.center(), vel.normalize_or_zero(), self.radius());
        for p in &mut self.points {
            // The front starts faster than the back, so the ball stretches along its path.
            p.vel = vel * (1.0 + LAUNCH_STRETCH * (p.pos - center).dot(dir) / r);
        }
    }

    /// Speed towards the walls it touches, or 0 if it touches none.
    pub fn wall_speed(&self, vel: Vec2, walls: &[Wall]) -> f32 {
        let hits = walls.iter().filter(|w| self.points().any(|p| w.normal.dot(p) < w.offset));
        hits.map(|w| -w.normal.dot(vel)).fold(0.0, f32::max)
    }

    /// Distance from `p` to the ball, 0 inside it.
    pub fn distance_to(&self, p: Vec2) -> f32 {
        if self.contains(p) {
            0.0
        } else {
            self.nearest_edge(p).2.distance(p)
        }
    }

    /// Adds speed to the whole ball.
    pub fn push(&mut self, vel: Vec2) {
        for p in &mut self.points {
            p.vel += vel;
        }
    }

    pub fn points(&self) -> impl Iterator<Item = Vec2> + '_ {
        self.points.iter().map(|p| p.pos)
    }

    /// For each point, the direction from the center that it would have if the ball were round.
    pub fn directions(&self) -> impl Iterator<Item = Vec2> + '_ {
        let turn = self.turn(self.center());
        self.points.iter().map(move |p| turn.rotate(p.rest).normalize_or_zero())
    }

    /// How far the ball has turned, as a direction: (1, 0) is not at all.
    fn turn(&self, center: Vec2) -> Vec2 {
        let (mut cos, mut sin) = (0.0, 0.0);
        for p in &self.points {
            cos += p.rest.dot(p.pos - center);
            sin += p.rest.perp_dot(p.pos - center);
        }
        vec2(cos, sin).normalize_or_zero()
    }

    /// Average of `f` over all points.
    fn mean(&self, f: impl Fn(&Point) -> Vec2) -> Vec2 {
        self.points.iter().map(f).sum::<Vec2>() / self.points.len() as f32
    }

    pub fn center(&self) -> Vec2 {
        self.mean(|p| p.pos)
    }

    pub fn velocity(&self) -> Vec2 {
        self.mean(|p| p.vel)
    }

    fn current_area(&self) -> f32 {
        let n = self.points.len();
        (0..n).map(|i| self.points[i].pos.perp_dot(self.points[(i + 1) % n].pos)).sum::<f32>() / 2.0
    }

    /// The box around the ball: (top left, bottom right).
    pub fn bounds(&self) -> (Vec2, Vec2) {
        self.points().fold((Vec2::MAX, Vec2::MIN), |(lo, hi), p| (lo.min(p), hi.max(p)))
    }

    /// Part 1 of a step: remember the positions, then move by speed and gravity.
    pub fn predict(&mut self, gravity: f32) {
        // Launched balls grow to normal size; the extra weight fades.
        let target = if self.waiting { WAITING_SIZE } else { 1.0 };
        self.size = target.min(self.size + (1.0 - WAITING_SIZE) * STEP / GROW_TIME);
        self.thrust = (self.thrust - THRUST * STEP / THRUST_TIME).max(0.0);
        for p in &mut self.points {
            p.prev = p.pos;
            p.vel.y += gravity * STEP;
            p.pos += p.vel * STEP;
        }
    }

    /// Part 2: pull the ball back towards its shape.
    pub fn solve_shape(&mut self) {
        let n = self.points.len();

        // Round: find how far the ball has turned, then pull each point a little
        // towards its place on a circle turned the same way.
        let center = self.center();
        let turn = self.turn(center);
        for p in &mut self.points {
            let target = center + turn.rotate(p.rest) * self.size;
            p.pos += (target - p.pos) * ROUNDNESS;
        }

        // Outline: neighbors keep their distance.
        for i in 0..n {
            let j = (i + 1) % n;
            let d = self.points[j].pos - self.points[i].pos;
            let fix = d.normalize_or_zero() * (d.length() - self.edge_len * self.size) * 0.5 * EDGE_STIFFNESS;
            self.points[i].pos += fix;
            self.points[j].pos -= fix;
        }

        // Area: move all points outwards or inwards. `grads` says in which direction
        // moving a point changes the area most.
        let grads: Vec<Vec2> = (0..n)
            .map(|i| {
                let d = self.points[(i + 1) % n].pos - self.points[(i + n - 1) % n].pos;
                vec2(d.y, -d.x) * 0.5
            })
            .collect();
        let total: f32 = grads.iter().map(|g| g.length_squared()).sum();
        if total > 0.0 {
            let k = (self.area * self.size * self.size - self.current_area()) / total * AREA_STIFFNESS;
            for (p, g) in self.points.iter_mut().zip(grads) {
                p.pos += g * k;
            }
        }
    }

    /// Part 2: move points out of the walls and slow their sliding.
    pub fn solve_walls(&mut self, walls: &[Wall]) {
        for p in &mut self.points {
            for &Wall { normal, offset } in walls {
                let depth = offset - normal.dot(p.pos);
                if depth > 0.0 {
                    p.pos += normal * depth;
                    let moved = p.pos - p.prev;
                    p.pos -= (moved - normal * normal.dot(moved)) * FRICTION;
                }
            }
        }
    }

    /// Part 3: get the speeds from the real movement, then calm the wobble.
    pub fn finish(&mut self) {
        for p in &mut self.points {
            p.vel = (p.pos - p.prev) / STEP * (1.0 - AIR_DRAG);
        }
        // Wobble is everything that is not moving or turning as a whole.
        let (center, vel) = (self.center(), self.velocity());
        let (mut spin, mut inertia) = (0.0, 0.0);
        for p in &self.points {
            let arm = p.pos - center;
            spin += arm.perp_dot(p.vel - vel);
            inertia += arm.length_squared();
        }
        let omega = if inertia > 0.0 { spin / inertia } else { 0.0 };
        for p in &mut self.points {
            let rigid = vel + (p.pos - center).perp() * omega;
            p.vel += (rigid - p.vel) * WOBBLE_DAMPING;
        }
    }

    /// Whether `p` is inside: a line from it to the right crosses the outline an odd number of times.
    fn contains(&self, p: Vec2) -> bool {
        let n = self.points.len();
        let mut inside = false;
        for i in 0..n {
            let (a, b) = (self.points[i].pos, self.points[(i + 1) % n].pos);
            if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x) {
                inside = !inside;
            }
        }
        inside
    }

    /// The edge closest to `p`: (index, how far along it from 0 to 1, closest point).
    fn nearest_edge(&self, p: Vec2) -> (usize, f32, Vec2) {
        let n = self.points.len();
        let mut best = (0, 0.0, Vec2::ZERO);
        let mut best_dist = f32::MAX;
        for i in 0..n {
            let (a, b) = (self.points[i].pos, self.points[(i + 1) % n].pos);
            let ab = b - a;
            let t = ((p - a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
            let q = a + ab * t;
            let dist = q.distance_squared(p);
            if dist < best_dist {
                best_dist = dist;
                best = (i, t, q);
            }
        }
        best
    }
}

/// Part 2 for two balls: wherever a point of one is inside the other, push that point and
/// the nearest edge apart. Returns whether they touched.
pub fn collide(a: &mut Body, b: &mut Body) -> bool {
    let ((alo, ahi), (blo, bhi)) = (a.bounds(), b.bounds());
    if alo.cmpgt(bhi).any() || blo.cmpgt(ahi).any() {
        return false;
    }
    let first = push_points_out(a, b, blo, bhi);
    let second = push_points_out(b, a, alo, ahi);
    first || second
}

/// Pushes the points of `a` out of `b`. `lo` and `hi` are the box around `b`.
fn push_points_out(a: &mut Body, b: &mut Body, lo: Vec2, hi: Vec2) -> bool {
    let n = b.points.len();
    let (a_weight, b_weight) = (a.push_weight(), b.push_weight());
    let mut touched = false;
    for p in &mut a.points {
        if p.pos.cmplt(lo).any() || p.pos.cmpgt(hi).any() || !b.contains(p.pos) {
            continue;
        }
        touched = true;
        let (i, t, surface) = b.nearest_edge(p.pos);
        let j = (i + 1) % n;
        // The nearer end of the edge moves more.
        let (wi, wj) = (1.0 - t, t);
        let total = a_weight + b_weight * (wi * wi + wj * wj);

        // Remove the overlap and, along the edge, some of the sliding.
        let out = surface - p.pos;
        let edge = (b.points[j].pos - b.points[i].pos).normalize_or_zero();
        let edge_moved =
            (b.points[i].pos - b.points[i].prev) * wi + (b.points[j].pos - b.points[j].prev) * wj;
        let slide = edge * edge.dot(p.pos - p.prev - edge_moved) * FRICTION;
        let fix = (out - slide) / total;

        p.pos += fix * a_weight;
        b.points[i].pos -= fix * b_weight * wi;
        b.points[j].pos -= fix * b_weight * wj;
    }
    touched
}

/// Measurements used by the tests.
#[cfg(test)]
impl Body {
    pub fn area_ratio(&self) -> f32 {
        self.current_area() / (self.area * self.size * self.size)
    }

    pub fn size(&self) -> Vec2 {
        let (lo, hi) = self.bounds();
        hi - lo
    }
}
