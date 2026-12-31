//! All the numbers you can tune, in one place.
//!
//! Lengths are in "world units": the whole picture is always 540 x 1040 units,
//! whatever the window or phone size. Times are in seconds, speeds in units per second.
//! Balls are described by a "level": level 0 shows 1, level 1 shows 2, level 11 shows 2048.

use macroquad::prelude::{vec2, Vec2};

// ---- Picture and container ----

/// The picture starts above the container to leave room for the score and the pause button.
pub const VIEW_TOP: f32 = -90.0;
pub const VIEW: Vec2 = vec2(540.0, 1040.0);

// Inner walls of the container.
pub const LEFT: f32 = 30.0;
pub const RIGHT: f32 = 510.0;
pub const TOP: f32 = 40.0;
pub const BOTTOM: f32 = 920.0;
/// Size of the slanted corners at the bottom.
pub const BEVEL: f32 = 55.0;

// ---- Balls ----

/// Radius of the smallest ball, and how much bigger each level is than the one before.
pub const RADIUS_START: f32 = 28.0;
pub const RADIUS_GROWTH: f32 = 1.2;
/// Level of 2048. Balls stop growing here.
pub const TOP_LEVEL: u32 = 11;
/// Balls at this level never merge, so the number on a ball cannot grow without end.
pub const MAX_LEVEL: u32 = 30;

pub fn radius(level: u32) -> f32 {
    RADIUS_START * RADIUS_GROWTH.powi(level.min(TOP_LEVEL) as i32)
}

// ---- Physics ----

/// Length of one physics step.
pub const STEP: f32 = 1.0 / 240.0;
/// Correction rounds in each step. More is more exact, but slower.
pub const ITERATIONS: usize = 3;
/// For launched balls, in every difficulty.
pub const GRAVITY: f32 = 1400.0;
/// For new balls falling in above the dashed line. DIFFICULTIES can make them faster still.
pub const WAITING_GRAVITY: f32 = 3360.0;
/// Part of the speed lost in each step, so that rolling balls slow down.
pub const AIR_DRAG: f32 = 0.0005;
/// Part of the sliding between touching surfaces removed in each correction.
pub const FRICTION: f32 = 0.04;

// ---- Softness ----

/// How strongly a ball returns to a circle in each round. Smaller is softer.
pub const ROUNDNESS: f32 = 0.012;
/// How firmly the outline keeps its length, 0 to 1.
pub const EDGE_STIFFNESS: f32 = 0.5;
/// How firmly a ball keeps its area, 0 to 1. Smaller is easier to squeeze.
pub const AREA_STIFFNESS: f32 = 1.0;
/// Part of the wobble removed in each step. Bigger stops the wobble sooner.
pub const WOBBLE_DAMPING: f32 = 0.012;

// ---- New balls ----

/// Height of the dashed line in the easiest difficulty. New balls wait above it, where nothing
/// merges; the pile below must stay under it. Smaller numbers are higher up.
pub const LINE: f32 = 145.0;
/// Speed at which the line moves to its place when that changes.
pub const LINE_SPEED: f32 = 25.0;
/// Waiting balls are drawn and simulated at this part of their normal size.
pub const WAITING_SIZE: f32 = 0.65;
/// After launch, a ball grows back to normal size in this time.
pub const GROW_TIME: f32 = 0.25;
/// Time before the very first ball.
pub const SPAWN_FIRST: f32 = 0.3;
/// Time between new balls before the difficulty shortens it, see DIFFICULTIES: it starts here, is
/// multiplied by SPAWN_SPEEDUP after every ball, and never goes below SPAWN_MIN.
pub const SPAWN_START: f32 = 3.0;
pub const SPAWN_SPEEDUP: f32 = 0.99;
pub const SPAWN_MIN: f32 = 1.2;
/// New balls are picked from this many of the lowest levels: 3 means 1, 2 or 4.
pub const START_LEVELS: u32 = 3;
/// A new ball takes the roomiest of this many random places.
pub const SPAWN_PLACES: usize = 8;

// ---- Difficulty ----

/// What changes with the difficulty. Everything else is the same for all.
pub struct Difficulty {
    /// How fast new balls fall in above the dashed line: their physics steps in each step of the
    /// game. Launched balls always move at the same speed.
    pub waiting_speed: u32,
    /// The time between new balls is multiplied by this. Smaller means that they come sooner.
    pub spawn_time: f32,
    /// Height of the dashed line at the start, and when new balls come at full speed.
    /// The higher the line, the less room there is for waiting balls.
    pub line: [f32; 2],
}

/// Choices in the settings, from easy to hard. The rest of the code uses the index in this list.
/// The save file stores best scores for each one, so changing the length of this list
/// also means changing `save.rs`.
pub const DIFFICULTIES: [Difficulty; 3] = [
    Difficulty { waiting_speed: 1, spawn_time: 0.45, line: [LINE, LINE] },
    Difficulty { waiting_speed: 2, spawn_time: 0.36, line: [130.0, 118.0] },
    Difficulty { waiting_speed: 4, spawn_time: 0.28, line: [115.0, 105.0] },
];

// ---- Launching ----

