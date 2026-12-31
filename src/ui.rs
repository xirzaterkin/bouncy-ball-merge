//! Score, buttons, and the panels for "paused" and "game over".
//!
//! To add a button: add it to `Button` in game.rs and say there what it does,
//! then give it a place in `buttons` and a look in one of the `draw_...` functions here.

use crate::config::*;
use crate::draw::style::{GREEN, GREY, MUTED, ORANGE, PANEL, PAUSE_BUTTON};
use crate::draw::View;
use crate::game::{Button, Game};
use crate::world::{number, Loss};
use macroquad::prelude::*;

/// Middle of the picture from left to right.
const MIDDLE: f32 = VIEW.x / 2.0;

const PAUSE: Rect = Rect::new(440.0, -62.0, 70.0, 70.0);
const SOUND: Rect = Rect::new(92.0, 282.0, 112.0, 50.0);
const MUSIC: Rect = Rect::new(214.0, 282.0, 112.0, 50.0);
const VIBRATE: Rect = Rect::new(336.0, 282.0, 112.0, 50.0);
const RESUME: Rect = Rect::new(150.0, 535.0, 240.0, 70.0);
const RESTART: Rect = Rect::new(150.0, 620.0, 240.0, 70.0);
const DEMO: Rect = Rect::new(150.0, 705.0, 240.0, 54.0);

/// The names of DIFFICULTIES, in the same order.
const DIFFICULTY_NAMES: [&str; DIFFICULTIES.len()] = ["简单", "普通", "困难"];

/// The row of buttons for the difficulty; `i` is the index in DIFFICULTIES.
fn difficulty_rect(i: usize) -> Rect {
    Rect::new(92.0 + 122.0 * i as f32, 375.0, 112.0, 50.0)
}

/// The row of buttons for the blast setting; `i` is the index in BLAST_LEVELS.
fn blast_rect(i: usize) -> Rect {
    Rect::new(88.0 + 61.0 * i as f32, 465.0, 58.0, 50.0)
}

/// The buttons that can be pressed right now, and where they are.
fn buttons(game: &Game) -> Vec<(Button, Rect)> {
    if game.is_demo() {
        vec![]
    } else if game.is_over() {
        vec![(Button::Restart, RESTART)]
    } else if game.paused {
        let mut buttons = vec![
            (Button::Sound, SOUND),
            (Button::Music, MUSIC),
            (Button::Vibrate, VIBRATE),
            (Button::Resume, RESUME),
            (Button::Restart, RESTART),
            (Button::Demo, DEMO),
        ];
        for i in 0..DIFFICULTIES.len() {
            buttons.push((Button::Difficulty(i), difficulty_rect(i)));
        }
        for (i, &level) in BLAST_LEVELS.iter().enumerate() {
            buttons.push((Button::Blast(level), blast_rect(i)));
        }
        buttons
    } else {
        vec![(Button::Pause, PAUSE)]
    }
}

pub fn button_at(game: &Game, p: Vec2) -> Option<Button> {
    buttons(game).into_iter().find(|(_, rect)| rect.contains(p)).map(|(button, _)| button)
}

pub fn draw(view: &View, font: &Font, game: &Game) {
    if game.is_demo() {
        view.text(font, "点任意处返回", vec2(MIDDLE, -30.0), 26.0, MUTED);
        return;
    }
    draw_scores(view, font, game);
    if game.is_over() {
        draw_panel(view, 270.0, 450.0);
        draw_game_over(view, font, game);
    } else if game.paused {
        draw_panel(view, 185.0, 595.0);
        draw_pause_menu(view, font, game);
    } else {
        draw_pause_button(view);
    }
}

fn draw_scores(view: &View, font: &Font, game: &Game) {
    view.text(font, "分数", vec2(110.0, -62.0), 22.0, MUTED);
    view.text(font, &game.world.score.to_string(), vec2(110.0, -22.0), 46.0, WHITE);
    view.text(font, "最高分", vec2(300.0, -62.0), 22.0, MUTED);
    view.text(font, &game.best().to_string(), vec2(300.0, -22.0), 32.0, MUTED);
}

