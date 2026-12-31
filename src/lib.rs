//! Connects the parts: opens the window and runs the main loop.
//! The desktop version starts in `main.rs`, the Android version in `quad_main` below.
//!
//! Every frame: input -> game (rules, physics) -> sound and vibration -> picture.

mod android;
mod config;
mod draw;
mod feedback;
mod game;
mod input;
mod save;
mod text;
mod ui;
mod world;

use config::{AWAY_TIME, SAVE_EVERY};
use draw::{Fonts, LoadedSkin, View};
use game::Game;
use input::{Input, Pointer};
use macroquad::prelude::*;

const TITLE: &str = "弹球游戏";

pub fn run() {
    macroquad::Window::from_config(window_conf(), main_loop());
}

/// Called by miniquad (the library under macroquad) after MainActivity.java has loaded this code.
#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn quad_main() {
    run();
}

fn window_conf() -> Conf {
    Conf {
        window_title: TITLE.to_owned(),
        window_width: 450,
        window_height: 800,
        high_dpi: true,
        // Smooth edges. Off on Android: miniquad crashes on phones that do not support it,
        // and phone pixels are so small that nobody sees the difference.
        sample_count: if cfg!(target_os = "android") { 0 } else { 4 },
        ..Default::default()
    }
}

async fn main_loop() {
    let fonts = Fonts::load();
    let mut input = Input::new();
    let mut game = Game::load();
    let mut skin = LoadedSkin::load(game.settings.skin);
    let mut since_save = 0.0;
    let mut first_frame = true;

    loop {
        let view = View::current();
        let dt = get_frame_time();
        if dt > AWAY_TIME && !first_frame {
            game.pause();
        }
        first_frame = false;

        if let Some(event) = input.poll() {
            handle_pointer(&mut game, event.map(|p| view.to_world(p)));
        }
        game.update(dt);

        since_save += dt;
        if since_save >= SAVE_EVERY && game.is_running() {
            game.store();
            since_save = 0.0;
        }

        if skin.skin != game.settings.skin {
            skin = LoadedSkin::load(game.settings.skin);
        }
        draw::draw_world(&view, &fonts, game.texts(), &skin, game.shown_world());
        ui::draw(&view, &fonts, &skin, &game);
        next_frame().await;
    }
}

/// A press on a button goes to the button, everything else goes to the balls.
fn handle_pointer(game: &mut Game, event: Pointer) {
    if let Pointer::Press(p) = event {
        if let Some(button) = ui::button_at(game, p) {
            game.press(button);
            return;
        }
    }
    game.pointer(event);
}
