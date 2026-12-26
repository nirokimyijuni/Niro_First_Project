//! M13 안테나 시험 (수산나): 자리 뽑기, 줍기, 가방, 켜기·끄기 (US-151, D123·D124).

#[path = "../src/config.rs"]
mod config;
#[allow(dead_code)]
#[path = "../src/logic/mod.rs"]
mod logic;

use config::*;
use logic::character::CharacterKind;
use logic::antenna::{Antenna, AntennaPlace};
use logic::game::{Game, GatherEvent, Usable};
use logic::player::{Facing, PlayerInput};
use logic::world::{really_overlaps, World};
use macroquad::math::Rect;

const FRAME: f32 = 1.0 / 60.0;
const MANY_SEEDS: u32 = 5000;

fn new_game(seed: u32) -> Game {
    Game::new(CharacterKind::Niro, seed)
}

fn antenna_of(seed: u32) -> Antenna {
    Antenna::on_new_map(&World::long_map(seed), &World::cave(), seed)
}

/// 캐기 버튼(E)을 한 번 눌렀다 뗀다.
fn tap(g: &mut Game) {
    for held in [true, false] {
        g.mine_held = held;
        g.update(&PlayerInput::default(), FRAME);
    }
}

/// 안테나가 있는 곳(동굴이면 동굴 안)에 가서 바로 그 자리에 선다.
fn go_to_antenna(g: &mut Game, seed: u32) -> Antenna {
    let antenna = antenna_of(seed);
    g.in_cave = antenna.place == AntennaPlace::Cave;
    g.player.pos.x = antenna.rect.center().x - PLAYER_WIDTH / 2.0;
    antenna
}

/// 그 구역에 안테나가 놓이는 첫 시드.
fn seed_with(place: AntennaPlace) -> u32 {
    (0..200).find(|seed| antenna_of(*seed).place == place).expect("200개 안에 있다")
}

// ---- 자리 ----

#[test]
fn every_place_comes_up_evenly_and_never_inside_the_house() {
    let mut counts = [0u32; 5];
    let mut fallbacks = 0;
    for seed in 0..MANY_SEEDS {
        let antenna = antenna_of(seed);
        counts[antenna.place as usize] += 1;
        let (left, right) = (antenna.rect.x, antenna.rect.x + antenna.rect.w);
        fallbacks += (antenna.rect.center().x == ANTENNA_FALLBACK_X) as u32;
        if antenna.place == AntennaPlace::Cave {
            assert!(0.0 <= left && right <= SCREEN_WIDTH, "시드 {seed}: 동굴 화면 안");
            continue;
        }
        assert!(right <= ANTENNA_HOUSE_LEFT || ANTENNA_HOUSE_RIGHT <= left, "시드 {seed}: 집에 놓였다");
        // 구역 값과 진짜 자리가 맞는다
        assert_eq!((left / SCREEN_WIDTH) as usize, antenna.place as usize, "시드 {seed}");
    }
    assert_eq!(fallbacks, 0, "어느 구역이든 빈자리가 있다");
    println!("구역별 (해변, 화산, 산, 집 근처, 동굴): {counts:?}, 기본 자리: {fallbacks}");
    let fair = MANY_SEEDS / 5;
    assert!(counts.iter().all(|n| (fair * 8 / 10..=fair * 12 / 10).contains(n)), "{counts:?}");
}

#[test]
fn antenna_never_touches_or_hides_behind_other_things() {
    for seed in 0..MANY_SEEDS {
        let (world, cave) = (World::long_map(seed), World::cave());
        let antenna = Antenna::on_new_map(&world, &cave, seed);
        let around = Rect::new(antenna.rect.x - ANTENNA_CLEAR_AROUND, GROUND_Y - PLAYER_HEIGHT, ANTENNA_SIZE + ANTENNA_CLEAR_AROUND * 2.0, PLAYER_HEIGHT + 1.0);
        let mut things = Vec::new();
        if antenna.place == AntennaPlace::Cave {
            things.push(cave.cave_exit());
            things.extend(ORE_LUMP_XS.iter().map(|x| cave.thing_on_ground(*x, ORE_LUMP_WIDTH, ORE_LUMP_HEIGHT)));
        } else {
            things.extend(world.obstacles.iter().copied().chain(world.trees()).chain(world.hole()));
            things.extend(world.cave_entrance().into_iter().chain(world.workbench()).chain(world.house_door()));
            things.extend(HIDE_SPOTS.iter().map(|(_, x, height)| Rect::new(x - MISS_WIDTH / 2.0, GROUND_Y - height - MISS_HEIGHT, MISS_WIDTH, MISS_HEIGHT)));
            things.extend(CITIZEN_XS.iter().map(|x| world.thing_on_ground(*x, CITIZEN_WIDTH, CITIZEN_HEIGHT)));
        }
        for thing in things {
            assert!(!really_overlaps(around, thing), "시드 {seed}: {:?}가 {thing:?}에 붙었다", antenna.rect);
        }
        assert_eq!(antenna.rect.y + antenna.rect.h, GROUND_Y, "땅 위에 있다");
    }
}

