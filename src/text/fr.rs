//! French.

use super::{Texts, Typeface};

pub const TEXTS: Texts = Texts {
    code: "fr",
    name: "Français",
    typeface: Typeface::Rounded,

    score: "Score",
    best: "Record",
    combo: "Combo",

    paused: "Pause",
    sound: "Sons",
    music: "Musique",
    vibration: "Vibreur",
    on: "oui",
    off: "non",
    difficulties: ["Facile", "Normal", "Difficile"],
    difficulty_hint: "Plus dur : les balles tombent et arrivent plus vite",
    blast_hint: "Nombre qui déclenche la grande explosion",
    record_hint: "Cette partie compte pour : {difficulty}, explosion {blast}",
    resume: "Continuer",
    restart: "Recommencer",
    demo: "Voir l’explosion",
    language: "Langue / Language",

    automatic: "Automatique",
    back: "Retour",

    tap_to_return: "Touchez pour revenir",

    game_over: "Partie terminée",
    piled_up: "Les balles ont dépassé la ligne",
    pushed_out: "Une balle est sortie par le haut",
    new_best: "Nouveau record !",
};
