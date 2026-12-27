//! M13 도깨비 골 큐브 시험 (수산나): 몬스터 세계의 시간 (D132), 큐브 캐기와 쓰기 (US-155), 60마리 상과 갑옷 (US-158).

#[path = "../src/config.rs"]
mod config;
#[allow(dead_code)]
#[path = "../src/logic/mod.rs"]
mod logic;

use config::*;
use logic::character::CharacterKind;
use logic::combat::CombatEvent;
use logic::dokkaebi::DokkaebiState;
use logic::game::{Game, GameEvent, ItemEvent, Usable};
use logic::gathering::Material;
use logic::mission::MissionKind;
use logic::monster::SeededRandom;
use logic::monster_world::MonsterWorldEvent;
use logic::player::{Facing, PlayerInput};
use logic::boxes::SurpriseItem;
use logic::shop::{Armor, CantBuy, CantUse, ShopItem};
use logic::world::shortest_dx;
use macroquad::math::{vec2, Rect};

const FRAME: f32 = 1.0 / 60.0;
const ORES: [Material; 7] = [
    Material::Iron,
    Material::Copper,
    Material::Silver,
    Material::Gold,
    Material::Ruby,
    Material::Emerald,
    Material::Diamond,
];

fn still() -> PlayerInput {
    PlayerInput::default()
}

/// 2일째 밤이 막 시작된 때 몬스터 세계에 도착한 게임.
fn arrived(seed: u32) -> Game {
    let mut g = Game::new(CharacterKind::Niro, seed);
    g.missions.turn_off_all();
    go_in(&mut g);
    g
}

fn go_in(g: &mut Game) {
    assert!(g.go_to_monster_world());
    g.take_monster_world_events();
}

fn player_x(g: &Game) -> f32 {
    g.player.rect().center().x
}

fn stand_at(g: &mut Game, center_x: f32) {
    g.player.pos = vec2(center_x - PLAYER_WIDTH / 2.0, GROUND_Y - PLAYER_HEIGHT);
}

/// 다치지 않고 `seconds`초 가만히 있는다.
fn wait_safely(g: &mut Game, seconds: f32) -> Vec<GameEvent> {
    let mut events = Vec::new();
    for _ in 0..(seconds / FRAME).round() as usize {
        g.combat.health.stay_safe_for(1.0);
        events.extend(g.update(&still(), FRAME));
    }
    events
}

/// 도깨비를 주인공에게서 `away` 픽셀 떨어진 곳에만 세운다 (모자라면 있는 만큼).
fn put_dokkaebis(g: &mut Game, away: &[f32]) {
    let x = player_x(g);
    let list = &mut g.combat.dokkaebis.list;
    list.truncate(away.len());
    for (dokkaebi, dx) in list.iter_mut().zip(away) {
        dokkaebi.pos.x = x + dx - DOKKAEBI_WIDTH / 2.0;
    }
}

fn go_to_morning(g: &mut Game) {
    let left = g.clock.seconds_left_in_phase();
    g.clock.update(left - FRAME / 2.0);
    g.update(&still(), FRAME);
    assert!(!g.is_in_monster_world());
}

fn ore_counts(g: &Game) -> Vec<u32> {
    ORES.iter().map(|ore| g.gathering.bag.count(*ore)).collect()
}

// ---- 시간 (D132) ----

#[test]
fn a_whole_night_there_is_about_five_real_minutes() {
    let mut g = arrived(1);
    assert!(NIGHT_SECONDS - g.clock.seconds_left_in_phase() < 1.0, "밤이 시작될 때 들어갔다");
    let mut real_seconds = 0.0;
    for _ in 0..60 * 400 {
        if !g.is_in_monster_world() {
            break;
        }
        g.combat.health.stay_safe_for(1.0);
        let scale = g.time_scale(true);
        g.update_with_time_scale(&still(), FRAME, scale);
        real_seconds += FRAME;
    }
    assert!(!g.is_in_monster_world());
    assert!((real_seconds - 300.0).abs() < 3.0, "실제 {real_seconds}초");
}

#[test]
fn time_is_slow_only_there_and_only_when_fast_forward_is_on() {
    let mut g = Game::new(CharacterKind::Niro, 1);
    assert_eq!((g.time_scale(true), g.time_scale(false)), (DEV_FAST_FORWARD_SCALE, 1.0));
    g.missions.turn_off_all();
    go_in(&mut g);
    assert_eq!((g.time_scale(true), g.time_scale(false)), (2.0, 1.0));
    go_to_morning(&mut g);
    assert_eq!((g.time_scale(true), g.time_scale(false)), (DEV_FAST_FORWARD_SCALE, 1.0), "돌아오면 원래대로");
}

// ---- 큐브 캐기 (US-155) ----

#[test]
fn three_cubes_lie_far_from_the_arrival_spot_and_from_each_other() {
    let mut first_spots = Vec::new();
    for seed in 0..300 {
        let g = arrived(seed);
        let cubes = g.cubes_here();
        assert_eq!(cubes.len(), 3);
        for (i, cube) in cubes.iter().enumerate() {
            assert_eq!(cube.y + cube.h, GROUND_Y);
            assert!((MONSTER_WORLD_LEFT..MONSTER_WORLD_LEFT + MONSTER_WORLD_WIDTH).contains(&cube.x), "{}", cube.x);
            let from_arrival = shortest_dx(MONSTER_WORLD_ARRIVAL_X, cube.center().x).abs();
            assert!(from_arrival >= CUBE_CLEAR_AROUND_ARRIVAL - 0.1, "시드 {seed}: 도착 자리에서 {from_arrival}");
            for other in &cubes[i + 1..] {
                let gap = shortest_dx(cube.center().x, other.center().x).abs();
                assert!(gap >= CUBE_MIN_GAP - 0.1, "시드 {seed}: 서로 {gap}");
            }
        }
        first_spots.push(cubes[0].x);
        assert_eq!(arrived(seed).cubes_here(), cubes, "같은 시드면 같은 자리");
    }
    first_spots.sort_by(f32::total_cmp);
    first_spots.dedup();
    assert!(first_spots.len() > 250, "시드마다 자리가 다르다");
}

