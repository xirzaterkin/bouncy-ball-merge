//! Score, buttons, and the panels for "paused" and "game over".
//!
//! To add a button: add it to `Button` in game.rs and say there what it does,
//! then give it a place in `buttons` and a look in one of the `draw_...` functions here.

use crate::config::*;
use crate::draw::style::{GREEN, GREY, MUTED, ORANGE, PANEL, PAUSE_BUTTON};
use crate::draw::{draw_sample, Fonts, LoadedSkin, View, SKINS};
use crate::game::{Button, Game, Page};
use crate::text::{Texts, LANGUAGES};
use crate::world::{number, Loss};
use macroquad::prelude::*;

/// Middle of the picture from left to right.
const MIDDLE: f32 = VIEW.x / 2.0;
/// Left edge and width of the panels, and of the rows of buttons in them.
const PANEL_X: [f32; 2] = [40.0, 460.0];
const ROW_X: [f32; 2] = [50.0, 440.0];
/// Space between the edge of a button and its text.
const PADDING: f32 = 6.0;

/// Shown in the pause menu. Comes from Cargo.toml.
const VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"));

const PAUSE: Rect = Rect::new(440.0, -62.0, 70.0, 70.0);
const RESUME: Rect = Rect::new(110.0, 535.0, 320.0, 70.0);
const RESTART: Rect = Rect::new(110.0, 620.0, 320.0, 70.0);
const DEMO: Rect = Rect::new(110.0, 705.0, 320.0, 54.0);
const BACK: Rect = Rect::new(110.0, 740.0, 320.0, 70.0);

/// Button `i` of `count` in a row across the panel.
fn in_row(i: usize, count: usize, y: f32, height: f32) -> Rect {
    const GAP: f32 = 6.0;
    let width = (ROW_X[1] + GAP) / count as f32;
    Rect::new(ROW_X[0] + width * i as f32, y, width - GAP, height)
}

/// Sound, music and vibration.
fn switch_rect(i: usize) -> Rect {
    in_row(i, 3, 282.0, 50.0)
}

/// `i` is the index in DIFFICULTIES.
fn difficulty_rect(i: usize) -> Rect {
    in_row(i, DIFFICULTIES.len(), 375.0, 50.0)
}

/// `i` is the index in BLAST_LEVELS.
fn blast_rect(i: usize) -> Rect {
    in_row(i, BLAST_LEVELS.len(), 465.0, 50.0)
}

/// The buttons that open the pages for skins and languages.
fn page_rect(i: usize) -> Rect {
    in_row(i, 2, 773.0, 54.0)
}

/// `i` is the index in SKINS.
fn skin_rect(i: usize) -> Rect {
    in_row(i % 2, 2, 300.0 + 76.0 * (i / 2) as f32, 66.0)
}

/// The language menu has two columns: first "automatic", then LANGUAGES.
fn language_rect(i: usize) -> Rect {
    in_row(i % 2, 2, 340.0 + 76.0 * (i / 2) as f32, 66.0)
}

/// The choices in the language menu, as stored in the settings.
fn language_choices() -> impl Iterator<Item = Option<&'static str>> {
    std::iter::once(None).chain(LANGUAGES.into_iter().map(|t| Some(t.code)))
}

