//! Scorchball played by a test with two pads: they join, ready up, kick off,
//! and Blue walks the ball into Red's goal.

use scorchball::Run;
use sindri_core::EntityId;
use sindri_platform::{GamepadAxis, GamepadButton};

const STEP: f32 = 1.0 / 60.0;
const BLUE: u32 = 10;
const RED: u32 = 20;

fn step(run: &mut Run) {
    let notes = run.step(STEP);
    assert!(notes.is_empty(), "the game reported: {notes:?}");
}

fn steps(run: &mut Run, count: usize) {
    for _ in 0..count {
        step(run);
    }
}

/// A press and a release, a frame apart, as a thumb does it.
fn tap(run: &mut Run, pad: u32, button: GamepadButton) {
    run.button(pad, button, true);
    step(run);
    run.button(pad, button, false);
    step(run);
}

fn at_centre([x, y]: [f32; 2]) -> bool {
    x.hypot(y) < 1e-4
}

fn slot_of(run: &Run, player: EntityId) -> f32 {
    run.world
        .get(player)
        .and_then(|data| data.components.get("sindri.script"))
        .and_then(|script| script["properties"]["slot"].as_f64())
        .map_or(0.0, |slot| {
            #[allow(clippy::cast_possible_truncation)]
            let slot = slot as f32;
            slot
        })
}

fn player(run: &Run, slot: f32) -> EntityId {
    run.tagged("player")
        .into_iter()
        .find(|player| (slot_of(run, *player) - slot).abs() < f32::EPSILON)
        .expect("that player is on the pitch")
}

/// Two pads join and ready up, and the countdown runs out.
fn kicked_off() -> Run {
    kickoff_mode(0)
}

fn kickoff_mode(mode: usize) -> Run {
    let mut run = Run::open().expect("the project opens");
    steps(&mut run, 5);
    run.connect(BLUE);
    run.connect(RED);
    for _ in 0..mode {
        tap(&mut run, BLUE, GamepadButton::RightBumper);
    }
    tap(&mut run, BLUE, GamepadButton::South);
    tap(&mut run, RED, GamepadButton::South);
    tap(&mut run, BLUE, GamepadButton::North);
    tap(&mut run, RED, GamepadButton::North);
    steps(&mut run, 10);
    assert!(
        (run.board("phase") - 1.0).abs() < f32::EPSILON,
        "counting down"
    );
    steps(&mut run, 60 * 4);
    assert!(
        (run.board("phase") - 2.0).abs() < f32::EPSILON,
        "kicked off"
    );
    run
}

/// Steers a pad's player so its feet reach a point, a frame at a time.
fn walk_to(run: &mut Run, pad: u32, slot: f32, target: [f32; 2], frames: usize) -> bool {
    for _ in 0..frames {
        let at = run.position(player(run, slot));
        let feet = [at[0], at[1] - 1.1];
        let (dx, dy) = (target[0] - feet[0], target[1] - feet[1]);
        let length = dx.hypot(dy);
        if length < 0.3 {
            run.axis(pad, GamepadAxis::LeftX, 0.0);
            run.axis(pad, GamepadAxis::LeftY, 0.0);
            return true;
        }
        // The pad measures down as positive; the pitch measures up.
        run.axis(pad, GamepadAxis::LeftX, dx / length);
        run.axis(pad, GamepadAxis::LeftY, -dy / length);
        step(run);
    }
    run.axis(pad, GamepadAxis::LeftX, 0.0);
    run.axis(pad, GamepadAxis::LeftY, 0.0);
    false
}

#[test]
fn nobody_plays_until_a_pad_joins() {
    let mut run = Run::open().expect("the project opens");
    steps(&mut run, 60);
    assert!(run.tagged("player").is_empty());
    assert!(
        run.board("phase").abs() < f32::EPSILON,
        "waiting in the lobby"
    );
    let ball = run.entity("ball").expect("the ball");
    assert!(at_centre(run.position(ball)), "on the centre spot");
}

#[test]
fn pads_join_on_their_own_sides_and_one_ready_player_is_not_a_match() {
    let mut run = Run::open().expect("the project opens");
    run.connect(BLUE);
    run.connect(RED);
    tap(&mut run, RED, GamepadButton::Start);
    tap(&mut run, BLUE, GamepadButton::South);
    // Slots follow the order pads pressed in, whichever pad it is.
    let first = player(&run, 1.0);
    let second = player(&run, 2.0);
    assert!(
        run.position(first)[0] < 0.0,
        "slot 1 plays for Blue, on the left"
    );
    assert!(
        run.position(second)[0] > 0.0,
        "slot 2 plays for Red, on the right"
    );
    // Unready players stand tall in the lobby.
    steps(&mut run, 60);
    assert!(run.scale(first) > 5.0 && run.scale(second) > 5.0);

    // The second pad to press is slot 2, so this readies the Red player.
    tap(&mut run, BLUE, GamepadButton::North);
    steps(&mut run, 60);
    assert!(run.board("phase").abs() < f32::EPSILON, "one is not enough");
    assert!(run.scale(second) < 4.0, "a ready player shrinks to size");
    assert!(run.scale(first) > 5.0, "the other is still waiting");
}

