//! The font files. Each one only holds the characters the game uses, see docs/development.md.

use crate::text::{Texts, Typeface};
use macroquad::prelude::{load_ttf_font_from_bytes, Font};

pub struct Fonts {
    chinese: Font,
    rounded: Font,
    korean: Font,
}

impl Fonts {
    pub fn load() -> Self {
        let load = |bytes: &[u8]| load_ttf_font_from_bytes(bytes).unwrap();
        Self {
            chinese: load(include_bytes!("../../assets/font-chinese.ttf")),
            rounded: load(include_bytes!("../../assets/font-rounded.ttf")),
            korean: load(include_bytes!("../../assets/font-korean.ttf")),
        }
    }

    /// For the words of a language.
    pub fn of(&self, texts: &Texts) -> &Font {
        match texts.typeface {
            Typeface::Chinese => &self.chinese,
            Typeface::Rounded => &self.rounded,
            Typeface::Korean => &self.korean,
        }
    }

    /// For numbers on balls and scores. They look the same in every language.
    pub fn numbers(&self) -> &Font {
        &self.chinese
    }
}
