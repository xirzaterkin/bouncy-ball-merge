//! The cartoon burst when two balls merge, and the combo text. Drawn with simple shapes only.

use super::motion::{ease, jelly, span, vary};
use super::style::*;
use super::view::{Outline, View};
use crate::config::*;
use crate::world::{Burst, BurstKind, World};
use macroquad::prelude::*;
use std::f32::consts::TAU;

/// Three colors of a cloud: dark edge, main color, bright side.
type CloudColors = [u32; 3];
const WHITE_SMOKE: CloudColors = [0x8d99a5, 0xdde3e8, 0xffffff];
const FIRE_CLOUD: CloudColors = [0x8a4a3a, 0xf0642d, 0xffa53c];
const ASH: CloudColors = [0x7c8590, 0xd5dae0, 0xffffff];

/// Layers of the flame, from back to front: size and color.
const FLAMES: [(f32, u32); 4] = [(1.15, 0xd9362b), (0.92, 0xff7a29), (0.66, 0xffc93d), (0.36, 0xfffbe0)];

pub fn draw_bursts(view: &View, world: &World) {
    for burst in &world.bursts {
        draw_burst(view, burst);
    }
}

fn draw_burst(view: &View, burst: &Burst) {
    // t goes from 0 to 1 during the burst.
    let t = burst.age / burst.time();
    let r = radius(burst.level) * burst.scale();
    let smoke = WHITE_SMOKE.map(|c| hex(c, 1.0));
    match burst.kind() {
        BurstKind::Smoke => draw_smoke_ring(view, burst, r, t, smoke),
        BurstKind::Rays => {
            draw_rays(view, burst, r, t, [0xffe27a, 0xff9a4d]);
            draw_smoke_ring(view, burst, r, t, smoke);
        }
        BurstKind::Fire => draw_fire(view, burst, r, t),
    }
    draw_drops(view, burst, r, t);
}

/// A ring of clouds that moves outwards. The clouds swell up, then shrink away.
fn draw_smoke_ring(view: &View, burst: &Burst, r: f32, t: f32, colors: [Color; 3]) {
    const CLOUDS: usize = 14;
    const SPECKS: usize = 7;
    let seed = burst.seed;
    // The ring gets wider and taller in turns, like a soft ball.
    let wobble = 0.14 * (t * 16.0).sin() * (1.0 - t);
    let place = |angle: f32, distance: f32| {
        burst.center + Vec2::from_angle(angle) * vec2(1.0 + wobble, 1.0 - wobble) * distance
    };

    let ring = r * (0.8 + 0.34 * ease(t));
    let size = r * 0.36 * jelly(t * 2.2) * (1.0 - span(t, 0.45, 1.0).powi(2));
    let clouds: Vec<_> = (0..CLOUDS)
        .map(|i| {
            let angle = (i as f32 + 0.5 * vary(seed, i)) * TAU / CLOUDS as f32 + t * 0.5;
            let p = place(angle, ring * (0.94 + 0.12 * vary(seed, i + 20)));
            (p, (size * (0.75 + 0.5 * vary(seed, i + 40))).max(0.0))
        })
        .filter(|&(_, r)| r > 0.5)
        .collect();
    draw_clouds(view, &clouds, colors);

    // Small specks that fly further out.
    let specks: Vec<_> = (0..SPECKS)
        .map(|i| {
            let angle = vary(seed, i + 60) * TAU;
            let distance = r * (0.9 + (0.6 + 0.5 * vary(seed, i + 70)) * ease(t));
            (place(angle, distance), r * 0.1 * (1.0 - t))
        })
        .collect();
    draw_clouds(view, &specks, colors);
}

/// Draws one color of all clouds before the next color, so that they look like one piece.
fn draw_clouds(view: &View, clouds: &[(Vec2, f32)], [edge, main, bright]: [Color; 3]) {
    for &(p, r) in clouds {
        view.circle(p, r + 3.5, edge);
    }
    for &(p, r) in clouds {
        view.circle(p, r, main);
    }
    for &(p, r) in clouds {
        view.circle(p - Vec2::splat(r * 0.2), r * 0.68, bright);
    }
}

