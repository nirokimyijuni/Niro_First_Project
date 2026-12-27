//! M13 몬스터 세계 시험 (수산나): 도깨비 간격 (BUG-043, D142), 들어가기와 60마리 (US-153), 아침에 돌아오기 (US-157).

#[path = "../src/config.rs"]
mod config;
#[allow(dead_code)]
#[path = "../src/logic/mod.rs"]
mod logic;

use config::*;
use logic::character::CharacterKind;
use logic::combat::CombatEvent;
use logic::dokkaebi::DokkaebiState;
use logic::game::{Game, GameEvent, GatherEvent, ItemEvent, Usable};
use logic::mission::{MissionEvent, MissionKind};
use logic::monster::{monster_hp_on_day, SeededRandom, Zombie};
use logic::monster_world::{dokkaebi_spots, free_spot_to_return, MonsterPlace, MonsterWorldEvent};
use logic::player::{Facing, PlayerInput};
use logic::shop::Potion;
use logic::sound::{choose_track, MusicSituation, Track};
use logic::weapon::Weapon;
use logic::world::{really_overlaps, shortest_dx, World};
use macroquad::math::Rect;

const FRAME: f32 = 1.0 / 60.0;

fn new_game(seed: u32) -> Game {
    let mut g = Game::new(CharacterKind::Niro, seed);
    g.missions.turn_off_all();
    g
}

/// 가장 가까운 두 도깨비의 몸 가운데 거리.
fn smallest_gap(g: &Game) -> f32 {
    let centers: Vec<f32> = g.combat.dokkaebis.list.iter().map(|d| d.rect().center().x).collect();
    let mut smallest = f32::MAX;
    for (i, a) in centers.iter().enumerate() {
        for b in &centers[i + 1..] {
            smallest = smallest.min(shortest_dx(*a, *b).abs());
        }
    }
    smallest
}

// ---- 도깨비 간격 (BUG-043, D142) ----

#[test]
fn four_dokkaebis_called_at_once_never_look_like_one() {
    // 바로 한꺼번에, 그리고 엘리가 재현한 것처럼 0.4초 간격으로
    for frames_between in [0, 24] {
        let mut g = new_game(3);
        g.world.obstacles.clear();
        for _ in 0..4 {
            assert!(g.spawn_dokkaebi_near_player().is_some());
            assert!(smallest_gap(&g) >= 20.0, "나오자마자 {}", smallest_gap(&g));
            for _ in 0..frames_between {
                g.update(&PlayerInput::default(), FRAME);
            }
        }
        for frame in 0..60 * 15 {
            g.update(&PlayerInput::default(), FRAME);
            assert_eq!(g.combat.dokkaebis.list.len(), 4);
            assert!(smallest_gap(&g) >= 20.0, "{frame}프레임: {}", smallest_gap(&g));
        }
        assert!(smallest_gap(&g) < DOKKAEBI_WIDTH / 2.0, "모이면 서로 겹쳐 선다 (D142): {}", smallest_gap(&g));
    }
}

#[test]
fn dokkaebis_stopped_by_a_box_do_not_pile_up() {
    let mut g = new_game(3);
    let x = g.player.rect().center().x;
    // 도깨비가 나오는 자리(220픽셀 앞)와 주인공 사이를 상자로 막는다
    g.world.obstacles = vec![Rect::new(x + 100.0, GROUND_Y - 48.0, 48.0, 48.0)];
    for _ in 0..4 {
        assert!(g.spawn_dokkaebi_near_player().is_some());
    }
    for _ in 0..60 * 15 {
        g.update(&PlayerInput::default(), FRAME);
        assert!(smallest_gap(&g) >= 20.0, "{}", smallest_gap(&g));
    }
}

// ---- 들어가기 (US-153) ----

/// 문을 여는 자리 (몸 가운데 x). 터지는 시민과 미스에서 먼 곳이다.
const GATE_SPOT: f32 = 2200.0;

/// `day`일째 밤에 저승문을 막 연 게임. 상자는 없다.
fn gate_opened(seed: u32, day: u32) -> Game {
    gate_opened_with_missions(seed, day, vec![])
}

fn gate_opened_with_missions(seed: u32, day: u32, missions: Vec<MissionKind>) -> Game {
    let mut g = new_game(seed);
    g.missions.turned_on = missions;
    g.world.obstacles.clear();
    g.gathering.bag.has_antenna = true;
    g.clock.update((day - 1) as f32 * (DAY_SECONDS + NIGHT_SECONDS) + DAY_SECONDS + 1.0);
    stand_at(&mut g, GATE_SPOT);
    g.update(&still(), FRAME);
    assert!(g.use_antenna());
    g.take_gather_events();
    g
}

fn stand_at(g: &mut Game, center_x: f32) {
    let ground_y = g.world.ground_y;
    g.player.pos = macroquad::math::vec2(center_x - PLAYER_WIDTH / 2.0, ground_y - PLAYER_HEIGHT);
}

fn still() -> PlayerInput {
    PlayerInput::default()
}