/// 누르고 있는 동안 다 캘 때까지 걸린 프레임. 많아야 10초 본다.
fn frames_to_mine(g: &mut Game, count: impl Fn(&Game) -> u32) -> usize {
    g.mine_held = false;
    g.update(&still(), FRAME);
    let before = count(g);
    g.mine_held = true;
    for frame in 1..=600 {
        g.combat.health.stay_safe_for(1.0);
        g.update(&still(), FRAME);
        if count(g) > before {
            g.mine_held = false;
            return frame;
        }
    }
    panic!("10초 안에 다 캐야 한다");
}

#[test]
fn a_cube_takes_as_long_as_a_tree_even_without_a_pickaxe() {
    for has_pickaxe in [false, true] {
        let mut on_beach = Game::new(CharacterKind::Niro, 1);
        on_beach.world.obstacles.clear();
        on_beach.gathering.bag.has_pickaxe = has_pickaxe;
        stand_at(&mut on_beach, TREE_XS[0]);
        assert!(matches!(on_beach.usable_in_reach(), Some(Usable::Tree(_))));
        let tree = frames_to_mine(&mut on_beach, |g| g.gathering.bag.count(Material::Wood));

        let mut g = arrived(1);
        g.gathering.bag.has_pickaxe = has_pickaxe;
        g.combat.dokkaebis.list.truncate(1);
        let spot = g.cubes_here()[1].center();
        stand_at(&mut g, spot.x + 60.0);
        assert_eq!(g.usable_in_reach(), Some(Usable::Cube(1)));
        assert_eq!(Usable::Cube(1).button_text(), "캐기");
        let cube = frames_to_mine(&mut g, |g| g.gathering.bag.cubes);
        assert_eq!(cube, tree, "곡괭이 {has_pickaxe}");
        assert_eq!(g.gathering.bag.cubes, 1);
        assert_eq!(g.cubes_here().len(), 2, "캔 큐브는 땅에서 없어진다");
        let mut events = g.take_monster_world_events();
        events.retain(|e| !matches!(e, MonsterWorldEvent::PlaceEntered { .. })); // 큐브가 다른 곳에 있다 (US-154)
        assert_eq!(events, vec![MonsterWorldEvent::CubeMined { at: spot }]);
        assert_eq!(events[0].texts(), ["도깨비 골 큐브를 캤어요!"]);
        wait_safely(&mut g, 60.0);
        assert_eq!(g.cubes_here().len(), 2, "그 밤에는 다시 안 생긴다");
        assert_eq!(g.gathering.bag.count(Material::Wood), 0);
    }
}

/// 큐브 앞에서 도깨비 하나에게 맞을 때까지 캔다. 많아야 5초 본다. 맞기 바로 전까지 캔 만큼을 돌려준다.
fn mine_a_cube_until_hit() -> (Game, f32) {
    let mut g = arrived(1);
    let spot = g.cubes_here()[0].center();
    stand_at(&mut g, spot.x);
    put_dokkaebis(&mut g, &[-70.0]);
    g.update(&still(), FRAME);
    g.mine_held = true;
    let mut before = 0.0;
    for _ in 0..60 * 5 {
        let hp = g.combat.health.hp();
        let events = g.update(&still(), FRAME);
        if events.iter().any(|e| matches!(e, GameEvent::Combat(CombatEvent::PlayerHurt { .. }))) {
            assert_eq!(g.combat.health.hp(), hp - DOKKAEBI_CLUB_ATTACK, "체력은 평소처럼 준다");
            return (g, before);
        }
        before = g.mining_progress().expect("맞기 전에는 캐는 중");
    }
    panic!("5초 안에 맞아야 한다");
}

#[test]
fn getting_hit_does_not_stop_mining_a_cube() {
    let (mut g, before) = mine_a_cube_until_hit();
    assert!(before > 0.1);
    assert!(g.mining_progress().is_some_and(|now| now > before), "처음으로 돌아가지 않고 이어진다");
    for _ in 0..(MINE_SECONDS_BARE_HAND * 60.0) as usize {
        g.update(&still(), FRAME);
    }
    assert_eq!((g.gathering.bag.cubes, g.cubes_here().len()), (1, 2));
}

#[test]
fn letting_go_or_walking_away_still_stops_mining_a_cube() {
    let (mut g, _) = mine_a_cube_until_hit();
    g.mine_held = false;
    g.update(&still(), FRAME);
    assert_eq!(g.mining_progress(), None, "손을 떼면 멈춘다");
    let (mut g, _) = mine_a_cube_until_hit();
    let far = player_x(&g) + 300.0;
    stand_at(&mut g, far);
    g.update(&still(), FRAME);
    assert_eq!((g.mining_progress(), g.gathering.bag.cubes), (None, 0), "멀어지면 멈춘다");
}