/// The buttons that can be pressed right now, and where they are.
fn buttons(game: &Game) -> Vec<(Button, Rect)> {
    if game.is_demo() {
        vec![]
    } else if game.is_over() {
        vec![(Button::Restart, RESTART)]
    } else if game.paused && game.page == Page::Skins {
        let mut buttons: Vec<_> =
            SKINS.into_iter().enumerate().map(|(i, skin)| (Button::Skin(skin), skin_rect(i))).collect();
        buttons.push((Button::Open(Page::Main), BACK));
        buttons
    } else if game.paused && game.page == Page::Languages {
        let choices = language_choices().enumerate();
        let mut buttons: Vec<_> =
            choices.map(|(i, code)| (Button::Language(code), language_rect(i))).collect();
        buttons.push((Button::Open(Page::Main), BACK));
        buttons
    } else if game.paused {
        let mut buttons = vec![
            (Button::Sound, switch_rect(0)),
            (Button::Music, switch_rect(1)),
            (Button::Vibrate, switch_rect(2)),
            (Button::Resume, RESUME),
            (Button::Restart, RESTART),
            (Button::Demo, DEMO),
            (Button::Open(Page::Skins), page_rect(0)),
            (Button::Open(Page::Languages), page_rect(1)),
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

pub fn draw(view: &View, fonts: &Fonts, skin: &LoadedSkin, game: &Game) {
    let texts = game.texts();
    let ui = Ui { view, fonts, font: fonts.of(texts), texts };
    if game.is_demo() {
        ui.line(texts.tap_to_return, -30.0, 26.0, MUTED);
        return;
    }
    ui.draw_scores(game);
    if game.is_over() {
        ui.draw_panel(270.0, 450.0);
        ui.draw_game_over(game);
    } else if game.paused {
        ui.draw_panel(185.0, 680.0);
        match game.page {
            Page::Main => ui.draw_pause_menu(game),
            Page::Skins => ui.draw_skin_menu(skin),
            Page::Languages => ui.draw_language_menu(game),
        }
    } else {
        ui.draw_pause_button();
    }
}

/// What every drawing function here needs.
struct Ui<'a> {
    view: &'a View,
    fonts: &'a Fonts,
    /// The font for `texts`.
    font: &'a Font,
    texts: &'a Texts,
}

impl Ui<'_> {
    fn draw_scores(&self, game: &Game) {
        let (view, numbers) = (self.view, self.fonts.numbers());
        view.text_fitted(self.font, self.texts.score, vec2(110.0, -62.0), 22.0, 160.0, MUTED);
        view.text(numbers, &game.world.score.to_string(), vec2(110.0, -22.0), 46.0, WHITE);
        view.text_fitted(self.font, self.texts.best, vec2(300.0, -62.0), 22.0, 160.0, MUTED);
        view.text(numbers, &game.best().to_string(), vec2(300.0, -22.0), 32.0, MUTED);
    }

    fn draw_pause_button(&self) {
        self.view.rect(PAUSE, PAUSE_BUTTON);
        let c = PAUSE.center();
        for dx in [-15.0, 5.0] {
            self.view.rect(Rect::new(c.x + dx, c.y - 16.0, 10.0, 32.0), WHITE);
        }
    }

    /// Darkens the game and draws the empty panel.
    fn draw_panel(&self, top: f32, height: f32) {
        self.view.cover_screen(Color::new(0.0, 0.0, 0.0, 0.55));
        self.view.rect(Rect::new(PANEL_X[0], top, PANEL_X[1], height), PANEL);
    }

    fn draw_game_over(&self, game: &Game) {
        let texts = self.texts;
        let reason = match game.world.loss {
            Some(Loss::PiledUp) => texts.piled_up,
            Some(Loss::PushedOut) => texts.pushed_out,
            None => "",
        };
        self.line(texts.game_over, 320.0, 50.0, WHITE);
        self.line(reason, 372.0, 26.0, MUTED);
        self.line(&format!("{} {}", texts.score, game.world.score), 435.0, 40.0, WHITE);
        if game.new_best {
            self.line(texts.new_best, 490.0, 32.0, ORANGE);
        }
        self.button(RESTART, texts.restart, ORANGE);
    }

    fn draw_pause_menu(&self, game: &Game) {
        let texts = self.texts;
        self.line(texts.paused, 235.0, 50.0, WHITE);
        let settings = &game.settings;
        for (i, (name, on)) in [
            (texts.sound, settings.sound),
            (texts.music, settings.music),
            (texts.vibration, settings.vibrate),
        ]
        .into_iter()
        .enumerate()
        {
            let label = format!("{name} {}", if on { texts.on } else { texts.off });
            self.box_with_text(switch_rect(i), &label, 24.0, GREY, if on { WHITE } else { MUTED });
        }

        // After a change in the middle of a game, tell the player where the score will count.
        let world = &game.world;
        let hint = if (world.record_level, world.record_difficulty) == (world.blast_level, world.difficulty) {
            texts.difficulty_hint.to_owned()
        } else {
            let difficulty = texts.difficulties[world.record_difficulty];
            let blast = self.blast_name(world.record_level);
            texts.record_hint.replace("{difficulty}", difficulty).replace("{blast}", &blast)
        };
        self.line(&hint, 355.0, 22.0, MUTED);
        for (i, name) in texts.difficulties.iter().enumerate() {
            self.choice(difficulty_rect(i), name, i == settings.difficulty);
        }

        self.line(texts.blast_hint, 447.0, 22.0, MUTED);
        for (i, &level) in BLAST_LEVELS.iter().enumerate() {
            self.choice(blast_rect(i), &self.blast_name(level), level == settings.blast_level);
        }

        self.button(RESUME, texts.resume, GREEN);
        self.button(RESTART, texts.restart, ORANGE);
        self.button(DEMO, texts.demo, GREY);
        self.box_with_text(page_rect(0), texts.skin, 26.0, GREY, WHITE);
        self.box_with_text(page_rect(1), texts.language, 26.0, GREY, WHITE);
        self.line(VERSION, 846.0, 20.0, MUTED);
    }

    /// The choices, and below them all balls from 1 to 2048 in the chosen skin.
    fn draw_skin_menu(&self, skin: &LoadedSkin) {
        self.line(self.texts.skin, 245.0, 42.0, WHITE);
        for (i, name) in self.texts.skins.iter().enumerate() {
            self.choice(skin_rect(i), name, SKINS[i] == skin.skin);
        }
        const COLUMNS: u32 = 4;
        for level in 0..=TOP_LEVEL {
            let cell = in_row((level % COLUMNS) as usize, COLUMNS as usize, 0.0, 0.0);
            let center = vec2(cell.center().x, 503.0 + 88.0 * (level / COLUMNS) as f32);
            draw_sample(self.view, self.fonts, skin, level, center, 40.0);
        }
        self.button(BACK, self.texts.back, GREY);
    }

    fn draw_language_menu(&self, game: &Game) {
        self.line(self.texts.language, 260.0, 42.0, WHITE);
        for (i, code) in language_choices().enumerate() {
            // Every language is written with its own name, in its own font.
            let ui = match code {
                Some(_) => Ui { font: self.fonts.of(LANGUAGES[i - 1]), texts: LANGUAGES[i - 1], ..*self },
                None => Ui { ..*self },
            };
            let name = if code.is_some() { ui.texts.name } else { ui.texts.automatic };
            ui.choice(language_rect(i), name, code == game.settings.language);
        }
        self.button(BACK, self.texts.back, GREY);
    }

    /// Text in the middle of the panel.
    fn line(&self, text: &str, y: f32, size: f32, color: Color) {
        self.view.text_fitted(self.font, text, vec2(MIDDLE, y), size, ROW_X[1] - 2.0 * PADDING, color);
    }

    fn button(&self, rect: Rect, label: &str, color: Color) {
        self.box_with_text(rect, label, 34.0, color, WHITE);
    }

    /// One of several buttons, where one is chosen.
    fn choice(&self, rect: Rect, label: &str, chosen: bool) {
        let (color, text_color) = if chosen { (ORANGE, WHITE) } else { (GREY, MUTED) };
        self.box_with_text(rect, label, 24.0, color, text_color);
    }

    fn box_with_text(&self, rect: Rect, label: &str, size: f32, color: Color, text_color: Color) {
        self.view.rect(rect, color);
        self.view.text_fitted(self.font, label, rect.center(), size, rect.w - 2.0 * PADDING, text_color);
    }

    fn blast_name(&self, level: u32) -> String {
        if level == BLAST_OFF {
            self.texts.off.to_owned()
        } else {
            number(level).to_string()
        }
    }
}
