//! Draws a `World`. Drawing only reads the world and never changes it.
//!
//! - `view`: converts world units to pixels and draws simple shapes and text
//! - `style`: colors
//! - `motion`: small functions that make movement look lively
//! - `scene`: container, balls and aiming line
//! - `burst`: effect of a merge, and the combo text
//! - `finale`: effect of the big blast

mod burst;
mod finale;
mod motion;
mod scene;
pub mod style;
mod view;

pub use view::View;

use crate::world::World;
use macroquad::prelude::Font;

/// Draws everything in the container, from back to front.
pub fn draw_world(view: &View, font: &Font, world: &World) {
    // Only this part shakes. Score, buttons and touch positions stay where they are.
    let view = &view.shifted(burst::shake(world) + finale::shake(world));
    scene::draw_container_and_balls(view, font, world);
    burst::draw_bursts(view, world);
    burst::draw_combo(view, font, world);
    finale::draw(view, font, world);
    scene::draw_aim(view, world);
}