/// 맨손으로 도착해 피하지도 싸우지도 않고 가까운 큐브부터 차례로 걸어가 캔다.
/// (캔 큐브, 남은 체력, 첫 큐브까지 걸린 초)를 돌려준다. 많아야 120초 본다.
fn mine_all_cubes_in_the_crowd(seed: u32) -> (u32, u32, f32) {
    let mut g = arrived(seed);
    assert!(!g.gathering.bag.has_pickaxe);
    let mut first = 0.0;
    for frame in 0..60 * 120 {
        let dx = g.cubes_here().iter().map(|cube| shortest_dx(player_x(&g), cube.center().x)).min_by(|a, b| a.abs().total_cmp(&b.abs()));
        let Some(dx) = dx.filter(|_| !g.combat.health.is_down()) else {
            break;
        };
        g.mine_held = dx.abs() < 20.0;
        let walk = !g.mine_held;
        g.update(&PlayerInput { right: walk && dx > 0.0, left: walk && dx < 0.0, ..still() }, FRAME);
        if g.gathering.bag.cubes == 1 && first == 0.0 {
            first = frame as f32 / 60.0;
        }
    }
    (g.gathering.bag.cubes, g.combat.health.hp(), first)
}

#[test]
fn a_bare_handed_player_can_mine_cubes_while_sixty_gather() {
    for seed in 0..12 {
        let (cubes, hp, first) = mine_all_cubes_in_the_crowd(seed);
        println!("시드 {seed}: 큐브 {cubes}, 체력 {hp}, 첫 큐브 {first:.1}초");
        assert!(cubes == 3 && hp > 0, "시드 {seed}: 큐브 {cubes}, 체력 {hp}");
    }
}

#[test]
fn morning_in_the_middle_of_mining_does_not_mine_a_tree_on_the_map() {
    // 나무 바로 앞에서 들어가서 나무 바로 앞으로 돌아온다
    let mut g = Game::new(CharacterKind::Niro, 1);
    g.missions.turn_off_all();
    g.world.obstacles.clear();
    stand_at(&mut g, TREE_XS[0]);
    go_in(&mut g);
    let spot = g.cubes_here()[0].center();
    stand_at(&mut g, spot.x);
    g.update(&still(), FRAME);
    g.mine_held = true;
    g.combat.dokkaebis.list.truncate(1);
    wait_safely(&mut g, 1.0);
    assert!(g.mining_progress().is_some());
    go_to_morning(&mut g);
    assert!(matches!(g.usable_in_reach(), Some(Usable::Tree(_))));
    assert_eq!(g.mining_progress(), None);
    wait_safely(&mut g, 5.0);
    assert_eq!((g.gathering.bag.cubes, g.gathering.bag.count(Material::Wood)), (0, 0));
}

#[test]
fn next_to_a_cube_e_mines_it_and_does_not_slam() {
    let mut g = arrived(1);
    g.gathering.bag.has_ender_power = true;
    assert!(g.slam_power_here().is_some(), "큐브가 멀면 쿵");
    let spot = g.cubes_here()[0].center();
    stand_at(&mut g, spot.x);
    assert_eq!(g.slam_power_here(), None);
    frames_to_mine(&mut g, |g| g.gathering.bag.cubes);
    assert!(g.gathering.bag.has_ender_power, "힘은 그대로");
}

#[test]
fn no_cubes_on_the_beach_or_in_the_cave() {
    let mut g = Game::new(CharacterKind::Niro, 1);
    assert!(g.cubes_here().is_empty() && g.rain_ores_here().is_empty());
    g.in_cave = true;
    assert!(g.cubes_here().is_empty());
}

// ---- 큐브 쓰기 (US-155) ----

fn used(events: &[MonsterWorldEvent]) -> (Vec<u32>, Vec<f32>) {
    let counts = events.iter().filter_map(|e| if let MonsterWorldEvent::CubeUsed { caught, .. } = e { Some(*caught) } else { None });
    let spots = events.iter().filter_map(|e| if let MonsterWorldEvent::DokkaebiCaught { at } = e { Some(at.x) } else { None });
    (counts.collect(), spots.collect())
}

#[test]
fn a_cube_takes_in_the_near_ones_and_leaves_the_far_ones() {
    let mut g = arrived(1);
    g.gathering.bag.cubes = 2;
    put_dokkaebis(&mut g, &[600.0, -100.0, 900.0, 710.0, 730.0]);
    let (x, coins, score) = (player_x(&g), g.wallet.coins(), g.score());
    assert_eq!(g.why_cant_use_cube(), None);
    assert!(g.use_cube());
    let events = g.take_monster_world_events();
    assert_eq!(events[0], MonsterWorldEvent::CubeUsed { at: g.player.rect().center(), caught: 3 });
    assert_eq!(used(&events).1, vec![x - 100.0, x + 600.0, x + 710.0], "가까운 순서로, 있던 자리");
    assert_eq!((g.gathering.bag.cubes, g.gathering.bag.caught_dokkaebis), (1, 3));
    assert_eq!(g.combat.dokkaebis.list.len(), 2);
    // 코인도 경험치도 점수도 없고, 쓰러졌다는 일도 없다
    let later = g.update(&still(), FRAME);
    assert!(!later.iter().any(|e| matches!(e, GameEvent::Combat(CombatEvent::DokkaebiDefeated { .. }))));
    assert_eq!((g.wallet.coins(), g.score(), g.combat.experience, g.combat.monsters_given_experience), (coins, score, 0, 0));
}

#[test]
fn at_most_twenty_go_in_and_the_nearest_ones_first() {
    let mut g = arrived(1);
    g.gathering.bag.cubes = 1;
    // 20마리 상한만 보려고 겹쳐 세운다
    let away: Vec<f32> = (0..25).map(|i| (i as f32 * 10.0 + 5.0) * if i % 2 == 0 { 1.0 } else { -1.0 }).collect();
    put_dokkaebis(&mut g, &away);
    assert!(g.use_cube());
    assert_eq!(used(&g.take_monster_world_events()).0, vec![20]);
    assert_eq!(g.gathering.bag.caught_dokkaebis, 20);
    let x = player_x(&g);
    let left: Vec<f32> = g.combat.dokkaebis.list.iter().map(|d| (d.rect().center().x - x).abs()).collect();
    assert_eq!(left.len(), 5);
    assert!(left.iter().all(|away| *away > 200.0), "먼 다섯이 남는다: {left:?}");
}

