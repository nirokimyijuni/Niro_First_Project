//! M13 저승문 시험 (수산나): 여는 때, 여는 자리, 닫히기, 시험용 준비 (US-152, D121~D125).

#[path = "../src/config.rs"]
mod config;
#[allow(dead_code)]
#[path = "../src/logic/mod.rs"]
mod logic;

use config::*;
use logic::character::CharacterKind;
use logic::game::{Game, GatherEvent};
use logic::gate::CantOpenGate;
use logic::player::PlayerInput;
use logic::world::{really_overlaps, shortest_dx, World};
use macroquad::math::Rect;

const FRAME: f32 = 1.0 / 60.0;

fn new_game(seed: u32) -> Game {
    let mut g = Game::new(CharacterKind::Niro, seed);
    g.missions.turn_off_all();
    g
}

/// `day`일째 낮이나 밤이 시작되고 `seconds`초 지난 때로 시계만 옮긴다.
fn go_to(g: &mut Game, day: u32, night: bool, seconds: f32) {
    let days = (day - 1) as f32 * (DAY_SECONDS + NIGHT_SECONDS);
    g.clock.update(days + if night { DAY_SECONDS } else { 0.0 } + seconds);
    assert_eq!((g.clock.day_number(), g.clock.is_night()), (day, night));
}

/// 안테나를 가지고 `day`일째 밤에 있는 게임.
fn night_with_antenna(seed: u32, day: u32) -> Game {
    let mut g = new_game(seed);
    g.gathering.bag.has_antenna = true;
    go_to(&mut g, day, true, 1.0);
    g
}

fn stand_at(g: &mut Game, center_x: f32) {
    g.player.pos.x = g.world.wrap_x(center_x - PLAYER_WIDTH / 2.0);
    // 땅, 상자, 산꼭대기, 나뭇가지, 구멍 바닥 가운데 그 자리의 맨 위에 선다
    g.player.pos.y = g.world.surface_y_under(g.player.rect()) - PLAYER_HEIGHT;
}

// ---- 여는 때 ----

/// D140 (US-163): 한 번 열면 안테나가 사라진다 (전: opens_on_the_second_night_and_the_antenna_stays, 가방에 남았다).
#[test]
fn opens_on_the_second_night_and_the_antenna_is_used_up() {
    let mut g = night_with_antenna(1, 2);
    assert_eq!(g.gate_here(), None, "쓰기 전에는 문이 없다");
    assert_eq!(g.why_cant_open_gate(), None);
    assert!(g.use_antenna());
    let gate = g.gate_here().expect("문이 생긴다");
    assert_eq!((gate.rect.w, gate.rect.h), (GATE_WIDTH, GATE_HEIGHT));
    assert_eq!(g.take_gather_events(), vec![GatherEvent::GateOpened { at: gate.rect.center() }]);
    assert!(!g.gathering.bag.has_antenna, "안테나는 사라진다");
    assert!(!g.use_antenna(), "또 쓸 수 없다");
    assert_eq!(GATE_OPENED_TEXT, "저승문이 열렸어요!");
}

#[test]
fn first_night_does_not_open_even_after_midnight() {
    for seconds in [1.0, NIGHT_SECONDS / 2.0 + 1.0, NIGHT_SECONDS - 1.0] {
        let mut g = new_game(1);
        g.gathering.bag.has_antenna = true;
        go_to(&mut g, 1, true, seconds);
        assert_eq!(g.why_cant_open_gate(), Some(CantOpenGate::FirstNight), "{seconds}초");
        assert!(!g.use_antenna());
        assert!(g.gate_here().is_none() && g.take_gather_events().is_empty());
        assert!(g.gathering.bag.has_antenna);
    }
    // 2일째 밤은 자정이 지나 06:00 바로 앞까지 열린다
    let mut g = new_game(1);
    g.gathering.bag.has_antenna = true;
    go_to(&mut g, 2, true, NIGHT_SECONDS - 1.0);
    assert!(g.use_antenna());
}