#[test]
fn blue_takes_the_ball_and_scores_in_reds_goal() {
    let mut run = kicked_off();
    // Red steps out of the lane: touching a held ball steals it.
    assert!(
        walk_to(&mut run, RED, 2.0, [7.0, -5.0], 60 * 3),
        "Red stood aside"
    );
    assert!(
        walk_to(&mut run, BLUE, 1.0, [0.0, 0.0], 60 * 4),
        "reached the ball"
    );
    steps(&mut run, 2);
    assert!(
        (run.board("holder") - 1.0).abs() < f32::EPSILON,
        "Blue has it"
    );

    // Dribble towards Red's goal, then kick it in.
    run.axis(BLUE, GamepadAxis::LeftX, 1.0);
    let ball = run.entity("ball").expect("the ball");
    for _ in 0..60 * 3 {
        step(&mut run);
        if run.position(ball)[0] > 9.0 {
            break;
        }
    }
    run.axis(BLUE, GamepadAxis::LeftX, 0.0);
    assert!(run.position(ball)[0] > 9.0, "dribbled up the pitch");
    run.axis(BLUE, GamepadAxis::RightX, 1.0);
    tap(&mut run, BLUE, GamepadButton::RightBumper);
    for _ in 0..60 * 2 {
        step(&mut run);
        if run.board("score_blue") > 0.0 {
            break;
        }
    }
    assert!(
        (run.board("score_blue") - 1.0).abs() < f32::EPSILON,
        "a goal for Blue"
    );
    assert!(run.board("score_red").abs() < f32::EPSILON);
    step(&mut run);
    assert!(at_centre(run.position(ball)), "back on the centre spot");
}

#[test]
fn unplugging_a_pad_takes_its_player_off() {
    let mut run = kicked_off();
    assert_eq!(run.tagged("player").len(), 2);
    run.disconnect(RED);
    steps(&mut run, 2);
    assert_eq!(run.tagged("player").len(), 1);
    assert!((slot_of(&run, run.tagged("player")[0]) - 1.0).abs() < f32::EPSILON);
}

#[test]
fn a_sign_drops_from_the_sky_and_cannot_be_taken_until_it_lands() {
    let mut run = kicked_off();
    let mut sign = None;
    for _ in 0..60 * 16 {
        step(&mut run);
        sign = run.tagged("powerup").first().copied();
        if sign.is_some() {
            break;
        }
    }
    let sign = sign.expect("a sign dropped");
    // Blue waits exactly where it will land, and it is only taken once there.
    let at = run.position(sign);
    let blue = player(&run, 1.0);
    run.world
        .get_mut(blue)
        .and_then(|data| data.transform_3d.as_mut())
        .expect("Blue")
        .position = [at[0], at[1] + 1.1, 1.0];
    step(&mut run);
    assert!(run.world.get(sign).is_some(), "still falling");
    steps(&mut run, 60 * 2);
    assert!(run.world.get(sign).is_none(), "taken once it landed");
}

#[test]
fn power_ups_appear_during_play() {
    let mut run = kicked_off();
    for _ in 0..60 * 16 {
        step(&mut run);
        if !run.tagged("powerup").is_empty() {
            return;
        }
    }
    panic!("no power-up appeared within the longest wait");
}

/// The kind a sign was made with, as the match authored it: its `Power`
/// variant, numbered in the order the enum declares them, from 1.
fn kind_of(run: &Run, sign: EntityId) -> u32 {
    let authored = run
        .world
        .get(sign)
        .and_then(|data| data.components.get("sindri.script"))
        .and_then(|script| script["properties"]["kind"].as_str().map(str::to_owned));
    match authored.as_deref() {
        Some("Grow") => 1,
        Some("Boost") => 2,
        Some("Wind") => 3,
        Some("Fire") => 4,
        _ => 0,
    }
}

