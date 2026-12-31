//! English.

use super::{Texts, Typeface};

pub const TEXTS: Texts = Texts {
    code: "en",
    name: "English",
    typeface: Typeface::Rounded,

    score: "Score",
    best: "Best",
    combo: "Combo",

    paused: "Paused",
    sound: "Sound",
    music: "Music",
    vibration: "Vibration",
    on: "on",
    off: "off",
    difficulties: ["Easy", "Normal", "Hard"],
    difficulty_hint: "Harder: faster balls, less room at the top",
    blast_hint: "Number that sets off the big blast",
    record_hint: "This game counts for: {difficulty}, blast {blast}",
    resume: "Resume",
    restart: "Restart",
    demo: "Preview the blast",
    skin: "Skins",
    language: "Language",

    skins: ["Classic", "Planets", "Fruit", "Faces"],

    automatic: "Automatic",
    back: "Back",

    tap_to_return: "Tap anywhere to return",

    game_over: "Game over",
    piled_up: "The pile rose above the line",
    pushed_out: "A ball was pushed off the top",
    new_best: "New best!",
};
