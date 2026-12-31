//! Draws a `World`. Drawing only reads the world and never changes it.
//!
//! - `fonts`: which font file is used for what
//! - `view`: converts world units to pixels and draws simple shapes and text
//! - `style`: colors
//! - `motion`: small functions that make movement look lively
//! - `scene`: container, balls and aiming line
//! - `burst`: effect of a merge, and the combo text
//! - `finale`: effect of the big blast

mod burst;
mod finale;
mod fonts;
mod motion;
mod scene;
pub mod style;
mod view;

pub use fonts::Fonts;
pub use view::View;

use crate::text::Texts;
use crate::world::World;

/// Draws everything in the container, from back to front.
pub fn draw_world(view: &View, fonts: &Fonts, texts: &Texts, world: &World) {
    // Only this part shakes. Score, buttons and touch positions stay where they are.
    let view = &view.shifted(burst::shake(world) + finale::shake(world));
    scene::draw_container_and_balls(view, fonts.numbers(), world);
    burst::draw_bursts(view, world);
    burst::draw_combo(view, fonts.of(texts), texts.combo, world);
    finale::draw(view, fonts.numbers(), world);
    scene::draw_aim(view, world);
}