/// 시드마다 다른 곳에 서서 큐브마다 `wait`초 모은 뒤, 20마리가 안 들어오면 많은 쪽으로 (길어야 1초) 걸어가서 쓴다. 큐브마다 잡은 수와 끝난 게임.
fn catch_with_three_cubes(seed: u32, wait: f32) -> (Vec<u32>, Game) {
    let mut g = arrived(seed);
    g.gathering.bag.cubes = 3;
    let start = SeededRandom::new(seed + 70).next_unit() * MONSTER_WORLD_WIDTH;
    stand_at(&mut g, MONSTER_WORLD_LEFT + start);
    let mut caught = Vec::new();
    for _ in 0..3 {
        wait_safely(&mut g, wait);
        for _ in 0..60 {
            let from_player: Vec<f32> = g.combat.dokkaebis.list.iter().map(|d| shortest_dx(player_x(&g), d.rect().center().x)).collect();
            if from_player.iter().filter(|dx| dx.abs() <= CUBE_CATCH_RANGE).count() >= CUBE_CATCH_MOST {
                break;
            }
            let right = from_player.iter().filter(|dx| **dx > 0.0).count() * 2 > from_player.len();
            g.combat.health.stay_safe_for(1.0);
            g.update(&PlayerInput { right, left: !right, ..still() }, FRAME);
        }
        g.use_cube();
        caught.extend(used(&g.take_monster_world_events()).0);
    }
    (caught, g)
}

/// 도깨비는 20픽셀씩 어긋나 겹쳐 서서 (D142) 큐브 거리 안에 많이 들어오지만, 먼 데서 걸어오는 데 시간이 걸린다. 그래서 큐브마다 `WAIT`초 모은 뒤 쓴다.
/// 땅이 5,760에서 9,600으로 넓어져서 (US-154) 전의 30초로는 모자란다.
#[test]
fn three_cubes_catch_all_sixty_when_used_in_the_middle_of_the_crowd() {
    const WAIT: f32 = 40.0;
    for seed in 0..12 {
        let (caught, g) = catch_with_three_cubes(seed, WAIT);
        assert_eq!(caught, vec![20, 20, 20], "시드 {seed}");
        assert_eq!((g.gathering.bag.caught_dokkaebis, g.rain_ores_here().len()), (60, 21), "60마리 상까지 나온다");
    }
}

#[test]
fn cubes_reach_over_the_seam_of_the_ground() {
    let mut g = arrived(1);
    g.gathering.bag.cubes = 1;
    stand_at(&mut g, MONSTER_WORLD_LEFT + 30.0);
    g.combat.dokkaebis.list.truncate(1);
    g.combat.dokkaebis.list[0].pos.x = MONSTER_WORLD_LEFT + MONSTER_WORLD_WIDTH - 100.0;
    assert!(g.use_cube());
    assert_eq!(g.gathering.bag.caught_dokkaebis, 1);
}

#[test]
fn a_cube_is_kept_when_it_cannot_be_used() {
    // 가까이에 없다
    let mut g = arrived(1);
    g.gathering.bag.cubes = 1;
    put_dokkaebis(&mut g, &[740.0]);
    assert_eq!(g.why_cant_use_cube(), Some(CantUse::NoDokkaebiNear));
    assert_eq!(CantUse::NoDokkaebiNear.text(), "가까이에 도깨비가 없어요");
    assert!(!g.use_cube());
    // 하나도 없다
    let mut empty = arrived(1);
    put_dokkaebis(&mut empty, &[50.0]);
    assert_eq!(empty.why_cant_use_cube(), Some(CantUse::NoneLeft));
    assert!(!empty.use_cube());
    // 해변 (`?qa`로 부른 도깨비가 옆에 있어도)
    let mut beach = Game::new(CharacterKind::Niro, 1);
    beach.gathering.bag.cubes = 1;
    beach.spawn_dokkaebi_near_player();
    assert_eq!(beach.why_cant_use_cube(), Some(CantUse::OnlyInMonsterWorld));
    assert!(!beach.use_cube());
    // 쓰러졌다
    let mut down = arrived(1);
    down.gathering.bag.cubes = 1;
    put_dokkaebis(&mut down, &[50.0]);
    down.combat.health.lose_from_quiz(1000);
    assert!(!down.use_cube());
    for (g, name) in [(g, "멀다"), (beach, "해변"), (down, "쓰러짐")] {
        assert_eq!((g.gathering.bag.cubes, g.gathering.bag.caught_dokkaebis), (1, 0), "{name}");
    }
}

#[test]
fn cubes_and_caught_dokkaebis_stay_in_the_bag_and_new_cubes_come_next_night() {
    let mut g = arrived(1);
    g.gathering.bag.cubes = 3;
    put_dokkaebis(&mut g, &[100.0, 200.0, 900.0]);
    assert!(g.use_cube());
    let first_night: Vec<Rect> = g.cubes_here().to_vec();
    go_to_morning(&mut g);
    assert_eq!((g.gathering.bag.cubes, g.gathering.bag.caught_dokkaebis), (2, 2));
    assert_eq!(ore_counts(&g), vec![0; 7], "다 못 잡으면 상이 없다");
    assert_eq!(g.gathering.bag.dia_rarelite_armors, 0);
    go_in(&mut g);
    assert_eq!((g.cubes_here().len(), g.combat.dokkaebis.list.len()), (3, 60));
    assert_ne!(g.cubes_here(), first_night, "밤마다 자리가 다르다");
}

