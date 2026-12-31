use super::body::collide;
use super::physics::{container_walls, Wall};
use super::*;
use crate::input::Pointer;

/// A world without new balls, to test one rule at a time.
fn quiet() -> World {
    let mut w = World::new(7);
    w.spawn_in = f32::MAX;
    w
}

fn put(w: &mut World, center: Vec2, vel: Vec2, level: u32) {
    let mut ball = Body::new(center, level);
    ball.launch(vel);
    w.balls.push(ball);
}

fn put_waiting(w: &mut World, x: f32, level: u32) {
    w.balls.push(Body::waiting(vec2(x, LINE - radius(level) * WAITING_SIZE), level));
}

fn drag(w: &mut World, from: Vec2, by: Vec2) {
    w.pointer(Pointer::Press(from));
    w.pointer(Pointer::Move(from + by * 0.5));
    w.pointer(Pointer::Release(from + by));
}

/// Plays for some seconds, or until the game is lost.
fn play(w: &mut World, seconds: f32) {
    for _ in 0..(seconds / STEP) as usize {
        if w.loss.is_none() {
            w.tick();
        }
    }
}

/// Runs only the physics and checks at every step that no ball leaves the container.
fn run(w: &mut World, seconds: f32) {
    for _ in 0..(seconds / STEP) as usize {
        w.launched_step();
        for ball in &w.balls {
            for Wall { normal, offset } in container_walls() {
                // Right after a merge, a squashed ball may stick out a little for one step.
                for p in ball.points() {
                    assert!(normal.dot(p) - offset > -4.0, "outside the container: {p}");
                }
            }
        }
    }
}

/// The hits that made a sound so far.
fn bumps(w: &mut World) -> Vec<Bump> {
    let events = w.take_events().into_iter();
    events.filter_map(|e| if let Event::Bump(b) = e { Some(b) } else { None }).collect()
}

fn finale_events(w: &mut World) -> Vec<Event> {
    let mut events = w.take_events();
    events.retain(|e| matches!(e, Event::FinaleCharge { .. } | Event::FinaleBlast { .. }));
    events
}

fn levels(w: &World) -> Vec<u32> {
    let mut levels: Vec<u32> = w.balls.iter().map(|b| b.level).collect();
    levels.sort();
    levels
}

#[test]
fn launches_the_pressed_ball_opposite_to_drag() {
    let mut w = quiet();
    put_waiting(&mut w, 100.0, 1);
    put_waiting(&mut w, 400.0, 2);
    drag(&mut w, vec2(400.0, LINE - 40.0), vec2(-DRAG_MAX / 2.0, 0.0));
    assert!(w.balls[0].waiting && !w.balls[1].waiting);
    assert!((w.balls[1].velocity() - vec2(SPEED_MAX / 2.0, 0.0)).length() < 0.5);
    // A longer drag does not go beyond full speed.
    drag(&mut w, vec2(100.0, LINE - 40.0), vec2(0.0, -DRAG_MAX * 3.0));
    assert!((w.balls[0].velocity().length() - SPEED_MAX).abs() < 0.5);
}

#[test]
fn short_cancelled_or_missed_drag_does_not_launch() {
    let mut w = quiet();
    put_waiting(&mut w, 100.0, 1);
    let on_ball = vec2(100.0, LINE - 40.0);
    drag(&mut w, on_ball, vec2(DRAG_MIN - 1.0, 0.0));
    w.pointer(Pointer::Press(on_ball));
    w.pointer(Pointer::Move(on_ball + vec2(200.0, 0.0)));
    w.pointer(Pointer::Cancel);
    w.pointer(Pointer::Release(on_ball + vec2(200.0, 0.0)));
    drag(&mut w, vec2(400.0, 600.0), vec2(0.0, 200.0));
    assert!(w.balls[0].waiting);
}

