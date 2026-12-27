//! M13 귀요미 우체통과 지도 시험 (수산나): 자리, 편지, 지도, 멈춤, 안 읽은 판은 전과 같음 (US-148·149, D138).

#[path = "../src/config.rs"]
#[allow(dead_code)]
mod config;
#[allow(dead_code)]
#[path = "../src/logic/mod.rs"]
mod logic;

use config::*;
use logic::antenna::AntennaPlace;
use logic::character::CharacterKind;
use logic::game::{Game, GatherEvent, Usable};
use logic::gate::CantOpenGate;
use logic::player::PlayerInput;
use logic::postbox::CantOpenMap;
use logic::shop::Potion;
use logic::world::{really_overlaps, World};
use macroquad::math::Rect;

const FRAME: f32 = 1.0 / 60.0;
const MANY_SEEDS: u32 = 1000;

fn new_game(seed: u32) -> Game {
    let mut g = Game::new(CharacterKind::Niro, seed);
    g.missions.turn_off_all();
    g
}

/// 캐기 버튼(E)을 한 번 눌렀다 뗀다.
fn tap(g: &mut Game) {
    for held in [true, false] {
        g.mine_held = held;
        g.update(&PlayerInput::default(), FRAME);
    }
}

fn stand_at(g: &mut Game, center_x: f32) {
    g.player.pos.x = g.world.wrap_x(center_x - PLAYER_WIDTH / 2.0);
}

/// `day`일째 낮이나 밤이 시작된 바로 뒤로 시계만 옮긴다.
fn go_to(g: &mut Game, day: u32, night: bool) {
    g.clock.update((day - 1) as f32 * (DAY_SECONDS + NIGHT_SECONDS) + if night { DAY_SECONDS } else { 0.0 } + 1.0);
    assert_eq!((g.clock.day_number(), g.clock.is_night()), (day, night));
}

fn game_with_map(seed: u32) -> Game {
    let mut g = new_game(seed);
    assert!(g.put_map_in_bag());
    g
}

/// 안테나가 그 구역에 있는 게임.
fn game_with_antenna_in(place: AntennaPlace) -> Game {
    (0..200).map(new_game).find(|g| g.antenna_place() == Some(place)).expect("200개 안에 있다")
}

/// 멈춰 있어야 하는 것들.
fn frozen_things(g: &Game) -> String {
    let monsters: Vec<Rect> = g.combat.dokkaebis.list.iter().map(|d| d.rect()).collect();
    format!("{:?} {:?} {} {} {:?}", g.clock.seconds_left_in_phase(), g.player.pos, g.shop.hat_seconds_left(), g.combat.health.hp(), monsters)
}

// ---- 우체통 자리 ----

#[test]
fn postbox_never_overlaps_anything_on_a_thousand_maps() {
    for seed in 0..MANY_SEEDS {
        let mut g = new_game(seed);
        let postbox = g.postbox().expect("늘 있다");
        assert_eq!(postbox.y + postbox.h, GROUND_Y);
        let mut things: Vec<Rect> = g.world.obstacles.clone();
        things.extend(g.world.trees());
        things.extend(g.world.workbench());
        things.extend(g.world.house_door());
        things.extend(g.world.cave_entrance());
        things.extend(g.citizens.list.iter().map(|citizen| citizen.rect));
        things.push(g.player.rect());
        if g.antenna_place() != Some(AntennaPlace::Cave) {
            things.extend(g.antenna_here());
        }
        for thing in things {
            assert!(!really_overlaps(postbox, thing), "시드 {seed}: {thing:?}");
        }
        // 우체통 둘레 어디서 열어도 저승문이 우체통을 가리지 않는다
        g.gathering.bag.has_antenna = true;
        go_to(&mut g, GATE_FIRST_DAY, true);
        let from = -400.0 + (seed % 81) as f32 * 10.0;
        stand_at(&mut g, POSTBOX_X + from);
        assert!(g.use_antenna());
        assert!(!really_overlaps(postbox, g.gate_here().unwrap().rect), "시드 {seed}, {from}");
    }
}

#[test]
fn postbox_is_on_the_first_screen_and_only_outside() {
    let mut g = new_game(1);
    let postbox = g.postbox().unwrap();
    assert!(g.world.is_on_screen(postbox.x, g.player.rect().center().x), "시작하자마자 보인다");
    g.in_cave = true;
    assert!(g.postbox().is_none() && !g.has_new_letter() && !g.open_letter());
    g.in_cave = false;
    assert!(g.go_to_monster_world());
    assert!(g.postbox().is_none() && !g.has_new_letter() && !g.open_letter() && !g.go_to_postbox());
    assert!(Game::on_world(CharacterKind::Niro, 1, World::m1()).postbox().is_none(), "연습 맵에는 없다");
}

