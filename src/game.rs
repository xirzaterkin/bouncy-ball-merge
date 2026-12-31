//! One level above the rules: pausing, settings, best scores, restarting,
//! and trying out the blast. What happens to the balls is in `world`.

use crate::config::*;
use crate::draw::Skin;
use crate::feedback::Feedback;
use crate::input::Pointer;
use crate::save::{self, Bests, Settings};
use crate::text::{self, Texts};
use crate::world::World;
use macroquad::miniquad::date;

/// Everything the player can press. Where the buttons are is in `ui.rs`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Button {
    Pause,
    Resume,
    Restart,
    Sound,
    Music,
    Vibrate,
    /// Choose a difficulty, by its index in DIFFICULTIES.
    Difficulty(usize),
    /// Choose the level that sets off the big blast.
    Blast(u32),
    /// Go to another page of the pause menu.
    Open(Page),
    Skin(Skin),
    /// Choose a language. None means the language of the phone.
    Language(Option<&'static str>),
    /// Watch the blast without touching the real game.
    Demo,
}

/// Pages of the pause menu.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Page {
    Main,
    Skins,
    Languages,
}

pub struct Game {
    pub world: World,
    pub settings: Settings,
    pub paused: bool,
    /// This game has beaten the best score.
    pub new_best: bool,
    pub page: Page,
    system_texts: &'static Texts,
    bests: Bests,
    /// A separate world that shows the blast. The real game waits meanwhile.
    demo: Option<World>,
    feedback: Feedback,
}

impl Game {
    /// Continues the saved game. It starts paused, so the player has time to get ready.
    pub fn load() -> Self {
        let (bests, settings, saved) = save::load();
        let paused = saved.is_some();
        let world = saved.unwrap_or_else(|| new_world(settings));
        let feedback = Feedback::default();
        feedback.music(settings.music);
        Self {
            world,
            settings,
            paused,
            new_best: false,
            page: Page::Main,
            system_texts: text::of_system(),
            bests,
            demo: None,
            feedback,
        }
    }

    pub fn store(&self) {
        save::store(self.bests, self.settings, &self.world);
    }

    pub fn is_over(&self) -> bool {
        self.world.loss.is_some()
    }

    pub fn is_running(&self) -> bool {
        !self.paused && !self.is_over()
    }

    pub fn is_demo(&self) -> bool {
        self.demo.is_some()
    }

    /// The world to draw: the demo while it runs, otherwise the real game.
    pub fn shown_world(&self) -> &World {
        self.demo.as_ref().unwrap_or(&self.world)
    }

    /// The words to show, in the chosen language.
    pub fn texts(&self) -> &'static Texts {
        self.settings.language.and_then(text::find).unwrap_or(self.system_texts)
    }

    /// Best score for the difficulty and blast setting this game counts for.
    pub fn best(&self) -> u64 {
        self.bests.get(self.world.record_difficulty, self.world.record_level)
    }

    pub fn press(&mut self, button: Button) {
        match button {
            Button::Pause => self.pause(),
            Button::Resume => self.paused = false,
            Button::Restart => self.restart(),
            Button::Sound => {
                self.settings.sound = !self.settings.sound;
                self.store();
            }
            Button::Music => {
                self.settings.music = !self.settings.music;
                self.feedback.music(self.settings.music);
                self.store();
            }
            Button::Vibrate => {
                self.settings.vibrate = !self.settings.vibrate;
                self.store();
            }
            Button::Difficulty(index) => {
                self.settings.difficulty = index;
                self.world.set_difficulty(index);
                self.store();
            }
            Button::Blast(level) => {
                self.settings.blast_level = level;
                self.world.set_blast_level(level);
                self.store();
            }
            Button::Open(page) => self.page = page,
            // The page stays open and shows the new skin.
            Button::Skin(skin) => {
                self.settings.skin = skin;
                self.store();
            }
            Button::Language(code) => {
                self.settings.language = code;
                self.page = Page::Main;
                self.store();
            }
            // With the blast set to "off", the demo shows the one for 2048.
            Button::Demo => self.demo = Some(World::demo(self.settings.blast_level.min(TOP_LEVEL))),
        }
    }

    /// Handles a touch that is not on a button.
    pub fn pointer(&mut self, event: Pointer) {
        if self.is_demo() {
            if matches!(event, Pointer::Press(_)) {
                self.end_demo();
            }
        } else if self.is_running() {
            self.world.pointer(event);
        }
    }

    pub fn pause(&mut self) {
        if !self.is_over() {
            self.paused = true;
            self.world.pointer(Pointer::Cancel);
            self.feedback.hush();
            self.store();
        }
    }

    pub fn update(&mut self, dt: f32) {
        let Settings { sound, vibrate, .. } = self.settings;
        if let Some(demo) = &mut self.demo {
            demo.update(dt);
            self.feedback.play(&demo.take_events(), dt, sound, vibrate);
            if demo.score > 0 && demo.finale.is_none() {
                self.end_demo();
            }
        } else if self.is_running() {
            self.world.update(dt);
            self.feedback.play(&self.world.take_events(), dt, sound, vibrate);
            if self.world.score > self.best() {
                self.bests.set(self.world.record_difficulty, self.world.record_level, self.world.score);
                self.new_best = true;
            }
            if self.is_over() {
                self.store();
            }
        }
    }

    fn restart(&mut self) {
        self.world = new_world(self.settings);
        self.new_best = false;
        self.paused = false;
        self.store();
    }

    fn end_demo(&mut self) {
        self.demo = None;
        self.feedback.hush();
    }
}

/// A fresh game. The clock picks the random balls, so every game is different.
fn new_world(settings: Settings) -> World {
    let mut world = World::new((date::now() * 1000.0) as u64);
    world.set_blast_level(settings.blast_level);
    world.set_difficulty(settings.difficulty);
    world
}
