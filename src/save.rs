//! The save file: best scores, settings and the unfinished game, all in one text file.
//!
//! Players have files in this format. When you change it, old files must still load.

use crate::config::{BLAST_LEVELS, DIFFICULTIES, TOP_LEVEL};
use crate::draw::Skin;
use crate::text;
use crate::world::{Body, World};
use std::io::Read;
use std::path::{Path, PathBuf};

/// First line of the file.
const HEADER: &str = "softball-save 2";
/// First line of files from before the dashed line moved up.
const OLD_HEADER: &str = "softball-save 1";
/// Real files are far smaller than this. A bigger one is damaged, and reading all of it
/// could use up the memory.
const MAX_FILE_BYTES: u64 = 1 << 20;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub sound: bool,
    pub music: bool,
    pub vibrate: bool,
    /// The level that sets off the big blast, one of BLAST_LEVELS.
    pub blast_level: u32,
    /// Index in DIFFICULTIES.
    pub difficulty: usize,
    /// Code of a language in `text::LANGUAGES`. None means the language of the phone.
    pub language: Option<&'static str>,
    pub skin: Skin,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            sound: true,
            music: true,
            vibrate: true,
            blast_level: TOP_LEVEL,
            difficulty: 0,
            language: None,
            skin: Skin::Classic,
        }
    }
}

/// One best score for each difficulty and blast setting, in the order of DIFFICULTIES
/// and BLAST_LEVELS.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bests([[u64; BLAST_LEVELS.len()]; DIFFICULTIES.len()]);

impl Bests {
    pub fn get(&self, difficulty: usize, blast_level: u32) -> u64 {
        self.0[difficulty][Self::index(blast_level)]
    }

    pub fn set(&mut self, difficulty: usize, blast_level: u32, score: u64) {
        self.0[difficulty][Self::index(blast_level)] = score;
    }

    fn index(blast_level: u32) -> usize {
        BLAST_LEVELS.iter().position(|&l| l == blast_level).unwrap_or(BLAST_LEVELS.len() - 1)
    }
}

/// Without a save file, or with a broken one, the game starts as if played for the first time.
pub fn load() -> (Bests, Settings, Option<World>) {
    path().and_then(|p| read(&p)).and_then(|text| decode(&text)).unwrap_or_default()
}

/// The text of the save file. None if it is missing, too big or not text.
fn read(path: &Path) -> Option<String> {
    let mut text = String::new();
    // One byte more than allowed, to notice files that are too big.
    std::fs::File::open(path).ok()?.take(MAX_FILE_BYTES + 1).read_to_string(&mut text).ok()?;
    (text.len() as u64 <= MAX_FILE_BYTES).then_some(text)
}

/// Writes a second file first and then renames it, so that being closed halfway cannot
/// break the old file. If saving fails, the game simply goes on.
pub fn store(bests: Bests, settings: Settings, world: &World) {
    if let Some(path) = path() {
        let temp = path.with_extension("tmp");
        if std::fs::write(&temp, encode(bests, settings, world)).is_ok() {
            let _ = std::fs::rename(&temp, &path);
        }
    }
}

/// On Android, MainActivity.java puts the app's own folder into SOFTBALL_DIR.
fn path() -> Option<PathBuf> {
    let dir = ["SOFTBALL_DIR", "APPDATA", "HOME"].iter().find_map(std::env::var_os)?;
    Some(PathBuf::from(dir).join("softball-save.txt"))
}

