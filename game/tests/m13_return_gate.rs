//! M13 돌아가는 문 시험 (수산나, US-159): 60마리를 다 잡으면 열리고, 들어가면 원래 세상의 밤이 이어진다.

#[path = "../src/config.rs"]
#[allow(dead_code)]
mod config;
#[allow(dead_code)]
#[path = "../src/logic/mod.rs"]
mod logic;

use config::*;
use logic::character::CharacterKind;
use logic::combat::CombatEvent;
use logic::game::{Game, GameEvent, Usable};
use logic::gathering::Material;
use logic::mission::{MissionEvent, MissionKind};
use logic::monster::Zombie;
use logic::monster_world::{MonsterPlace, MonsterWorldEvent};
use logic::player::PlayerInput;
use logic::sound::{choose_track, MusicSituation, Track};
use logic::world::{really_overlaps, shortest_dx};
use macroquad::math::{vec2, Rect};

const FRAME: f32 = 1.0 / 60.0;
/// 문을 여는 자리. 터지는 시민과 미스에서 먼 곳이다.
const GATE_SPOT: f32 = 2200.0;

fn still() -> PlayerInput {
    PlayerInput::default()
}

fn stand_at(g: &mut Game, center_x: f32) {
    g.player.pos = vec2(center_x - PLAYER_WIDTH / 2.0, GROUND_Y - PLAYER_HEIGHT);
}

fn player_x(g: &Game) -> f32 {
    g.player.rect().center().x
}

/// `day`일째 밤, 해변 맵에 저승문을 열고 그 앞에 선 게임.
fn gate_opened(day: u32, missions: Vec<MissionKind>) -> Game {
    let mut g = Game::new(CharacterKind::Niro, 1);
    g.missions.turn_off_all();
    g.missions.turned_on = missions;
    g.world.obstacles.clear();
    g.gathering.bag.has_antenna = true;
    g.clock.update((day - 1) as f32 * (DAY_SECONDS + NIGHT_SECONDS) + DAY_SECONDS + 1.0);
    stand_at(&mut g, GATE_SPOT);
    g.update(&still(), FRAME);
    assert!(g.use_antenna());
    g
}

/// E 키나 폰 버튼을 한 번 눌렀다 뗀다.
fn press_use(g: &mut Game) -> Vec<GameEvent> {
    g.mine_held = false;
    let mut events = g.update(&still(), FRAME);
    g.mine_held = true;
    events.extend(g.update(&still(), FRAME));
    g.mine_held = false;
    events
}

fn go_in(g: &mut Game) {
    press_use(g);
    assert!(g.is_in_monster_world());
    g.take_monster_world_events();
}

fn arrived_on(day: u32) -> Game {
    let mut g = gate_opened(day, vec![]);
    go_in(&mut g);
    g
}

/// 60마리를 다 없앤 2일째 밤.
fn all_gone() -> Game {
    let mut g = arrived_on(2);
    assert!(g.defeat_all_dokkaebis());
    g
}

/// 돌아가는 문 앞으로 가서 누른다.
fn leave_by_gate(g: &mut Game) -> Vec<MonsterWorldEvent> {
    g.take_monster_world_events();
    let x = g.return_gate_here().expect("문이 열려 있다").door().center().x;
    stand_at(g, x);
    assert_eq!(g.usable_in_reach(), Some(Usable::ReturnGate));
    press_use(g);
    assert!(!g.is_in_monster_world());
    g.take_monster_world_events()
}

fn just_before_morning(g: &mut Game, seconds: f32) {
    let left = g.clock.seconds_left_in_phase();
    g.clock.update(left - seconds);
}

fn ore_total(g: &Game) -> u32 {
    Material::ALL.into_iter().map(|what| g.gathering.bag.count(what)).sum()
}

fn is_gate_event(event: &MonsterWorldEvent) -> bool {
    matches!(event, MonsterWorldEvent::ReturnGateOpened { .. })
}

// ---- 열리기 ----

