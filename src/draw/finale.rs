//! The show for the big blast: the ball wobbles more and more, then bursts into
//! jelly and confetti that fill the screen. When it starts and what it does to the
//! game is in `world/finale.rs`.

use super::ball::{draw_number, draw_shape, Look, Shape};
use super::motion::{ease, jelly, span, vary};
use super::skins::LoadedSkin;
use super::style::*;
use super::view::{Outline, View};
use crate::config::*;
use crate::world::{charge_time, grade, show_time, Finale, World};
use macroquad::prelude::*;
use std::f32::consts::TAU;

/// Slower than the balls, so that the drops can be seen flying.
const JELLY_GRAVITY: f32 = 1400.0;
const PARTY: [u32; 6] = [0xff5a5a, 0xffc93d, 0x6fe06a, 0x4fd0ff, 0xb486ff, 0xff86cf];
const PINK: u32 = 0xff9ad5;
/// Jelly drops bounce at this height.
const FLOOR: f32 = 935.0;

pub fn draw(view: &View, font: &Font, skin: &LoadedSkin, world: &World) {
    if let Some(finale) = &world.finale {
        if finale.is_charging() {
            draw_charge(view, font, skin, finale);
        } else {
            draw_blast(view, font, finale);
        }
    }
}

/// How far the picture is moved right now: more and more during the charge,
/// most at the blast, then less and less.
pub fn shake(world: &World) -> Vec2 {
    let Some(finale) = &world.finale else {
        return Vec2::ZERO;
    };
    let (age, charge) = (finale.age, charge_time(finale.level));
    let size = if finale.is_charging() {
        6.0 * (age / charge).powi(2)
    } else {
        24.0 * (1.0 - span(age - charge, 0.0, 1.1)).powi(2)
    };
    vec2((age * 88.0).sin(), (age * 71.0 + 1.0).cos()) * size * (0.5 + 0.5 * grade(finale.level))
}

fn draw_charge(view: &View, font: &Font, skin: &LoadedSkin, finale: &Finale) {
    let t = finale.age;
    let r = finale.radius;
    // From 0 to 1 while it charges up.
    let charge = t / charge_time(finale.level);
    view.cover_screen(Color::new(0.02, 0.02, 0.08, 0.15 * charge));

    // The ball beats faster and faster, wobbles and trembles.
    let beat = (t * t * 4.4 + t * 5.0).sin();
    let swell = 1.0 + 0.10 * charge + 0.035 * beat * charge;
    let wobble = 0.11 * charge * (t * 15.0).sin();
    let stretch = vec2(1.0 + wobble, 1.0 - wobble);
    let center = finale.center + vec2((t * 97.0).sin(), (t * 83.0).cos()) * 5.0 * charge;

    // A glow of several see-through layers.
    for i in (1..=6).rev() {
        let grow = 1.0 + i as f32 * 0.07 * charge * (1.2 + 0.4 * beat);
        view.ellipse(center, r * swell * grow, stretch, 64, hex(PINK, 0.13 * charge));
    }
    let shape = Shape::ellipse(center, r * swell, stretch);
    let glow = (hex(PINK, 1.0), charge * (0.75 + 0.2 * beat));
    draw_shape(view, skin, finale.level, &shape, Look { edge_width: 5.0, glow, ..Look::default() });
    draw_number(view, font, skin, finale.level, &shape, r, swell * (1.0 + 0.06 * beat * charge));

    draw_sucked_in_dots(view, center, r, swell, t, charge);
}

/// Colored dots that are pulled into the ball from all sides, more and more of them.
fn draw_sucked_in_dots(view: &View, center: Vec2, r: f32, swell: f32, t: f32, charge: f32) {
    const DOTS: usize = 70;
    const TRIP: f32 = 0.55; // seconds from outside to the ball
    for i in 0..DOTS {
        // After each trip the dot starts again from another place.
        let trips = t / TRIP + vary(3.0, i);
        let (k, seed) = (trips.fract(), i + 97 * trips as usize);
        if vary(5.0, seed) > charge * 1.3 {
            continue;
        }
        let far = r * (1.3 + 1.1 * vary(9.0, seed));
        let distance = far + (r * swell * 0.95 - far) * k * k;
        let p = center + Vec2::from_angle(vary(7.0, seed) * TAU) * distance;
        view.ellipse(p, 8.0 * (1.0 - 0.5 * k), Vec2::ONE, 14, hex(PARTY[seed % 6], 1.0));
    }
}