#[test]
fn waiting_ball_rests_on_line_and_launched_ball_falls_through() {
    let mut w = quiet();
    put_waiting(&mut w, 100.0, 1);
    put_waiting(&mut w, 200.0, 2);
    play(&mut w, 1.0);
    drag(&mut w, vec2(200.0, LINE - 40.0), vec2(0.0, -100.0));
    play(&mut w, 2.0);
    assert!(w.balls[0].bounds().1.y < LINE + 1.0);
    assert!(w.balls[1].bounds().0.y > LINE);
}

#[test]
fn spawns_speed_up_to_a_limit() {
    let mut w = World::new(3);
    play(&mut w, SPAWN_FIRST + SPAWN_START * DIFFICULTIES[0].spawn_time + 0.1);
    assert_eq!(w.balls.len(), 2);
    assert!(w.balls.iter().all(|b| number(b.level) <= 4));
    for _ in 0..200 {
        w.spawn_in = 0.0;
        w.tick();
        w.balls.clear();
    }
    assert_eq!(w.spawn_gap, SPAWN_MIN);
}

/// Harder means that new balls fall in faster and come sooner. Launched balls fly the same in all.
#[test]
fn harder_games_are_faster() {
    let mut last = (f32::MAX, 0);
    let mut flights = Vec::new();
    for difficulty in 0..DIFFICULTIES.len() {
        let mut w = quiet();
        w.set_difficulty(difficulty);
        // Same way for all, so that only the speed differs.
        w.balls.push(Body::waiting(vec2(270.0, -400.0), 2));
        let mut fall = 0.0;
        while w.balls[0].bounds().1.y < 60.0 {
            w.waiting_step();
            fall += STEP;
        }
        let mut w = quiet();
        w.set_difficulty(difficulty);
        put(&mut w, vec2(270.0, 200.0), vec2(700.0, -300.0), 2);
        play(&mut w, 1.0);
        flights.push(w.balls[0].center());
        let mut w = World::new(3);
        w.set_difficulty(difficulty);
        let mut spawned = 0;
        for _ in 0..(20.0 / STEP) as usize {
            w.tick();
            spawned += w.balls.len();
            w.balls.clear();
        }
        println!("difficulty {difficulty}: falls in {fall:.2} s, {spawned} balls in 20 s");
        assert!(fall < last.0 * 0.6 && spawned > last.1);
        last = (fall, spawned);
    }
    assert!(flights.iter().all(|&end| end == flights[0]), "{flights:?}");
}

/// The score counts for the easiest difficulty used, but only once there are points.
#[test]
fn score_counts_for_easiest_difficulty() {
    let mut w = quiet();
    w.set_difficulty(2);
    assert_eq!(w.record_difficulty, 2);
    w.score = 5;
    w.set_difficulty(1);
    w.set_difficulty(2);
    assert_eq!((w.difficulty, w.record_difficulty), (2, 1));
    w.spawn_in = 1.0;
    let text = w.to_text();
    assert_eq!(World::from_text(&text).unwrap().record_difficulty, 1);
    assert!(World::from_text(&text.replacen(" 1\n", " 3\n", 1)).is_none());
}

#[test]
fn chain_merges_pause_and_score_combo() {
    // In the dip between two big balls: 1+1 makes 2, with a 2 makes 4, with a 4 makes 8.
    let mut w = quiet();
    put(&mut w, vec2(LEFT + radius(9), BOTTOM - radius(9)), Vec2::ZERO, 9);
    put(&mut w, vec2(RIGHT - radius(8), BOTTOM - radius(8)), Vec2::ZERO, 8);
    for (y, level) in [(600.0, 0), (540.0, 0), (470.0, 1), (390.0, 2)] {
        put(&mut w, vec2(290.0, y), Vec2::ZERO, level);
    }
    let mut times = Vec::new();
    for i in 0..(4.0 / STEP) as usize {
        let before = w.balls.len();
        w.tick();
        if w.balls.len() < before {
            times.push(i as f32 * STEP);
        }
    }
    println!("merge times {times:?}");
    assert_eq!(levels(&w), [3, 8, 9]);
    assert!(times.windows(2).all(|t| t[1] - t[0] >= MERGE_PAUSE - 0.01));
    assert_eq!(w.score, 2 + 4 * 2 + 8 * 3);
}