#[test]
fn every_reason_has_its_own_easy_words() {
    let mut g = new_game(1);
    go_to(&mut g, 2, true, 1.0);
    assert_eq!(g.why_cant_open_gate(), Some(CantOpenGate::NoAntenna));
    assert!(!g.use_antenna() && g.gate_here().is_none(), "안테나가 없으면 안 열린다");

    let mut g = new_game(1);
    g.gathering.bag.has_antenna = true;
    assert_eq!(g.why_cant_open_gate(), Some(CantOpenGate::Daytime));
    assert!(!g.use_antenna());
    g.in_cave = true;
    assert_eq!(g.why_cant_open_gate(), Some(CantOpenGate::Inside), "동굴");
    assert!(!g.use_antenna());

    let mut g = night_with_antenna(1, 2);
    g.shop.open();
    assert_eq!(g.why_cant_open_gate(), Some(CantOpenGate::Inside), "집 안 (상점)");
    assert!(!g.use_antenna());
    g.close_shop();
    assert!(g.use_antenna());
    let gate = g.gate_here();
    g.take_gather_events();
    assert_eq!(g.why_cant_open_gate(), Some(CantOpenGate::NoAntenna), "한 번 쓰면 없다 (D140)");
    // 문이 열린 밤에 안테나가 또 있는 일은 `?qa`뿐이다
    g.gathering.bag.has_antenna = true;
    stand_at(&mut g, 1500.0);
    assert_eq!(g.why_cant_open_gate(), Some(CantOpenGate::AlreadyOpen));
    assert!(!g.use_antenna());
    assert!(g.gathering.bag.has_antenna, "못 열면 사라지지 않는다");
    assert!(g.gate_here() == gate && g.take_gather_events().is_empty(), "문은 한 번에 하나, 그 자리 그대로");

    let words: Vec<_> = CantOpenGate::ALL.iter().map(|why| why.text()).collect();
    assert_eq!(words, ["안테나를 먼저 찾아요", "밖에서 써요", "밤에 써요", "아직은 안 돼요. 내일 밤에 가요", "저승문이 벌써 열려 있어요"]);
}

#[test]
fn nothing_happens_while_a_window_is_open_or_the_run_is_over() {
    let mut g = night_with_antenna(1, 2);
    g.crafting.open();
    assert!(g.why_cant_open_gate().is_none() && !g.use_antenna());
    let mut g = night_with_antenna(1, 2);
    g.math.add_waiting();
    g.math.open_next_waiting();
    assert!(g.why_cant_open_gate().is_none() && !g.use_antenna());
    let mut g = night_with_antenna(1, 2);
    g.combat.health.lose_from_quiz(1000);
    assert!(g.is_over());
    assert!(g.why_cant_open_gate().is_none() && !g.use_antenna());
}

/// D136 (US-162): 일반 플레이에서도 안테나를 주울 수 있게 되어 이름을 바꿨다 (전: normal_play_cannot_open_the_gate_yet).
#[test]
fn without_picking_the_antenna_the_gate_cannot_be_opened() {
    let mut g = new_game(1);
    go_to(&mut g, 2, true, 1.0);
    assert!(!g.use_antenna());
    assert!(g.gate_here().is_none());
}

// ---- 닫히기 ----

#[test]
fn closes_in_the_morning_and_opens_again_the_next_night() {
    let mut g = night_with_antenna(1, 2);
    assert!(g.use_antenna());
    let at = g.gate_here().unwrap().rect.center();
    g.clock.update(g.clock.seconds_left_in_phase() - 1.0);
    g.update(&PlayerInput::default(), FRAME);
    assert!(g.gate_here().is_some(), "06:00 전에는 열려 있다");
    g.take_gather_events();
    g.update(&PlayerInput::default(), 1.5);
    assert!(!g.clock.is_night());
    assert_eq!(g.gate_here(), None);
    assert_eq!(g.take_gather_events(), vec![GatherEvent::GateClosed { at }, GatherEvent::AntennaAppeared], "한 번만 닫히고, 새 안테나가 생긴다 (D140)");
    g.update(&PlayerInput::default(), FRAME);
    assert!(g.take_gather_events().is_empty());
    g.clock.update(DAY_SECONDS);
    assert!(!g.use_antenna(), "새 안테나를 안 주웠다");
    g.gathering.bag.has_antenna = true;
    assert!(g.use_antenna(), "새로 주우면 다음 밤에 또 열린다");
}