/// A touch this close to a ball still picks it up. Helps with small balls.
pub const PICK_MARGIN: f32 = 25.0;
/// A shorter drag than this cancels the launch.
pub const DRAG_MIN: f32 = 15.0;
/// A drag this long gives full power.
pub const DRAG_MAX: f32 = 220.0;
/// Launch speed at full power.
pub const SPEED_MAX: f32 = 1500.0;
/// How much a ball stretches along its path at launch.
pub const LAUNCH_STRETCH: f32 = 0.25;
/// Extra weight of a ball launched at full power, as a multiple of its own weight.
/// It lets hard shots push other balls away. Weaker shots get much less.
pub const THRUST: f32 = 1.0;
/// The extra weight fades away in this time.
pub const THRUST_TIME: f32 = 1.5;

// ---- Merging and combos ----

/// A new merged ball waits this long before it can merge again.
pub const MERGE_PAUSE: f32 = 0.3;
/// A new merged ball starts at this part of its size and swells up.
pub const MERGE_START: f32 = 0.6;
/// Merges at most this far apart count as one combo.
pub const COMBO_TIME: f32 = 1.2;
/// A merge pushes away balls within this distance...
pub const MERGE_PUSH_RANGE: f32 = 90.0;
/// ...with this speed when they touch the new ball, and less further away.
pub const MERGE_PUSH_SPEED: f32 = 260.0;

// ---- Losing ----

/// The game is lost when a launched ball stays over the dashed line for this long.
/// It needs some time, because balls start above the line and may bounce over it.
pub const OVER_TIME: f32 = 2.0;
/// New balls fall in from above the container. One that is not all the way in after this time has
/// no room, and the game is lost. Once inside, any part that sticks out loses at once.
pub const ENTER_TIME: f32 = 0.6;

// ---- Big blast ----

/// "Off" in the settings: a level that no ball can reach.
pub const BLAST_OFF: u32 = 99;
/// Choices in the settings: off, then 128 to 2048.
/// The save file stores one best score per choice, so changing this list
/// also means changing `save.rs`.
pub const BLAST_LEVELS: [u32; 6] = [BLAST_OFF, 7, 8, 9, 10, 11];
/// Time to charge up, for 128 and for 2048. Numbers in between get times in between.
pub const FINALE_CHARGE: [f32; 2] = [1.0, 2.0];
/// How long the effect lasts after the blast, also for 128 and 2048.
pub const FINALE_SHOW: [f32; 2] = [1.8, 3.4];
/// The blast scores this many times the number on the ball.
pub const FINALE_BONUS: u64 = 10;
/// Speed at which a 2048 blast pushes the other balls. Smaller numbers push less.
pub const FINALE_PUSH: f32 = 650.0;

// ---- Merge effects ----

/// How long each kind of burst lasts: white smoke, smoke with rays, big fire.
pub const BURST_TIME: [f32; 3] = [0.55, 0.65, 0.9];
/// Each extra combo makes the burst this much bigger, up to COMBO_GROW_MAX times.
pub const COMBO_GROW: f32 = 0.12;
pub const COMBO_GROW_MAX: f32 = 1.6;
/// How long the combo text stays.
pub const COMBO_SHOW: f32 = 1.0;
/// How long and how far the picture shakes in a big burst.
pub const SHAKE_TIME: f32 = 0.35;
pub const SHAKE_SIZE: f32 = 7.0;

// ---- Sound and vibration (Android only) ----

/// Pitch of combo 1, 2, 3... in semitones: the notes of a major scale.
pub const COMBO_NOTES: [i32; 8] = [0, 2, 4, 5, 7, 9, 11, 12];
/// Volume of a merge in percent: start, added per level, added per extra combo.
pub const MERGE_VOLUME: [i32; 3] = [50, 5, 4];
/// Length of the merge vibration in milliseconds: start, per level, per combo, limit.
pub const MERGE_SHAKE_MS: [i32; 4] = [30, 12, 14, 220];
/// Strength of the merge vibration: start, per level, per combo. Android's limit is 255.
pub const MERGE_SHAKE_POWER: [i32; 3] = [120, 22, 25];
/// Background music volume in percent.
pub const MUSIC_VOLUME: i32 = 35;

/// Hits slower than BUMP_MIN are silent, so a resting pile makes no noise.
/// Hits at BUMP_MAX or faster are the loudest.
pub const BUMP_MIN: f32 = 150.0;
pub const BUMP_MAX: f32 = 1300.0;
/// One ball makes at most one hit sound in this time.
pub const BUMP_REST: f32 = 0.15;
/// The whole game makes at most one hit sound in this time.
pub const BUMP_GAP: f32 = 0.05;
/// Hits weaker than this (0 to 1) are too soft to play.
pub const BUMP_SILENT: f32 = 0.06;
/// From this strength (0 to 1) on, the recording of a heavy hit is used.
pub const BUMP_HEAVY: f32 = 0.4;
/// Loudest volume of a light and a heavy hit, 0 to 1. Kept far below the merge sounds.
pub const BALL_BUMP_VOLUME: [f32; 2] = [0.0996, 0.2464];
pub const WALL_BUMP_VOLUME: [f32; 2] = [0.0909, 0.2040];

// ---- Main loop ----

/// How often the game is saved while playing.
pub const SAVE_EVERY: f32 = 1.0;
/// A frame longer than this means the app was in the background: pause the game.
pub const AWAY_TIME: f32 = 2.0;