#[test]
fn the_gate_opens_only_when_the_sixtieth_is_gone() {
    let mut g = arrived_on(2);
    // 가장 먼 것들이 앞 번호에 남지 않게 하나만 남기고, 때려서 없앤다
    g.combat.dokkaebis.list.truncate(1);
    g.combat.health.stay_safe_for(60.0);
    for _ in 0..60 {
        g.update(&still(), FRAME);
    }
    assert!(g.return_gate_here().is_none() && g.take_monster_world_events().is_empty(), "한 마리라도 있으면 안 열린다");
    let x = player_x(&g);
    g.combat.dokkaebis.list[0].pos.x = x + 40.0;
    g.combat.dokkaebis.list[0].hp = 1;
    g.update(&PlayerInput { attack_pressed: true, ..still() }, FRAME);
    let events = g.take_monster_world_events();
    let gate = g.return_gate_here().expect("바로 열린다");
    let at = g.player.rect().center();
    assert_eq!(events, vec![MonsterWorldEvent::AllDefeated { at }, MonsterWorldEvent::ReturnGateOpened { at: gate.rect.center() }]);
    let words: Vec<&str> = events.iter().flat_map(|e| e.texts().iter().copied()).collect();
    assert_eq!(words, ["도깨비를 모두 잡았어요! 광석이 쏟아져요!", "다이아레어라이트 갑옷을 얻었어요!", "돌아가는 문이 열렸어요!"]);
    assert_eq!((gate.rect.w, gate.rect.h, gate.rect.y + gate.rect.h), (GATE_WIDTH, GATE_HEIGHT, GROUND_Y), "저승문과 같은 문");
}

#[test]
fn a_cube_that_takes_the_last_ones_opens_the_gate_too() {
    let mut g = arrived_on(2);
    g.gathering.bag.cubes = 1;
    assert!(g.leave_only_one_dokkaebi());
    assert!(g.use_cube());
    assert!(g.return_gate_here().is_some());
    let events = g.take_monster_world_events();
    assert!(matches!(events[..], [MonsterWorldEvent::CubeUsed { .. }, MonsterWorldEvent::DokkaebiCaught { .. }, MonsterWorldEvent::AllDefeated { .. }, MonsterWorldEvent::ReturnGateOpened { .. }]), "{events:?}");
}

#[test]
fn the_gate_is_on_screen_and_covers_nothing_wherever_the_player_stands() {
    for seed in 0..40 {
        for spot in 0..(MONSTER_WORLD_WIDTH / 20.0) as usize {
            let mut g = Game::new(CharacterKind::Niro, seed);
            g.missions.turn_off_all();
            assert!(g.go_to_monster_world());
            stand_at(&mut g, MONSTER_WORLD_LEFT + spot as f32 * 20.0);
            assert!(g.defeat_all_dokkaebis());
            let gate = g.return_gate_here().unwrap().rect;
            let away = shortest_dx(player_x(&g), gate.center().x).abs();
            assert!(away + GATE_WIDTH / 2.0 <= SCREEN_WIDTH / 2.0, "시드 {seed} 자리 {spot}: {away} 떨어져 화면 밖");
            assert!(!really_overlaps(gate, g.player.rect()));
            assert_ne!(g.usable_in_reach(), Some(Usable::ReturnGate), "연달아 누르던 버튼으로 바로 들어가지 않는다");
            assert!(g.cubes_here().iter().all(|cube| !really_overlaps(gate, *cube)), "시드 {seed} 자리 {spot}: 문 {gate:?} 큐브 {:?}", g.cubes_here());
            for place in MonsterPlace::ALL {
                assert!(!really_overlaps(gate, place.sign()), "시드 {seed} 자리 {spot}: 이름표");
                let over = place.bridge().map(|b| Rect::new(b.x, 0.0, b.w, GROUND_Y));
                assert!(!over.is_some_and(|b| really_overlaps(gate, b)), "시드 {seed} 자리 {spot}: 다리");
            }
        }
    }
}