#[test]
fn catching_does_not_count_for_the_mission() {
    let mut g = Game::new(CharacterKind::Niro, 1);
    g.missions.turned_on = vec![MissionKind::Monsters];
    go_in(&mut g);
    g.gathering.bag.cubes = 1;
    // "몬스터 잡기" 미션이 있는 채로 쓴다
    g.missions.give_night_mission(g.clock.day_number());
    let before = g.mission_now().expect("미션이 있다");
    assert_eq!(before.kind, MissionKind::Monsters);
    put_dokkaebis(&mut g, &[50.0, 100.0, 4000.0]);
    assert!(g.use_cube());
    g.update(&still(), FRAME);
    assert_eq!(g.gathering.bag.caught_dokkaebis, 2);
    assert_eq!(g.mission_now(), Some(before), "미션 수는 그대로");
}

// ---- 60마리 상 (US-158) ----

/// 도깨비 하나를 큐브로 잡아 상을 받는다.
fn catch_the_last_one(g: &mut Game) {
    g.gathering.bag.cubes = 1;
    put_dokkaebis(g, &[100.0]);
    assert!(g.use_cube());
}

fn all_defeated_count(events: &[MonsterWorldEvent]) -> usize {
    events.iter().filter(|e| matches!(e, MonsterWorldEvent::AllDefeated { .. })).count()
}

#[test]
fn every_ore_falls_three_times_and_walking_picks_them_all() {
    let mut g = arrived(1);
    let hp = g.combat.health.hp();
    catch_the_last_one(&mut g);
    assert_eq!(all_defeated_count(&g.take_monster_world_events()), 1);
    assert_eq!(g.gathering.bag.dia_rarelite_armors, 1, "갑옷은 바로 가방에");
    assert_eq!(g.rain_ores_here().len(), 21);
    let x = player_x(&g);
    for ore in g.rain_ores_here() {
        assert!(ore.rect.y + ore.rect.h <= 0.0, "화면 위에서 시작한다");
        assert!(shortest_dx(x, ore.rect.center().x).abs() + ore.rect.w / 2.0 < SCREEN_WIDTH / 2.0, "한 화면에 다 보인다");
    }
    for ore in ORES {
        assert_eq!(g.rain_ores_here().iter().filter(|o| o.what == ore).count(), 3, "{ore:?}");
    }
    // 가만히 서 있으면 머리 위로 떨어져도 안 다치고, 발밑 것만 주워진다
    for _ in 0..60 * 8 {
        g.update(&still(), FRAME);
    }
    assert_eq!(g.combat.health.hp(), hp, "맞아도 안 다친다");
    assert!(g.rain_ores_here().iter().all(|o| o.rect.y + o.rect.h == GROUND_Y), "모두 땅에 놓였다");
    let left = g.rain_ores_here().len();
    assert!((17..21).contains(&left), "{left}");
    // 오른쪽 끝까지, 그리고 왼쪽 끝까지 걸어서 모두 줍는다
    for (seconds, right) in [(2.5, true), (5.0, false)] {
        for _ in 0..(seconds / FRAME) as usize {
            g.update(&PlayerInput { right, left: !right, ..still() }, FRAME);
        }
    }
    assert!(g.rain_ores_here().is_empty());
    assert_eq!(ore_counts(&g), vec![3; 7]);
    assert_eq!(g.gathering.bag.count(Material::Wood), 0);
    let mut picked = g.take_monster_world_events();
    picked.retain(|e| !matches!(e, MonsterWorldEvent::PlaceEntered { .. })); // 왼쪽 끝은 옆 곳이다 (US-154)
    assert_eq!(picked.len(), 21);
    assert!(picked.iter().all(|e| matches!(e, MonsterWorldEvent::OrePicked { .. })));
    // 아침에 또 들어오지 않는다
    go_to_morning(&mut g);
    assert_eq!(ore_counts(&g), vec![3; 7]);
    assert!(!g.take_monster_world_events().iter().any(|e| matches!(e, MonsterWorldEvent::LeftOresPutInBag { .. })));
}

#[test]
fn ores_in_the_air_are_not_picked_up() {
    let mut g = arrived(1);
    catch_the_last_one(&mut g);
    for _ in 0..60 * 8 {
        let landed_before = g.rain_ores_here().iter().filter(|o| o.rect.y + o.rect.h == GROUND_Y).count();
        g.take_monster_world_events();
        g.update(&still(), FRAME);
        for event in g.take_monster_world_events() {
            let MonsterWorldEvent::OrePicked { at, .. } = event else { panic!("{event:?} (놓인 것 {landed_before})") };
            assert_eq!(at.y, GROUND_Y - ORE_RAIN_SIZE / 2.0);
        }
    }
}

#[test]
fn ores_left_behind_come_into_the_bag_in_the_morning() {
    // 떨어지는 중이어도, 땅에 놓여 있어도 같다
    for seconds in [0.5, 10.0] {
        let mut g = arrived(1);
        catch_the_last_one(&mut g);
        wait_safely(&mut g, seconds);
        let left = g.rain_ores_here().len() as u32;
        assert!(left > 0);
        g.take_monster_world_events();
        go_to_morning(&mut g);
        assert_eq!(ore_counts(&g), vec![3; 7], "{seconds}초");
        let events = g.take_monster_world_events();
        assert_eq!(events[0], MonsterWorldEvent::LeftOresPutInBag { count: left });
        assert!(matches!(events[1..], [MonsterWorldEvent::Returned { .. }]));
        assert_eq!(g.gathering.bag.dia_rarelite_armors, 1);
    }
}