#[test]
fn aim_stays_on_the_held_ball_when_others_merge() {
    let mut w = quiet();
    put(&mut w, vec2(200.0, 700.0), Vec2::ZERO, 1);
    put(&mut w, vec2(230.0, 700.0), Vec2::ZERO, 1);
    put_waiting(&mut w, 300.0, 3);
    w.pointer(Pointer::Press(vec2(300.0, LINE - 40.0)));
    w.merge(&[(0, 1)]);
    assert_eq!(w.balls[w.aim.unwrap().ball].level, 3);
}

#[test]
fn nothing_merges_above_the_line() {
    // Waiting balls that touch.
    let mut w = quiet();
    put_waiting(&mut w, 200.0, 2);
    put_waiting(&mut w, 240.0, 2);
    // A launched ball that flies through a waiting one and comes back down.
    put_waiting(&mut w, 400.0, 1);
    put(&mut w, vec2(400.0, 500.0), vec2(0.0, -1700.0), 1);
    let mut highest = f32::MAX;
    for _ in 0..(3.0 / STEP) as usize {
        w.tick();
        highest = highest.min(w.balls[3].center().y);
    }
    assert!(highest < LINE - 20.0, "it did not reach the waiting ball: {highest}");
    assert_eq!((levels(&w), w.score), (vec![1, 1, 2, 2], 0));
    // Two launched balls that meet above the line.
    let mut w = quiet();
    put(&mut w, vec2(240.0, 90.0), vec2(100.0, 0.0), 0);
    put(&mut w, vec2(300.0, 90.0), vec2(-100.0, 0.0), 0);
    play(&mut w, 0.1);
    assert_eq!(w.balls.len(), 2);
    // Once launched, balls merge below the line as always.
    let mut w = quiet();
    put_waiting(&mut w, 270.0, 2);
    put(&mut w, vec2(270.0, BOTTOM - radius(2)), Vec2::ZERO, 2);
    drag(&mut w, vec2(270.0, LINE - 30.0), vec2(0.0, -100.0));
    play(&mut w, 2.0);
    assert_eq!(levels(&w), [3]);
}

/// The line is higher in harder games, rises during a game, and does not throw balls around.
#[test]
fn line_rises_with_difficulty_and_time() {
    let mut last = f32::MAX;
    for difficulty in 0..DIFFICULTIES.len() {
        let mut w = quiet();
        w.set_difficulty(difficulty);
        let [start, end] = DIFFICULTIES[difficulty].line;
        assert_eq!(w.line, start);
        assert!(start < last && end <= start);
        last = start;
        w.spawn_gap = SPAWN_MIN;
        play(&mut w, 3.0);
        assert!((w.line - end).abs() < 0.01);
        // The biggest new ball must fit, or it would be lost without any mistake.
        assert!(end - radius(START_LEVELS - 1) * WAITING_SIZE > TOP + 15.0);
    }
    // Made harder with waiting balls: they are lifted gently and end above the line.
    let mut w = quiet();
    for (i, x) in [80.0, 160.0, 240.0, 320.0, 400.0].into_iter().enumerate() {
        put_waiting(&mut w, x, i as u32 % 4);
    }
    play(&mut w, 1.0);
    w.set_difficulty(2);
    assert!(w.line > LINE - 2.0);
    let mut fastest = 0.0f32;
    for _ in 0..(3.0 / STEP) as usize {
        w.tick();
        fastest = w.balls.iter().map(|b| b.velocity().length()).fold(fastest, f32::max);
    }
    assert!(fastest < 150.0, "thrown around: {fastest}");
    assert!(w.loss.is_none() && w.balls.iter().all(|b| b.bounds().1.y < w.line + 1.5));
}

