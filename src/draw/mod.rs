//! Draws a `World`. Drawing only reads the world and never changes it.
//!
//! - `fonts`: which font file is used for what
//! - `view`: converts world units to pixels and draws simple shapes and text
//! - `style`: colors
//! - `motion`: small functions that make movement look lively
//! - `ball`: one ball with its number
//! - `skins`: how the balls look
//! - `scene`: container, balls and aiming line
//! - `burst`: effect of a merge, and the combo text
//! - `finale`: effect of the big blast

mod ball;
mod burst;
mod finale;
mod fonts;
mod motion;
mod scene;
mod skins;
pub mod style;
mod view;

pub use fonts::Fonts;
pub use skins::{LoadedSkin, Skin, SKINS};
pub use view::View;

use crate::text::Texts;
use crate::world::World;
use macroquad::prelude::Vec2;

/// Draws everything in the container, from back to front.
pub fn draw_world(view: &View, fonts: &Fonts, texts: &Texts, skin: &LoadedSkin, world: &World) {
    // Only this part shakes. Score, buttons and touch positions stay where they are.
    let view = &view.shifted(burst::shake(world) + finale::shake(world));
    scene::draw_container_and_balls(view, fonts.numbers(), skin, world);
    burst::draw_bursts(view, world);
    burst::draw_combo(view, fonts.of(texts), texts.combo, world);
    finale::draw(view, fonts.numbers(), skin, world);
    scene::draw_aim(view, world);
}

/// A round ball that is not part of a game, for the skin menu.
pub fn draw_sample(view: &View, fonts: &Fonts, skin: &LoadedSkin, level: u32, center: Vec2, radius: f32) {
    let shape = ball::Shape::ellipse(center, radius, Vec2::ONE);
    ball::draw_shape(view, skin, level, &shape, ball::Look::default());
    ball::draw_number(view, fonts.numbers(), skin, level, &shape, radius, 1.0);
}