#[test]
fn door_and_postbox_are_pressed_separately_and_the_player_walks_past() {
    let mut g = new_game(4);
    let (mut door, mut postbox) = (0, 0);
    for x in 3480..3760 {
        stand_at(&mut g, x as f32);
        match g.usable_in_reach() {
            Some(Usable::HouseDoor) => {
                assert!(x < 3600 && postbox == 0, "{x}");
                door += 1;
            }
            Some(Usable::Postbox) => postbox += 1,
            _ => {}
        }
    }
    assert_eq!((door, postbox), (85, 65), "문 84픽셀과 우체통 64픽셀, 양 끝을 넣는다");
    // 우체통 자리를 걸어서 지나간다
    stand_at(&mut g, 3600.0);
    let y = g.player.pos.y;
    for _ in 0..60 {
        g.update(&PlayerInput { right: true, ..Default::default() }, FRAME);
        assert_eq!(g.player.pos.y, y);
    }
    assert!(g.player.pos.x > POSTBOX_X, "{}", g.player.pos.x);
}

#[test]
fn an_antenna_near_the_house_can_still_be_picked() {
    let mut seen = 0;
    for seed in 0..MANY_SEEDS {
        let mut g = new_game(seed);
        let Some(antenna) = g.antenna_here().filter(|a| (a.center().x - POSTBOX_X).abs() < 200.0) else {
            continue;
        };
        seen += 1;
        stand_at(&mut g, antenna.center().x);
        assert_eq!(g.usable_in_reach(), Some(Usable::Antenna), "시드 {seed}");
        stand_at(&mut g, POSTBOX_X);
        assert_eq!(g.usable_in_reach(), Some(Usable::Postbox), "시드 {seed}");
    }
    assert!(seen > 0);
}

// ---- 편지 ----

#[test]
fn letter_waits_from_the_first_morning_and_gives_the_map_once() {
    let mut g = new_game(2);
    assert_eq!((g.clock.day_number(), g.clock.is_night()), (1, false));
    assert!(g.has_new_letter() && !g.has_map());
    assert_eq!(g.why_cant_open_map(), Some(CantOpenMap::NoMap));
    assert!(!g.open_map());
    assert!(g.go_to_postbox());
    assert_eq!(Usable::Postbox.button_text(), "편지 보기");
    tap(&mut g);
    assert!(g.is_letter_open() && !g.has_new_letter() && !g.has_map(), "닫을 때 받는다");
    assert!(g.take_gather_events().is_empty());
    g.close_letter();
    assert!(!g.is_letter_open() && g.has_map() && !g.has_new_letter());
    assert_eq!(g.take_gather_events(), [GatherEvent::LetterReceived]);
    g.close_letter();
    // 밤에도 또 볼 수 있지만 또 받지 않는다
    go_to(&mut g, 1, true);
    assert!(g.open_letter());
    g.close_letter();
    assert!(g.take_gather_events().is_empty() && g.has_map());
    let again = new_game(2);
    assert!(again.has_new_letter() && !again.has_map(), "새 게임이면 처음부터");
}

#[test]
fn letter_says_the_same_day_as_the_gate() {
    let day_names = ["첫째 날", "둘째 날", "셋째 날", "넷째 날", "다섯째 날", "여섯째 날", "일곱째 날"];
    let day = day_names[GATE_FIRST_DAY as usize - 1];
    assert!(LETTER_LINES.iter().any(|line| line.contains(&format!("{day} 밤부터"))), "편지에 {day}이 없다");
    let mut g = new_game(3);
    g.gathering.bag.has_antenna = true;
    go_to(&mut g, 1, true);
    assert_eq!(g.why_cant_open_gate(), Some(CantOpenGate::FirstNight));
    assert_eq!(g.antenna_how_text(), "내일 밤에 가방에서 안테나를 써 보세요!");
    let mut g = new_game(3);
    g.gathering.bag.has_antenna = true;
    go_to(&mut g, 2, true);
    assert_eq!(g.why_cant_open_gate(), None);
    assert_eq!(g.antenna_how_text(), "밤에 가방에서 안테나를 써 보세요!");
}

// ---- 멈춤 ----