fn draw_blast(view: &View, font: &Font, finale: &Finale) {
    // Seconds since the blast.
    let t = finale.age - charge_time(finale.level);
    let grade = grade(finale.level);
    for i in 0..(60.0 + 70.0 * grade) as usize {
        draw_confetti(view, finale, i, t);
    }
    for i in 0..(60.0 + 90.0 * grade) as usize {
        draw_jelly_drop(view, finale, i, t);
    }
    draw_bonus(view, font, finale, t);
    // A flash at the start.
    view.cover_screen(Color::new(1.0, 0.8, 0.92, 1.0 - span(t, 0.0, 0.2)));
}

/// One piece of paper that sways down from the top of the screen.
fn draw_confetti(view: &View, finale: &Finale, i: usize, t: f32) {
    let show = show_time(finale.level);
    // The pieces start one after another, sooner in a short show.
    let age = t - 0.25 * show / 3.4 - 0.9 * show / 3.4 * vary(23.0, i);
    if age < 0.0 {
        return;
    }
    let top = view.to_world(Vec2::ZERO).y - 20.0;
    let x = VIEW.x * vary(29.0, i) + 26.0 * (age * 3.0 + i as f32).sin();
    let p = vec2(x, top + (330.0 + 260.0 * vary(31.0, i)) * age);
    let along = Vec2::from_angle(age * 3.0 + i as f32) * 9.0;
    // It gets narrow and wide again, as if it turned over.
    let side = along.perp() * 0.75 * (age * 7.0 + i as f32).cos();
    let color = hex(PARTY[i % 6], 1.0 - span(t, show - 0.5, show));
    view.triangle(p - along - side, p + along - side, p + along + side, color);
    view.triangle(p - along - side, p + along + side, p - along + side, color);
}

/// One drop of jelly that bounces off the sides and the floor. Nothing about it is stored:
/// every frame works out its whole flight again from the start.
fn draw_jelly_drop(view: &View, finale: &Finale, i: usize, t: f32) {
    let show = show_time(finale.level);
    let gone = span(t, show - 1.0 + 0.6 * vary(53.0, i), show - 0.1);
    let r = (9.0 + 21.0 * vary(47.0, i).powi(2)) * (1.0 - gone);
    if r < 0.5 {
        return;
    }
    // Mostly upwards, spread to both sides.
    let direction = Vec2::from_angle(-TAU * 0.25 + (vary(37.0, i) - 0.5) * 4.4);
    let speed = direction * (350.0 + 1150.0 * vary(41.0, i)) * (0.7 + 0.3 * grade(finale.level));
    let start = finale.center + direction * finale.radius * 0.7 * vary(43.0, i);

    // Sideways: folding the straight path back and forth is the same as bouncing off the sides.
    let x = (start.x + speed.x * t).rem_euclid(VIEW.x * 2.0);
    let x = if x > VIEW.x { VIEW.x * 2.0 - x } else { x };
    // Up and down: step by step, because of the bounces on the floor.
    let (mut y, mut fall, mut left, mut squash) = (start.y, speed.y, t, 0.0f32);
    while left > 0.0 {
        let step = left.min(1.0 / 60.0);
        fall += JELLY_GRAVITY * step;
        y += fall * step;
        squash *= 0.86;
        if y > FLOOR {
            y = FLOOR;
            squash = (fall / 1500.0).min(0.5);
            fall *= -0.55;
        }
        left -= step;
    }

    // Long while it flies fast, flat when it lands.
    let fly = (fall.abs() / 4500.0).min(0.25);
    let stretch = vec2(1.0 + squash - fly, 1.0 - squash + fly);
    let (p, color) = (vec2(x, y), hex(PARTY[i % 6], 1.0));
    view.ellipse(p, r + 2.5, stretch, 18, darker(color, 0.72));
    view.ellipse(p, r, stretch, 18, color);
    let shine = p - vec2(r * 0.32, r * 0.35);
    view.ellipse(shine, r * 0.24, Vec2::ONE, 10, hex(0xffffff, 0.85));
}

/// The points for the blast, in big letters.
fn draw_bonus(view: &View, font: &Font, finale: &Finale, t: f32) {
    let show = show_time(finale.level);
    let zoom = jelly((t - 0.15) * 1.6) * (1.0 - ease(span(t, show - 0.7, show - 0.2)));
    if t < 0.15 || zoom < 0.15 {
        return;
    }
    let text = format!("+{}", finale.bonus());
    // With the blast turned off for a while, the ball and its points can get very big.
    let size = 104.0 * (6.0 / text.len() as f32).min(1.0);
    let outline = Outline { color: hex(0x3a1626, 1.0), width: 5.0, copies: 12 };
    let at = vec2(VIEW.x / 2.0, 430.0);
    view.text_outlined(font, &text, at, size, zoom, hex(0xffe04a, 1.0), outline);
}
