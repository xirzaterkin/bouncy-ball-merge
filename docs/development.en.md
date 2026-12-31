# Development guide

[中文](development.md) | English

## Running and testing on a computer

Install [Rust](https://www.rust-lang.org/tools/install). On Windows you also need "Desktop development with C++" from the Visual Studio Build Tools; the Rust installer tells you about it.

```
cargo run --release     # run the game
cargo test --release    # automatic tests, about half a minute
cargo fmt               # format the code
```

Always run the tests after changing the rules or the physics. They check that balls never leave the container, that merging and points are right, that old save files can be read, that whole games end properly, and more.

## Building the Android app

This runs on Linux. (WSL on Windows should work, but has not been tried.) The tools you need are listed at the top of [`android/build-apk.sh`](../android/build-apk.sh).

```
ANDROID_HOME=/path/to/android/sdk KEYSTORE=/path/to/signing/key KEYSTORE_PASS=password android/build-apk.sh
```

Without `KEYSTORE`, a test key is made automatically. An app signed with it is only good for trying things out yourself.

- **Always use the same signing key, and never publish the key or its password.** Do not write the password into code or scripts. A phone only lets a new version replace the old one if both are signed with the same key. With another key, the old version must be uninstalled first, and the saved game is lost.
- For each release, add 1 to `versionCode` in `android/AndroidManifest.xml` and change `versionName`, and also `version` in `Cargo.toml`. Describe the changes in `CHANGELOG.md` and `CHANGELOG.en.md`.
- Do not change `package="io.github.xirzaterkin.bouncyballmerge"`, unless you publish your own changed version: then use a name of your own. This is how the phone knows that it is the same app. With another name it is a different app that cannot read the old save file.

## What to change where

| To change | Edit |
| --- | --- |
| Power, gravity, softness, speed of new balls, points | `src/config.rs` |
| Colors of balls and buttons | `src/draw/style.rs` |
| Place and look of the buttons | `src/ui.rs` |
| Text on the screen, translations | The file of that language in `src/text/`; new characters need new font files, see below |
| Pictures of a skin | Replace the files in `assets/skins/`, or change `tools/make_skins.py` and run it |
| Effect of a merge | `src/draw/burst.rs` |
| Effect of the big blast | `src/draw/finale.rs` |
| Volume and pitch of sounds, strength of vibration | "Sound and vibration" in `src/config.rs` |
| A sound effect | Replace the file with the same name in `android/res/raw/` |
| Name of the game | `android/res/values/strings.xml` (on the phone; `values-zh` for Chinese phones) and `TITLE` in `src/lib.rs` (window on the computer) |
| English name of the project | `name` in `Cargo.toml`, the titles of `README.en.md` and `README.ja.md`, and the file name in `android/build-apk.sh` |

### Example 1: new balls from 1 to 16

Change one number in `src/config.rs`: `START_LEVELS` from 4 to 5.

### Example 2: an "undo" button

1. `src/game.rs`: add `Undo` to `Button`, and say in `press` what it does, such as going back to the last saved position.
2. `src/ui.rs`: give it a place in `buttons` and draw it.

The compiler checks that `press` handles every button, so you cannot forget one.

### Example 3: a bomb ball

1. `src/world/body.rs`: add a mark to the ball that says whether it is a bomb.
2. `src/world/mod.rs`: decide in `spawn` when a bomb appears, and add a new kind of `Event`, such as `BombExploded`.
3. `src/world/physics.rs`: set it off when it touches another ball, and note the event.
4. `src/world/save_text.rs`: save the mark too, and make sure that old files can still be read.
5. `src/feedback.rs` decides how it sounds, `src/draw/scene.rs` how it looks.

### Example 4: another language

1. Copy `src/text/en.rs`, name it after the two-letter code of the language, such as `it.rs` for Italian, and translate the text in it.
2. `src/text/mod.rs`: add `mod it;` at the top and add the language to `LANGUAGES`. If a text is missing, the game does not compile.
3. Update the fonts as described in the next section. For letters that none of the three fonts has, such as Thai, also add a font to `Typeface`, `src/draw/fonts.rs` and `tools/make_font.py`.
4. The language menu is full with its 10 places. For more, change `language_rect` in `src/ui.rs`.

### Example 5: another skin

1. Make a folder in `assets/skins/` with 12 square pictures, from `1.png` and `2.png` to `2048.png`. The ball must fill the whole picture. Do not draw the numbers. About 640 pixels are enough for the big balls.
2. `src/draw/skins.rs`: add the skin to `Skin` and `SKINS`, and fill in `code` and `pictures` like for the others.
3. `src/text/`: add its name to `skins` in every language, then update the fonts. If a language is missing, the game does not compile.
4. The skin menu is full with its 4 places. For more, change `skin_rect` and the place of the preview below it in `src/ui.rs`.

Only use pictures you made yourself, or pictures whose license allows them in an open source project.

## Easy mistakes

- **New characters do not show up**: to save space, the font files only hold the characters in use. After adding text with new ones, download the three full fonts into one folder and run `python3 tools/make_font.py folder`. The top of `tools/make_font.py` says where to get them.
- **Java and Rust functions must match**: `src/android.rs` calls functions in `MainActivity.java` by name. If a name or the number of arguments differs, it still compiles, but the app crashes when the function is called.
- **Do not delete `setFullScreen` in `MainActivity.java`**: nothing seems to use it, but macroquad calls it at the start.
- **macroquad is fixed at 0.4.16**: before moving to another version, test on a phone again. The two points above depend on how it works inside.
- **After changing the libraries**: run `python3 tools/make_license_list.py` to update the list of licenses. Releases must come with `THIRD_PARTY_LICENSES.txt` and `assets/font-OFL.txt`.
- **Do not trust the save file**: when you save something new, check its range when reading it back, and add a test in `src/save.rs` or `src/world/tests.rs`.
- **Check for known security problems now and then**: run `cargo install cargo-audit`, then `cargo audit`. It lists known problems in the libraries.
- **After changing the documentation**: change the Chinese and the English version together. The front page also has a Japanese version.
