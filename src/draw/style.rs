//! Colors.

use macroquad::prelude::Color;

// Panels, buttons and text.
pub const PANEL: Color = Color::new(0.13, 0.18, 0.23, 1.0);
pub const MUTED: Color = Color::new(0.62, 0.72, 0.8, 1.0);
pub const GREEN: Color = Color::new(0.24, 0.65, 0.4, 1.0);
pub const ORANGE: Color = Color::new(0.83, 0.47, 0.22, 1.0);
pub const GREY: Color = Color::new(0.27, 0.34, 0.4, 1.0);
pub const RED: Color = Color::new(0.95, 0.3, 0.3, 1.0);
pub const PAUSE_BUTTON: Color = Color::from_hex(0x35495a);

// Container and balls.
pub const CONTAINER: Color = Color::from_hex(0x151c24);
pub const WALL: Color = Color::from_hex(0x435a6b);
pub const DASHED_LINE: Color = Color::new(1.0, 1.0, 1.0, 0.28);
pub const BALL_TEXT: Color = Color::from_hex(0x1b1b24);

/// Color of the balls 1, 2, 4... After the last color it starts again with the first.
const BALLS: [u32; 10] =
    [0xf26b6b, 0xf5b84d, 0x7bcf56, 0x3dc4bf, 0x529cf5, 0xa676f0, 0xf37cc4, 0xf5914f, 0xcfd957, 0x3fd48c];

pub fn ball_color(level: u32) -> Color {
    Color::from_hex(BALLS[level as usize % BALLS.len()])
}

/// Color from a hex code like 0xff8800, with `alpha` from 0 (invisible) to 1 (solid).
pub fn hex(color: u32, alpha: f32) -> Color {
    Color { a: alpha, ..Color::from_hex(color) }
}

/// The same color with only `keep` (0 to 1) of its brightness.
pub fn darker(c: Color, keep: f32) -> Color {
    Color::new(c.r * keep, c.g * keep, c.b * keep, c.a)
}

/// A color between `a` (t = 0) and `b` (t = 1).
pub fn blend(a: Color, b: Color, t: f32) -> Color {
    Color::from_vec(a.to_vec().lerp(b.to_vec(), t))
}
