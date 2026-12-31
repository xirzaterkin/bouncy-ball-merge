//! Spanish.

use super::{Texts, Typeface};

pub const TEXTS: Texts = Texts {
    code: "es",
    name: "Español",
    typeface: Typeface::Rounded,

    score: "Puntos",
    best: "Récord",
    combo: "Combo",

    paused: "Pausa",
    sound: "Sonido",
    music: "Música",
    vibration: "Vibración",
    on: "sí",
    off: "no",
    difficulties: ["Fácil", "Normal", "Difícil"],
    difficulty_hint: "Más difícil: las bolas caen más rápido y salen antes",
    blast_hint: "Número que provoca la gran explosión",
    record_hint: "Esta partida cuenta para: {difficulty}, explosión {blast}",
    resume: "Continuar",
    restart: "Reiniciar",
    demo: "Ver la explosión",
    skin: "Aspecto",
    language: "Idioma / Language",

    skins: ["Clásico", "Planetas", "Frutas", "Caritas"],

    automatic: "Automático",
    back: "Volver",

    tap_to_return: "Toca para volver",

    game_over: "Fin de la partida",
    piled_up: "Las bolas superaron la línea",
    pushed_out: "Una bola se salió por arriba",
    new_best: "¡Nuevo récord!",
};
