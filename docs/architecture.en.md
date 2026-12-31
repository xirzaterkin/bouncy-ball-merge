# Architecture

[中文](architecture.md) | English

The game is written in Rust. It uses the library [macroquad](https://macroquad.rs) to draw and to read touches. The Android version has a thin layer of Java around it.

## What happens in every frame

The screen is redrawn about 60 times a second. Each time is called a frame. In every frame, the main loop in `src/lib.rs` does four things:

<img src="images/structure.en.svg" width="420" alt="Diagram: touches go through input and buttons to the game, then to the rules and physics; what happened goes to the sound, ball positions go to the picture">

1. **Read input**: `input.rs` turns touches and the mouse into the same kinds of event: press, move, release and cancel. A press on a button does what the button says; everything else goes to the balls.
2. **Move the game forward**: `world/` moves and merges balls, counts points and decides whether the game is lost. It notes what happened as a list of events, such as "merged a 64, combo 3".
3. **Sound and vibration**: `feedback.rs` reads these events and decides which sound to play and how strongly to vibrate.
4. **Draw**: `draw/` draws everything where the balls are now, and `ui.rs` adds the score and the buttons.

## The most important rule

**`world/` contains only the rules. It does not know that pictures, sound or phones exist.** Other parts may read its state, but it never calls them. So:

- Changing pictures or sound cannot break the rules, and changing the rules does not touch the pictures.
- The rules can be tested without a phone or a window. 33 of the 40 automatic tests are for them.

## What each file does

### Connecting the parts

| File | What it does |
| --- | --- |
| `src/main.rs` | Start of the desktop version, a single line |
| `src/lib.rs` | Opens the window, main loop, start of the Android version |
| `src/config.rs` | **All the numbers you can tune** |
| `src/game.rs` | Everything around the rules: pause, settings, best scores, restart, trying out the blast |
| `src/ui.rs` | Score, place and look of the buttons, panels for "paused" and "game over" |
| `src/text/` | The words on the screen: `mod.rs` decides which language to use, and each language has its own file |
| `src/input.rs` | Turns touches and the mouse into the same kinds of event |
| `src/save.rs` | Reads and writes the save file |
| `src/feedback.rs` | Which sound and vibration belongs to each event, how loud and how strong |
| `src/android.rs` | The only place where Rust calls Java; does nothing on a computer |

### `src/world/`: rules and physics

| File | What it does |
| --- | --- |
| `mod.rs` | The whole state of a game, new balls, losing, the kinds of event |
| `aim.rs` | Holding, aiming and launching a ball, and predicting its path |
| `physics.rs` | How all balls move in one step, where the walls are, who touches whom |
| `body.rs` | One soft ball: how it keeps its shape, gets squashed and bounces back |
| `merge.rs` | Two balls become one, combos, points, pushing neighbors away |
| `finale.rs` | When the big blast starts and ends, and what it does to balls and score |
| `save_text.rs` | Turns a game into text and back |
| `tests.rs` | Automatic tests for the rules and the physics |

### `src/draw/`: the picture

| File | What it does |
| --- | --- |
| `mod.rs` | The order of drawing, from back to front |
| `scene.rs` | Container, dashed line, aiming line, and the order of drawing the balls |
| `ball.rs` | One ball: outline, color or picture, number |
| `skins.rs` | Which skins there are, and loading their pictures |
| `burst.rs` | Smoke, rays and flames of a merge, and the combo text |
| `finale.rs` | Charging, jelly and confetti of the big blast |
| `fonts.rs` | Loads the three font files and decides which language uses which |
| `style.rs` | Colors |
| `motion.rs` | Small formulas that make movement lively, such as "go too far and swing back" |
| `view.rs` | Converts world units to pixels; draws circles, lines and text |

### Android, assets and tools

| Place | What it does |
| --- | --- |
| `android/java/io/github/xirzaterkin/bouncyballmerge/MainActivity.java` | The Android app: full-screen picture, passes on touches and going to the background |
| `android/java/io/github/xirzaterkin/bouncyballmerge/GameAudio.java` | Plays the sound effects and the music |
| `android/java/io/github/xirzaterkin/bouncyballmerge/GameVibration.java` | Vibration patterns |
| `android/java/quad_native/QuadNative.java` | Interface fixed by macroquad; must not change |
| `android/res/` | Icon, app name, sounds and music |
| `android/build-apk.sh` | Builds the Android app |
| `assets/` | The three font files and their license |
| `assets/skins/` | Pictures of the skins: one folder for each skin, one file for each number |
| `docs/` | Documentation, with the same content in Chinese and English |
| `tools/` | Small programs that make the sounds, music, skin pictures, fonts and license list; rarely needed |

## How the soft balls work

Each ball is a ring of 20 to 48 points, like beads holding hands in a circle. The physics takes 240 steps per second, and each step has three parts:

1. **Move**: every point moves a little, by its own speed and gravity.
2. **Correct**: points in the wrong place are simply moved back, in three rounds. The ball should stay round, neighbors should keep their distance, the area inside should stay the same, and no point may be inside a wall or another ball.
3. **Work out the speed**: how far each point really moved gives its new speed.

<img src="images/soft-ball.en.svg" width="560" alt="A ball falls, is squashed by the floor, pushes itself round again and bounces up">

When a ball hits the floor, the floor stops its lower points and the ball gets flat. In the next steps it wants to be round again and pushes itself up, which looks like a bounce. There is no number for "bounciness" in the code; softness and bouncing both come from this. The method is called "position based dynamics".

## Save file

The save file is a text file called `softball-save.txt`. The first line is the version, the second holds the best scores and settings, and the unfinished game comes after that. On Android it is in the app's own folder, on Windows in `%APPDATA%`, and on other systems in the user's home folder.

The game is saved every second while playing, and also when it is paused, when a setting changes and when it ends. Files from all earlier versions can still be read. Keep it that way when you change the format; `src/save.rs` has tests for this.

A save file can be damaged or changed by someone, so the game does not trust it: a file over 1 MB, more than 100 balls (a normal game has about 30) or impossible numbers must not crash or freeze the game. If the unfinished game cannot be read, a new one starts; best scores and settings are kept if they can be read.