#[test]
fn same_seed_gives_the_same_spot_and_it_stays() {
    for seed in 0..20 {
        assert_eq!(antenna_of(seed), antenna_of(seed));
        let mut g = new_game(seed);
        g.turn_on_antenna();
        let place = g.antenna_place();
        assert_eq!(place, Some(antenna_of(seed).place), "시작하자마자 있다");
        for _ in 0..300 {
            g.update(&PlayerInput::default(), FRAME);
        }
        assert_eq!(g.antenna_place(), place);
    }
}

#[test]
fn fallback_spot_is_free_on_every_map() {
    for seed in 0..500 {
        assert!(logic::antenna::is_free_spot(&World::long_map(seed), false, ANTENNA_FALLBACK_X), "시드 {seed}");
    }
}

// ---- 줍기와 가방 ----

#[test]
fn antenna_is_picked_in_every_place_on_day_one() {
    for place in AntennaPlace::ALL {
        let seed = seed_with(place);
        let mut g = new_game(seed);
        g.turn_on_antenna();
        let antenna = go_to_antenna(&mut g, seed);
        assert_eq!(g.antenna_here(), Some(antenna.rect));
        assert_eq!(g.usable_in_reach(), Some(Usable::Antenna), "{place:?}");
        assert_eq!(Usable::Antenna.button_text(), "줍기");
        assert!(!g.gathering.bag.has_antenna);

        tap(&mut g);
        assert_eq!(g.clock.day_number(), 1);
        assert!(g.gathering.bag.has_antenna, "{place:?}");
        assert_eq!(g.take_gather_events(), vec![GatherEvent::AntennaPicked { at: antenna.rect.center() }]);
        assert_eq!((g.antenna_here(), g.antenna_place()), (None, None), "맵에서 사라졌다");

        tap(&mut g);
        assert!(!g.take_gather_events().iter().any(|e| matches!(e, GatherEvent::AntennaPicked { .. })), "두 번 줍지 않는다");
        assert!(g.gathering.bag.has_antenna);
    }
}

#[test]
fn antenna_in_the_cave_is_not_seen_from_outside_and_the_other_way() {
    for place in [AntennaPlace::Cave, AntennaPlace::Beach] {
        let seed = seed_with(place);
        let mut g = new_game(seed);
        g.turn_on_antenna();
        go_to_antenna(&mut g, seed);
        g.in_cave = !g.in_cave;
        assert_eq!(g.antenna_here(), None);
        assert_ne!(g.usable_in_reach(), Some(Usable::Antenna));
        assert_eq!(g.antenna_place(), Some(place), "지도에는 어디서나 나온다");
    }
}

#[test]
fn antenna_stays_in_the_bag_through_shop_crafting_and_slam() {
    let mut g = new_game(1);
    g.gathering.bag.has_antenna = true;
    for material in logic::gathering::Material::ALL {
        g.gathering.bag.add(material);
        let _ = g.sell(material);
    }
    let needs = logic::crafting::Recipe::Pickaxe.needs();
    for (material, count) in needs {
        (0..count).for_each(|_| g.gathering.bag.add(material));
    }
    for row in 0..CRAFT_GRID_HEIGHT {
        for column in 0..CRAFT_GRID_WIDTH {
            if let Some(material) = logic::crafting::Recipe::Pickaxe.material_at(row, column) {
                g.crafting.tap_cell(row, column, material, &g.gathering.bag);
            }
        }
    }
    assert!(g.crafting.take_result(&mut g.gathering.bag).is_some());
    g.gathering.bag.has_ender_power = true;
    g.player.pos.x = 400.0;
    tap(&mut g);
    assert!(!g.gathering.bag.has_ender_power, "쿵 했다");
    g.clock.update(DAY_SECONDS + NIGHT_SECONDS);
    g.update(&PlayerInput::default(), FRAME);
    assert!(g.gathering.bag.has_antenna);
    assert!(!new_game(1).gathering.bag.has_antenna, "새 게임이면 다시 찾는다");
}