/// Any part outside the top loses at once, but a new ball gets time to fall in.
#[test]
fn sticking_out_of_the_top_loses() {
    for difficulty in 0..DIFFICULTIES.len() {
        let mut w = quiet();
        w.set_difficulty(difficulty);
        w.spawn();
        play(&mut w, 1.0);
        assert_eq!((w.balls.len(), w.loss), (1, None));
        // Inside, pushed up so that a small part is out while the center is still far inside.
        w.balls[0].push(vec2(0.0, -900.0));
        while w.loss.is_none() && w.balls[0].center().y > TOP {
            w.tick();
        }
        assert_eq!(w.loss, Some(Loss::PushedOut));
        assert!(w.balls[0].center().y > TOP);
    }
    // A ball that never gets in, because others are in the way.
    let mut w = quiet();
    w.balls.push(Body::waiting(vec2(270.0, TOP - 200.0), 2));
    w.balls[0].push(vec2(0.0, -1500.0));
    play(&mut w, ENTER_TIME - 0.05);
    assert_eq!(w.loss, None);
    play(&mut w, 0.1);
    assert_eq!(w.loss, Some(Loss::PushedOut));
}

#[test]
fn loses_only_after_staying_over() {
    // Flying across the line is fine.
    let mut w = quiet();
    put(&mut w, vec2(270.0, 600.0), vec2(0.0, -1300.0), 2);
    play(&mut w, 6.0);
    assert_eq!(w.loss, None);
    // A pile that stays over the line is not. Different numbers, so that nothing merges.
    let mut w = quiet();
    w.set_blast_level(BLAST_OFF);
    for (i, level) in [11, 10, 9, 8, 7].into_iter().enumerate() {
        put(&mut w, vec2(150.0 + 220.0 * (i % 2) as f32, 400.0), Vec2::ZERO, level);
        play(&mut w, 1.0);
    }
    play(&mut w, 8.0);
    assert_eq!(w.loss, Some(Loss::PiledUp));
}

/// Doing nothing loses the game, in reasonable time.
#[test]
fn ignoring_waiting_balls_loses() {
    for seed in 1..=6 {
        let mut w = World::new(seed * 7919);
        w.set_blast_level(if seed <= 3 { TOP_LEVEL } else { 7 });
        let mut t = 0.0;
        while w.loss.is_none() && t < 400.0 {
            play(&mut w, 1.0);
            t += 1.0;
        }
        println!("seed {seed}: {t} s, {:?}, score {}", w.loss, w.score);
        assert_eq!(w.loss, Some(Loss::PushedOut));
    }
}

#[test]
fn save_round_trips_and_rejects_garbage() {
    let mut w = World::new(42);
    play(&mut w, 20.0);
    put(&mut w, vec2(270.0, 600.0), vec2(300.0, 0.0), 5);
    let text = w.to_text();
    let mut back = World::from_text(&text).unwrap();
    assert_eq!(back.to_text(), text);
    play(&mut back, 5.0);
    assert!(back.loss.is_none());
    for bad in ["", "x", "1 2 3", "0 1 3 5\n0 1 0 0 5 5", &text[..text.len() / 2]] {
        assert!(World::from_text(bad).is_none(), "{bad}");
    }
}

#[test]
fn save_with_impossible_values_is_refused_or_corrected() {
    let mut w = quiet();
    put(&mut w, vec2(200.0, 800.0), Vec2::ZERO, 3);
    w.spawn_in = 1.0;
    let text = w.to_text();
    let (head, ball) = text.trim_end().split_once('\n').unwrap();
    // Too many balls would make the physics too slow to play.
    assert!(World::from_text(&format!("{head}\n{}", format!("{ball}\n").repeat(100))).is_some());
    assert!(World::from_text(&format!("{head}\n{}", format!("{ball}\n").repeat(101))).is_none());
    // Cooldown and time over the limit are the third and fourth number of a ball.
    let odd = ball.replacen("3 0 0.000 0.000", "3 0 90000 -90000", 1);
    assert_ne!(odd, ball);
    let odd = World::from_text(&format!("{head}\n{odd}")).unwrap();
    assert_eq!((odd.balls[0].cooldown, odd.balls[0].over), (MERGE_PAUSE, 0.0));
    // The score stops at the highest possible number.
    let full = head.replacen("0 ", &format!("{} ", u64::MAX), 1);
    let mut full = World::from_text(&format!("{full}\n{ball}\n{ball}")).unwrap();
    full.tick();
    assert_eq!((full.score, levels(&full)), (u64::MAX, vec![4]));
}