/// Blue walks into sign after sign until it has had every power, and each
/// does what it says.
#[test]
fn every_power_does_what_it_says() {
    let mut run = kicked_off();
    // Red waits out of the way, so Blue is the only one collecting.
    assert!(walk_to(&mut run, RED, 2.0, [12.0, -5.5], 60 * 3));
    let mut seen = [false; 5];
    for _ in 0..16 {
        let mut sign = None;
        for _ in 0..60 * 16 {
            step(&mut run);
            if let Some(found) = run.tagged("powerup").first() {
                sign = Some(*found);
                break;
            }
        }
        let sign = sign.expect("a sign dropped");
        let kind = kind_of(&run, sign);
        // It is taken at the player's feet, once it has landed on its shadow.
        steps(&mut run, 60);
        let at = run.position(sign);
        walk_to(&mut run, BLUE, 1.0, at, 60 * 4);
        steps(&mut run, 3);
        assert!(run.world.get(sign).is_none(), "the sign was taken");
        steps(&mut run, 60);
        let blue = player(&run, 1.0);
        match kind {
            1 => assert!(run.scale(blue) > 4.5, "the Enlarger grew Blue"),
            3 => assert!(run.board("wind") > 0.0, "Blue's wind blows towards Red"),
            4 => assert!(run.session.effects().live() > 0, "the ball is burning"),
            _ => {}
        }
        seen[kind as usize] = true;
        if seen[1..].iter().all(|seen| *seen) {
            return;
        }
    }
    panic!("not every power came up: {seen:?}");
}

/// A burning ball sets alight an opponent of the player who lit it, and they
/// run wild until it burns out.
#[test]
fn a_fireball_sets_an_opponent_running_wild() {
    let mut run = kicked_off();
    // Collect until Blue has lit the ball.
    for _ in 0..16 {
        let mut sign = None;
        for _ in 0..60 * 16 {
            step(&mut run);
            sign = run.tagged("powerup").first().copied();
            if sign.is_some() {
                break;
            }
        }
        let sign = sign.expect("a sign dropped");
        let kind = kind_of(&run, sign);
        steps(&mut run, 60);
        let at = run.position(sign);
        walk_to(&mut run, BLUE, 1.0, at, 60 * 4);
        steps(&mut run, 3);
        if kind == 4 {
            break;
        }
    }
    assert!(run.session.effects().live() > 0, "the ball is burning");
    // Red walks into the burning ball, and is set alight: with its stick at
    // rest it keeps moving, which is running wild.
    let ball = run.entity("ball").expect("the ball");
    let at = run.position(ball);
    walk_to(&mut run, RED, 2.0, at, 60 * 4);
    steps(&mut run, 20);
    let red = player(&run, 2.0);
    let before = run.position(red);
    steps(&mut run, 60);
    let after = run.position(red);
    let moved = (after[0] - before[0]).hypot(after[1] - before[1]);
    assert!(
        moved > 2.0,
        "Red ran wild with its stick at rest: moved {moved}"
    );
    // Five seconds later it is out, and Red stands still again.
    steps(&mut run, 60 * 5);
    let settled = run.position(red);
    steps(&mut run, 30);
    let still = run.position(red);
    assert!(
        (still[0] - settled[0]).hypot(still[1] - settled[1]) < 0.2,
        "the fire went out"
    );
}

#[test]
fn three_goals_end_the_game_and_the_same_pads_can_rejoin() {
    let mut run = kicked_off();
    assert!(walk_to(&mut run, RED, 2.0, [7.0, -5.0], 180));
    for goal in 1_u8..=3 {
        assert!(walk_to(&mut run, BLUE, 1.0, [0.0, 0.0], 160));
        assert!(walk_to(&mut run, BLUE, 1.0, [8.0, 0.0], 120));
        tap(&mut run, BLUE, GamepadButton::South);
        steps(&mut run, 52);
        assert!((run.board("score_blue") - f32::from(goal)).abs() < 0.01);
    }
    assert!((run.board("phase") - 3.0).abs() < 0.01);
    steps(&mut run, 45);
    tap(&mut run, BLUE, GamepadButton::South);
    steps(&mut run, 6);
    assert!(run.tagged("player").is_empty());
    assert!(run.board("score_blue").abs() < 0.01);
    tap(&mut run, BLUE, GamepadButton::South);
    tap(&mut run, RED, GamepadButton::South);
    steps(&mut run, 3);
    assert_eq!(run.tagged("player").len(), 2);
}