// ---- 켜고 끄기, 시험용으로 앞에 놓기 ----

#[test]
fn normal_play_has_no_antenna_yet() {
    for place in AntennaPlace::ALL {
        let seed = seed_with(place);
        let mut g = new_game(seed);
        go_to_antenna(&mut g, seed);
        assert_eq!((g.antenna_here(), g.antenna_place()), (None, None));
        assert_ne!(g.usable_in_reach(), Some(Usable::Antenna));
        tap(&mut g);
        assert!(!g.gathering.bag.has_antenna, "{place:?}");
    }
}

#[test]
fn qa_puts_the_antenna_in_front_and_it_can_be_picked() {
    for seed in 0..50 {
        for (in_cave, x) in [(false, 1180.0), (false, 2.0), (false, 300.0), (true, 150.0), (true, 900.0), (true, 0.0)] {
            for facing in [Facing::Left, Facing::Right] {
                let mut g = new_game(seed);
                g.in_cave = in_cave;
                g.player.pos.x = x;
                g.player.facing = facing;
                assert!(g.put_antenna_in_front_of_player());
                let rect = g.antenna_here().expect("켜지고 보인다");
                assert!(!in_cave || (0.0 <= rect.x && rect.x + rect.w <= SCREEN_WIDTH));
                // 앞뒤가 막혔으면 조금 멀리 놓이니 안테나 자리로 간다
                g.player.pos.x = rect.center().x - PLAYER_WIDTH / 2.0;
                tap(&mut g);
                assert!(g.gathering.bag.has_antenna, "시드 {seed} x {x} 동굴 {in_cave}");
                assert!(!g.put_antenna_in_front_of_player(), "가졌으면 또 생기지 않는다");
                assert_eq!(g.antenna_here(), None);
            }
        }
    }
    let mut g = new_game(3);
    g.player.pos.x = 1210.0;
    g.player.facing = Facing::Right;
    g.put_antenna_in_front_of_player();
    assert_eq!(g.antenna_here().unwrap().center().x, g.player.rect().center().x - ANTENNA_QA_DISTANCE, "앞이 바위라 뒤에 놓인다");
}

// ---- 전과 같은 랜덤 ----

/// 글을 숫자 하나로 줄인 것 (FNV). 같은 글이면 같은 숫자다.
fn fingerprint(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |sum, byte| (sum ^ byte as u64).wrapping_mul(0x0100_0000_01b3))
}

/// 그 시드의 랜덤 결과를 적은 글: 상자, 상자 속 깜짝, 미스, 미션, 문제 6개, 밤 20초 동안 나온 몬스터.
fn random_results(seed: u32) -> String {
    let mut g = Game::new(CharacterKind::Niro, seed);
    let mut text = format!("{:?}{:?}{:?}", g.world.obstacles, g.miss.as_ref().map(|m| m.rect(&g.world)), g.mission_now());
    for _ in 0..10 {
        text += &format!("{:?}{:?}{:?}", g.boxes.dice.roll_surprise(), g.boxes.dice.roll_item(&[]), g.boxes.dice.roll_monster());
    }
    for _ in 0..6 {
        g.math.add_waiting();
        g.math.open_next_waiting();
        text += &format!("{:?}{:?}{:?}", g.math.question(), g.math.english_question(), g.math.puzzle_question());
        g.math.answer_right();
        g.math.wait_after_answer(MATH_RIGHT_SHOW_SECONDS + 1.0);
    }
    g.missions.turn_off_all();
    g.clock.update(DAY_SECONDS + 1.0);
    for _ in 0..1200 {
        text += &format!("{:?}", g.update(&PlayerInput::default(), FRAME));
    }
    text
}

/// 안테나를 넣기 전 코드(af80edf)에서 잰 값. 안테나 뽑기가 다른 뽑기를 건드리면 달라진다.
const RESULTS_BEFORE_ANTENNA: [u64; 8] = [
    12273028622926166742,
    6821117136373651863,
    16315696351353490813,
    5759399700692622973,
    12970435434349162813,
    3812829833208030384,
    11429547980701429467,
    13141545976648082118,
];

#[test]
fn old_random_results_did_not_change() {
    let now: Vec<u64> = (0..8).map(|seed| fingerprint(&random_results(seed))).collect();
    assert_eq!(now, RESULTS_BEFORE_ANTENNA, "상자·미스·미션·문제·몬스터가 전과 같다");
}
