# Bouncy Ball Merge (弹球游戏)

[中文](README.md) | English | [日本語](README.ja.md)

**Pull. Flick. Pop!** Squishy number balls bump, squish and merge all the way from 1 to 2048, then burst into a screen full of jelly and confetti.

Waiting in line, riding the train, waiting for food: there is always a spare minute, so flick a few balls. No internet, no ads. Stop whenever you like and carry on where you left off. With four skins, three difficulties and nine languages.

<p>
  <img src="docs/images/aim.png" width="24%" alt="Holding a ball and pulling back; the dots show where it will fly">
  <img src="docs/images/combo.png" width="24%" alt="Merging again quickly: combo x2">
  <img src="docs/images/charge.png" width="24%" alt="A 2048 ball charging up">
  <img src="docs/images/blast.png" width="24%" alt="2048 bursts and scores 20480">
</p>

## Four skins, switch any time

- **Planets:** merge your way from Ceres up to the sun.
- **Fruit:** from a blueberry up to a watermelon.
- **Faces:** every number has its own face, and it gets squashed along with the ball.
- **Classic:** clean, plain colors.

One tap in the pause menu changes the look at once, even in the middle of a game.

<p>
  <img src="docs/images/skin-planets.png" width="24%" alt="Planets">
  <img src="docs/images/skin-fruit.png" width="24%" alt="Fruit">
  <img src="docs/images/skin-faces.png" width="24%" alt="Faces">
</p>

## Three difficulties, each more frantic

In harder games, new balls drop in faster and come sooner, and the dashed line is higher up, so fewer balls can wait at the top. In Normal and Hard, the line keeps creeping up as you play.

| Difficulty | New balls | Room at the top | Good for |
| --- | --- | --- | --- |
| Easy | Every 1.35 seconds, speeding up to 0.54 | The most, and it stays that way | Getting the hang of it |
| Normal | Every 1.08 seconds, speeding up to 0.43 | Less, and slowly shrinking | Going for a high score |
| Hard | Every 0.84 seconds, speeding up to 0.34 | About one row | Testing how fast you are |

<p>
  <img src="docs/images/difficulty-easy.png" width="24%" alt="Easy: the line is low and there is plenty of room at the top">
  <img src="docs/images/difficulty-hard.png" width="24%" alt="Hard: the line is high and only one row of balls fits above it">
</p>

Each difficulty keeps its own best scores. Switch in the pause menu whenever you like.

## New in 1.5

- New balls drop in faster at the top: Easy is now as fast as Hard used to be, Normal is twice as fast as that, and Hard 4 times.
- Fixed in 1.5.1: in 1.5.0, launched balls sped up as well. They now fly at their original speed in every difficulty.
- Back to the old rule in 1.5.2: a ball at the top may stick out a little. The game ends only when its center has been pushed out for 2 seconds. New balls are 1 to 8 again, too.

<p>
  <img src="docs/images/game-over.png" width="24%" alt="Balls have been pushed out of the top and the game is over">
</p>

## How to play

- Soft numbered balls keep appearing at the top. Hold one, pull back like a slingshot and let go: it shoots off the opposite way, and the further you pull, the harder it flies.
- When two balls with the same number touch below the dashed line, they merge into a bigger one with twice the number. Above the line nothing merges, so shoot the balls down before too many pile up.
- Merge again quickly to build a combo. The longer the chain, the more points you get, the bigger the smoke, the higher the notes and the stronger the buzz.
- A ball that reaches 2048 wobbles more and more, then bursts for 20,480 points. Can't wait? The pause menu lets you set it off as early as 128.
- The game ends when the pile rises above the dashed line, or when a ball at the top gets pushed out. There are no levels and no energy bars: your only rival is your own best score.

## Features

- Nine languages: Chinese, English, Japanese, Korean, Spanish, French, German, Portuguese and Russian. The game follows your phone, or you can choose one in the pause menu.
- No internet, no ads and no data collection. The Android version asks for one permission only: vibration.
- Your game is saved automatically whenever you leave.
- Every number has its own merge sound. Sound, music and vibration can each be turned off.
- Written in Rust. The soft, bouncy balls use the game's own physics, without a physics engine.

## Download and run

- **Android**: get the APK file from the [download page](../../releases/latest) and open it on your phone. Needs Android 8.0 or newer.
- **Computer** (no sound or vibration):
  1. Install [Rust](https://www.rust-lang.org/tools/install).
  2. [Download the source code as a ZIP file](../../archive/refs/heads/main.zip), or click the green **Code** button at the top of this page and then **Download ZIP**.
  3. Unpack it, open a terminal in the folder that contains `Cargo.toml` and run `cargo run --release`.

## How the program works

The screen is redrawn about 60 times a second. Each time, the program goes once through this picture:

<img src="docs/images/structure.en.svg" width="420" alt="Diagram: touches go through input and buttons to the game, then to the rules and physics; what happened goes to the sound, ball positions go to the picture">

Say you shoot a 32 at another 32:

1. **Input**: the program sees that you let go, and where.
2. **Rules**: the ball flies off, the two 32s touch and become a 64, the score goes up, and a note is made: "a 64 was merged".
3. **Sound and vibration**: this part reads the note, plays the trumpet that belongs to 64 and makes the phone vibrate.
4. **Picture**: everything is drawn again at its new place, with smoke and rays where the balls merged.

The most important idea: **the rules know nothing about pictures or sound**. They only note what happened. So a new explosion effect cannot break the score, and a new merging rule does not touch the drawing.

## Read more

- [Architecture](docs/architecture.en.md): what each file does, and why the balls are soft
- [Game design](docs/design.en.md): rules and numbers
- [Changelog](CHANGELOG.en.md): what is new in each version
- [Development guide](docs/development.en.md): building, testing, making the Android app, and where to change what

## License

Code, music, sound effects and the pictures on the balls are under the [MIT license](LICENSE). The fonts are ZCOOL KuaiLe, M PLUS Rounded 1c and Jua, all under the [SIL Open Font License](assets/font-OFL.txt). For the libraries used, see [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt).