#[test]
fn touching_the_gate_does_not_go_in_but_pressing_does() {
    let mut g = all_gone();
    let door = g.return_gate_here().unwrap().door();
    stand_at(&mut g, door.center().x);
    for _ in 0..120 {
        g.update(&still(), FRAME);
    }
    assert!(g.is_in_monster_world());
    // 문에 닿기 전부터 누르고 있던 버튼도 안 된다
    stand_at(&mut g, door.center().x - 400.0);
    g.mine_held = true;
    for _ in 0..120 {
        g.update(&PlayerInput { right: true, ..still() }, FRAME);
    }
    assert_eq!(g.usable_in_reach(), Some(Usable::ReturnGate));
    assert!(g.is_in_monster_world());
    assert_eq!(Usable::ReturnGate.button_text(), "들어가기");
    press_use(&mut g);
    assert!(!g.is_in_monster_world());
}

#[test]
fn there_is_no_way_out_before_all_sixty_are_gone() {
    let mut g = arrived_on(2);
    g.combat.dokkaebis.list.truncate(1);
    for step in 0..(MONSTER_WORLD_WIDTH / 60.0) as usize {
        stand_at(&mut g, MONSTER_WORLD_LEFT + step as f32 * 60.0);
        g.combat.health.stay_safe_for(5.0);
        press_use(&mut g);
        assert!(g.is_in_monster_world());
    }
}

// ---- 나가기 ----

#[test]
fn the_same_night_goes_on_next_to_the_first_gate() {
    let mut g = gate_opened(2, vec![]);
    let gate = g.gate_here();
    g.combat.zombies.list = vec![Zombie::new(1900.0, GROUND_Y, false)];
    g.combat.health.lose_from_quiz(2);
    let hp = g.combat.health.hp();
    go_in(&mut g);
    let (day, nights, seconds) = (g.clock.day_number(), g.clock.nights_survived(), g.clock.seconds_left_in_phase());
    g.combat.health.stay_safe_for(60.0);
    for _ in 0..60 * 20 {
        g.update(&still(), FRAME);
    }
    assert!(g.defeat_all_dokkaebis());
    let frozen = g.combat.zombies.list[0].pos;
    let events = leave_by_gate(&mut g);
    let at = g.player.rect().center();
    assert_eq!(events.last(), Some(&MonsterWorldEvent::LeftByGate { at }));
    assert_eq!(events.last().unwrap().texts(), ["원래 세상으로 돌아왔어요!"]);
    assert!((player_x(&g) - GATE_SPOT).abs() < 0.1, "저승문을 연 자리: {}", player_x(&g));
    assert_eq!(g.gate_here(), gate, "저승문은 그대로 열려 있다");
    assert!(g.return_gate_here().is_none() && g.rain_ores_here().is_empty() && g.combat.dokkaebis.list.is_empty());
    // 시계는 거기서 흐른 만큼만 갔고, 아침 일은 하나도 없다
    let passed = seconds - g.clock.seconds_left_in_phase();
    assert!((passed - 20.0).abs() < 0.2, "{passed}초");
    assert!(g.clock.is_night());
    assert_eq!((g.clock.day_number(), g.clock.nights_survived(), g.combat.health.hp()), (day, nights, hp));
    assert_eq!(choose_track(&MusicSituation::from_game(&g)), Some(Track::Night));
    assert_eq!(g.time_scale(true), DEV_FAST_FORWARD_SCALE);
    // 멈춰 있던 몬스터가 그 자리에서 다시 움직인다
    assert_eq!(g.combat.zombies.list[0].pos, frozen);
    let mut appeared = false;
    for _ in 0..60 * 20 {
        g.combat.health.stay_safe_for(1.0);
        let events = g.update(&still(), FRAME);
        appeared |= events.iter().any(|e| matches!(e, GameEvent::Combat(CombatEvent::ZombieAppeared { .. } | CombatEvent::SkeletonAppeared { .. })));
        assert!(!events.iter().any(|e| matches!(e, GameEvent::Combat(CombatEvent::HealthRefilled))));
    }
    assert!(appeared, "밤 몬스터도 다시 나온다");
    assert!(g.combat.zombies.list.first().is_none_or(|z| z.pos != frozen));
}

#[test]
fn safe_for_two_seconds_after_coming_out() {
    let mut g = all_gone();
    leave_by_gate(&mut g);
    let mut safe_frames = 0;
    for _ in 0..600 {
        g.combat.zombies.list = vec![Zombie::new(g.player.pos.x, GROUND_Y, false)];
        let events = g.update(&still(), FRAME);
        if events.iter().any(|e| matches!(e, GameEvent::Combat(CombatEvent::PlayerHurt { .. }))) {
            break;
        }
        safe_frames += 1;
    }
    assert!((118..=122).contains(&safe_frames), "약 2초: {safe_frames}프레임");
}