#[test]
fn full_power_balls_stay_inside_and_settle_round() {
    for (level, difficulty) in [(0, 0), (3, 0), (3, 2)] {
        for i in 0..16 {
            let dir = Vec2::from_angle(i as f32 * std::f32::consts::TAU / 16.0);
            let mut w = quiet();
            w.set_difficulty(difficulty);
            put(&mut w, vec2(270.0, 200.0), dir * SPEED_MAX, level);
            run(&mut w, 12.0);
            let ball = &w.balls[0];
            assert!(ball.velocity().length() < 25.0, "direction {i} still moving: {}", ball.velocity());
            assert!((ball.area_ratio() - 1.0).abs() < 0.1, "area {}", ball.area_ratio());
        }
    }
}

#[test]
fn floor_hit_squashes_then_bounces() {
    let mut w = quiet();
    put(&mut w, vec2(270.0, 500.0), vec2(0.0, 600.0), 3);
    let (mut squash, mut up) = (1.0f32, 0.0f32);
    for _ in 0..(1.0 / STEP) as usize {
        w.launched_step();
        let size = w.balls[0].size();
        squash = squash.min(size.y / size.x);
        up = up.max(-w.balls[0].velocity().y);
    }
    assert!(squash < 0.85, "squashed too little: {squash}");
    assert!(up > 200.0, "bounced too little: {up}");
}

#[test]
fn colliding_balls_exchange_momentum() {
    let mut a = Body::new(vec2(200.0, 400.0), 2);
    let mut b = Body::new(vec2(300.0, 400.0), 2);
    a.push(vec2(500.0, 0.0)); // not `launch`: its extra weight would change the momentum
    for _ in 0..60 {
        for ball in [&mut a, &mut b] {
            ball.predict(GRAVITY);
            ball.solve_shape();
        }
        collide(&mut a, &mut b);
        a.finish();
        b.finish();
    }
    assert!(b.velocity().x > 250.0 && b.velocity().x > a.velocity().x);
    // Only air drag may reduce the total momentum.
    let expected = 500.0 * (1.0 - AIR_DRAG).powi(60);
    assert!((a.velocity().x + b.velocity().x - expected).abs() < 2.0);
}

#[test]
fn two_1024_make_2048_that_charges_blasts_and_vanishes() {
    let mut w = World::demo(TOP_LEVEL);
    let others = w.balls.len() - 2;
    let mut cues = Vec::new();
    let (mut t, mut save_ok) = (0.0, false);
    while cues.len() < 2 && t < 10.0 {
        play(&mut w, 0.1);
        t += 0.1;
        cues.extend(finale_events(&mut w));
        // Saved and opened again in the middle of the charge, it charges anew.
        if cues.len() == 1 && !save_ok {
            assert_eq!(w.balls.iter().filter(|b| b.level == TOP_LEVEL).count(), 1);
            w.spawn_in = 3.0;
            let mut back = World::from_text(&w.to_text()).unwrap();
            w.spawn_in = f32::MAX;
            play(&mut back, 0.1);
            save_ok = finale_events(&mut back) == [Event::FinaleCharge { level: TOP_LEVEL }];
        }
    }
    println!("blast at {t}");
    let level = TOP_LEVEL;
    assert_eq!(cues, [Event::FinaleCharge { level }, Event::FinaleBlast { level }]);
    assert!(save_ok);
    assert_eq!((w.balls.len(), w.score), (others, 2048 + 20480));
    play(&mut w, 6.0);
    assert!(w.finale.is_none() && w.loss.is_none());
}