#[test]
fn winner_can_request_an_immediate_rematch() {
    let mut run = kicked_off();
    let ball = run.entity("ball").unwrap();
    for _ in 0..3 {
        run.world
            .get_mut(ball)
            .unwrap()
            .transform_3d
            .as_mut()
            .unwrap()
            .position[0] = -15.1;
        steps(&mut run, 4);
    }
    assert!((run.board("score_red") - 3.0).abs() < 0.01);
    steps(&mut run, 50);
    tap(&mut run, RED, GamepadButton::North);
    steps(&mut run, 240);
    assert_eq!(run.tagged("player").len(), 2);
    assert!(run.board("score_red").abs() < 0.01);
    assert!((run.board("phase") - 2.0).abs() < 0.01);
}

#[test]
fn a_timed_shot_banks_off_the_boards() {
    let mut run = kicked_off();
    assert!(walk_to(&mut run, BLUE, 1.0, [0.0, 0.0], 120));
    let ball = run.entity("ball").unwrap();
    run.axis(BLUE, GamepadAxis::RightY, -1.0);
    run.button(BLUE, GamepadButton::South, true);
    steps(&mut run, 38);
    assert!(run.world.is_active(run.entity("gauge").unwrap()));
    run.button(BLUE, GamepadButton::South, false);
    steps(&mut run, 5);
    assert!(run.position(ball)[1] > 2.3);
    assert!(run.world.is_active(run.entity("tail").unwrap()));
    steps(&mut run, 8);
    let high = run.position(ball)[1];
    steps(&mut run, 4);
    let low = run.position(ball)[1];
    assert!(high > 4.0 && low < high && low > 1.0, "{high} then {low}");
}

#[test]
fn solo_from_the_title_needs_no_controller() {
    use sindri_platform::Key;
    let mut run = Run::open().unwrap();
    steps(&mut run, 4);
    run.key(Key::Enter, true);
    step(&mut run);
    run.key(Key::Enter, false);
    steps(&mut run, 114);
    assert_eq!(run.tagged("player").len(), 2);
    let blue = player(&run, 1.0);
    let start = run.position(blue)[0];
    run.key(Key::D, true);
    steps(&mut run, 12);
    assert!(run.position(blue)[0] > start + 0.5);
}

fn doubles(mode: usize) -> Run {
    let mut run = Run::open().unwrap();
    steps(&mut run, 4);
    for pad in [10, 20, 30, 40] {
        run.connect(pad);
        if pad == BLUE {
            for _ in 0..mode {
                tap(&mut run, BLUE, GamepadButton::RightBumper);
            }
        }
        tap(&mut run, pad, GamepadButton::South);
    }
    for pad in [10, 20, 30, 40] {
        tap(&mut run, pad, GamepadButton::North);
    }
    steps(&mut run, 230);
    assert_eq!(run.tagged("player").len(), 4);
    assert!((run.board("phase") - 2.0).abs() < 0.01);
    run
}

#[test]
fn four_players_can_share_two_sides_and_one_pitch() {
    let run = doubles(0);
    for (first, second, side) in [(1.0, 3.0, -1.0), (2.0, 4.0, 1.0)] {
        let [x, y] = run.position(player(&run, first));
        let [xx, yy] = run.position(player(&run, second));
        assert!(x * side > 0.0 && xx * side > 0.0 && (yy - y).abs() > 2.0);
    }
}

#[test]
fn a_pad_can_pick_an_arena_and_cycle_every_striker() {
    let mut run = Run::open().unwrap();
    steps(&mut run, 4);
    run.connect(BLUE);
    tap(&mut run, BLUE, GamepadButton::DPadRight);
    tap(&mut run, BLUE, GamepadButton::South);
    steps(&mut run, 3);
    assert!(run.world.is_active(run.entity("tour").unwrap()));
    assert!(!run.world.is_active(run.entity("arena").unwrap()));
    let blue = player(&run, 1.0);
    for skin in [
        "ginger", "yellow", "bolt", "orbit", "rex", "bloom", "fang", "pixel", "nova", "echo",
        "ginger",
    ] {
        step(&mut run);
        let label = label_text(&run, "Pick1").unwrap();
        let name = match skin {
            "ginger" => "JET".to_owned(),
            "yellow" => "ACE".to_owned(),
            other => other.to_uppercase(),
        };
        assert!(label.contains(&name) && label.contains('/'), "{label}");
        let animation = &run.world.get(blue).unwrap().components["sindri.animation.sprite"];
        assert_eq!(animation["playing"], format!("{skin}-idle-rd"));
        tap(&mut run, BLUE, GamepadButton::DPadDown);
    }
    assert_eq!(run.tagged("player").len(), 1);
}