fn attack() -> PlayerInput {
    PlayerInput { attack_pressed: true, ..still() }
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

/// `day`일째 밤 몬스터 세계에 막 도착한 게임.
fn arrived(seed: u32, day: u32) -> Game {
    let mut g = gate_opened(seed, day);
    press_use(&mut g);
    assert!(g.is_in_monster_world());
    g.take_monster_world_events();
    g
}

fn player_x(g: &Game) -> f32 {
    g.player.rect().center().x
}

/// 06:00까지 `seconds`초 남긴다.
fn just_before_morning(g: &mut Game, seconds: f32) {
    let left = g.clock.seconds_left_in_phase();
    g.clock.update(left - seconds);
}

#[test]
fn pressing_at_the_open_gate_goes_in_but_touching_does_not() {
    let mut g = gate_opened(1, 2);
    let gate = g.gate_here().unwrap();
    assert_eq!(gate.door().center().x, gate.rect.center().x, "그림의 입구 가운데가 문 가운데다");
    assert_eq!(gate.door().y + gate.door().h, gate.rect.y + gate.rect.h);
    assert_eq!((gate.door().w, gate.door().h), (89.0, 78.0));
    // 문 한가운데를 지나 걸어 다녀도 들어가지 않는다
    stand_at(&mut g, gate.door().center().x);
    for _ in 0..120 {
        g.update(&still(), FRAME);
    }
    assert!(really_overlaps(g.player.rect(), gate.door()));
    assert!(!g.is_in_monster_world() && g.take_monster_world_events().is_empty());
    assert_eq!(g.usable_in_reach(), Some(Usable::Gate));
    assert_eq!(Usable::Gate.button_text(), "들어가기");

    press_use(&mut g);
    assert!(g.is_in_monster_world());
    let arrived = g.take_monster_world_events();
    let at = g.player.rect().center();
    assert_eq!(arrived, vec![MonsterWorldEvent::Arrived { at }, MonsterWorldEvent::PlaceEntered { place: MonsterPlace::Mountain, at }]);
    assert_eq!(arrived[0].texts(), ["몬스터 세계에 왔어요!"]);
    assert_eq!(player_x(&g), MONSTER_WORLD_ARRIVAL_X);
    assert_eq!(g.place_name(), "도깨비산");
}

#[test]
fn no_open_gate_no_way_in() {
    // 문을 열기 전, 그리고 문에서 먼 곳
    let mut g = gate_opened(1, 2);
    stand_at(&mut g, 700.0);
    press_use(&mut g);
    assert!(!g.is_in_monster_world(), "멀면 안 들어간다");
    // 안테나를 써서 문을 열지 않으면 온 맵을 다니며 눌러도 들어갈 수 없다 (D136: 일반 플레이라 다니다 안테나를 주울 수는 있다)
    let mut g = new_game(1);
    g.clock.update(DAY_SECONDS + NIGHT_SECONDS + DAY_SECONDS + 1.0);
    for step in 0..(MAP_WIDTH / 40.0) as usize {
        stand_at(&mut g, step as f32 * 40.0);
        assert_ne!(g.usable_in_reach(), Some(Usable::Gate));
        g.combat.health.stay_safe_for(5.0);
        press_use(&mut g);
        g.close_shop();
        g.crafting.close();
        assert!(!g.is_in_monster_world());
    }
}

#[test]
fn between_cave_and_gate_only_the_nearer_one_is_picked() {
    // 동굴 입구 바로 옆에 문을 연다
    let mut g = new_game(1);
    g.world.obstacles.clear();
    g.gathering.bag.has_antenna = true;
    g.clock.update(DAY_SECONDS + NIGHT_SECONDS + DAY_SECONDS + 1.0);
    stand_at(&mut g, CAVE_ENTRANCE_X + 60.0);
    assert!(g.use_antenna());
    let gate_x = g.gate_here().unwrap().door().center().x;
    let mut seen = (0, 0);
    for x in (CAVE_ENTRANCE_X as i32 - 40)..(gate_x as i32 + 40) {
        stand_at(&mut g, x as f32);
        let (to_cave, to_gate) = ((x as f32 - CAVE_ENTRANCE_X).abs(), (x as f32 - gate_x).abs());
        if to_cave == to_gate {
            continue;
        }
        let nearer = if to_gate < to_cave { Usable::Gate } else { Usable::CaveEntrance };
        assert_eq!(g.usable_in_reach(), Some(nearer), "x {x}");
        if nearer == Usable::Gate { seen.0 += 1 } else { seen.1 += 1 }
    }
    assert!(seen.0 > 20 && seen.1 > 20, "{seen:?}");
}

#[test]
fn everything_carried_is_the_same_after_arriving_and_after_coming_back() {
    let mut g = gate_opened(1, 2);
    g.wallet.add(37);
    g.weapons.add_bought(Weapon::Axe);
    g.shop.add_potion(Potion::Health);
    g.gathering.bag.syringe_guns = 2;
    g.combat.health.lose_from_quiz(1);
    let carried = |g: &Game| {
        (g.wallet.coins(), g.weapons.owned(), g.weapons.held(), g.shop.potions(Potion::Health), g.gathering.bag.syringe_guns, g.gathering.bag.has_antenna)
    };
    let (before, hp) = (carried(&g), g.combat.health.hp());
    press_use(&mut g);
    assert!(g.is_in_monster_world());
    assert_eq!((carried(&g), g.combat.health.hp()), (before.clone(), hp));
    just_before_morning(&mut g, 0.5);
    g.update(&still(), 1.0);
    assert!(!g.is_in_monster_world());
    assert_eq!(carried(&g), before);
    assert_eq!(g.combat.health.hp(), g.combat.health.max_hp(), "아침이라 체력이 찬다");
}

// ---- 몬스터 세계의 땅과 도깨비 60마리 ----

#[test]
fn sixty_dokkaebis_stand_apart_and_far_from_the_arrival_spot() {
    for day in [2, 5] {
        let g = arrived(1, day);
        let list = &g.combat.dokkaebis.list;
        assert_eq!(list.len(), 60);
        assert!(smallest_gap(&g) > 60.0, "{}", smallest_gap(&g));
        for d in list {
            let away = shortest_dx(MONSTER_WORLD_ARRIVAL_X, d.rect().center().x).abs() - DOKKAEBI_WIDTH / 2.0;
            assert!(away >= 159.0, "도착하고 한 프레임 뒤에도 비어 있다: {away}");
            assert_eq!(d.hp, monster_hp_on_day(DOKKAEBI_HP, day), "{day}일째 체력");
        }
    }
    let spots = dokkaebi_spots();
    assert!(spots.iter().all(|x| shortest_dx(MONSTER_WORLD_ARRIVAL_X, *x).abs() >= 160.0 + DOKKAEBI_WIDTH / 2.0 - 0.01));
    assert!(World::monster_world().width > 3600.0);
}

#[test]
fn the_ground_goes_around_and_has_nothing_from_the_map() {
    let world = World::monster_world();
    assert!(world.obstacles.is_empty() && !world.is_long_map());
    assert!(world.trees().is_empty() && world.hole().is_none() && world.cave_entrance().is_none());
    assert!(world.workbench().is_none() && world.house_door().is_none());
    let end = MONSTER_WORLD_LEFT + MONSTER_WORLD_WIDTH;
    assert_eq!(shortest_dx(end - 10.0, MONSTER_WORLD_LEFT + 10.0), 20.0, "이음매 너머가 가깝다");
    assert!(shortest_dx(700.0, MONSTER_WORLD_LEFT + 700.0) > 10_000.0, "두 세계의 것은 서로 닿지 않는다");

    // 한쪽으로 계속 걸으면 막히지 않고 한 바퀴 돈다
    let mut g = arrived(1, 2);
    g.combat.dokkaebis.list.clear();
    let frames = (MONSTER_WORLD_WIDTH / PLAYER_WALK_SPEED * 60.0) as usize;
    let mut walked = 0.0;
    for _ in 0..frames {
        let before = player_x(&g);
        g.update(&PlayerInput { right: true, ..still() }, FRAME);
        walked += shortest_dx(before, player_x(&g));
        assert!(g.player.pos.x >= MONSTER_WORLD_LEFT && g.player.pos.x < end);
        let usable = g.usable_in_reach();
        assert!(matches!(usable, None | Some(Usable::Cube(_) | Usable::ReturnGate | Usable::DokkaebiShopDoor)), "큐브(US-155), 돌아가는 문(US-159), 도깨비 상점 문(US-160) 말고는 쓸 것이 없다: {usable:?}");
    }
    assert!((walked - MONSTER_WORLD_WIDTH).abs() < 20.0, "{walked}");
}

#[test]
fn the_crowd_keeps_its_gap_and_at_most_four_clubs_are_up() {
    let mut most_clubs = 0;
    let mut ever_waited = false;
    for seed in 0..4 {
        let mut g = arrived(seed, 2);
        let mut random = SeededRandom::new(seed + 100);
        let mut input = still();
        // 뛰어다니고 멈추고 점프하며 60초. 갑옷처럼 다치지 않게 해서 끝까지 본다.
        for frame in 0..60 * 60 {
            if frame % 40 == 0 {
                let pick = random.next_unit();
                input = PlayerInput { right: pick < 0.3, left: pick > 0.7, ..still() };
            }
            input.jump_pressed = random.next_unit() < 0.03;
            g.combat.health.stay_safe_for(1.0);
            g.update(&input, FRAME);
            assert_eq!(g.combat.dokkaebis.list.len(), 60);
            let clubs = g.combat.dokkaebis.list.iter().filter(|d| d.state == DokkaebiState::RaisingClub).count();
            most_clubs = most_clubs.max(clubs);
            ever_waited |= g.combat.dokkaebis.list.iter().any(|d| d.is_waiting);
            assert!(clubs <= 4, "시드 {seed} {frame}프레임: 방망이 {clubs}개");
            assert!(smallest_gap(&g) >= 20.0, "시드 {seed} {frame}프레임: {}", smallest_gap(&g));
        }
    }
    println!("가장 많이 든 방망이 {most_clubs}");
    assert!(most_clubs >= 2 && ever_waited);
}

/// 겹쳐 서도 떨지 않는다 (D142): 가만히 서 있는 주인공에게 60마리가 모이는 동안, 걷던 쪽을 바로 뒤집는 도깨비가 없고 끝내 모두 다가와 있다.
#[test]
fn the_crowd_comes_close_without_shaking() {
    let mut g = arrived(1, 2);
    let x_of = |g: &Game| -> Vec<f32> { g.combat.dokkaebis.list.iter().map(|d| d.pos.x).collect() };
    let (mut before, mut last_move) = (x_of(&g), vec![(0.0_f32, 0); 60]);
    let mut turns = 0;
    for frame in 0..60 * 150 {
        g.combat.health.stay_safe_for(1.0);
        g.update(&still(), FRAME);
        let now = x_of(&g);
        for i in 0..60 {
            let moved = shortest_dx(before[i], now[i]);
            if moved.abs() > 0.05 {
                if moved * last_move[i].0 < 0.0 && frame - last_move[i].1 < 30 {
                    turns += 1;
                }
                last_move[i] = (moved, frame);
            }
        }
        before = now;
    }
    let farthest = g.combat.dokkaebis.list.iter().map(|d| shortest_dx(player_x(&g), d.rect().center().x).abs()).fold(0.0, f32::max);
    println!("0.5초 안에 뒤집은 수 {turns}, 가장 먼 도깨비 {farthest}");
    assert_eq!(turns, 0);
    assert!(farthest < 900.0, "멈춰 버린 도깨비가 있다: {farthest}");
}

#[test]
fn only_four_clubs_go_up_even_when_a_heap_surrounds_the_player() {
    let mut g = arrived(1, 2);
    // 간격 규칙과 따로 보려고, 여섯 마리를 주인공 둘레에 억지로 겹쳐 세우고 간격 때문에 물러나기 전에 본다
    let x = player_x(&g);
    g.combat.dokkaebis.list.truncate(6);
    for (i, d) in g.combat.dokkaebis.list.iter_mut().enumerate() {
        d.pos.x = x - DOKKAEBI_WIDTH / 2.0 + (i as f32 - 2.5) * 10.0;
    }
    for _ in 0..60 * 20 {
        g.combat.health.stay_safe_for(1.0);
        g.update(&still(), FRAME);
        assert!(g.combat.dokkaebis.clubs_up() <= 4);
    }
    assert!(smallest_gap(&g) >= 20.0, "겹쳐 있던 도깨비들이 떨어졌다: {}", smallest_gap(&g));
}

#[test]
fn all_defeated_is_told_once_and_nobody_comes_back_that_night() {
    let mut g = arrived(1, 2);
    g.combat.dokkaebis.list.truncate(1);
    let x = player_x(&g);
    g.combat.dokkaebis.list[0].pos.x = x + 40.0;
    g.combat.dokkaebis.list[0].hp = 1;
    g.combat.health.stay_safe_for(5.0);
    let coins = g.wallet.coins();
    g.update(&attack(), FRAME);
    assert!(g.combat.dokkaebis.list.is_empty());
    assert_eq!(g.wallet.coins(), coins + DOKKAEBI_COIN_DROP);
    let told = g.take_monster_world_events();
    let gate = g.return_gate_here().expect("돌아가는 문 (US-159)").rect.center();
    assert_eq!(told, vec![MonsterWorldEvent::AllDefeated { at: g.player.rect().center() }, MonsterWorldEvent::ReturnGateOpened { at: gate }]);
    assert_eq!(told[0].texts(), ["도깨비를 모두 잡았어요! 광석이 쏟아져요!", "다이아레어라이트 갑옷을 얻었어요!"]);
    for _ in 0..60 * 30 {
        g.update(&attack(), FRAME);
        assert!(g.combat.dokkaebis.list.is_empty(), "그 밤에는 다시 안 나온다");
    }
    let later = g.take_monster_world_events();
    assert!(later.iter().all(|e| matches!(e, MonsterWorldEvent::OrePicked { .. })), "한 번만 알린다. 뒤에는 광석 줍기(US-158)뿐이다: {later:?}");
    assert!(g.is_in_monster_world(), "아침까지 있는다");
    // 다음 밤에 들어가면 다시 60마리이고, 또 알릴 수 있다
    just_before_morning(&mut g, 0.1);
    g.update(&still(), 0.2);
    g.clock.update(DAY_SECONDS);
    g.update(&still(), FRAME);
    g.gathering.bag.has_antenna = true; // 아침에 생긴 새 안테나를 주웠다 (D140)
    assert!(g.use_antenna(), "{:?}", g.why_cant_open_gate());
    press_use(&mut g);
    assert!(g.is_in_monster_world());
    assert_eq!(g.combat.dokkaebis.list.len(), 60);
    assert_eq!(g.combat.dokkaebis.list[0].hp, monster_hp_on_day(DOKKAEBI_HP, 3));
}

#[test]
fn a_whole_night_of_fighting_can_defeat_all_sixty() {
    let mut g = arrived(2, 2);
    g.weapons.add_bought(Weapon::Gun);
    g.weapons.hold(Weapon::Gun);
    let mut told = 0;
    for frame in 0..60 * 550 {
        g.combat.health.stay_safe_for(1.0);
        let nearest = g.combat.dokkaebis.list.iter().map(|d| shortest_dx(player_x(&g), d.rect().center().x)).min_by(|a, b| a.abs().total_cmp(&b.abs()));
        let Some(dx) = nearest else { break };
        g.player.facing = if dx < 0.0 { Facing::Left } else { Facing::Right };
        g.update(&PlayerInput { attack_pressed: frame % 15 == 0, ..still() }, FRAME);
        told += g.take_monster_world_events().iter().filter(|e| matches!(e, MonsterWorldEvent::AllDefeated { .. })).count();
    }
    assert!(g.combat.dokkaebis.list.is_empty());
    assert_eq!(told, 1);
    assert_eq!(g.combat.monsters_given_experience, 60);
}

// ---- 무기와 가방 물건 ----

#[test]
fn every_weapon_hits_dokkaebis_there() {
    for weapon in Weapon::ORDER {
        let mut g = arrived(1, 2);
        if !g.weapons.has(weapon) {
            g.weapons.add_bought(weapon);
        }
        g.weapons.hold(weapon);
        let x = player_x(&g);
        g.combat.dokkaebis.list.truncate(1);
        g.combat.dokkaebis.list[0].pos.x = x + PLAYER_WIDTH / 2.0 + g.attack_reach() - 5.0;
        g.combat.dokkaebis.list[0].hp = 9;
        let events = g.update(&attack(), FRAME);
        assert!(events.iter().any(|e| matches!(e, GameEvent::Combat(CombatEvent::DokkaebiHit { .. } | CombatEvent::DokkaebiDefeated { .. }))), "{weapon:?}");
    }
}

#[test]
fn slam_syringe_gun_and_potions_work_there() {
    // 주사기총: 화면 안 도깨비만 쓰러진다
    let mut g = arrived(1, 2);
    g.gathering.bag.syringe_guns = 1;
    let on_screen = g.combat.count_monsters_on_screen(g.camera_left());
    assert!((1..60).contains(&on_screen), "{on_screen}");
    assert!(g.fire_syringe_gun());
    assert_eq!(g.combat.dokkaebis.list.len(), 60 - on_screen);
    assert_eq!(g.gathering.bag.syringe_guns, 0);

    // 쿵: 바닷가가 아니어도 어디서나 된다
    let mut g = arrived(1, 2);
    assert_eq!(g.slam_power_here(), None, "힘이 없으면 안 된다");
    g.gathering.bag.has_diamond_pickaxe = true;
    assert!(g.slam_power_here().is_some());
    press_use(&mut g);
    assert!(g.take_item_events().iter().any(|e| matches!(e, ItemEvent::Slammed { monsters, .. } if *monsters as usize == on_screen)));
    assert_eq!(g.combat.dokkaebis.list.len(), 60 - on_screen);

    // 체력 포션과 독약 포션
    let mut g = arrived(1, 2);
    g.shop.add_potion(Potion::Health);
    g.shop.add_potion(Potion::Poison);
    g.combat.health.lose_from_quiz(1);
    assert!(g.use_potion(Potion::Health));
    let x = player_x(&g);
    g.combat.dokkaebis.list.truncate(2);
    g.combat.dokkaebis.list[0].pos.x = x + 100.0;
    g.combat.dokkaebis.list[1].pos.x = x + 1000.0;
    assert!(g.use_potion(Potion::Poison));
    let coins = g.wallet.coins();
    let mut frames_left = 60 * 60;
    while g.combat.dokkaebis.list.len() == 2 && frames_left > 0 {
        frames_left -= 1;
        g.combat.health.stay_safe_for(1.0);
        g.update(&still(), FRAME);
    }
    assert_eq!(g.combat.dokkaebis.list.len(), 1, "독으로 쓰러진다");
    assert_eq!(g.wallet.coins(), coins + DOKKAEBI_COIN_DROP);
}

#[test]
fn last_ones_swept_away_are_told_too() {
    let mut g = arrived(1, 2);
    g.combat.dokkaebis.list.truncate(2);
    g.gathering.bag.syringe_guns = 1;
    assert!(g.fire_syringe_gun());
    g.update(&still(), FRAME);
    assert!(matches!(g.take_monster_world_events()[..], [MonsterWorldEvent::AllDefeated { .. }, MonsterWorldEvent::ReturnGateOpened { .. }]));
}

// ---- 원래 맵은 멈춘다 ----

#[test]
fn the_map_stands_still_while_away_and_only_the_clock_runs() {
    let mut g = gate_opened_with_missions(4, 2, vec![MissionKind::Monsters]);
    assert_eq!(g.mission_now().map(|m| (m.kind, m.count)), Some((MissionKind::Monsters, 0)));
    // 문 앞에 밤 몬스터가 있고 코인을 막 주웠고 나무를 막 캤다고 친다
    g.combat.zombies.list = vec![Zombie::new(1900.0, GROUND_Y, true)];
    let map = |g: &Game| {
        let zombies: Vec<_> = g.combat.zombies.list.iter().map(|z| (z.pos, z.hp, z.state)).collect();
        let skeletons: Vec<_> = g.combat.skeletons.list.iter().map(|s| s.rect()).collect();
        let citizens: Vec<_> = g.citizens.walkers.iter().map(|w| w.rect).chain(g.citizens.list.iter().map(|c| c.rect)).collect();
        let coins: Vec<_> = g.coins.list.iter().map(|c| c.is_visible()).collect();
        let miss = g.miss.as_ref().map(|m| (m.is_hiding(), m.rect(&g.world)));
        (zombies, skeletons, citizens, coins, miss, format!("{:?}{:?}", g.missions.current(), g.weapons.dropped.len()))
    };
    press_use(&mut g);
    assert!(g.is_in_monster_world());
    let (before, seconds) = (map(&g), g.clock.seconds_left_in_phase());
    g.combat.dokkaebis.list.truncate(3);
    let mut defeated = 0;
    for frame in 0..60 * 60 {
        g.combat.health.stay_safe_for(1.0);
        let events = g.update(&PlayerInput { attack_pressed: frame % 5 == 0, right: frame % 90 < 40, ..still() }, FRAME);
        defeated += events.iter().filter(|e| matches!(e, GameEvent::Combat(CombatEvent::DokkaebiDefeated { .. }))).count();
        assert!(!events.iter().any(|e| matches!(e, GameEvent::Combat(CombatEvent::ZombieAppeared { .. } | CombatEvent::SkeletonAppeared { .. }))));
        assert!(!g.math.is_open());
    }
    assert!(defeated > 0);
    assert_eq!(map(&g), before);
    assert!((seconds - g.clock.seconds_left_in_phase() - 60.0).abs() < 0.1, "시계는 간다");
}

// ---- 아침에 돌아오기 (US-157) ----

#[test]
fn comes_back_at_six_exactly_once_next_to_where_the_gate_was_opened() {
    let mut g = arrived(1, 2);
    g.combat.zombies.list = vec![Zombie::new(1500.0, GROUND_Y, false)];
    g.combat.health.lose_from_quiz(1);
    just_before_morning(&mut g, 0.5);
    for _ in 0..25 {
        g.update(&still(), FRAME);
        assert!(g.is_in_monster_world(), "06:00 전에는 돌아오지 않는다");
    }
    g.take_gather_events();
    let (mut days, mut refills, mut returned, mut closed) = (0, 0, Vec::new(), 0);
    for _ in 0..60 {
        let events = g.update(&still(), FRAME);
        days += events.iter().filter(|e| matches!(e, GameEvent::DayStarted { .. })).count();
        refills += events.iter().filter(|e| matches!(e, GameEvent::Combat(CombatEvent::HealthRefilled))).count();
        let back = g.take_monster_world_events();
        if !back.is_empty() {
            assert!(!g.is_in_monster_world());
            assert!((player_x(&g) - GATE_SPOT).abs() < 1.0, "연 자리: {}", player_x(&g));
        }
        returned.extend(back);
        closed += g.take_gather_events().iter().filter(|e| matches!(e, GatherEvent::GateClosed { .. })).count();
    }
    assert_eq!((days, refills, returned.len(), closed), (1, 1, 1, 1));
    assert_eq!(returned[0].texts(), ["꼬끼오~ 도깨비들이 없어졌어요", "아침이 되어서 몬스터 세계에서 원래 세상으로 돌아왔어요"]);
    assert_eq!((g.clock.day_number(), g.clock.nights_survived()), (3, 2));
    assert_eq!(g.combat.health.hp(), g.combat.health.max_hp());
    assert!(g.combat.dokkaebis.list.is_empty() && g.combat.zombies.list.is_empty(), "도깨비도 밤 몬스터도 없다");
    assert!(g.gate_here().is_none() && !g.gathering.bag.has_antenna, "쓴 안테나는 돌아오지 않는다 (D140)");
    assert!(g.antenna_place().is_some(), "맵에 새 안테나가 생겼다");
    assert_eq!(g.place_name(), g.world.place_name_at(GATE_SPOT));
}

#[test]
fn safe_for_two_seconds_after_coming_back() {
    let mut g = arrived(1, 2);
    just_before_morning(&mut g, 0.01);
    g.update(&still(), FRAME);
    assert!(!g.is_in_monster_world());
    let mut safe_frames = 1;
    for _ in 0..600 {
        // 돌아온 자리에 상자 몬스터가 겹쳐 있어도 다치지 않는다
        g.combat.zombies.list = vec![Zombie::new(g.player.pos.x, GROUND_Y, false)];
        g.update(&still(), FRAME);
        if g.combat.health.hp() < g.combat.health.max_hp() {
            break;
        }
        safe_frames += 1;
    }
    assert!((118..=122).contains(&safe_frames), "약 2초: {safe_frames}프레임");
}

#[test]
fn one_very_long_frame_over_the_morning_still_comes_back_once() {
    let mut g = arrived(1, 2);
    // 멈춰 있던 폰이 깨어나 다음 밤까지 한 프레임에 지나도 돌아와 있다
    let long = g.clock.seconds_left_in_phase() + DAY_SECONDS + 5.0;
    g.update(&still(), long);
    assert!(!g.is_in_monster_world());
    assert_eq!(g.take_monster_world_events().iter().filter(|e| matches!(e, MonsterWorldEvent::Returned { .. })).count(), 1);
    assert_eq!(g.clock.nights_survived(), 2);
}

#[test]
fn coming_back_never_lands_in_a_box_or_the_hole() {
    let mut moved = 0;
    for seed in 0..40 {
        let world = World::long_map(seed);
        for step in 0..(MAP_WIDTH / 10.0) as usize {
            let from = step as f32 * 10.0;
            let spot = free_spot_to_return(&world, from);
            let body = Rect::new(world.wrap_x(spot - PLAYER_WIDTH / 2.0), GROUND_Y - PLAYER_HEIGHT, PLAYER_WIDTH, PLAYER_HEIGHT);
            assert!(!world.monster_walls().any(|wall| really_overlaps(body, wall)), "시드 {seed} x {from}");
            let away = shortest_dx(from, spot).abs();
            moved += (away > 0.0) as u32;
            assert!(away < SCREEN_WIDTH / 2.0, "시드 {seed} x {from}: {away} 떨어진 곳");
        }
    }
    assert!(moved > 0);
    // 더 가까운 쪽으로 비킨다
    let world = World { width: MAP_WIDTH, ground_y: GROUND_Y, obstacles: vec![Rect::new(1500.0, GROUND_Y - 64.0, 64.0, 64.0)] };
    assert_eq!(free_spot_to_return(&world, 1510.0), 1500.0 - PLAYER_WIDTH / 2.0);
    assert_eq!(free_spot_to_return(&world, 1555.0), 1564.0 + PLAYER_WIDTH / 2.0);
}

#[test]
fn the_seventh_morning_clears_the_game_from_there_too() {
    let mut g = arrived(1, DAYS_TO_CLEAR);
    just_before_morning(&mut g, 0.2);
    let (mut cleared, mut returned) = (0, 0);
    for _ in 0..60 {
        let events = g.update(&still(), FRAME);
        cleared += events.iter().filter(|e| matches!(e, GameEvent::GameCleared)).count();
        returned += g.take_monster_world_events().len();
        if cleared == 1 {
            assert_eq!(returned, 1, "돌아온 뒤에 클리어한다");
        }
    }
    assert_eq!((cleared, returned), (1, 1));
    assert!(g.is_cleared() && !g.is_in_monster_world());
    assert_eq!(g.clock.nights_survived(), DAYS_TO_CLEAR);
}

#[test]
fn the_night_mission_ends_once_in_the_morning() {
    let mut g = gate_opened_with_missions(1, 2, vec![MissionKind::KeepHealth]);
    assert_eq!(g.mission_now().map(|m| m.kind), Some(MissionKind::KeepHealth));
    g.take_mission_events();
    press_use(&mut g);
    let coins = g.wallet.coins();
    g.missions.turned_on = vec![MissionKind::Coins];
    just_before_morning(&mut g, 0.1);
    g.update(&still(), 0.2);
    let events = g.take_mission_events();
    assert_eq!(events.len(), 2, "밤 미션 끝, 새 낮 미션 하나: {events:?}");
    assert_eq!(g.wallet.coins(), coins + MISSION_REWARD_COINS);
}

/// 못 끝낸 밤 미션 `kind`가 있는 2일째 밤. 체력은 1이라 "체력 지키기"도 실패할 처지다.
fn unfinished_night_mission(kind: MissionKind, go_in: bool) -> Game {
    let mut g = gate_opened_with_missions(1, 2, vec![kind]);
    assert_eq!(g.mission_now().map(|m| m.kind), Some(kind));
    if go_in {
        press_use(&mut g);
    }
    assert_eq!(g.is_in_monster_world(), go_in);
    let hp = g.combat.health.hp();
    g.combat.health.lose_from_quiz(hp - 1);
    g.take_mission_events();
    just_before_morning(&mut g, 0.01);
    g
}

#[test]
fn an_unfinished_night_mission_costs_nothing_after_the_monster_world() {
    for kind in MissionKind::NIGHT_KINDS {
        let mut g = unfinished_night_mission(kind, true);
        let coins = g.wallet.coins();
        let events = g.update(&still(), FRAME);
        assert!(!g.is_over() && !g.is_in_monster_world(), "{kind:?}: 체력 1로 돌아와도 쓰러지지 않는다");
        assert!(!events.iter().any(|e| matches!(e, GameEvent::Combat(CombatEvent::PlayerHurt { .. } | CombatEvent::PlayerDown))), "{kind:?}: {events:?}");
        assert!(g.take_mission_events().is_empty(), "{kind:?}: 실패 글도 성공 글도 없다");
        assert_eq!(g.wallet.coins(), coins, "{kind:?}: 보상도 없다");
        assert_eq!(g.mission_now(), None);
        // 다음 날 밤 미션은 평소처럼 나오고, 안 간 밤이라 실패하면 체력이 준다
        g.clock.update(DAY_SECONDS);
        g.update(&still(), FRAME);
        let appeared = g.take_mission_events();
        assert!(matches!(appeared[..], [MissionEvent::Appeared { kind: next, .. }] if next == kind), "{kind:?}: {appeared:?}");
        let hp = g.combat.health.hp();
        g.combat.health.lose_from_quiz(hp - 2);
        just_before_morning(&mut g, 0.01);
        let events = g.update(&still(), FRAME);
        assert!(events.contains(&GameEvent::Combat(CombatEvent::PlayerHurt { amount: 1, hp_left: 1 })), "{kind:?}: {events:?}");
    }
}

#[test]
fn an_unfinished_night_mission_still_costs_one_when_the_player_did_not_go() {
    for kind in MissionKind::NIGHT_KINDS {
        let mut g = unfinished_night_mission(kind, false);
        g.update(&still(), FRAME);
        assert!(g.is_over(), "{kind:?}: 체력 1에서 1 줄어 쓰러진다");
        assert_eq!(g.take_mission_events(), vec![MissionEvent::Failed { kind }]);
    }
}

#[test]
fn a_night_mission_finished_before_going_keeps_its_reward() {
    let mut g = gate_opened_with_missions(1, 2, vec![MissionKind::Monsters]);
    let goal = g.mission_now().unwrap().goal;
    let coins = g.wallet.coins();
    // 문 앞에서 좀비를 한 마리씩 쓰러뜨려 미션을 끝낸다
    for _ in 0..goal {
        let mut zombie = Zombie::new(player_x(&g) + 30.0, GROUND_Y, false);
        zombie.hp = 1;
        g.combat.zombies.list = vec![zombie];
        g.combat.skeletons.list.clear();
        g.update(&attack(), FRAME);
    }
    assert_eq!(g.mission_now(), None);
    assert_eq!(g.wallet.coins(), coins + MISSION_REWARD_COINS);
    press_use(&mut g);
    g.take_mission_events();
    just_before_morning(&mut g, 0.01);
    g.update(&still(), FRAME);
    assert!(!g.is_in_monster_world() && g.take_mission_events().is_empty());
    assert_eq!(g.wallet.coins(), coins + MISSION_REWARD_COINS, "보상은 그대로, 한 번만");
}

#[test]
fn falling_there_is_the_usual_end_and_a_new_game_starts_at_the_beach() {
    let mut g = arrived(1, 2);
    let hp = g.combat.health.hp();
    g.combat.health.lose_from_quiz(hp - 1);
    let mut down = 0;
    for _ in 0..60 * 60 {
        let events = g.update(&still(), FRAME);
        down += events.iter().filter(|e| matches!(e, GameEvent::Combat(CombatEvent::PlayerDown))).count();
    }
    assert_eq!(down, 1, "방망이에 맞아 쓰러진다");
    assert!(g.is_over() && !g.is_cleared() && g.is_in_monster_world());
    assert_eq!(choose_track(&MusicSituation::from_game(&g)), None);
    assert!(!new_game(1).is_in_monster_world());
}

#[test]
fn antenna_does_not_open_a_gate_there() {
    let mut g = arrived(1, 2);
    assert!(g.gate_here().is_none(), "화면에 원래 맵의 문을 그리지 않는다");
    assert!(g.why_cant_open_gate().is_some() && !g.use_antenna());
    assert!(g.take_gather_events().iter().all(|e| !matches!(e, GatherEvent::GateOpened { .. } | GatherEvent::GateClosed { .. })));
}

// ---- 음악 ----

#[test]
fn halloween_music_there_and_the_day_music_after_coming_back() {
    let mut g = gate_opened(1, 2);
    let track = |g: &Game| choose_track(&MusicSituation::from_game(g));
    assert_eq!(track(&g), Some(Track::Night));
    press_use(&mut g);
    assert_eq!(track(&g), Some(Track::MonsterWorld));
    assert_eq!(Track::MonsterWorld.asset_path(), "sounds/music/monster_world.ogg");
    just_before_morning(&mut g, 0.01);
    g.update(&still(), FRAME);
    assert_eq!(track(&g), Some(Track::Day));
}

// ---- `?qa` ----

#[test]
fn qa_goes_there_at_once_and_to_just_before_morning() {
    for (seconds, in_cave) in [(5.0, false), (5.0, true), (DAY_SECONDS + 5.0, false), (DAY_SECONDS * 2.0 + NIGHT_SECONDS + 5.0, false)] {
        let mut g = new_game(6);
        g.clock.update(seconds);
        g.in_cave = in_cave;
        assert!(g.go_to_monster_world(), "{seconds}초");
        assert!(g.is_in_monster_world() && !g.in_cave);
        assert_eq!(g.combat.dokkaebis.list.len(), 60);
        assert!(!g.go_to_monster_world(), "이미 거기 있다");
        g.combat.health.lose_from_quiz(1);
        let day = g.clock.day_number();
        assert!(g.go_to_just_before_morning());
        assert_eq!((g.clock.day_number(), g.clock.hour_minute().0), (day, 5));
        assert!(g.clock.hour_minute().1 >= 57);
        for _ in 0..180 {
            g.update(&still(), FRAME);
        }
        assert_eq!(g.clock.day_number(), day + 1);
        assert!(!g.is_in_monster_world());
        assert_eq!(g.combat.health.hp(), g.combat.health.max_hp());
    }
    // 낮에 해변에서 눌러도 그날 밤 끝으로 간다
    let mut g = new_game(6);
    assert!(g.go_to_just_before_morning() && g.clock.is_night() && g.clock.day_number() == 1);
    // 끝난 판과 창이 열린 때에는 아무 일도 없다
    g.combat.health.lose_from_quiz(1000);
    assert!(!g.go_to_just_before_morning() && !g.go_to_monster_world());
    let mut g = new_game(6);
    g.shop.open();
    assert!(!g.go_to_monster_world() && !g.gathering.bag.has_antenna);
}

// ---- 빠르기 (숫자는 `--ignored --nocapture`로 본다) ----

#[test]
#[ignore = "빠르기를 잴 때만 돌린다"]
fn measure_frame_time_with_sixty_dokkaebis() {
    let mut g = arrived(1, 2);
    let mut times = Vec::new();
    for frame in 0..60 * 120 {
        g.combat.health.stay_safe_for(1.0);
        let start = std::time::Instant::now();
        g.update(&PlayerInput { right: frame % 200 < 60, ..still() }, FRAME);
        times.push(start.elapsed().as_secs_f64() * 1e6);
    }
    times.sort_by(f64::total_cmp);
    let mean = times.iter().sum::<f64>() / times.len() as f64;
    println!("60마리 한 프레임: 평균 {mean:.1}us, 99% {:.1}us, 가장 긴 것 {:.1}us (60fps 한 프레임은 16667us)", times[times.len() * 99 / 100], times[times.len() - 1]);
}