#[test]
fn gate_does_not_stay_when_the_clock_jumps_to_another_night() {
    let mut g = night_with_antenna(1, 2);
    assert!(g.use_antenna());
    // `?qa` 단축처럼 시계만 하루를 건너뛴다
    g.clock.update(DAY_SECONDS + NIGHT_SECONDS);
    assert!(g.clock.is_night());
    assert_eq!(g.gate_here(), None, "어제 문은 없다");
    g.gathering.bag.has_antenna = true;
    assert!(g.use_antenna());
    assert!(g.gate_here().is_some());
}

// ---- 자리 ----

/// 문이 겹치면 안 되는 것들.
fn things_on(world: &World) -> Vec<Rect> {
    let house = Rect::new(ANTENNA_HOUSE_LEFT, 0.0, ANTENNA_HOUSE_RIGHT - ANTENNA_HOUSE_LEFT, GROUND_Y);
    let mut things: Vec<Rect> = world.monster_walls().chain(world.trees()).chain(world.workbench()).chain(world.cave_entrance()).collect();
    things.push(house);
    things
}

#[test]
fn gate_opens_next_to_the_player_anywhere_without_covering_things() {
    let (mut opened, mut on_the_spot) = (0, 0);
    for seed in 0..40 {
        let mut g = night_with_antenna(seed, 2);
        let things = things_on(&g.world);
        for step in 0..(MAP_WIDTH / 12.0) as usize {
            let x = step as f32 * 12.0;
            stand_at(&mut g, x);
            let body = g.player.rect();
            g.gathering.bag.has_antenna = true; // 앞자리에서 열며 사라졌다 (D140)
            assert!(g.use_antenna(), "시드 {seed} x {x}: 아무 데서나 열린다");
            let gate = g.gate_here().unwrap();
            opened += 1;
            assert_eq!(gate.opened_from_x, body.center().x);
            assert!((0.0..MAP_WIDTH).contains(&gate.rect.x));
            let away = shortest_dx(body.center().x, gate.rect.center().x).abs();
            assert!(away + GATE_WIDTH / 2.0 <= SCREEN_WIDTH / 2.0, "시드 {seed} x {x}: 화면 안에 다 보인다");
            if away < 1.0 {
                on_the_spot += 1;
                assert_eq!(gate.rect.y + gate.rect.h, body.y + body.h, "시드 {seed} x {x}: 발밑에 서서 묻히지 않는다");
            } else {
                assert_eq!(gate.rect.y + gate.rect.h, GROUND_Y, "땅 위에 선다");
                assert!(!really_overlaps(gate.rect, body), "시드 {seed} x {x}: 열리자마자 몸에 닿지 않는다");
                for thing in &things {
                    assert!(!really_overlaps(gate.rect, *thing), "시드 {seed} x {x}: {:?}가 {thing:?}에 겹친다", gate.rect);
                }
            }
            // 다음 밤으로: 문이 닫힌다
            g.clock.update(DAY_SECONDS + NIGHT_SECONDS);
        }
    }
    println!("연 자리 {opened}, 빈자리가 없어 쓴 자리에 연 것 {on_the_spot}");
    // 가까운 곳이 상자와 나무로 꽉 찬 자리가 열에 하나쯤 있다
    assert!(on_the_spot * 100 < opened * 15, "거의 늘 빈자리를 찾는다: {on_the_spot}/{opened}");
}