#[test]
fn chaos_rotates_for_both_players_and_leaves_classic_clean() {
    use sindri_platform::Key;
    let mut run = Run::open().unwrap();
    steps(&mut run, 4);
    run.connect(BLUE);
    run.connect(RED);
    tap(&mut run, BLUE, GamepadButton::RightBumper);
    for pad in [BLUE, RED] {
        tap(&mut run, pad, GamepadButton::South);
    }
    for pad in [BLUE, RED] {
        tap(&mut run, pad, GamepadButton::North);
    }
    steps(&mut run, 230);
    let clock = run.entity("rule-clock").unwrap();
    let hint = run.entity("hint").unwrap();
    assert!(run.world.is_active(clock));
    for name in [
        "TURBO RUN",
        "SUPER BOUNCE",
        "ROCKET SHOTS",
        "GIANT LEAGUE",
        "TURBO RUN",
    ] {
        let message = &run.world.get(hint).unwrap().components["sindri.text"]["text"];
        assert!(message.as_str().unwrap().contains(name), "{message}");
        if name == "GIANT LEAGUE" {
            for id in run.tagged("player") {
                assert!(run.scale(id) > 4.0);
            }
        }
        steps(&mut run, 360);
    }
    run.key(Key::Escape, true);
    step(&mut run);
    run.key(Key::Escape, false);
    steps(&mut run, 5);
    tap(&mut run, BLUE, GamepadButton::LeftBumper);
    tap(&mut run, BLUE, GamepadButton::West);
    steps(&mut run, 140);
    assert!(!run.world.is_active(clock));
    assert!((run.board("phase") - 2.0).abs() < 0.01);
}

#[test]
fn touch_settings_carry_into_solo_play() {
    use sindri_platform::InputEvent;
    let mut run = Run::open().unwrap();
    steps(&mut run, 5);
    for button in ["Venue", "Rules", "Striker", "Play vs Bot"] {
        run.present().unwrap();
        let (id, _) = run
            .world
            .entities()
            .find(|(_, e)| e.name.as_deref() == Some(button))
            .unwrap();
        let [x, y] = run.on_screen(id).unwrap();
        run.input.apply(InputEvent::TouchStarted { id: 1, x, y });
        step(&mut run);
        run.input.apply(InputEvent::TouchEnded { id: 1 });
        steps(&mut run, 2);
    }
    steps(&mut run, 120);
    assert!(run.world.is_active(run.entity("tour").unwrap()));
    assert!(run.world.is_active(run.entity("rule-clock").unwrap()));
    let blue = player(&run, 1.0);
    assert_eq!(
        run.world.get(blue).unwrap().components["sindri.script"]["properties"]["character"]
            .as_f64(),
        Some(1.0)
    );
}

fn goal_line(run: &mut Run, ball: &str, x: f32) {
    let id = run.entity(ball).unwrap();
    let transform = run
        .world
        .get_mut(id)
        .unwrap()
        .transform_3d
        .as_mut()
        .unwrap();
    transform.position[0] = x;
    transform.position[1] = 0.0;
}

#[test]
fn multiball_has_independent_carriers_and_shots() {
    let mut run = kickoff_mode(2);
    let north = run.entity("ball-north").unwrap();
    let south = run.entity("ball-south").unwrap();
    assert!(walk_to(&mut run, BLUE, 1.0, [0.0, 3.8], 180));
    assert!(walk_to(&mut run, RED, 2.0, [0.0, -3.8], 180));
    assert!(walk_to(&mut run, BLUE, 1.0, [3.0, 3.8], 90));
    assert!(walk_to(&mut run, RED, 2.0, [-3.0, -3.8], 90));
    assert!(run.position(north)[0] > 2.0);
    assert!(run.position(south)[0] < -2.0);
    run.axis(BLUE, GamepadAxis::RightX, 1.0);
    tap(&mut run, BLUE, GamepadButton::South);
    steps(&mut run, 15);
    assert!(run.position(north)[0] > 6.0);
    assert!(run.position(south)[0] > -5.0);
    assert!(at_centre(run.position(run.entity("ball").unwrap())));
}

#[test]
fn multiball_caps_simultaneous_goals_at_three() {
    let mut run = kickoff_mode(2);
    for _ in 0..2 {
        goal_line(&mut run, "ball", 15.5);
        goal_line(&mut run, "ball-north", 15.5);
        steps(&mut run, 3);
    }
    assert!((run.board("score_blue") - 3.0).abs() < 0.01);
    assert!((run.board("phase") - 3.0).abs() < 0.01);
}