#[test]
fn a_blocked_return_spot_moves_to_free_ground() {
    let mut g = gate_opened(2, vec![]);
    go_in(&mut g);
    let box_there = Rect::new(GATE_SPOT - 32.0, GROUND_Y - 64.0, 64.0, 64.0);
    g.world.obstacles = vec![box_there];
    g.defeat_all_dokkaebis();
    leave_by_gate(&mut g);
    assert!(!really_overlaps(g.player.rect(), box_there));
    assert!((player_x(&g) - GATE_SPOT).abs() < 100.0);
}

#[test]
fn ores_left_in_the_air_or_on_the_ground_come_into_the_bag() {
    for seconds in [0.0, 1.5, 10.0] {
        let mut g = all_gone();
        g.gathering.bag.cubes = 2;
        g.gathering.bag.caught_dokkaebis = 40;
        let coins = g.wallet.coins();
        for _ in 0..(seconds / FRAME) as usize {
            g.update(&still(), FRAME);
        }
        let events = leave_by_gate(&mut g);
        for ore in Material::ALL {
            assert_eq!(g.gathering.bag.count(ore), if ore == Material::Wood { 0 } else { 3 }, "{seconds}초 {ore:?}");
        }
        let count = events.iter().find_map(|e| if let MonsterWorldEvent::LeftOresPutInBag { count } = e { Some(*count) } else { None });
        let picked = events.iter().filter(|e| matches!(e, MonsterWorldEvent::OrePicked { .. })).count() as u32;
        assert!(count.unwrap() + picked <= 21);
        assert_eq!((g.gathering.bag.cubes, g.gathering.bag.caught_dokkaebis, g.gathering.bag.dia_rarelite_armors, g.wallet.coins()), (2, 40, 1, coins));
    }
}

#[test]
fn the_morning_after_leaving_is_a_usual_morning() {
    let mut g = all_gone();
    leave_by_gate(&mut g);
    g.combat.health.lose_from_quiz(1);
    just_before_morning(&mut g, FRAME / 2.0);
    let events = g.update(&still(), FRAME);
    assert!(events.contains(&GameEvent::DayStarted { day_number: 3 }));
    assert!(events.contains(&GameEvent::Combat(CombatEvent::HealthRefilled)));
    assert_eq!(g.clock.nights_survived(), 2, "하나만 는다");
    assert!(g.take_monster_world_events().is_empty(), "꼬끼오 글은 없다");
    assert!(g.gate_here().is_none());
}

#[test]
fn an_unfinished_mission_costs_nothing_after_leaving_by_the_gate() {
    for kind in MissionKind::NIGHT_KINDS {
        let mut g = gate_opened(2, vec![kind]);
        assert_eq!(g.mission_now().map(|m| m.kind), Some(kind));
        go_in(&mut g);
        g.defeat_all_dokkaebis();
        leave_by_gate(&mut g);
        assert_eq!(g.mission_now().map(|m| m.kind), Some(kind), "미션은 이어진다");
        let hp = g.combat.health.hp();
        g.combat.health.lose_from_quiz(hp - 1);
        g.take_mission_events();
        just_before_morning(&mut g, 0.01);
        g.update(&still(), FRAME);
        assert!(!g.is_over(), "{kind:?}: 체력 1이어도 안 쓰러진다");
        assert!(g.take_mission_events().is_empty());
        // 안 간 다음 밤은 전과 같다
        g.clock.update(DAY_SECONDS);
        g.update(&still(), FRAME);
        let hp = g.combat.health.hp();
        g.combat.health.lose_from_quiz(hp - 1);
        g.take_mission_events();
        just_before_morning(&mut g, 0.01);
        g.update(&still(), FRAME);
        assert!(g.is_over(), "{kind:?}");
        assert_eq!(g.take_mission_events(), vec![MissionEvent::Failed { kind }]);
    }
}

