//! Converts between world units and pixels, and draws simple shapes given in world units.

use crate::config::{VIEW, VIEW_TOP};
use macroquad::prelude::*;
use std::f32::consts::TAU;

/// The picture is scaled to fit the screen and centered.
pub struct View {
    scale: f32,
    offset: Vec2,
}

impl View {
    pub fn current() -> Self {
        let screen = vec2(screen_width(), screen_height());
        let scale = (screen / VIEW).min_element();
        let margin = (screen - VIEW * scale) / 2.0;
        Self { scale, offset: margin - vec2(0.0, VIEW_TOP) * scale }
    }

    /// The same view moved by `by` world units.
    pub fn shifted(&self, by: Vec2) -> Self {
        Self { scale: self.scale, offset: self.offset + by * self.scale }
    }

    pub fn to_screen(&self, p: Vec2) -> Vec2 {
        p * self.scale + self.offset
    }

    pub fn to_world(&self, p: Vec2) -> Vec2 {
        (p - self.offset) / self.scale
    }

    pub fn circle(&self, p: Vec2, r: f32, color: Color) {
        let p = self.to_screen(p);
        draw_poly(p.x, p.y, 48, r * self.scale, 0.0, color);
    }

    /// A circle stretched sideways by `stretch.x` and up and down by `stretch.y`.
    pub fn ellipse(&self, center: Vec2, r: f32, stretch: Vec2, sides: usize, color: Color) {
        let point = |i: usize| center + Vec2::from_angle(i as f32 * TAU / sides as f32) * r * stretch;
        for i in 0..sides {
            self.triangle(center, point(i), point(i + 1), color);
        }
    }

    pub fn triangle(&self, a: Vec2, b: Vec2, c: Vec2, color: Color) {
        draw_triangle(self.to_screen(a), self.to_screen(b), self.to_screen(c), color);
    }

    pub fn rect(&self, r: Rect, color: Color) {
        let p = self.to_screen(r.point());
        draw_rectangle(p.x, p.y, r.w * self.scale, r.h * self.scale, color);
    }

    pub fn line(&self, a: Vec2, b: Vec2, width: f32, color: Color) {
        let (a, b) = (self.to_screen(a), self.to_screen(b));
        draw_line(a.x, a.y, b.x, b.y, width * self.scale, color);
    }

    /// Fills the whole screen, including the margins around the picture.
    pub fn cover_screen(&self, color: Color) {
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), color);
    }

    /// One line of text around `center`.
    pub fn text(&self, font: &Font, text: &str, center: Vec2, size: f32, color: Color) {
        self.text_zoomed(font, text, center, size, 1.0, color);
    }

    /// One line of text that is made smaller if it is wider than `width`, because some languages
    /// need longer words. All text of one size has the same baseline, so that it lines up.
    pub fn text_fitted(&self, font: &Font, text: &str, center: Vec2, size: f32, width: f32, color: Color) {
        let measure =
            |text, size: f32| measure_text(text, Some(font), (size * self.scale).max(1.0) as u16, 1.0);
        let size = size * (width * self.scale / measure(text, size).width).min(1.0);
        let font_size = (size * self.scale).max(1.0) as u16;
        let center = self.to_screen(center);
        let x = center.x - measure(text, size).width / 2.0;
        let y = center.y + measure("H", size).height / 2.0;
        draw_text_ex(text, x, y, TextParams { font: Some(font), font_size, color, ..Default::default() });
    }

    /// For text that changes its size: `size` stays the same and only `zoom` changes.
    /// A new `size` in every frame would make macroquad store new letter pictures every time.
    pub fn text_zoomed(&self, font: &Font, text: &str, center: Vec2, size: f32, zoom: f32, color: Color) {
        let center = self.to_screen(center);
        let font_size = (size * self.scale).max(1.0) as u16;
        let m = measure_text(text, Some(font), font_size, zoom);
        let y = center.y - m.height / 2.0 + m.offset_y;
        let params =
            TextParams { font: Some(font), font_size, font_scale: zoom, color, ..Default::default() };
        draw_text_ex(text, center.x - m.width / 2.0, y, params);
    }

    /// Text with an outline, readable on any background.
    #[allow(clippy::too_many_arguments)]
    pub fn text_outlined(
        &self,
        font: &Font,
        text: &str,
        center: Vec2,
        size: f32,
        zoom: f32,
        color: Color,
        outline: Outline,
    ) {
        for i in 0..outline.copies {
            let shift = Vec2::from_angle(i as f32 * TAU / outline.copies as f32) * outline.width;
            self.text_zoomed(font, text, center + shift, size, zoom, outline.color);
        }
        self.text_zoomed(font, text, center, size, zoom, color);
    }
}

/// Drawn as copies of the text, moved a little in all directions.
pub struct Outline {
    pub color: Color,
    pub width: f32,
    pub copies: usize,
}