/// Second line: best score for 2048, sound, vibration, music, blast setting, the other best
/// scores of the easiest difficulty, difficulty, then all best scores of the harder ones,
/// the language, or "auto", and the skin.
/// The order looks odd because new values were only ever added at the end.
/// After that comes the unfinished game; a lost game is left out.
fn encode(bests: Bests, settings: Settings, world: &World) -> String {
    let Settings { sound, vibrate, music, blast_level, difficulty, language, skin } = settings;
    let [off, b128, b256, b512, b1024, b2048] = bests.0[0];
    let harder: String = bests.0[1..].iter().flatten().map(|best| format!(" {best}")).collect();
    let flags = format!("{} {} {}", sound as u8, vibrate as u8, music as u8);
    let game = if world.loss.is_none() { world.to_text() } else { String::new() };
    let (language, skin) = (language.unwrap_or("auto"), skin.code());
    let easiest = format!("{off} {b128} {b256} {b512} {b1024}");
    format!(
        "{HEADER}\n{b2048} {flags} {blast_level} {easiest} {difficulty}{harder} {language} {skin}\n{game}"
    )
}

fn decode(text: &str) -> Option<(Bests, Settings, Option<World>)> {
    let (header, rest) = text.split_once('\n')?;
    if header != HEADER && header != OLD_HEADER {
        return None;
    }
    let (values, game) = rest.split_once('\n')?;
    let mut values = values.split(' ');
    let mut bests = Bests::default();
    bests.set(0, TOP_LEVEL, values.next()?.parse().ok()?);
    // Older files end earlier. Missing switches are on, a missing blast setting is 2048,
    // a missing difficulty is the easiest, and missing best scores are 0.
    let mut switch = || values.next() != Some("0");
    let (sound, vibrate, music) = (switch(), switch(), switch());
    let blast_level = values.next().and_then(|v| v.parse().ok()).filter(|l| BLAST_LEVELS.contains(l));
    for &level in &BLAST_LEVELS[..BLAST_LEVELS.len() - 1] {
        bests.set(0, level, values.next().and_then(|v| v.parse().ok()).unwrap_or(0));
    }
    let difficulty = values.next().and_then(|v| v.parse().ok()).filter(|&d| d < DIFFICULTIES.len());
    for best in bests.0[1..].iter_mut().flatten() {
        *best = values.next().and_then(|v| v.parse().ok()).unwrap_or(0);
    }
    let language = values.next().and_then(text::find).map(|t| t.code);
    let skin = values.next().and_then(Skin::find).unwrap_or_default();
    let settings = Settings {
        sound,
        music,
        vibrate,
        blast_level: blast_level.unwrap_or(TOP_LEVEL),
        difficulty: difficulty.unwrap_or(0),
        language,
        skin,
    };

    let mut world = World::from_text(game);
    if let Some(world) = &mut world {
        world.blast_level = settings.blast_level;
        world.difficulty = settings.difficulty;
        if header == OLD_HEADER {
            world.balls.iter_mut().for_each(Body::fit_old_waiting_area);
        }
        world.place_line();
    }
    Some((bests, settings, world))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::Loss;

    #[test]
    fn keeps_bests_and_settings_and_drops_lost_game() {
        let mut w = World::new(5);
        w.set_difficulty(1);
        w.score = 33;
        let settings = Settings {
            sound: false,
            vibrate: true,
            music: false,
            blast_level: 8,
            difficulty: 2,
            language: Some("ja"),
            skin: Skin::Fruit,
        };
        let bests = Bests([[1, 2, 3, 4, 5, 6], [7, 8, 9, 10, 11, 12], [13, 14, 15, 16, 17, 18]]);
        let (loaded, kept, game) = decode(&encode(bests, settings, &w)).unwrap();
        let game = game.unwrap();
        assert_eq!((loaded, kept, game.score, game.blast_level), (bests, settings, 33, 8));
        assert_eq!((game.difficulty, game.record_difficulty), (2, 1));
        w.loss = Some(Loss::PiledUp);
        let settings = Settings { language: None, ..settings };
        let (loaded, kept, game) = decode(&encode(bests, settings, &w)).unwrap();
        assert!(loaded == bests && kept == settings && game.is_none());
        assert!(decode("broken").is_none());
    }

    #[test]
    fn reads_older_saves() {
        // The oldest files have no switches, later ones have three. In both, the first
        // line of the game has two values less.
        let game = World::new(5).to_text().replacen(&format!(" {TOP_LEVEL} 0\n"), "\n", 1);
        for (text, sound) in
            [(format!("{OLD_HEADER}\n77\n{game}"), true), (format!("{HEADER}\n77 0 1 1\n{game}"), false)]
        {
            let (bests, settings, game) = decode(&text).unwrap();
            assert_eq!(bests, Bests([[0, 0, 0, 0, 0, 77], [0; 6], [0; 6]]));
            assert_eq!(settings, Settings { sound, ..Settings::default() });
            let game = game.unwrap();
            assert_eq!((game.record_level, game.record_difficulty), (TOP_LEVEL, 0));
        }
        // Version 1.0.0 did not know the difficulty.
        let game = World::new(5).to_text().replacen(" 11 0\n", " 8\n", 1);
        let (bests, settings, game) = decode(&format!("{HEADER}\n6 1 0 1 9 1 2 3 4 5\n{game}")).unwrap();
        assert_eq!(bests, Bests([[1, 2, 3, 4, 5, 6], [0; 6], [0; 6]]));
        assert_eq!(settings, Settings { vibrate: false, blast_level: 9, ..Settings::default() });
        let game = game.unwrap();
        assert_eq!((game.record_level, game.difficulty, game.record_difficulty), (8, 0, 0));
        // Version 1.1.0 did not know the language.
        let numbers = "6 1 1 1 9 1 2 3 4 5 2 7 7 7 7 7 7 8 8 8 8 8 8";
        let (bests, settings, _) = decode(&format!("{HEADER}\n{numbers}\n")).unwrap();
        assert_eq!(bests, Bests([[1, 2, 3, 4, 5, 6], [7; 6], [8; 6]]));
        assert_eq!(settings, Settings { blast_level: 9, difficulty: 2, ..Settings::default() });
        // Version 1.2.0 did not know the skins.
        let (_, settings, _) = decode(&format!("{HEADER}\n{numbers} ko\n")).unwrap();
        assert_eq!((settings.language, settings.skin), (Some("ko"), Skin::Classic));
    }

    #[test]
    fn refuses_files_that_are_too_big_or_not_text() {
        let path = std::env::temp_dir().join(format!("softball-test-{}.txt", std::process::id()));
        let limit = MAX_FILE_BYTES as usize;
        for (content, ok) in
            [(vec![b'1'; limit], true), (vec![b'1'; limit + 1], false), (vec![0xff, 0xfe, 0x00], false)]
        {
            std::fs::write(&path, content).unwrap();
            assert_eq!(read(&path).is_some(), ok);
        }
        std::fs::remove_file(&path).unwrap();
        assert!(read(&path).is_none());
    }

    /// Changes random characters of a real save file. The game must open or refuse the result,
    /// and keep running without crashing, freezing or losing track of a ball.
    #[test]
    fn survives_damaged_files() {
        let mut played = World::new(9);
        for _ in 0..600 {
            played.update(1.0 / 60.0);
        }
        let good = encode(Bests([[1, 2, 3, 4, 5, 6]; 3]), Settings::default(), &played);
        let mut dice = 12345u32;
        let mut roll = |sides: usize| {
            dice = dice.wrapping_mul(1664525).wrapping_add(1013904223);
            (dice >> 8) as usize % sides
        };
        let mut opened = 0;
        for _ in 0..2000 {
            let mut bytes = good.clone().into_bytes();
            for _ in 0..=roll(3) {
                let at = roll(bytes.len());
                match roll(3) {
                    0 => bytes[at] = b"0123456789.- \ne"[roll(15)],
                    1 => bytes.truncate(at + 1),
                    _ => drop(bytes.splice(at..at, *b"99")),
                }
            }
            let Some((_, _, Some(mut world))) = decode(&String::from_utf8(bytes).unwrap()) else {
                continue;
            };
            opened += 1;
            for _ in 0..30 {
                world.update(1.0 / 60.0);
            }
            assert!(world.balls.iter().all(|b| b.center().is_finite()));
        }
        assert!(opened > 100, "only {opened} files could be opened");
    }
}