#[test]
fn the_reward_comes_once_a_night_and_again_the_next_night() {
    let mut g = arrived(1);
    for night in 1..=2 {
        catch_the_last_one(&mut g);
        wait_safely(&mut g, 20.0);
        assert_eq!(all_defeated_count(&g.take_monster_world_events()), 1, "{night}번째 밤");
        go_to_morning(&mut g);
        assert_eq!(all_defeated_count(&g.take_monster_world_events()), 0);
        assert_eq!(g.gathering.bag.dia_rarelite_armors, night);
        assert_eq!(ore_counts(&g), vec![night * 3; 7]);
        if night == 1 {
            go_in(&mut g);
        }
    }
}

#[test]
fn catching_and_defeating_add_up_to_sixty() {
    let mut g = arrived(1);
    g.gathering.bag.cubes = 1;
    put_dokkaebis(&mut g, &[-200.0, 40.0]);
    // 하나는 때려서, 하나는 큐브로
    g.combat.dokkaebis.list[1].hp = 1;
    g.combat.health.stay_safe_for(9.0);
    g.update(&PlayerInput { attack_pressed: true, ..still() }, FRAME);
    assert_eq!(g.combat.dokkaebis.list.len(), 1);
    assert!(g.rain_ores_here().is_empty());
    assert!(g.use_cube());
    assert_eq!(g.rain_ores_here().len(), 21);
}

#[test]
fn the_last_one_gone_on_the_very_last_frame_still_gives_the_reward() {
    // 주사기총은 `update` 밖에서 쓰러뜨리고, 바로 다음 프레임이 06:00이다. 마지막 날(7일째)은 그 프레임에 게임도 끝난다
    for day in [GATE_FIRST_DAY, DAYS_TO_CLEAR] {
        let mut g = Game::new(CharacterKind::Niro, 1);
        g.missions.turn_off_all();
        g.clock.update((day - 1) as f32 * (DAY_SECONDS + NIGHT_SECONDS));
        go_in(&mut g);
        assert_eq!(g.clock.day_number(), day);
        put_dokkaebis(&mut g, &[100.0]);
        g.gathering.bag.syringe_guns = 1;
        assert!(g.fire_syringe_gun());
        g.clock.update(g.clock.seconds_left_in_phase() - FRAME / 2.0);
        let events = g.update(&still(), FRAME);
        assert!(!g.is_in_monster_world());
        let cleared = events.iter().filter(|e| matches!(e, GameEvent::GameCleared)).count();
        assert_eq!(cleared, usize::from(day == DAYS_TO_CLEAR), "{day}일째");
        assert_eq!(all_defeated_count(&g.take_monster_world_events()), 1, "{day}일째");
        assert_eq!((g.gathering.bag.dia_rarelite_armors, ore_counts(&g)), (1, vec![3; 7]), "{day}일째");
    }
}

#[test]
fn a_fallen_player_gets_nothing_more() {
    let mut g = arrived(1);
    catch_the_last_one(&mut g);
    wait_safely(&mut g, 10.0);
    let before = ore_counts(&g);
    g.combat.health.lose_from_quiz(1000);
    for _ in 0..60 {
        g.update(&PlayerInput { right: true, ..still() }, 10.0);
    }
    assert!(g.is_over() && g.is_in_monster_world());
    assert_eq!(ore_counts(&g), before);
}

// ---- 다이아레어라이트 갑옷 (US-158) ----

#[test]
fn the_armor_keeps_the_player_safe_for_24_game_minutes() {
    let mut g = arrived(1);
    g.gathering.bag.dia_rarelite_armors = 1;
    assert_eq!(g.why_cant_wear_dia_rarelite_armor(), None);
    assert!(g.wear_dia_rarelite_armor());
    assert_eq!((g.gathering.bag.dia_rarelite_armors, g.shop.armor()), (0, Some(Armor::DiaRarelite)));
    assert_eq!(g.shop.armor_seconds_left(), 1440.0);
    assert_eq!(DIA_RARELITE_ARMOR_SECONDS, DIAMOND_ARMOR_SECONDS * 2.0);
    let hp = g.combat.health.hp();
    put_dokkaebis(&mut g, &[60.0]);
    for _ in 0..60 * 10 {
        g.update_with_time_scale(&still(), FRAME, 2.0);
    }
    assert_eq!(g.combat.health.hp(), hp, "방망이에 맞아도 안 다친다");
    assert!((g.shop.armor_seconds_left() - (1440.0 - 20.0)).abs() < 0.1, "게임 속 시간으로 준다");
    // 다 되면 벗겨지고 다시 다친다
    g.shop.wear_armor(1420.0 - 0.01);
    let mut hurt = false;
    for _ in 0..60 * 10 {
        hurt |= g.update(&still(), FRAME).iter().any(|e| matches!(e, GameEvent::Combat(CombatEvent::PlayerHurt { .. })));
    }
    assert!(g.shop.armor().is_none() && hurt);
}

