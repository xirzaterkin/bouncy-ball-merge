//! Small functions that make movement look lively. Most of them turn a time
//! from 0 to 1 into a position or size from 0 to 1.

/// How far `t` has come on its way from `from` to `to`: 0 before, 1 after.
pub fn span(t: f32, from: f32, to: f32) -> f32 {
    ((t - from) / (to - from)).clamp(0.0, 1.0)
}

/// Fast at first, then slower.
pub fn ease(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

/// Goes too far and swings back, like jelly.
pub fn jelly(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (-6.0 * t).exp() * (t * 11.0).cos()
}

/// A "random" number from 0 to 1 that is always the same for the same `seed` and `i`.
/// Effects are drawn from scratch in every frame, so their pieces must not jump around.
pub fn vary(seed: f32, i: usize) -> f32 {
    ((seed * 0.137 + i as f32 * 12.9898).sin() * 43758.547).rem_euclid(1.0)
}