#[test]
fn bomb_ball_only_penalizes_a_carrier() {
    let mut run = kickoff_mode(3);
    assert!(walk_to(&mut run, BLUE, 1.0, [0.0, 0.0], 180));
    assert!(walk_to(&mut run, BLUE, 1.0, [-3.0, 0.0], 90));
    steps(&mut run, 365);
    assert!((run.board("score_red") - 1.0).abs() < 0.01);
    assert!(walk_to(&mut run, BLUE, 1.0, [0.0, 0.0], 180));
    steps(&mut run, 330);
    assert!(run.world.is_active(run.entity("rule-clock").unwrap()));
    run.axis(BLUE, GamepadAxis::RightY, 1.0);
    tap(&mut run, BLUE, GamepadButton::South);
    run.axis(BLUE, GamepadAxis::LeftX, -1.0);
    steps(&mut run, 50);
    assert!((run.board("score_red") - 1.0).abs() < 0.01);
    assert!(at_centre(run.position(run.entity("ball").unwrap())));
}

#[test]
fn tournament_rotates_modes_and_restarts_after_a_decider() {
    let mut run = kickoff_mode(4);
    let series = run.entity("series").unwrap();
    for (round, end) in [15.5, -15.5, 15.5, -15.5, 15.5].into_iter().enumerate() {
        assert_eq!(run.tagged("player").len(), 2);
        assert!((run.board("phase") - 2.0).abs() < 0.01);
        assert_eq!(
            run.world.is_active(run.entity("ball-north").unwrap()),
            matches!(round, 1 | 4)
        );
        assert_eq!(run.world.is_active(run.entity("bomb").unwrap()), round == 2);
        assert_eq!(
            run.world.is_active(run.entity("rule-clock").unwrap()),
            round == 3
        );
        for _ in 0..3 {
            goal_line(&mut run, "ball", end);
            steps(&mut run, 3);
        }
        steps(&mut run, 390);
    }
    assert!((run.board("phase") - 3.0).abs() < 0.01);
    assert_eq!(label_text(&run, "Victor"), Some("BLUE CHAMPS"));
    let score = &run.world.get(series).unwrap().components["sindri.text"]["text"];
    assert_eq!(score, "CUP    3 - 2");
    tap(&mut run, BLUE, GamepadButton::North);
    steps(&mut run, 240);
    assert!((run.board("phase") - 2.0).abs() < 0.01);
    assert_eq!(
        run.world.get(series).unwrap().components["sindri.text"]["text"],
        "CUP    0 - 0"
    );
}

fn label_text<'a>(run: &'a Run, name: &str) -> Option<&'a str> {
    let (_, label) = run
        .world
        .entities()
        .find(|(_, data)| data.name.as_deref() == Some(name))?;
    label.components["sindri.text"]["text"].as_str()
}

#[test]
fn recap_counts_opponent_steals_and_kicks_then_clears_for_rematch() {
    let mut run = kicked_off();
    assert!(walk_to(&mut run, BLUE, 1.0, [0.0, 0.0], 180));
    steps(&mut run, 18);
    run.axis(RED, GamepadAxis::LeftX, -1.0);
    for _ in 0..120 {
        step(&mut run);
        if run.board("holder") > 1.5 {
            break;
        }
    }
    run.axis(RED, GamepadAxis::LeftX, 0.0);
    assert!((run.board("holder") - 2.0).abs() < 0.01);
    run.axis(RED, GamepadAxis::LeftY, 1.0);
    steps(&mut run, 12);
    run.axis(RED, GamepadAxis::RightY, 1.0);
    tap(&mut run, RED, GamepadButton::South);
    steps(&mut run, 8);
    assert!(run.board("holder").abs() < 0.01);
    for _ in 0..3 {
        goal_line(&mut run, "ball", -15.5);
        step(&mut run);
    }
    steps(&mut run, 50);
    assert_eq!(label_text(&run, "Victor"), Some("RED WINS"));
    assert_eq!(label_text(&run, "Red Total"), Some("3"));
    assert_eq!(label_text(&run, "Blue Steals"), Some("0"));
    assert_eq!(label_text(&run, "Red Steals"), Some("1"));
    assert_eq!(label_text(&run, "Red Kicks"), Some("1"));
    tap(&mut run, BLUE, GamepadButton::North);
    steps(&mut run, 240);
    assert_eq!(label_text(&run, "Victor"), None);
    for _ in 0..3 {
        goal_line(&mut run, "ball", 15.5);
        step(&mut run);
    }
    steps(&mut run, 30);
    assert_eq!(label_text(&run, "Victor"), Some("BLUE WINS"));
    assert_eq!(label_text(&run, "Red Steals"), Some("0"));
    assert_eq!(label_text(&run, "Red Kicks"), Some("0"));
}