#[test]
fn blast_setting_picks_number_and_off_keeps_merging() {
    // Every choice works, scores in proportion to its number, and smaller ones end sooner.
    let mut times = Vec::new();
    for level in 7..=11 {
        let mut w = World::demo(level);
        let mut t = 0.0;
        while (w.finale.is_some() || w.score == 0) && t < 12.0 {
            play(&mut w, 0.05);
            t += 0.05;
        }
        assert_eq!(w.score, (1 << level) * 11);
        assert!(w.balls.iter().all(|b| b.level < level));
        times.push(t);
    }
    println!("seconds until each blast is over {times:?}");
    assert!(times[0] < times[4] - 1.5);
    // Off: the balls stay and can even make 4096.
    let mut w = quiet();
    w.set_blast_level(BLAST_OFF);
    put(&mut w, vec2(240.0, 700.0), Vec2::ZERO, 11);
    put(&mut w, vec2(300.0, 700.0), Vec2::ZERO, 11);
    play(&mut w, 3.0);
    assert_eq!((levels(&w), w.finale.is_none()), (vec![12], true));
    // Turned on later: big balls go off one after another, and the score counts for the lowest choice used.
    put(&mut w, vec2(120.0, 200.0), Vec2::ZERO, 8);
    w.set_blast_level(7);
    w.set_blast_level(9);
    w.set_blast_level(7);
    play(&mut w, 12.0);
    assert!(w.balls.is_empty());
    assert_eq!(
        (
            w.record_level,
            World::from_text(&w.to_text().replace("inf", "3").replacen(&f32::MAX.to_string(), "3", 1))
                .unwrap()
                .record_level
        ),
        (7, 7)
    );
}

/// Harder hits are louder, and a resting pile is silent.
#[test]
fn bumps_follow_impact_and_resting_pile_is_silent() {
    let hit = |speed: f32| {
        let mut w = quiet();
        put(&mut w, vec2(270.0, 850.0), vec2(0.0, speed), 2);
        play(&mut w, 0.2);
        bumps(&mut w)[0].strength
    };
    assert!(hit(1200.0) > hit(500.0) && hit(500.0) > 0.0);
    let mut w = quiet();
    for i in 0..14u32 {
        put(&mut w, vec2(120.0 + (i * 97 % 300) as f32, 200.0), vec2(0.0, 300.0), i % 7);
        play(&mut w, 0.4);
    }
    println!("14 falling balls make {} sounds", bumps(&mut w).len());
    play(&mut w, 6.0);
    w.take_events();
    play(&mut w, 5.0);
    assert_eq!(bumps(&mut w), []);
}

#[test]
fn blast_keeps_aim_on_the_same_ball() {
    let mut w = quiet();
    put(&mut w, vec2(270.0, BOTTOM - radius(11)), Vec2::ZERO, 11);
    put_waiting(&mut w, 100.0, 1);
    put_waiting(&mut w, 400.0, 3);
    w.pointer(Pointer::Press(vec2(400.0, LINE - 20.0)));
    play(&mut w, 2.2);
    assert_eq!(w.balls.len(), 2);
    assert_eq!(w.balls[w.aim.unwrap().ball].level, 3);
}

/// A full-power hit moves another ball much more than a soft one.
#[test]
fn hard_launch_shoves_more_than_soft_one() {
    let shove = |power: f32| {
        let mut w = quiet();
        put(&mut w, vec2(400.0, BOTTOM - radius(4)), Vec2::ZERO, 4);
        put(&mut w, vec2(120.0, BOTTOM - radius(3)), vec2(SPEED_MAX * power, 0.0), 3);
        let mut fastest = 0.0f32;
        for _ in 0..240 {
            w.launched_step();
            fastest = fastest.max(w.balls[0].velocity().x);
        }
        fastest
    };
    assert!(shove(1.0) > 2.0 * shove(0.4), "{} {}", shove(1.0), shove(0.4));
}

