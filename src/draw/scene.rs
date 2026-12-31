//! Container, balls and aiming line.

use super::ball::{draw_number, draw_shape, Look, Shape};
use super::skins::LoadedSkin;
use super::style::{CONTAINER, DASHED_LINE, PANEL, RED, WALL};
use super::View;
use crate::config::*;
use crate::world::{Body, World};
use macroquad::prelude::*;

/// Corners of the container, starting at the top left.
const CONTAINER_SHAPE: [Vec2; 6] = [
    vec2(LEFT, TOP),
    vec2(RIGHT, TOP),
    vec2(RIGHT, BOTTOM - BEVEL),
    vec2(RIGHT - BEVEL, BOTTOM),
    vec2(LEFT + BEVEL, BOTTOM),
    vec2(LEFT, BOTTOM - BEVEL),
];

pub fn draw_container_and_balls(view: &View, font: &Font, skin: &LoadedSkin, world: &World) {
    clear_background(PANEL);
    let shape = CONTAINER_SHAPE;
    for i in 1..shape.len() - 1 {
        view.triangle(shape[0], shape[i], shape[i + 1], CONTAINER);
    }

    let (pile_danger, top_danger) = world.danger();
    draw_dashed_line(view, world.line, warning_color(pile_danger, DASHED_LINE));

    // Waiting balls go on top of launched ones.
    let held = world.aim.map(|a| a.ball);
    for waiting in [false, true] {
        for (i, ball) in world.balls.iter().enumerate().filter(|(_, b)| b.waiting == waiting) {
            draw_ball(view, font, skin, ball, held == Some(i));
        }
    }

    // Hide what is above the container, so that new balls seem to come out of the edge.
    let top = view.to_screen(vec2(0.0, TOP)).y;
    draw_rectangle(0.0, 0.0, screen_width(), top, PANEL);
    for i in 0..shape.len() {
        let is_top = i == 0;
        let color = if is_top { warning_color(top_danger, WALL) } else { WALL };
        view.line(shape[i], shape[(i + 1) % shape.len()], 6.0, color);
    }
}

/// Red when the game is about to be lost.
fn warning_color(danger: f32, normal: Color) -> Color {
    if danger > 0.15 {
        RED
    } else {
        normal
    }
}

fn draw_dashed_line(view: &View, y: f32, color: Color) {
    let mut x = LEFT + 6.0;
    while x < RIGHT - 10.0 {
        view.line(vec2(x, y), vec2(x + 12.0, y), 3.0, color);
        x += 24.0;
    }
}

fn draw_ball(view: &View, font: &Font, skin: &LoadedSkin, ball: &Body, held: bool) {
    // The held ball has a white edge. A ball about to lose the game blinks red.
    let blinking = ball.over > 0.3 && (ball.over * 4.0).fract() < 0.5;
    let look = if held {
        Look { edge: Some(WHITE), edge_width: 6.0, ..Look::default() }
    } else if blinking {
        Look { edge: Some(RED), edge_width: 6.0, ..Look::default() }
    } else {
        Look::default()
    };
    let shape = Shape::of(ball);
    draw_shape(view, skin, ball.level, &shape, look);
    draw_number(view, font, skin, ball.level, &shape, ball.radius(), 1.0);
}

/// Dots along the expected path and a power bar at the top, both green to red with more power.
pub fn draw_aim(view: &View, world: &World) {
    let Some(power) = world.aim.and_then(|a| a.power()) else {
        return;
    };
    let color = Color::new(0.3 + 0.7 * power, 1.0 - 0.7 * power, 0.35, 1.0);
    for (i, p) in world.preview().into_iter().enumerate() {
        view.circle(p, 6.0 - i as f32 * 0.3, color);
    }
    view.rect(Rect::new(LEFT, TOP - 16.0, (RIGHT - LEFT) * power, 8.0), color);
}