#[test]
fn ace_taps_harder_and_bolt_reaches_gold_earlier() {
    fn shot(pick: usize, hold: usize) -> f32 {
        let mut run = Run::open().unwrap();
        steps(&mut run, 5);
        run.connect(BLUE);
        run.connect(RED);
        for _ in 0..pick {
            tap(&mut run, BLUE, GamepadButton::DPadDown);
        }
        for pad in [BLUE, RED] {
            tap(&mut run, pad, GamepadButton::South);
            tap(&mut run, pad, GamepadButton::North);
        }
        steps(&mut run, 230);
        assert!(!run.world.is_active(run.entity("card1").unwrap()));
        assert!(walk_to(&mut run, BLUE, 1.0, [0.0, 0.0], 180));
        steps(&mut run, 15);
        run.axis(BLUE, GamepadAxis::RightY, 1.0);
        run.button(BLUE, GamepadButton::South, true);
        steps(&mut run, hold);
        run.button(BLUE, GamepadButton::South, false);
        steps(&mut run, 8);
        -run.position(run.entity("ball").unwrap())[1]
    }
    assert!(shot(1, 1) > shot(0, 1) + 0.2);
    assert!(shot(2, 30) > shot(0, 30) + 0.8);
}

#[test]
fn pass_reaches_a_teammate_unless_a_defender_cuts_it_out() {
    for intercept in [false, true] {
        let mut run = doubles(0);
        if intercept {
            assert!(walk_to(&mut run, RED, 2.0, [-3.25, -2.3], 160));
        }
        assert!(walk_to(&mut run, BLUE, 1.0, [0.0, 0.0], 120));
        steps(&mut run, 12);
        tap(&mut run, BLUE, GamepadButton::West);
        steps(&mut run, 35);
        let expected = if intercept { 2.0 } else { 3.0 };
        assert!(
            (run.board("holder") - expected).abs() < 0.01,
            "holder {} expected {expected}",
            run.board("holder")
        );
    }
}

#[test]
fn pass_does_not_throw_away_possession_without_a_teammate() {
    let mut run = kicked_off();
    assert!(walk_to(&mut run, BLUE, 1.0, [0.0, 0.0], 120));
    tap(&mut run, BLUE, GamepadButton::West);
    steps(&mut run, 15);
    assert!((run.board("holder") - 1.0).abs() < 0.01);
}

#[test]
fn a_bot_finds_a_teammate_ahead_in_space() {
    let mut run = Run::open().unwrap();
    steps(&mut run, 4);
    for pad in [BLUE, RED] {
        run.connect(pad);
        tap(&mut run, pad, GamepadButton::South);
    }
    tap(&mut run, BLUE, GamepadButton::Select);
    for pad in [BLUE, RED] {
        tap(&mut run, pad, GamepadButton::North);
    }
    for _ in 0..240 {
        if run.board("phase") > 1.5 {
            break;
        }
        step(&mut run);
    }
    // The red bot starts on the lower right. Offer a forward pass upfield.
    let red = player(&run, 2.0);
    let position = &mut run
        .world
        .get_mut(red)
        .unwrap()
        .transform_3d
        .as_mut()
        .unwrap()
        .position;
    position[0] = -4.0;
    position[1] = 5.0;
    for _ in 0..160 {
        step(&mut run);
        if (run.board("holder") - 2.0).abs() < 0.01 {
            return;
        }
    }
    panic!("the red bot never passed to the open player");
}

#[test]
fn multiball_pass_skips_a_teammate_already_carrying() {
    let mut run = doubles(2);
    assert!(walk_to(&mut run, 30, 3.0, [0.0, -3.8], 150));
    assert!(walk_to(&mut run, BLUE, 1.0, [0.0, 0.0], 120));
    tap(&mut run, BLUE, GamepadButton::West);
    steps(&mut run, 25);
    assert!((run.board("holder") - 1.0).abs() < 0.01);
}

#[test]
fn a_pass_keeps_the_original_bomb_deadline() {
    let mut run = doubles(3);
    assert!(walk_to(&mut run, BLUE, 1.0, [0.0, 0.0], 120));
    steps(&mut run, 260);
    tap(&mut run, BLUE, GamepadButton::West);
    steps(&mut run, 40);
    assert!((run.board("holder") - 3.0).abs() < 0.01);
    steps(&mut run, 70);
    assert!((run.board("score_red") - 1.0).abs() < 0.01);
}