/// Waiting balls from old files must not shoot off when squeezed into the smaller area.
#[test]
fn old_waiting_balls_settle_in_new_zone() {
    let mut w = quiet();
    for (x, y, level) in [(100.0, 192.0, 4), (220.0, 210.0, 2), (300.0, 202.0, 3), (160.0, 110.0, 1)] {
        let mut ball = Body::new(vec2(x, y), level);
        ball.waiting = true;
        w.balls.push(ball);
    }
    let mut w =
        World::from_text(&w.to_text().replacen("inf", "3", 1).replacen(&f32::MAX.to_string(), "3", 1))
            .unwrap();
    w.balls.iter_mut().for_each(Body::fit_old_waiting_area);
    let mut fastest = 0.0f32;
    for _ in 0..480 {
        w.waiting_step();
        fastest = w.balls.iter().map(|b| b.velocity().length()).fold(fastest, f32::max);
    }
    assert!(fastest < 900.0, "shot off: {fastest}");
    assert!(w.balls.iter().all(|b| b.bounds().1.y < LINE + 1.0));
}

#[test]
fn equal_balls_merge_once_into_next_level() {
    let mut w = quiet();
    put(&mut w, vec2(200.0, 700.0), vec2(300.0, 0.0), 2);
    put(&mut w, vec2(320.0, 700.0), vec2(-300.0, 0.0), 2);
    run(&mut w, 3.0);
    assert_eq!(levels(&w), [3]);
    assert_eq!(w.bursts.len(), 1);
    assert!((w.balls[0].area_ratio() - 1.0).abs() < 0.05, "the new ball did not grow to full size");
    w.update(BURST_TIME[0]);
    assert!(w.bursts.is_empty(), "the burst did not end");
}

#[test]
fn different_balls_do_not_merge() {
    let mut w = quiet();
    put(&mut w, vec2(200.0, 700.0), vec2(300.0, 0.0), 1);
    put(&mut w, vec2(320.0, 700.0), vec2(-300.0, 0.0), 2);
    run(&mut w, 3.0);
    assert_eq!(w.balls.len(), 2);
}

#[test]
fn three_equal_balls_make_one_merge_and_keep_one() {
    let mut w = quiet();
    for x in [200.0, 270.0, 340.0] {
        put(&mut w, vec2(x, 700.0), Vec2::ZERO, 2);
    }
    w.merge(&[(0, 1), (0, 1), (1, 2)]);
    assert_eq!(levels(&w), [2, 3]);
}

/// Many random shots: the sum of all numbers stays the same, and nothing breaks or escapes.
#[test]
fn long_play_conserves_total_and_stays_stable() {
    let mut w = quiet();
    let mut total = 0;
    for i in 0..60u32 {
        let level = i * 7 % 4;
        total += 1 << level;
        let dir = Vec2::from_angle((i * 37 % 180) as f32 * std::f32::consts::PI / 180.0);
        put(&mut w, vec2(270.0, 200.0), dir * 1000.0, level);
        run(&mut w, 0.6);
    }
    run(&mut w, 4.0);
    assert_eq!(w.balls.iter().map(|b| 1 << b.level).sum::<i32>(), total);
    for (i, a) in w.balls.iter().enumerate() {
        assert!((a.area_ratio() - 1.0).abs() < 0.15, "area {}", a.area_ratio());
        assert!(a.velocity().length() < 30.0, "still moving: {}", a.velocity());
        for b in &w.balls[..i] {
            let gap = a.center().distance(b.center()) / (radius(a.level) + radius(b.level));
            assert!(gap > 0.6, "balls overlap: {gap}");
        }
    }
}

#[test]
fn pile_rests_without_collapsing() {
    for difficulty in 0..DIFFICULTIES.len() {
        let mut w = quiet();
        w.set_difficulty(difficulty);
        for i in 0..10u32 {
            let x = 120.0 + (i * 97 % 300) as f32;
            put(&mut w, vec2(x, 150.0), vec2(0.0, 300.0), i * 7 % 10);
            run(&mut w, 0.4);
        }
        run(&mut w, 12.0); // a last ball may still roll down slowly
        let mut fastest = 0.0f32;
        let mut gap = f32::MAX;
        let min_area = w.balls.iter().map(|b| b.area_ratio()).fold(1.0, f32::min);
        for (i, a) in w.balls.iter().enumerate() {
            fastest = fastest.max(a.velocity().length());
            for b in &w.balls[..i] {
                gap = gap.min(a.center().distance(b.center()) / (radius(a.level) + radius(b.level)));
            }
        }
        assert!(min_area > 0.85, "squeezed too much: {min_area}");
        assert!(gap > 0.6, "balls overlap: {gap}");
        assert!(fastest < 25.0, "the pile still shakes: {fastest}");
    }
}