#[test]
fn armor_rules_are_the_same_as_the_shop_armor() {
    let mut g = Game::new(CharacterKind::Niro, 1);
    assert_eq!(g.why_cant_wear_dia_rarelite_armor(), Some(CantUse::NoneLeft));
    assert!(!g.wear_dia_rarelite_armor());
    // 다른 갑옷 위에 입으면 바뀌고 24분부터다. 새 갑옷이 늘 더 길어서 입어서 손해 보는 일은 없다
    g.gathering.bag.dia_rarelite_armors = 2;
    g.shop.put_on_armor(Armor::Diamond);
    assert!(g.wear_dia_rarelite_armor());
    assert_eq!(g.shop.armor_seconds_left(), 1440.0);
    // 이미 입고 있으면 또 입어지지 않고 한 벌도 안 준다
    g.shop.wear_armor(100.0);
    assert_eq!(g.why_cant_wear_dia_rarelite_armor(), Some(CantUse::AlreadyWearing));
    assert_eq!(CantUse::AlreadyWearing.text(), "벌써 입고 있어요");
    assert!(!g.wear_dia_rarelite_armor());
    assert_eq!((g.shop.armor_seconds_left(), g.gathering.bag.dia_rarelite_armors), (1340.0, 1));
    // 벗겨지면 다시 입을 수 있다. 상점이 열려 있으면 안 입는다
    g.shop.wear_armor(1340.0);
    assert_eq!(g.why_cant_wear_dia_rarelite_armor(), None);
    g.shop.open();
    assert!(!g.wear_dia_rarelite_armor() && g.why_cant_wear_dia_rarelite_armor().is_none());
    assert_eq!(g.gathering.bag.dia_rarelite_armors, 1);
}

/// 새 갑옷이 `seconds_left`초 남은 게임. 코인은 넉넉하다.
fn wearing_dia_rarelite(seconds_left: f32) -> Game {
    let mut g = Game::new(CharacterKind::Niro, 1);
    g.missions.turn_off_all();
    g.wallet.add(COIN_MAX);
    g.shop.put_on_armor(Armor::DiaRarelite);
    g.shop.wear_armor(DIA_RARELITE_ARMOR_SECONDS - seconds_left);
    g
}

const SHORT_ARMORS: [(ShopItem, SurpriseItem, Armor); 2] = [
    (ShopItem::RainbowArmor, SurpriseItem::RainbowArmor, Armor::Rainbow),
    (ShopItem::DiamondArmor, SurpriseItem::DiamondArmor, Armor::Diamond),
];

#[test]
fn the_shop_does_not_sell_an_armor_that_would_make_the_time_shorter() {
    for (item, _, armor) in SHORT_ARMORS {
        let mut g = wearing_dia_rarelite(armor.seconds() + 1.0);
        let coins = g.wallet.coins();
        assert_eq!(g.buy(item), Err(CantBuy::BetterArmorOn));
        assert_eq!(CantBuy::BetterArmorOn.text(), "지금 갑옷이 더 좋아요");
        assert!(g.buy_rows().iter().any(|row| row.item == item && !row.can_buy && row.reason == Some(CantBuy::BetterArmorOn)));
        assert_eq!((g.wallet.coins(), g.shop.armor(), g.shop.armor_seconds_left()), (coins, Some(Armor::DiaRarelite), armor.seconds() + 1.0));
        // 남은 시간이 더 짧아졌으면 살 수 있다
        let mut g = wearing_dia_rarelite(armor.seconds() - 1.0);
        assert_eq!(g.buy(item), Ok(()));
        assert_eq!((g.shop.armor(), g.shop.armor_seconds_left()), (Some(armor), armor.seconds()));
    }
}

#[test]
fn an_armor_from_a_box_never_makes_the_time_shorter() {
    for (_, surprise, armor) in SHORT_ARMORS {
        for (left, kept) in [(armor.seconds() + 1.0, true), (armor.seconds() - 1.0, false)] {
            let mut g = wearing_dia_rarelite(left);
            let body = g.player.rect();
            g.boxes.drop_item(surprise, body, &g.world);
            for _ in 0..120 {
                g.update(&still(), 1.0 / 600.0);
            }
            assert!(g.boxes.items.is_empty(), "주웠다");
            assert_eq!(g.shop.armor(), Some(if kept { Armor::DiaRarelite } else { armor }), "{surprise:?} {left}초");
            assert!((g.shop.armor_seconds_left() - if kept { left } else { armor.seconds() }).abs() < 0.5);
        }
    }
}

#[test]
fn shop_armors_still_replace_each_other_as_before() {
    let mut g = Game::new(CharacterKind::Niro, 1);
    g.wallet.add(COIN_MAX);
    for (item, armor) in [(ShopItem::DiamondArmor, Armor::Diamond), (ShopItem::RainbowArmor, Armor::Rainbow), (ShopItem::RainbowArmor, Armor::Rainbow)] {
        assert_eq!(g.buy(item), Ok(()));
        assert_eq!((g.shop.armor(), g.shop.armor_seconds_left()), (Some(armor), armor.seconds()));
    }
}

// ---- 걷는 그림과 선 그림 (REVIEW-039 4번), 애서열매 글 (BUG-050) ----

#[test]
fn dokkaebis_do_not_flicker_between_walking_and_standing() {
    let (mut changes, mut shortest) = (0, f32::MAX);
    for seed in 0..3 {
        let mut g = arrived(seed);
        let mut random = SeededRandom::new(seed + 40);
        let mut input = still();
        // 도깨비마다 (선 그림인지, 그 그림이 된 지 몇 초인지)
        let mut looks = vec![(false, 0.0_f32); 60];
        for frame in 0..60 * 60 {
            if frame % 20 == 0 {
                let pick = random.next_unit();
                input = PlayerInput { right: pick < 0.35, left: pick > 0.65, ..still() };
            }
            g.combat.health.stay_safe_for(1.0);
            g.update(&input, FRAME);
            for (dokkaebi, look) in g.combat.dokkaebis.list.iter().zip(&mut looks) {
                look.1 += FRAME;
                if dokkaebi.state != DokkaebiState::Walking {
                    // 방망이 그림은 따로다. 다시 걸을 때부터 새로 센다
                    *look = (false, 100.0);
                } else if dokkaebi.is_waiting != look.0 {
                    changes += 1;
                    shortest = shortest.min(look.1);
                    *look = (dokkaebi.is_waiting, 0.0);
                }
            }
        }
    }
    assert!(changes > 50, "{changes}번 바뀌는 동안");
    assert!(shortest >= DOKKAEBI_LOOK_HOLD_SECONDS - FRAME, "가장 짧은 그림 {shortest}초");
}

