# Changelog

[中文](CHANGELOG.md) | English

## 1.6.1

- Normal and Hard are harder; Easy stays the same:

  | Difficulty | Falling speed of new balls | Time between new balls |
  | --- | --- | --- |
  | Normal | 4x (was 2) | 1.08 seconds, at least 0.43 (was 2.5 and 1) |
  | Hard | 6x (was 4) | 0.7 seconds, at least 0.28 (was 1.08 and 0.43) |

- The pause menu shows the version number at the bottom.

## 1.6.0

- Balls above the dashed line merge again, as in 1.3.0. A launched ball also merges with an equal waiting one when it passes.
- New balls come less often:

  | Difficulty | Time between new balls before | Now |
  | --- | --- | --- |
  | Easy | 1.35 seconds, at least 0.54 | 3 seconds, at least 1.2 |
  | Normal | 1.08 seconds, at least 0.43 | 2.5 seconds, at least 1 |
  | Hard | 0.84 seconds, at least 0.34 | 1.08 seconds, at least 0.43 |

- The launch speed, the falling speed above the line and the place of the line stay the same.

## 1.5.2

- The old rule for the balls at the top is back: the game ends when the center of a waiting ball has been above the container for 2 seconds. Sticking out a little is fine. This replaces the rule from 1.5.0, where any part outside ended the game at once.
- New balls are 1, 2, 4 or 8 again. In 1.5.0, 4 was the biggest.

## 1.5.1

- Fixed: in 1.5.0, launched balls also became faster with the difficulty. Now only the new balls that drop in at the top speed up. Launching, flying and falling are back to the speed of 1.0.0 in every difficulty.

## 1.5.0

- New balls are never bigger than 4; there are no new 8s any more.
- The game ends as soon as any part of a waiting ball is above the container. Before, its center had to be outside for 2 seconds. New balls fall in from above and have 0.6 seconds to get all the way in.
- All difficulties are faster. This includes launching and falling; the paths of the balls stay the same:

  | Difficulty | Speed of the balls (compared with Hard in 1.4.0) | Time between new balls | Height above the line |
  | --- | --- | --- | --- |
  | Easy | 1x | 1.35 seconds, at least 0.54 (like Hard before) | 105 |
  | Normal | 2x | 1.08 seconds, at least 0.43 | shrinks from 90 to 78 |
  | Hard | 4x | 0.84 seconds, at least 0.34 | shrinks from 75 to 65 |

- New balls look for a place with room, instead of landing on others while there is still space next to them.
- Best scores and the unfinished game from before are kept.

## 1.4.0

- Balls above the dashed line no longer merge; they have to be launched first. Before, waiting balls also merged on their own.
- Normal and Hard are clearly harder. The speed and room of Easy stay the same:

  | Difficulty | Gravity on the balls | Time between new balls | Height above the line |
  | --- | --- | --- | --- |
  | Easy | 1x | 3 seconds, at least 1.2 | 105 |
  | Normal | 1.6x (was 1.5x) | 2.1 seconds, at least 0.84 (was 2.4 and 0.96) | shrinks from 90 to 72 |
  | Hard | 2.4x (was 2x) | 1.35 seconds, at least 0.54 (was 1.8 and 0.72) | shrinks from 75 to 52 |

- Best scores and the unfinished game from before are kept.

## 1.3.0

- Three skins for the balls: planets, fruit and faces. The look from before is called "Classic" and is still the default. Switch at any time with "Skins" in the pause menu.
- Skins only change the look, not the game or the best scores.

## 1.2.0

- The text in the game comes in nine languages: Chinese, English, Japanese, Korean, Spanish, French, German, Portuguese and Russian.
- The game follows the language of the phone, and uses English if it does not have that language. You can also choose one with "Language" at the bottom of the pause menu.
- Name on the home screen: 弹球游戏 on Chinese phones, Bouncy Ball Merge on all others.

## 1.1.0

- Three difficulties. Choose one in the pause menu; you can change it at any time:

  | Difficulty | Gravity on the balls | Time between new balls |
  | --- | --- | --- |
  | Easy (the default, same as 1.0.0) | 1x | from 3 seconds down to 1.2 |
  | Normal | 1.5x | from 2.4 seconds down to 0.96 |
  | Hard | 2x | from 1.8 seconds down to 0.72 |

- Each difficulty has its own best scores. Best scores and the unfinished game from 1.0.0 are kept and count as Easy.

## 1.0.0

The first version.