/// A game with random shots. Prints how long it lasts and how long the physics takes per frame.
fn random_player_game(seed: u64) {
    let mut w = World::new(seed * 104729);
    w.set_difficulty(seed as usize % DIFFICULTIES.len());
    let mut dice = World::new(seed * 31 + 1000);
    let (mut t, mut most, mut slowest) = (0.0, 0, 0.0f64);
    while w.loss.is_none() && t < 600.0 {
        if let Some(ball) = w.balls.iter().find(|b| b.waiting && b.center().y > TOP + 20.0) {
            let from = ball.center();
            let by = vec2(dice.random() * 300.0 - 150.0, -40.0 - dice.random() * 120.0);
            drag(&mut w, from, by);
        }
        let start = std::time::Instant::now();
        play(&mut w, 2.0);
        slowest = slowest.max(start.elapsed().as_secs_f64() / 120.0);
        most = most.max(w.balls.len());
        t += 2.0;
    }
    println!(
        "seed {seed}: {t} s, {:?}, score {}, at most {most} balls, physics {:.2} ms per frame",
        w.loss,
        w.score,
        slowest * 1000.0
    );
    // A 2048 blast frees so much space that the game may still be going on.
    assert!(w.loss.is_some() || w.score > 20480);
}

// One test per game, so that they can run at the same time.
#[test]
fn random_player_game_1() {
    random_player_game(1);
}

#[test]
fn random_player_game_2() {
    random_player_game(2);
}

#[test]
fn random_player_game_3() {
    random_player_game(3);
}

/// How long a quick but simple player lasts: one ball every `pace` seconds, straight down onto an
/// equal ball if there is one, otherwise into the lowest place.
fn simple_player_time(difficulty: usize, seed: u64, pace: f32) -> (f32, u64) {
    let mut w = World::new(seed * 104729);
    w.set_difficulty(difficulty);
    let mut t = 0.0;
    while w.loss.is_none() && t < 240.0 {
        let next = w.balls.iter().filter(|b| b.waiting).max_by(|a, b| a.center().x.total_cmp(&b.center().x));
        if let Some((from, level)) = next.map(|b| (b.center(), b.level)) {
            let target = w
                .balls
                .iter()
                .filter(|b| !b.waiting && b.level == level)
                .map(Body::center)
                .min_by(|a, b| a.y.total_cmp(&b.y))
                .unwrap_or(vec2(270.0, 700.0));
            let way = target - from;
            // Aim a little above the target, because the ball falls on its way.
            let by = -(way + vec2(0.0, -way.x.abs() * 0.3)).normalize_or_zero() * DRAG_MAX * 0.7;
            drag(&mut w, from, by);
        }
        play(&mut w, pace);
        t += pace;
    }
    (t, w.score)
}

/// Harder means that the same player loses sooner, and so does somebody who does nothing.
#[test]
fn harder_games_end_sooner() {
    let mut last = (f32::MAX, f32::MAX);
    for difficulty in 0..DIFFICULTIES.len() {
        let (played, score) = simple_player_time(difficulty, 1, 1.4);
        let mut idle = 0.0;
        let mut fewest = usize::MAX;
        for seed in 1..=10 {
            let mut w = World::new(seed * 77);
            w.set_difficulty(difficulty);
            while w.loss.is_none() {
                play(&mut w, 0.1);
                idle += 0.1 / 10.0;
            }
            fewest = fewest.min(w.balls.len());
        }
        println!("difficulty {difficulty}: player {played:.0} s, score {score}; doing nothing {idle:.1} s, {fewest} balls");
        assert!(fewest >= 6, "lost although there was still room");
        assert!(played < last.0 * 0.8 && idle < last.1 * 0.8);
        last = (played, idle);
    }
}