#[test]
fn gate_opens_right_beside_the_player_when_there_is_room_and_across_the_seam() {
    let mut g = night_with_antenna(1, 2);
    stand_at(&mut g, 1400.0);
    g.world.obstacles.clear();
    assert!(g.use_antenna());
    assert_eq!(g.gate_here().unwrap().rect.center().x, 1400.0 + GATE_DISTANCE, "오른쪽 바로 옆");

    let mut g = night_with_antenna(1, 2);
    g.world.obstacles.clear();
    stand_at(&mut g, MAP_WIDTH - 10.0);
    assert!(g.use_antenna());
    let center = g.gate_here().unwrap().rect.center().x;
    assert_eq!(shortest_dx(MAP_WIDTH - 10.0, center), GATE_DISTANCE, "맵 끝에서는 이음매 너머에 선다");
}

#[test]
fn gate_opens_on_the_spot_when_there_is_no_room() {
    let mut g = night_with_antenna(1, 2);
    g.world.obstacles = vec![Rect::new(0.0, GROUND_Y - 48.0, MAP_WIDTH / 2.0, 48.0)];
    stand_at(&mut g, 960.0);
    assert!(g.use_antenna());
    let gate = g.gate_here().unwrap().rect;
    assert_eq!((gate.center().x, gate.y + gate.h), (960.0, GROUND_Y - 48.0), "상자 위에 선 자리 그대로");
}

#[test]
fn gate_opened_under_a_branch_stands_on_the_ground_not_on_the_branch() {
    let mut g = night_with_antenna(1, 2);
    // 온 맵이 머리 위 나뭇가지로 덮였다고 친다
    g.world.obstacles = vec![Rect::new(0.0, GROUND_Y - 128.0, MAP_WIDTH / 2.0, 16.0)];
    g.player.pos.x = 960.0;
    assert!(g.use_antenna());
    let gate = g.gate_here().unwrap().rect;
    assert_eq!((gate.center().x, gate.y + gate.h), (960.0 + PLAYER_WIDTH / 2.0, GROUND_Y));
}

// ---- 걷기와 몬스터 ----

#[test]
fn gate_blocks_nothing_and_monsters_come_as_before() {
    let play = |open: bool| {
        let mut g = night_with_antenna(3, 2);
        stand_at(&mut g, 1400.0);
        assert_eq!(open && g.use_antenna(), open);
        let gate = g.gate_here();
        let mut seen = Vec::new();
        for _ in 0..1200 {
            seen.push(format!("{:?}{:?}", g.update(&PlayerInput { right: true, ..Default::default() }, FRAME), g.player.pos));
            assert_eq!(g.gate_here(), gate, "문은 부서지지 않는다");
        }
        seen
    };
    let with_gate = play(true);
    assert!(with_gate.iter().any(|line| line.contains("Appeared")), "몬스터가 나온다");
    assert!(with_gate == play(false), "문이 있어도 걷기와 몬스터가 똑같다");
}

// ---- `?qa` ----

#[test]
fn qa_goes_to_the_second_night_with_the_antenna_at_once() {
    // 1일째 낮, 1일째 밤, 2일째 낮, 2일째 밤, 3일째 낮
    let starts = [(1, false, 2), (1, true, 2), (2, false, 2), (2, true, 2), (3, false, 3)];
    for (day, night, wanted) in starts {
        for in_cave in [false, true] {
            let mut g = new_game(5);
            go_to(&mut g, day, night, 5.0);
            g.in_cave = in_cave;
            g.turn_on_antenna();
            assert!(g.go_to_gate_night_with_antenna());
            assert_eq!((g.clock.day_number(), g.clock.is_night()), (wanted, true), "{day}일째 밤 {night}에서");
            assert!(g.gathering.bag.has_antenna && !g.in_cave);
            assert_eq!(g.antenna_place(), None, "맵에 하나 더 남지 않는다");
            assert!(g.use_antenna());
        }
    }
    let mut g = new_game(5);
    g.combat.health.lose_from_quiz(1000);
    assert!(!g.go_to_gate_night_with_antenna(), "끝난 판에서는 아무 일도 없다");
    assert!(!g.gathering.bag.has_antenna);
}