#[test]
fn ender_fruit_words_fit_the_place() {
    let mut g = Game::new(CharacterKind::Niro, 1);
    let mut words = Vec::new();
    for there in [false, true] {
        if there {
            g.missions.turn_off_all();
            go_in(&mut g);
        }
        g.gathering.bag.ender_fruits = 1;
        g.gathering.bag.has_ender_power = false;
        assert!(g.eat_ender_fruit());
        let events = g.take_item_events();
        let [ItemEvent::EnderFruitEaten { at }] = events[..] else { panic!("{events:?}") };
        words.push(ItemEvent::ender_fruit_eaten_text(at));
    }
    assert_eq!(words, ["애서열매를 먹었어요! 해변 바닷가에서 쿵 해 봐요", "애서열매를 먹었어요! 여기서 쿵 해 봐요"]);
}

// ---- `?qa` ----

#[test]
fn qa_gives_cubes_and_leaves_one_dokkaebi() {
    let mut g = Game::new(CharacterKind::Niro, 1);
    assert!(g.put_cubes_in_bag());
    assert_eq!(g.gathering.bag.cubes, 3);
    assert!(!g.leave_only_one_dokkaebi(), "해변에서는 안 된다");
    g.missions.turn_off_all();
    go_in(&mut g);
    let x = player_x(&g);
    let away = |g: &Game| g.combat.dokkaebis.list.iter().map(|d| shortest_dx(x, d.rect().center().x).abs()).fold(f32::MAX, f32::min);
    let nearest = away(&g);
    assert!(g.leave_only_one_dokkaebi());
    assert_eq!((g.combat.dokkaebis.list.len(), away(&g)), (1, nearest));
    g.update(&still(), FRAME);
    assert!(g.rain_ores_here().is_empty());
    assert!(g.use_cube(), "{:?}", g.why_cant_use_cube());
    assert_eq!(g.rain_ores_here().len(), 21);
    assert!(!g.leave_only_one_dokkaebi(), "이제 없다");
    g.combat.health.lose_from_quiz(1000);
    assert!(!g.put_cubes_in_bag());
}

// ---- 재기 (숫자는 `--ignored --nocapture`로 본다) ----

/// 큐브 셋으로 몇 마리나 잡는지. 시작하자마자 쓸 때와, 한자리에서 도깨비를 모은 뒤 쓸 때.
#[test]
#[ignore = "잴 때만 돌린다"]
fn measure_how_many_a_cube_catches() {
    for wait in [0.0, 10.0, 30.0, 60.0, 120.0] {
        let mut g = arrived(1);
        g.gathering.bag.cubes = 3;
        let mut caught = Vec::new();
        for _ in 0..3 {
            wait_safely(&mut g, wait);
            let before = g.gathering.bag.caught_dokkaebis;
            g.use_cube();
            caught.push(g.gathering.bag.caught_dokkaebis - before);
        }
        println!("{wait}초씩 기다렸다가: {caught:?}");
    }
}

/// 시드마다 다른 곳에 서서 큐브마다 `wait`초씩 모은 뒤 쓰면 몇 마리씩 들어가는지 (US-154의 넓은 땅).
#[test]
#[ignore = "잴 때만 돌린다"]
fn measure_three_cubes_after_waiting_on_one_spot() {
    for wait in [10.0, 20.0, 30.0, 40.0, 50.0, 60.0] {
        for seed in 0..4 {
            println!("{wait}초씩, 시드 {seed}: {:?}", catch_with_three_cubes(seed, wait).0);
        }
    }
}

/// 가만히 서서 도깨비가 모이는 동안 방망이(도끼) 한 번과 큐브 하나가 몇 마리에 닿는지 (D142).
#[test]
#[ignore = "숫자를 재는 시험. 필요할 때만 --ignored --nocapture"]
fn measure_how_many_one_swing_and_one_cube_reach() {
    let mut g = Game::new(CharacterKind::Niro, 1);
    g.missions.turn_off_all();
    assert!(g.go_to_monster_world());
    for second in 1..=100 {
        for _ in 0..60 {
            g.combat.health.stay_safe_for(1.0);
            g.update(&PlayerInput::default(), FRAME);
        }
        if ![5, 10, 20, 30, 45, 60, 80, 100].contains(&second) || !g.is_in_monster_world() {
            continue;
        }
        let body = g.player.rect();
        let reached = |facing, range| g.combat.dokkaebis.list.iter().filter(|d| logic::combat::is_reached(body, facing, range, d.rect())).count();
        let near = g.combat.dokkaebis.list.iter().filter(|d| d.rect().center().distance(body.center()) <= CUBE_CATCH_RANGE).count();
        println!(
            "{second}초: 맨손 {}/{}, 도끼 {}/{} (왼쪽/오른쪽), 큐브 거리 안 {near} (잡는 것은 {})",
            reached(Facing::Left, PLAYER_ATTACK_RANGE), reached(Facing::Right, PLAYER_ATTACK_RANGE),
            reached(Facing::Left, AXE_RANGE), reached(Facing::Right, AXE_RANGE), near.min(CUBE_CATCH_MOST),
        );
    }
}