/// Thin spikes of light. They shoot out of the center, then vanish from the inside.
fn draw_rays(view: &View, burst: &Burst, r: f32, t: f32, colors: [u32; 2]) {
    const RAYS: usize = 16;
    let (tip, root) = (ease(t * 2.5), ease(span(t, 0.15, 0.8)));
    if root >= 1.0 {
        return;
    }
    for i in 0..RAYS {
        let angle = (i as f32 + 0.7 * vary(burst.seed, i + 100)) * TAU / RAYS as f32;
        let direction = Vec2::from_angle(angle);
        let length = r * (1.4 + 1.1 * vary(burst.seed, i + 120));
        let side = direction.perp() * r * 0.09 * (1.0 - root);
        let a = burst.center + direction * length * root;
        let b = burst.center + direction * length * tip;
        // Pointed at both ends and widest near the inner one.
        let middle = a.lerp(b, 0.3);
        let color = hex(colors[i % 2], 1.0);
        view.triangle(a, middle + side, middle - side, color);
        view.triangle(b, middle + side, middle - side, color);
    }
}

/// Flames in a ring of fire that turns into grey smoke.
fn draw_fire(view: &View, burst: &Burst, r: f32, t: f32) {
    draw_rays(view, burst, r * 1.35, t, [0xffd54a, 0xff6a3d]);
    let cooled = span(t, 0.3, 0.6);
    let colors = [0, 1, 2].map(|i| blend(hex(FIRE_CLOUD[i], 1.0), hex(ASH[i], 1.0), cooled));
    draw_smoke_ring(view, burst, r * 1.08, t, colors);
    let flame = jelly(t * 2.5) * (1.0 - span(t, 0.22, 0.55));
    if flame > 0.02 {
        for (layer, (size, color)) in FLAMES.into_iter().enumerate() {
            draw_flame(view, burst, r * size * flame, layer, hex(color, 1.0));
        }
    }
}

/// One star-shaped layer of the flame.
fn draw_flame(view: &View, burst: &Burst, r: f32, layer: usize, color: Color) {
    const POINTS: usize = 26; // tips and dents in turns
    let point = |i: usize| {
        let i = i % POINTS;
        let angle = i as f32 * TAU / POINTS as f32 + burst.seed + layer as f32 * 0.2;
        let k = vary(burst.seed, i + 200 + layer * 30);
        let is_tip = i % 2 == 0;
        let distance = if is_tip { 1.0 + 0.45 * k } else { 0.68 + 0.12 * k };
        burst.center + Vec2::from_angle(angle) * r * distance
    };
    for i in 0..POINTS {
        view.triangle(burst.center, point(i), point(i + 1), color);
    }
}

/// A few drops in the color of the ball, thrown up and falling down.
fn draw_drops(view: &View, burst: &Burst, r: f32, t: f32) {
    const DROPS: usize = 8;
    for i in 0..DROPS {
        let angle = (i as f32 + vary(burst.seed, i + 300)) * TAU / DROPS as f32;
        let fly = Vec2::from_angle(angle) * r * (0.8 + 1.1 * ease(t) * vary(burst.seed, i + 310));
        let fall = vec2(0.0, 70.0 * t * t);
        let p = burst.center + fly + fall;
        view.circle(p, (4.0 + r * 0.06) * (1.0 - t), ball_color(burst.level));
    }
}

/// How far the picture is moved by big bursts right now.
pub fn shake(world: &World) -> Vec2 {
    let fires = world.bursts.iter().filter(|b| b.kind() == BurstKind::Fire);
    fires
        .map(|b| {
            let left = 1.0 - span(b.age, 0.0, SHAKE_TIME);
            let wave = vec2((b.age * 95.0).sin(), (b.age * 77.0 + 1.0).cos());
            wave * SHAKE_SIZE * b.scale() * left * left
        })
        .sum::<Vec2>()
        .clamp_length_max(SHAKE_SIZE * 2.0)
}

/// "Combo x3" where the last merge was, from the second merge on.
pub fn draw_combo(view: &View, font: &Font, word: &str, world: &World) {
    let t = world.combo_age / COMBO_SHOW;
    if world.combo < 2 || t >= 1.0 {
        return;
    }
    let text = format!("{word} x{}", world.combo);
    // Longer combos are bigger and redder.
    let grow = (1.0 + 0.1 * (world.combo - 2) as f32).min(1.6);
    let zoom = grow * jelly(t * 3.0) * (1.0 - span(t, 0.8, 1.0));
    let color = blend(hex(0xffe04a, 1.0), hex(0xff6a3d, 1.0), span(world.combo as f32, 2.0, 7.0));
    // It floats up, but never out of the container.
    let at = vec2(
        world.combo_at.x.clamp(LEFT + 110.0, RIGHT - 110.0),
        (world.combo_at.y - 30.0 * t).clamp(TOP + 40.0, BOTTOM - 60.0),
    );
    let outline = Outline { color: hex(0x2a1420, 1.0), width: 3.0, copies: 8 };
    view.text_outlined(font, &text, at, 46.0, zoom, color, outline);
}
