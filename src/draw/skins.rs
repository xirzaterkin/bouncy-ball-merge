//! How the balls look: the skins to choose from, and their pictures.

use crate::config::TOP_LEVEL;
use macroquad::prelude::{FilterMode, Texture2D};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Skin {
    /// Plain colors, without pictures.
    #[default]
    Classic,
    Planets,
    Fruit,
    Faces,
}

/// All skins, in the order of the skin menu. `Texts::skins` has their names in the same order.
pub const SKINS: [Skin; 4] = [Skin::Classic, Skin::Planets, Skin::Fruit, Skin::Faces];

/// The pictures of one skin, for the balls 1, 2, 4... to 2048. They are drawn by tools/make_skins.py.
type Pictures = [&'static [u8]; TOP_LEVEL as usize + 1];

macro_rules! pictures {
    ($folder:literal) => {
        pictures!($folder, "1", "2", "4", "8", "16", "32", "64", "128", "256", "512", "1024", "2048")
    };
    ($folder:literal, $($number:literal),*) => {
        [$(include_bytes!(concat!("../../assets/skins/", $folder, "/", $number, ".png"))),*]
    };
}

const PLANETS: Pictures = pictures!("planets");
const FRUIT: Pictures = pictures!("fruit");
const FACES: Pictures = pictures!("faces");

impl Skin {
    /// Written into the save file.
    pub fn code(self) -> &'static str {
        match self {
            Skin::Classic => "classic",
            Skin::Planets => "planets",
            Skin::Fruit => "fruit",
            Skin::Faces => "faces",
        }
    }

    pub fn find(code: &str) -> Option<Self> {
        SKINS.into_iter().find(|skin| skin.code() == code)
    }

    fn pictures(self) -> Option<&'static Pictures> {
        match self {
            Skin::Classic => None,
            Skin::Planets => Some(&PLANETS),
            Skin::Fruit => Some(&FRUIT),
            Skin::Faces => Some(&FACES),
        }
    }
}

/// A skin that is ready to draw. Only the chosen one is loaded, to save memory.
pub struct LoadedSkin {
    pub skin: Skin,
    textures: Vec<Texture2D>,
}

impl LoadedSkin {
    pub fn load(skin: Skin) -> Self {
        let pictures = skin.pictures().map_or(&[][..], |p| p);
        let textures = pictures.iter().map(|png| {
            let texture = Texture2D::from_file_with_format(png, None);
            texture.set_filter(FilterMode::Linear);
            texture
        });
        Self { skin, textures: textures.collect() }
    }

    /// The picture for a ball. None in the classic skin. Balls above 2048 look like 2048.
    pub fn texture(&self, level: u32) -> Option<&Texture2D> {
        self.textures.get(level.min(TOP_LEVEL) as usize)
    }
}
