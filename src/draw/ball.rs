//! One ball: its shape, filled with a color or with the picture of a skin, and its number.

use super::skins::{LoadedSkin, Skin};
use super::style::{ball_color, blend, darker, hex, BALL_TEXT};
use super::view::Outline;
use super::View;
use crate::world::{number, Body};
use macroquad::models::{draw_mesh, Mesh, Vertex};
use macroquad::prelude::*;
use std::f32::consts::TAU;

/// A point on the edge of a ball.
#[derive(Clone, Copy)]
struct EdgePoint {
    /// Where it is, in world units.
    at: Vec2,
    /// Which point of the picture belongs there, as a direction from the middle of the picture.
    picture: Vec2,
}

pub struct Shape {
    center: Vec2,
    /// Radius when it is not squashed.
    radius: f32,
    edge: Vec<EdgePoint>,
}

impl Shape {
    /// The current shape of a ball in the game. Squashing the ball squashes its picture, but
    /// when it rolls, the picture stays upright.
    pub fn of(ball: &Body) -> Self {
        let edge: Vec<EdgePoint> =
            ball.points().zip(ball.directions()).map(|(at, picture)| EdgePoint { at, picture }).collect();
        // Cut every corner of the outline once to make it rounder.
        let mut rounder = Vec::with_capacity(edge.len() * 2);
        for (i, a) in edge.iter().enumerate() {
            let b = edge[(i + 1) % edge.len()];
            for t in [0.25, 0.75] {
                let picture = a.picture.lerp(b.picture, t).normalize_or_zero();
                rounder.push(EdgePoint { at: a.at.lerp(b.at, t), picture });
            }
        }
        Self { center: ball.center(), radius: ball.radius(), edge: rounder }
    }

    /// A circle stretched sideways by `stretch.x` and up and down by `stretch.y`.
    pub fn ellipse(center: Vec2, radius: f32, stretch: Vec2) -> Self {
        const SIDES: usize = 64;
        let directions = (0..SIDES).map(|i| Vec2::from_angle(i as f32 * TAU / SIDES as f32));
        let edge = directions.map(|d| EdgePoint { at: center + d * radius * stretch, picture: d });
        Self { center, radius, edge: edge.collect() }
    }

    /// How far it reaches above and below its center.
    fn height(&self) -> (f32, f32) {
        let ys = || self.edge.iter().map(|p| p.at.y - self.center.y);
        (-ys().fold(0.0, f32::min), ys().fold(0.0, f32::max))
    }
}

/// Changes to the normal look.
pub struct Look {
    /// Color of the edge. None is a darker shade of the ball itself.
    pub edge: Option<Color>,
    pub edge_width: f32,
    /// How much it glows, 0 to 1: the color is mixed with this one.
    pub glow: (Color, f32),
}

impl Default for Look {
    fn default() -> Self {
        Self { edge: None, edge_width: 3.0, glow: (WHITE, 0.0) }
    }
}

/// Draws a ball without its number.
pub fn draw_shape(view: &View, skin: &LoadedSkin, level: u32, shape: &Shape, look: Look) {
    let texture = skin.texture(level);
    // The picture is multiplied with the color, so white leaves it as it is.
    let own_color = if texture.is_some() { WHITE } else { ball_color(level) };
    let color = blend(own_color, look.glow.0, look.glow.1);
    // First the whole ball in the color of the edge, then a slightly smaller one.
    match look.edge {
        Some(edge) => draw_fan(view, None, shape, 1.0, edge),
        None => draw_fan(view, texture, shape, 1.0, darker(color, 0.65)),
    }
    draw_fan(view, texture, shape, 1.0 - look.edge_width / shape.radius, color);
}

/// Fills the shape, made smaller by `size`, with triangles around its center.
fn draw_fan(view: &View, texture: Option<&Texture2D>, shape: &Shape, size: f32, color: Color) {
    let vertex = |p: Vec2, picture: Vec2| {
        let p = view.to_screen(p);
        Vertex::new2(p.extend(0.0), (picture + 1.0) / 2.0, color)
    };
    let mut vertices = vec![vertex(shape.center, Vec2::ZERO)];
    vertices.extend(shape.edge.iter().map(|p| vertex(shape.center.lerp(p.at, size), p.picture * size)));
    let count = shape.edge.len() as u16;
    let indices = (0..count).flat_map(|i| [0, i + 1, (i + 1) % count + 1]).collect();
    draw_mesh(&Mesh { vertices, indices, texture: texture.cloned() });
}

/// Draws the number of a ball. `full_radius` is the radius that `zoom` 1 belongs to.
/// It should not change in every frame, see `View::text_zoomed`.
pub fn draw_number(
    view: &View,
    font: &Font,
    skin: &LoadedSkin,
    level: u32,
    shape: &Shape,
    full_radius: f32,
    zoom: f32,
) {
    let text = number(level).to_string();
    if skin.skin == Skin::Classic {
        view.text_zoomed(font, &text, shape.center, number_size(&text, full_radius), zoom, BALL_TEXT);
        return;
    }
    // On a picture: white with a dark outline, and smaller on a flat ball, so that it fits.
    let (up, down) = shape.height();
    let zoom = zoom * ((up + down) / (2.0 * shape.radius) * 1.05).min(1.0);
    let mut size = number_size(&text, full_radius) * 0.68;
    let mut y = 0.04 * down;
    match skin.skin {
        // On the forehead.
        Skin::Faces => {
            size *= 0.8;
            y = -0.36 * up;
        }
        // Below the leaves.
        Skin::Fruit if matches!(level, 0 | 1 | 2 | 4 | 6 | 7 | 9) => y = 0.16 * down,
        _ => {}
    }
    let outline = Outline { color: hex(0x1b1b24, 1.0), width: (size * zoom * 0.075).max(1.2), copies: 8 };
    view.text_outlined(font, &text, shape.center + vec2(0.0, y), size, zoom, WHITE, outline);
}

/// Text size for the number on a ball. Long numbers are smaller, so that they fit.
fn number_size(text: &str, radius: f32) -> f32 {
    let fit = if text.len() < 4 { 1.7 } else { 1.4 };
    radius * fit / (text.len() as f32).sqrt()
}