#[test]
fn letter_and_map_stop_the_clock_the_hat_and_everything_else() {
    for with_map in [false, true] {
        let mut g = game_with_map(6);
        go_to(&mut g, 1, true);
        g.go_to_postbox();
        g.put_hats_in_bag();
        assert!(g.wear_hat());
        g.spawn_dokkaebi_near_player().expect("도깨비가 나온다");
        g.gathering.bag.has_antenna = true;
        g.shop.add_potion(Potion::Health);
        g.math = logic::math::MathQuiz::new(1);
        assert!(if with_map { g.open_map() } else { g.open_letter() });
        let before = frozen_things(&g);
        g.mine_held = true;
        for _ in 0..600 {
            let input = PlayerInput { right: true, jump_pressed: true, attack_pressed: true, ..Default::default() };
            assert!(g.update_with_time_scale(&input, FRAME, DEV_FAST_FORWARD_SCALE).is_empty());
        }
        assert_eq!(frozen_things(&g), before);
        // 열린 동안에는 다른 것을 열거나 쓰지 못한다
        assert_eq!(g.usable_in_reach(), None);
        assert_eq!((g.why_cant_open_gate(), g.why_cant_open_map()), (None, None));
        assert!(!g.use_antenna() && !g.use_potion(Potion::Health) && !g.open_map() && !g.open_letter() && !g.go_to_postbox());
        assert!(g.is_map_open() == with_map && g.is_letter_open() != with_map);
        g.close_letter();
        g.close_map();
        // 누르고 있던 E로 편지가 다시 열리지 않는다
        g.update(&PlayerInput::default(), FRAME);
        assert!(!g.is_letter_open() && !g.is_map_open());
        assert_ne!(frozen_things(&g), before, "닫으면 이어진다");
    }
}

#[test]
fn letter_and_map_do_not_open_over_other_windows_or_after_the_end() {
    let mut g = game_with_map(7);
    g.go_to_postbox();
    g.crafting.open();
    assert!(!g.open_letter() && !g.open_map());
    g.crafting.close();
    g.math.add_waiting();
    g.math.open_next_waiting();
    assert!(!g.open_letter() && !g.open_map());
    let mut g = game_with_map(7);
    g.combat.health.lose_from_quiz(1000);
    assert!(!g.open_letter() && !g.open_map() && !g.put_map_in_bag() && !g.go_to_postbox());
}

// ---- 지도 ----

#[test]
fn map_shows_the_real_antenna_in_all_five_places_before_and_after_picking() {
    let names = ["해변", "화산", "산", "집 근처", "동굴"];
    for (place, name) in AntennaPlace::ALL.into_iter().zip(names) {
        for picks_before_the_map in [false, true] {
            let mut g = game_with_antenna_in(place);
            let in_cave = place == AntennaPlace::Cave;
            g.in_cave = in_cave;
            let real_x = g.antenna_here().unwrap().center().x;
            let on_map = if in_cave { CAVE_ENTRANCE_X } else { real_x } / MAP_WIDTH;
            if !picks_before_the_map {
                assert!(g.put_map_in_bag() && g.open_map());
                let view = g.map_view().unwrap();
                assert_eq!((view.antenna, view.antenna_place, view.antenna_found), (Some(on_map), Some(place), false));
                assert_eq!(view.text(), format!("안테나는 {name}에 있어요!"));
                g.close_map();
            }
            stand_at(&mut g, real_x);
            tap(&mut g);
            assert!(g.gathering.bag.has_antenna, "{place:?}");
            assert!(g.antenna_here().is_none() && g.antenna_place().is_none() && g.antenna_hint().is_none());
            assert!(g.put_map_in_bag() && g.open_map());
            let view = g.map_view().unwrap();
            assert_eq!((view.antenna, view.antenna_place, view.antenna_found), (Some(on_map), Some(place), true));
            assert_eq!(view.text(), "안테나를 찾았어요!");
            assert!((view.player - on_map).abs() < 0.001, "주운 자리에 서 있다");
        }
    }
}