fn solo_on_device(mobile: bool) -> Run {
    use sindri_platform::Key;
    let mut run = Run::open().unwrap();
    let game = run.entity("match").unwrap();
    run.world
        .get_mut(game)
        .unwrap()
        .components
        .get_mut("sindri.script")
        .unwrap()["properties"]["mobile"] = mobile.into();
    steps(&mut run, 4);
    run.key(Key::Enter, true);
    step(&mut run);
    run.key(Key::Enter, false);
    steps(&mut run, 118);
    run
}

#[test]
fn desktop_touch_does_not_reveal_mobile_controls() {
    use sindri_platform::InputEvent;
    let mut run = solo_on_device(false);
    run.input.apply(InputEvent::TouchStarted {
        id: 1,
        x: 170.0,
        y: 550.0,
    });
    step(&mut run);
    for id in [
        "mobile-stick",
        "mobile-thumb",
        "mobile-shoot",
        "mobile-sprint",
        "mobile-exit",
    ] {
        assert!(!run.world.is_active(run.entity(id).unwrap()));
    }
}

#[test]
fn mobile_can_steer_and_charge_independently() {
    use sindri_platform::InputEvent;
    let mut run = solo_on_device(true);
    let blue = player(&run, 1.0);
    let ball = run.entity("ball").unwrap();
    let [bx, by] = run.position(blue);
    let pos = &mut run
        .world
        .get_mut(ball)
        .unwrap()
        .transform_3d
        .as_mut()
        .unwrap()
        .position;
    pos[0] = bx;
    pos[1] = by - 1.1;
    steps(&mut run, 2);
    assert!((run.board("holder") - 1.0).abs() < 0.01);
    let [x, y] = run.on_screen(run.entity("mobile-shoot").unwrap()).unwrap();
    run.input.apply(InputEvent::TouchStarted {
        id: 1,
        x: 140.0,
        y: 550.0,
    });
    step(&mut run);
    run.input.apply(InputEvent::TouchMoved {
        id: 1,
        x: 235.0,
        y: 550.0,
    });
    run.input.apply(InputEvent::TouchStarted { id: 2, x, y });
    steps(&mut run, 12);
    assert!(run.position(blue)[0] > bx + 0.5);
    assert!(run.world.is_active(run.entity("gauge").unwrap()));
    run.input.apply(InputEvent::TouchEnded { id: 1 });
    steps(&mut run, 4);
    assert!((run.board("holder") - 1.0).abs() < 0.01);
    run.input.apply(InputEvent::TouchEnded { id: 2 });
    steps(&mut run, 5);
    assert!(run.board("holder").abs() < 0.01);
    assert!(run.position(ball)[0] > run.position(blue)[0] + 1.0);
    let [x, y] = run.on_screen(run.entity("mobile-exit").unwrap()).unwrap();
    run.input.apply(InputEvent::TouchStarted { id: 3, x, y });
    step(&mut run);
    run.input.apply(InputEvent::TouchEnded { id: 3 });
    steps(&mut run, 4);
    assert!(run.tagged("player").is_empty());
    assert!(!run.world.is_active(run.entity("mobile-shoot").unwrap()));
}

#[test]
fn mobile_can_sprint_with_a_second_thumb() {
    use sindri_platform::InputEvent;
    let mut run = solo_on_device(true);
    let blue = player(&run, 1.0);
    let start = run.position(blue)[0];
    let [x, y] = run.on_screen(run.entity("mobile-sprint").unwrap()).unwrap();
    run.input.apply(InputEvent::TouchStarted { id: 2, x, y });
    step(&mut run);
    run.input.apply(InputEvent::TouchStarted {
        id: 1,
        x: 150.0,
        y: 550.0,
    });
    step(&mut run);
    run.input.apply(InputEvent::TouchMoved {
        id: 1,
        x: 275.0,
        y: 550.0,
    });
    steps(&mut run, 20);
    assert!(run.position(blue)[0] > start + 3.55);
}

#[test]
fn mobile_result_offers_a_rematch_or_the_menu() {
    use sindri_platform::InputEvent;
    for (x, rematch) in [(300.0, true), (980.0, false)] {
        let mut run = solo_on_device(true);
        for _ in 0..3 {
            goal_line(&mut run, "ball", 15.5);
            step(&mut run);
        }
        steps(&mut run, 50);
        assert!(!run.world.is_active(run.entity("mobile-shoot").unwrap()));
        run.input
            .apply(InputEvent::TouchStarted { id: 1, x, y: 640.0 });
        step(&mut run);
        run.input.apply(InputEvent::TouchEnded { id: 1 });
        steps(&mut run, 10);
        assert_eq!(run.tagged("player").len(), if rematch { 2 } else { 0 });
        assert_eq!(
            run.world.is_active(run.entity("mobile-stick").unwrap()),
            rematch
        );
    }
}