#[test]
fn leaving_on_the_seventh_night_clears_the_game_in_the_morning() {
    let mut g = arrived_on(DAYS_TO_CLEAR);
    g.defeat_all_dokkaebis();
    leave_by_gate(&mut g);
    assert!(!g.is_cleared(), "아직 밤이다");
    just_before_morning(&mut g, 0.2);
    let mut cleared = 0;
    for _ in 0..60 {
        cleared += g.update(&still(), FRAME).iter().filter(|e| matches!(e, GameEvent::GameCleared)).count();
    }
    assert_eq!(cleared, 1);
    assert_eq!(g.clock.nights_survived(), DAYS_TO_CLEAR);
    assert!(g.is_cleared() && g.take_monster_world_events().is_empty());
}

#[test]
fn pressing_on_the_very_frame_of_six_comes_back_once_and_uses_nothing_on_the_map() {
    // 돌아온 자리 바로 앞이 나무, 집 문, 동굴 입구여도 그 누름으로 쓰이지 않는다
    for spot in [GATE_SPOT, TREE_XS[0], HOUSE_DOOR_X, CAVE_ENTRANCE_X] {
        let mut g = Game::new(CharacterKind::Niro, 1);
        g.missions.turn_off_all();
        g.world.obstacles.clear();
        stand_at(&mut g, spot);
        assert!(g.go_to_monster_world() && g.defeat_all_dokkaebis());
        let x = g.return_gate_here().unwrap().door().center().x;
        stand_at(&mut g, x);
        g.update(&still(), FRAME);
        g.take_monster_world_events();
        just_before_morning(&mut g, FRAME / 2.0);
        g.mine_held = true;
        g.update(&still(), FRAME);
        let back: Vec<_> = g.take_monster_world_events().into_iter().filter(|e| matches!(e, MonsterWorldEvent::Returned { .. } | MonsterWorldEvent::LeftByGate { .. })).collect();
        assert!(matches!(back[..], [MonsterWorldEvent::Returned { .. }]), "아침이 이긴다: {back:?}");
        for _ in 0..60 * 5 {
            g.update(&still(), FRAME);
        }
        assert!(!g.is_in_monster_world() && !g.in_cave && !g.shop.is_open() && !g.crafting.is_open(), "{spot}");
        assert_eq!((g.gathering.bag.count(Material::Wood), ore_total(&g)), (0, 21), "{spot}");
    }
}

#[test]
fn leaving_one_frame_before_six_is_not_a_second_return() {
    let mut g = all_gone();
    let x = g.return_gate_here().unwrap().door().center().x;
    stand_at(&mut g, x);
    g.update(&still(), FRAME);
    g.take_monster_world_events();
    just_before_morning(&mut g, FRAME * 1.5);
    g.mine_held = true;
    g.update(&still(), FRAME);
    assert!(matches!(g.take_monster_world_events().last(), Some(MonsterWorldEvent::LeftByGate { .. })));
    for _ in 0..30 {
        g.update(&still(), FRAME);
    }
    assert!(!g.clock.is_night() && !g.is_in_monster_world());
    assert!(g.take_monster_world_events().is_empty());
    assert_eq!(ore_total(&g), 21);
}

#[test]
fn staying_until_the_morning_is_as_before() {
    let mut g = all_gone();
    for _ in 0..60 * 5 {
        g.update(&still(), FRAME);
    }
    g.take_monster_world_events();
    just_before_morning(&mut g, 0.01);
    g.update(&still(), FRAME);
    let events = g.take_monster_world_events();
    assert!(matches!(events[..], [MonsterWorldEvent::LeftOresPutInBag { .. }, MonsterWorldEvent::Returned { .. }]), "{events:?}");
    assert!(g.return_gate_here().is_none());
}