fn draw_pause_button(view: &View) {
    view.rect(PAUSE, PAUSE_BUTTON);
    let c = PAUSE.center();
    for dx in [-15.0, 5.0] {
        view.rect(Rect::new(c.x + dx, c.y - 16.0, 10.0, 32.0), WHITE);
    }
}

/// Darkens the game and draws the empty panel.
fn draw_panel(view: &View, top: f32, height: f32) {
    view.cover_screen(Color::new(0.0, 0.0, 0.0, 0.55));
    view.rect(Rect::new(80.0, top, 380.0, height), PANEL);
}

fn draw_game_over(view: &View, font: &Font, game: &Game) {
    let reason = match game.world.loss {
        Some(Loss::PiledUp) => "下面的球堆过线了",
        Some(Loss::PushedOut) => "上方的球挤出屏幕了",
        None => "",
    };
    view.text(font, "游戏结束", vec2(MIDDLE, 320.0), 50.0, WHITE);
    view.text(font, reason, vec2(MIDDLE, 372.0), 26.0, MUTED);
    let score = format!("分数 {}", game.world.score);
    view.text(font, &score, vec2(MIDDLE, 435.0), 40.0, WHITE);
    if game.new_best {
        view.text(font, "新纪录", vec2(MIDDLE, 490.0), 32.0, ORANGE);
    }
    draw_button(view, font, RESTART, "重新开始", ORANGE);
}

fn draw_pause_menu(view: &View, font: &Font, game: &Game) {
    view.text(font, "暂停", vec2(MIDDLE, 235.0), 50.0, WHITE);
    let settings = &game.settings;
    for (rect, name, on) in [
        (SOUND, "声音", settings.sound),
        (MUSIC, "音乐", settings.music),
        (VIBRATE, "震动", settings.vibrate),
    ] {
        let label = format!("{name} {}", if on { "开" } else { "关" });
        view.rect(rect, GREY);
        view.text(font, &label, rect.center(), 24.0, if on { WHITE } else { MUTED });
    }

    // After a change in the middle of a game, tell the player where the score will count.
    let world = &game.world;
    let hint = if (world.record_level, world.record_difficulty) == (world.blast_level, world.difficulty) {
        "难度越高，球落得越快、来得越勤".to_owned()
    } else {
        let (name, blast) = (DIFFICULTY_NAMES[world.record_difficulty], blast_name(world.record_level));
        format!("本局成绩记在“{name}，大爆炸 {blast}”")
    };
    view.text(font, &hint, vec2(MIDDLE, 355.0), 22.0, MUTED);
    for (i, name) in DIFFICULTY_NAMES.iter().enumerate() {
        draw_choice(view, font, difficulty_rect(i), name, i == settings.difficulty);
    }

    view.text(font, "合成到多少就大爆炸", vec2(MIDDLE, 447.0), 22.0, MUTED);
    for (i, &level) in BLAST_LEVELS.iter().enumerate() {
        draw_choice(view, font, blast_rect(i), &blast_name(level), level == settings.blast_level);
    }

    draw_button(view, font, RESUME, "继续", GREEN);
    draw_button(view, font, DEMO, "看爆炸效果", GREY);
    draw_button(view, font, RESTART, "重新开始", ORANGE);
}

/// One of several buttons in a row, where one is chosen.
fn draw_choice(view: &View, font: &Font, rect: Rect, label: &str, chosen: bool) {
    view.rect(rect, if chosen { ORANGE } else { GREY });
    view.text(font, label, rect.center(), 22.0, if chosen { WHITE } else { MUTED });
}

fn draw_button(view: &View, font: &Font, rect: Rect, label: &str, color: Color) {
    view.rect(rect, color);
    view.text(font, label, rect.center(), 34.0, WHITE);
}

fn blast_name(level: u32) -> String {
    if level == BLAST_OFF {
        "关".to_owned()
    } else {
        number(level).to_string()
    }
}
