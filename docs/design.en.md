# Game design

[中文](design.md) | English

This document explains the rules of the game and the reasons behind them. All numbers are in [`src/config.rs`](../src/config.rs); the names in brackets are the names used there.

## What kind of game

An offline game for commuting, queueing or any dull moment. There is no pressure, and you can stop at any time. So:

- The screen shows only the score, the best score and a pause button.
- The game is saved whenever you leave. Next time it opens paused and goes on when you are ready.
- There are no levels, no energy and no missions. The only goal is a better score.

## How a game goes

1. New balls come out of the top of the container and wait above the dashed line. Their number is 1, 2 or 4 (`START_LEVELS`), if possible in a free place (`SPAWN_PLACES`). Each comes 1% sooner than the one before (`SPAWN_SPEEDUP`), up to a limit; the times depend on the difficulty.
2. The player holds any of them, pulls back and lets go. The further the pull, the faster the ball. A pull of 220 gives full power (`DRAG_MAX`); one shorter than 15 is cancelled (`DRAG_MIN`).
3. The ball falls into the container and pushes against the others. Equal numbers merge.
4. The game is lost in either of these cases:
   - Any part of a waiting ball is above the container. This counts at once. New balls fall in from above and must be all the way in after 0.6 seconds (`ENTER_TIME`); one that finds no room also loses the game.
   - The pile below stays higher than the dashed line for 2 seconds (`OVER_TIME`). Balls are launched from above the line and may bounce back over it, so they need some time. Shortly before the end, the ball and the line turn red.

Lengths are in "world units". The whole picture is always 540 x 1040 units and is scaled to fit the screen, so the game feels the same on every phone.

## Difficulty

It is chosen in the pause menu and starts at the easiest. The numbers are in `DIFFICULTIES`:

| Difficulty | Speed of the balls | Time between new balls | Height above the line |
| --- | --- | --- | --- |
| Easy | 1x | 1.35 seconds, at least 0.54 | 105 |
| Normal | 2x | 1.08 seconds, at least 0.43 | shrinks from 90 to 78 |
| Hard | 4x | 0.84 seconds, at least 0.34 | shrinks from 75 to 65 |

- The dashed line rises as new balls come faster, and stops when they come at full speed. It moves slowly (`LINE_SPEED`), so that it does not throw waiting balls around.
- Balls are made faster by running more physics steps (`speed`): launching, falling and rolling all speed up equally and the paths stay the same, so aiming feels the same. Timers such as the time between new balls and for combos are not affected.
- A height of 65 is just enough for a 4. With less, new balls would stick out of the top as soon as they come in.
- A change works at once, without a restart.
- Each difficulty has its own best scores. If it is changed during a game, the score counts for the easiest one used. As long as there are no points yet, it is as if the game had started with the new choice.

## Balls

- Numbers start at 1 and double with each merge. Each step makes the radius 1.2 times as big (`RADIUS_GROWTH`), up to 2048. After that, balls stay the same size.
- Waiting balls are shrunk to 65% (`WAITING_SIZE`) and grow back quickly after launch. The waiting area is low, and otherwise they would not fit.
- Launched balls fly past waiting ones without hitting them, so that nothing is knocked away by accident.
- A ball launched with force is heavier for a while (`THRUST`), so that it can push others away. This wears off within 1.5 seconds.

## Merging and points

- Balls only merge below the dashed line. Those above it just push each other, and pile up unless they are launched.
- A new merged ball waits 0.3 seconds before it can merge again (`MERGE_PAUSE`). Without this pause, a chain of merges would be too fast to follow.
- Each merge scores the new number x the combo. A merge within 1.2 seconds of the last one continues the combo (`COMBO_TIME`). For example, making 2, 4 and 8 in a row scores 2x1 + 4x2 + 8x3 = 34 points.
- The new ball pushes the balls around it away a little.

## The big blast

When a ball reaches the chosen number, it charges up, blows up and disappears. This frees space, pushes the other balls away and scores 10 times the number (`FINALE_BONUS`).

- The number can be 128, 256, 512, 1024, 2048 or off. It starts at 2048.
- Bigger numbers get a longer show: 128 charges for 1 second, 2048 for 2 seconds (`FINALE_CHARGE`).
- The blast hides the balls, so meanwhile no new balls come and nobody can lose.
- In every difficulty, each choice has its own best score, because smaller numbers make it easier to keep playing. If the setting is changed during a game, the score counts for the smallest number used. "Off" is the hardest choice; after switching to any number, the score counts for that number.

## Skins

- There are four: classic (plain colors), planets, fruit and faces. They are chosen in the pause menu and change at once. A skin only changes the look, not the game or the best scores.
- The picture is squashed together with the ball, but stays upright when the ball rolls, so that numbers and faces are never upside down.
- Numbers on pictures are white with a dark outline, so that they can be read on anything. On the faces, the number is on the forehead.
- Balls above 2048, which only exist when the big blast is off, all use the picture of 2048. The number tells them apart.

## Languages

- The text comes in nine languages, one file for each in `src/text/`.
- The game follows the language of the phone, or uses English if it does not have that one. Once the player has chosen a language in the pause menu, the game keeps it.
- The language button always has the English word "Language" on it, so that players who chose a language they cannot read find their way back.
- Some languages need longer words. Text that does not fit is made smaller.

## Effects and sound

| Number made | Picture | Sound |
| --- | --- | --- |
| 2 to 8 | A ring of white smoke | Water drop, wood block, guitar |
| 16 to 64 | White smoke with rays of light | Glass bells, game console, trumpet |
| 128 and above | Flames, and the picture shakes | Harp, synthesizer, choir, orchestra |
| 2048 | Flames, and the picture shakes | All instruments together |
| The number chosen for the big blast | After the effect above, the ball wobbles more and more and bursts into jelly drops and confetti | A charging sound and a blast |

- Longer combos make the burst bigger, the sound higher and the vibration stronger.
- Hits make a soft, dull sound: louder for harder hits, lower for bigger balls. A resting pile is silent, and so is the launch itself.
- Only the Android version has sound and vibration.
