//! Every word the game shows, in all its languages: one file per language.
//!
//! To add a language: copy `en.rs`, translate it, and add it to `LANGUAGES`.
//! Then make new font files, see docs/development.md.

mod de;
mod en;
mod es;
mod fr;
mod ja;
mod ko;
mod pt;
mod ru;
mod zh;

use crate::config::DIFFICULTIES;
use crate::draw::SKINS;

/// All languages, in the order of the language menu.
pub const LANGUAGES: [&Texts; 9] = [
    &zh::TEXTS,
    &en::TEXTS,
    &ja::TEXTS,
    &ko::TEXTS,
    &es::TEXTS,
    &fr::TEXTS,
    &de::TEXTS,
    &pt::TEXTS,
    &ru::TEXTS,
];

/// Used when the phone is set to a language that the game does not have.
const FALLBACK: &Texts = &en::TEXTS;

/// Which font file has the letters of a language, see `draw/fonts.rs`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Typeface {
    /// Simplified Chinese. Also draws all numbers on balls and scores.
    Chinese,
    /// Latin and Cyrillic letters, and Japanese.
    Rounded,
    Korean,
}

/// The words of one language. A missing one is a compile error.
pub struct Texts {
    /// Two letters, as in ISO 639-1. Also written into the save file.
    pub code: &'static str,
    /// Name of the language in the language itself.
    pub name: &'static str,
    pub typeface: Typeface,

    // Top of the screen and effects.
    pub score: &'static str,
    pub best: &'static str,
    pub combo: &'static str,

    // Pause menu.
    pub paused: &'static str,
    pub sound: &'static str,
    pub music: &'static str,
    pub vibration: &'static str,
    pub on: &'static str,
    pub off: &'static str,
    /// Names of DIFFICULTIES, in the same order.
    pub difficulties: [&'static str; DIFFICULTIES.len()],
    pub difficulty_hint: &'static str,
    pub blast_hint: &'static str,
    /// {difficulty} and {blast} are replaced by the settings the score counts for.
    pub record_hint: &'static str,
    pub resume: &'static str,
    pub restart: &'static str,
    pub demo: &'static str,
    /// Label of the skin button.
    pub skin: &'static str,
    /// Label of the language button. Has the English word too, for players who chose a
    /// language they cannot read.
    pub language: &'static str,

    // Skin menu.
    /// Names of SKINS, in the same order.
    pub skins: [&'static str; SKINS.len()],

    // Language menu.
    /// Use the language of the phone.
    pub automatic: &'static str,
    pub back: &'static str,

    // Trying out the blast.
    pub tap_to_return: &'static str,

    // Game over.
    pub game_over: &'static str,
    pub piled_up: &'static str,
    pub pushed_out: &'static str,
    pub new_best: &'static str,
}

/// Finds a language by its code. More letters may follow, as in "ja_JP.UTF-8".
pub fn find(code: &str) -> Option<&'static Texts> {
    let code = code.split(|c: char| !c.is_ascii_alphabetic()).next()?;
    LANGUAGES.into_iter().find(|t| t.code.eq_ignore_ascii_case(code))
}

/// The language of the phone or computer. MainActivity.java puts it into SOFTBALL_LANG;
/// Linux and macOS use LANG.
pub fn of_system() -> &'static Texts {
    ["SOFTBALL_LANG", "LANG"]
        .iter()
        .find_map(|name| std::env::var(name).ok())
        .map_or(FALLBACK, |code| find(&code).unwrap_or(FALLBACK))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_languages_by_code() {
        for (i, texts) in LANGUAGES.into_iter().enumerate() {
            assert_eq!(LANGUAGES.iter().position(|t| t.code == texts.code), Some(i), "code used twice");
            assert_eq!(find(texts.code).unwrap().name, texts.name);
            assert!(texts.record_hint.contains("{difficulty}") && texts.record_hint.contains("{blast}"));
        }
        assert_eq!(find("ja_JP.UTF-8").unwrap().code, "ja");
        assert_eq!(find("pt-BR").unwrap().code, "pt");
        assert!(find("it").is_none() && find("").is_none() && find("C").is_none());
    }
}
