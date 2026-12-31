//! Portuguese.

use super::{Texts, Typeface};

pub const TEXTS: Texts = Texts {
    code: "pt",
    name: "Português",
    typeface: Typeface::Rounded,

    score: "Pontos",
    best: "Recorde",
    combo: "Combo",

    paused: "Pausa",
    sound: "Som",
    music: "Música",
    vibration: "Vibração",
    on: "sim",
    off: "não",
    difficulties: ["Fácil", "Normal", "Difícil"],
    difficulty_hint: "Mais difícil: as bolas caem mais rápido e surgem antes",
    blast_hint: "Número que causa a grande explosão",
    record_hint: "Esta partida conta para: {difficulty}, explosão {blast}",
    resume: "Continuar",
    restart: "Recomeçar",
    demo: "Ver a explosão",
    skin: "Visual",
    language: "Idioma / Language",

    skins: ["Clássico", "Planetas", "Frutas", "Carinhas"],

    automatic: "Automático",
    back: "Voltar",

    tap_to_return: "Toque para voltar",

    game_over: "Fim de jogo",
    piled_up: "As bolas passaram da linha",
    pushed_out: "Uma bola saiu por cima",
    new_best: "Novo recorde!",
};
