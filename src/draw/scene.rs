//! Container, balls and aiming line.

use super::style::{ball_color, darker, BALL_TEXT, CONTAINER, DASHED_LINE, PANEL, RED, WALL};
use super::View;
use crate::config::*;
use crate::world::{number, Body, World};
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

pub fn draw_container_and_balls(view: &View, font: &Font, world: &World) {
    clear_background(PANEL);
    let shape = CONTAINER_SHAPE;
    for i in 1..shape.len() - 1 {
        view.triangle(shape[0], shape[i], shape[i + 1], CONTAINER);
    }

    let (pile_danger, top_danger) = world.danger();
    draw_dashed_line(view, warning_color(pile_danger, DASHED_LINE));

    // Waiting balls go on top of launched ones.
    let held = world.aim.map(|a| a.ball);
    for waiting in [false, true] {
        for (i, ball) in world.balls.iter().enumerate().filter(|(_, b)| b.waiting == waiting) {
            draw_ball(view, font, ball, held == Some(i));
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

fn draw_dashed_line(view: &View, color: Color) {
    let mut x = LEFT + 6.0;
    while x < RIGHT - 10.0 {
        view.line(vec2(x, LINE), vec2(x + 12.0, LINE), 3.0, color);
        x += 24.0;
    }
}

fn draw_ball(view: &View, font: &Font, ball: &Body, held: bool) {
    let color = ball_color(ball.level);
    // The held ball has a white edge. A ball about to lose the game blinks red.
    let blinking = ball.over > 0.3 && (ball.over * 4.0).fract() < 0.5;
    let (edge, edge_width) = if held {
        (WHITE, 6.0)
    } else if blinking {
        (RED, 6.0)
    } else {
        (darker(color, 0.7), 3.0)
    };

    // Cut every corner of the outline once to make it rounder.
    let points: Vec<Vec2> = ball.points().map(|p| view.to_screen(p)).collect();
    let mut outline = Vec::with_capacity(points.len() * 2);
    for (i, &a) in points.iter().enumerate() {
        let b = points[(i + 1) % points.len()];
        outline.push(a.lerp(b, 0.25));
        outline.push(a.lerp(b, 0.75));
    }

    // First the whole ball in the edge color, then a slightly smaller one in its own color.
    let center = view.to_screen(ball.center());
    for (size, color) in [(1.0, edge), (1.0 - edge_width / ball.radius(), color)] {
        for (i, &a) in outline.iter().enumerate() {
            let b = outline[(i + 1) % outline.len()];
            draw_triangle(center, center.lerp(a, size), center.lerp(b, size), color);
        }
    }

    let text = number(ball.level).to_string();
    view.text(font, &text, ball.center(), number_size(&text, ball.radius()), BALL_TEXT);
}

/// Text size for the number on a ball. Long numbers are smaller, so that they fit.
pub fn number_size(text: &str, radius: f32) -> f32 {
    let fit = if text.len() < 4 { 1.7 } else { 1.4 };
    radius * fit / (text.len() as f32).sqrt()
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