#[test]
fn the_last_one_gone_at_six_does_not_say_a_gate_opened() {
    let mut g = arrived_on(2);
    assert!(g.leave_only_one_dokkaebi());
    g.gathering.bag.syringe_guns = 1;
    let x = player_x(&g);
    g.combat.dokkaebis.list[0].pos.x = x + 100.0;
    assert!(g.fire_syringe_gun());
    just_before_morning(&mut g, 0.01);
    g.update(&still(), FRAME);
    let events = g.take_monster_world_events();
    assert!(matches!(events[..], [MonsterWorldEvent::AllDefeated { .. }, MonsterWorldEvent::LeftOresPutInBag { .. }, MonsterWorldEvent::Returned { .. }]), "{events:?}");
    // 그 상은 어젯밤 것이다. 오늘 밤에는 다시 60마리가 있다
    g.clock.update(DAY_SECONDS);
    g.update(&still(), FRAME);
    g.gathering.bag.has_antenna = true; // 아침에 생긴 새 안테나를 주웠다 (D140)
    assert!(g.use_antenna());
    go_in(&mut g);
    assert_eq!(g.combat.dokkaebis.list.len(), 60);
}

// ---- 다시 들어가기 ----

#[test]
fn going_in_again_the_same_night_finds_nothing_but_the_way_out() {
    let mut g = all_gone();
    leave_by_gate(&mut g);
    let (ores, armors) = (ore_total(&g), g.gathering.bag.dia_rarelite_armors);
    for _ in 0..3 {
        press_use(&mut g);
        assert!(g.is_in_monster_world());
        let events = g.take_monster_world_events();
        assert!(matches!(events[..], [MonsterWorldEvent::Arrived { .. }, MonsterWorldEvent::PlaceEntered { .. }]), "{events:?}");
        for _ in 0..60 * 10 {
            g.update(&still(), FRAME);
        }
        assert!(g.combat.dokkaebis.list.is_empty() && g.cubes_here().is_empty() && g.rain_ores_here().is_empty());
        assert!(g.take_monster_world_events().is_empty(), "상도 문 소식도 다시 없다");
        assert!(!g.defeat_all_dokkaebis());
        let gate = g.return_gate_here().expect("돌아가는 문").rect;
        let away = shortest_dx(MONSTER_WORLD_ARRIVAL_X, gate.center().x).abs();
        assert!(away + GATE_WIDTH / 2.0 <= SCREEN_WIDTH / 2.0, "도착 자리 가까이: {away}");
        assert_ne!(g.usable_in_reach(), Some(Usable::ReturnGate));
        leave_by_gate(&mut g);
        assert_eq!((ore_total(&g), g.gathering.bag.dia_rarelite_armors), (ores, armors));
    }
}

#[test]
fn the_next_night_starts_all_over() {
    let mut g = all_gone();
    leave_by_gate(&mut g);
    just_before_morning(&mut g, 0.01);
    g.update(&still(), FRAME);
    g.clock.update(DAY_SECONDS);
    g.update(&still(), FRAME);
    stand_at(&mut g, GATE_SPOT);
    g.gathering.bag.has_antenna = true; // 아침에 생긴 새 안테나를 주웠다 (D140)
    assert!(g.use_antenna(), "{:?}", g.why_cant_open_gate());
    go_in(&mut g);
    assert_eq!((g.combat.dokkaebis.list.len(), g.cubes_here().len()), (60, 3));
    assert!(g.return_gate_here().is_none());
    g.defeat_all_dokkaebis();
    assert_eq!(g.take_monster_world_events().iter().filter(|e| is_gate_event(e)).count(), 1);
    assert_eq!(g.gathering.bag.dia_rarelite_armors, 2);
    leave_by_gate(&mut g);
    assert_eq!(ore_total(&g), 42);
}

// ---- `?qa` ----

#[test]
fn qa_defeats_all_only_when_there_are_some() {
    let mut g = Game::new(CharacterKind::Niro, 1);
    assert!(!g.defeat_all_dokkaebis(), "해변에서는 안 된다");
    let mut g = arrived_on(2);
    let (coins, score) = (g.wallet.coins(), g.score());
    assert!(g.defeat_all_dokkaebis());
    assert_eq!((g.rain_ores_here().len(), g.gathering.bag.dia_rarelite_armors), (21, 1));
    assert_eq!((g.wallet.coins(), g.score(), g.gathering.bag.caught_dokkaebis), (coins, score, 0), "잡은 것도 쓰러뜨린 것도 아니다");
    assert!(!g.defeat_all_dokkaebis());
    let mut down = arrived_on(2);
    down.combat.health.lose_from_quiz(1000);
    assert!(!down.defeat_all_dokkaebis());
}