#[test]
fn map_opens_in_the_cave_and_at_night_but_not_in_the_monster_world() {
    let mut g = game_with_map(8);
    assert!(g.map_view().is_none(), "펴야 보인다");
    for x in [1.0, 1900.0, 3839.0] {
        stand_at(&mut g, x);
        assert!(g.open_map());
        assert!((g.map_view().unwrap().player - x / MAP_WIDTH).abs() < 0.0001, "{x}");
        g.close_map();
    }
    g.in_cave = true;
    assert!(g.open_map());
    assert_eq!(g.map_view().unwrap().player, CAVE_ENTRANCE_X / MAP_WIDTH);
    g.close_map();
    g.in_cave = false;
    assert!(g.go_to_monster_world());
    assert_eq!(g.why_cant_open_map(), Some(CantOpenMap::InMonsterWorld));
    assert_eq!(CantOpenMap::InMonsterWorld.text(), "여기서는 지도를 볼 수 없어요");
    assert!(!g.open_map() && !g.is_map_open());
    g.defeat_all_dokkaebis();
    stand_at_return_gate(&mut g);
    tap(&mut g);
    assert!(!g.is_in_monster_world() && g.clock.is_night());
    assert!(g.open_map(), "돌아오면 밤에도 펴진다");
    // 문을 열어서 안테나가 사라졌다 (D140, 전에는 "안테나를 찾았어요!"였다)
    let view = g.map_view().unwrap();
    assert_eq!((view.antenna, view.antenna_place, view.antenna_found, view.text()), (None, None, false, "내일 아침에 새 안테나가 나와요!"));
    g.close_map();
    // `?qa`로 받은 안테나는 있던 자리가 없다
    assert!(g.go_to_gate_night_with_antenna() && g.open_map());
    let view = g.map_view().unwrap();
    assert_eq!((view.antenna, view.antenna_place, view.antenna_found, view.text()), (None, None, true, "안테나를 찾았어요!"));
}

fn stand_at_return_gate(g: &mut Game) {
    let door = g.return_gate_here().expect("돌아가는 문이 열렸다").door();
    g.player.pos.x = door.center().x - PLAYER_WIDTH / 2.0;
}

#[test]
fn qa_night_shortcut_keeps_the_place_of_a_really_picked_antenna() {
    let mut g = game_with_antenna_in(AntennaPlace::Beach);
    let x = g.antenna_here().unwrap().center().x;
    stand_at(&mut g, x);
    tap(&mut g);
    assert!(g.go_to_gate_night_with_antenna() && g.put_map_in_bag() && g.open_map());
    assert_eq!(g.map_view().unwrap().antenna, Some(x / MAP_WIDTH));
}

// ---- 편지를 안 읽은 판은 전과 같다 ----

/// 우체통을 모르는 놀이 로봇이 이틀 동안 한 일을 모두 적는다 (빨리감기, 문제는 틀린 채로 두지 않고 새로 뽑아 닫는다).
fn two_days(g: &mut Game, seed: u32) -> String {
    let mut diary = String::new();
    // 이틀은 빨리감기로 이 프레임 수보다 훨씬 짧다. 넘으면 아래에서 실패한다.
    for frame in 0..60 * 60 * 20u32 {
        if g.clock.day_number() > 2 || g.is_over() {
            break;
        }
        if g.math.is_open() {
            g.math = logic::math::MathQuiz::new(seed);
        }
        // 이틀을 다 보려고 체력을 늘 채워 준다.
        g.combat.health.heal(HEALTH_POTION_HEAL);
        let right = (frame / 900) % 3 != 1;
        let input = PlayerInput { right, left: !right, jump_pressed: frame % 50 == 0, attack_pressed: frame % 20 == 0 };
        let events = g.update_with_time_scale(&input, FRAME, DEV_FAST_FORWARD_SCALE);
        if !events.is_empty() || frame % 60 == 0 {
            let box_events = g.take_box_events();
            diary += &format!("{frame} {events:?} {:?} {box_events:?} {}\n", g.player.pos, g.score());
        }
    }
    assert!(g.clock.day_number() > 2 && !g.is_over(), "프레임 한도 안에 이틀을 다 지낸다");
    diary + &format!("{:?} {:?}", g.antenna_place(), g.combat.health.hp())
}

#[test]
fn reading_the_letter_and_the_map_changes_nothing_else_for_two_days() {
    for seed in 0..5 {
        let mut unread = Game::new(CharacterKind::Niro, seed);
        let mut read = Game::new(CharacterKind::Niro, seed);
        assert!(read.open_letter());
        read.update(&PlayerInput::default(), FRAME);
        read.close_letter();
        assert!(read.open_map());
        read.update(&PlayerInput::default(), FRAME);
        read.close_map();
        let diary = two_days(&mut unread, seed);
        assert!(diary.contains("Appeared"), "밤 몬스터까지 본다");
        assert!(diary == two_days(&mut read, seed), "시드 {seed}");
        assert!(unread.has_new_letter() || unread.postbox().is_none(), "안 읽었으면 그대로 기다린다");
    }
}
