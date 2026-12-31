//! German.

use super::{Texts, Typeface};

pub const TEXTS: Texts = Texts {
    code: "de",
    name: "Deutsch",
    typeface: Typeface::Rounded,

    score: "Punkte",
    best: "Rekord",
    combo: "Combo",

    paused: "Pause",
    sound: "Ton",
    music: "Musik",
    vibration: "Vibration",
    on: "an",
    off: "aus",
    difficulties: ["Leicht", "Normal", "Schwer"],
    difficulty_hint: "Schwerer: Bälle fallen schneller und kommen öfter",
    blast_hint: "Zahl, die die große Explosion auslöst",
    record_hint: "Dieses Spiel zählt für: {difficulty}, Explosion {blast}",
    resume: "Weiter",
    restart: "Neu starten",
    demo: "Explosion ansehen",
    skin: "Aussehen",
    language: "Sprache / Language",

    skins: ["Klassisch", "Planeten", "Früchte", "Gesichter"],

    automatic: "Automatisch",
    back: "Zurück",

    tap_to_return: "Tippen, um zurückzukehren",

    game_over: "Spiel vorbei",
    piled_up: "Die Bälle liegen über der Linie",
    pushed_out: "Ein Ball wurde oben hinausgedrückt",
    new_best: "Neuer Rekord!",
};
