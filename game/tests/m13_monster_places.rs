//! M13 몬스터 세계 다섯 곳 시험 (수산나, US-154): 순서와 이름, 들어설 때 알리기, 다리, 도깨비와 큐브 나누기, `?qa` 옮기기.

#[path = "../src/config.rs"]
#[allow(dead_code)]
mod config;
#[allow(dead_code)]
#[path = "../src/logic/mod.rs"]
mod logic;

use config::*;
use logic::character::CharacterKind;
use logic::game::Game;
use logic::monster_world::{MonsterPlace, MonsterWorldEvent};
use logic::player::PlayerInput;
use logic::world::{really_overlaps, shortest_dx, World};
use macroquad::math::{vec2, Rect};

const FRAME: f32 = 1.0 / 60.0;
const NAMES: [&str; 5] = ["도깨비산", "도깨비 화산", "도깨비 상점", "도깨비 바다", "도깨비 강"];

fn still() -> PlayerInput {
    PlayerInput::default()
}

fn walk(right: bool) -> PlayerInput {
    PlayerInput { right, left: !right, ..still() }
}

/// 몬스터 세계에 막 도착한 게임과 그때 온 일들.
fn just_arrived(seed: u32) -> (Game, Vec<MonsterWorldEvent>) {
    let mut g = Game::new(CharacterKind::Niro, seed);
    g.missions.turn_off_all();
    assert!(g.go_to_monster_world());
    let events = g.take_monster_world_events();
    (g, events)
}

fn arrived(seed: u32) -> Game {
    just_arrived(seed).0
}

fn player_x(g: &Game) -> f32 {
    g.player.rect().center().x
}

fn stand_at(g: &mut Game, center_x: f32) {
    g.player.pos = vec2(center_x - PLAYER_WIDTH / 2.0, GROUND_Y - PLAYER_HEIGHT);
}

/// 다치지 않고 한 프레임. 그동안 생긴 일을 돌려준다.
fn step(g: &mut Game, input: &PlayerInput) -> Vec<MonsterWorldEvent> {
    g.combat.health.stay_safe_for(1.0);
    g.update(input, FRAME);
    g.take_monster_world_events()
}

fn entered(events: &[MonsterWorldEvent]) -> Vec<MonsterPlace> {
    events.iter().filter_map(|e| if let MonsterWorldEvent::PlaceEntered { place, .. } = e { Some(*place) } else { None }).collect()
}

fn hot_count(events: &[MonsterWorldEvent]) -> usize {
    events.iter().filter(|e| matches!(e, MonsterWorldEvent::HotBridge { .. })).count()
}

// ---- 순서와 이름 ----

#[test]
fn five_places_in_order_cover_the_whole_ground() {
    assert_eq!(MONSTER_WORLD_WIDTH, 9_600.0);
    assert_eq!(MonsterPlace::ALL.map(MonsterPlace::name), NAMES);
    let ground = World::monster_world();
    for (i, place) in MonsterPlace::ALL.into_iter().enumerate() {
        let area = place.area();
        assert_eq!((area.x, area.w), (MONSTER_WORLD_LEFT + i as f32 * 1920.0, 1920.0));
        for x in [area.x, area.center().x, area.x + area.w - 0.1] {
            assert_eq!(MonsterPlace::at(x), place);
            assert_eq!(ground.place_name_at(x), NAMES[i]);
        }
    }
    // 이음매 너머: 강 다음은 다시 도깨비산이다
    assert_eq!(MonsterPlace::at(MONSTER_WORLD_LEFT - 1.0), MonsterPlace::River);
    assert_eq!(MonsterPlace::at(MONSTER_WORLD_LEFT + MONSTER_WORLD_WIDTH + 1.0), MonsterPlace::Mountain);
}

#[test]
fn arriving_tells_the_world_first_and_then_the_mountain() {
    let (g, events) = just_arrived(1);
    let at = g.player.rect().center();
    assert_eq!(events, vec![MonsterWorldEvent::Arrived { at }, MonsterWorldEvent::PlaceEntered { place: MonsterPlace::Mountain, at }]);
    assert_eq!(events[0].texts(), ["몬스터 세계에 왔어요!"]);
    assert_eq!(events[1].texts(), ["도깨비산에 왔어요!"]);
    assert_eq!(g.place_name(), "도깨비산");
}

#[test]
fn walking_all_the_way_around_tells_each_place_once_in_both_directions() {
    use MonsterPlace::*;
    for (right, order) in [(true, [Volcano, Shop, Sea, River, Mountain]), (false, [River, Sea, Shop, Volcano, Mountain])] {
        let mut g = arrived(1);
        g.combat.dokkaebis.list.truncate(1);
        let hp = g.combat.health.hp();
        let mut events = Vec::new();
        for _ in 0..(MONSTER_WORLD_WIDTH / PLAYER_WALK_SPEED / FRAME) as usize {
            let before = player_x(&g);
            for event in step(&mut g, &walk(right)) {
                if let MonsterWorldEvent::PlaceEntered { place, at } = event {
                    assert_eq!((MonsterPlace::at(at.x), g.place_name()), (place, place.name()));
                    assert_eq!(event.texts(), [format!("{}에 왔어요!", place.name())]);
                }
                events.push(event);
            }
            let moved = shortest_dx(before, player_x(&g)).abs();
            assert!((moved - PLAYER_WALK_SPEED * FRAME).abs() < 0.1, "막히거나 튀지 않는다: {moved}");
            assert!(g.player.on_ground && g.player.pos.y == GROUND_Y - PLAYER_HEIGHT, "빠지지 않는다");
        }
        assert_eq!(entered(&events), order);
        assert_eq!(hot_count(&events), 1, "바다 다리에서만");
        assert_eq!(g.combat.health.hp(), hp);
    }
}

#[test]
fn going_back_and_forth_at_a_border_does_not_repeat_the_words() {
    let mut g = arrived(1);
    g.combat.dokkaebis.list.truncate(1);
    let border = MonsterPlace::Volcano.area().x;
    stand_at(&mut g, border - 60.0);
    step(&mut g, &still());
    let mut told = Vec::new();
    // 20초 동안 경계를 왔다 갔다 한다 (0.5초마다 돌아선다)
    let mut crossings = 0;
    for frame in 0..60 * 20 {
        let before = g.place_name();
        told.extend(entered(&step(&mut g, &walk(frame / 30 % 2 == 0))));
        crossings += (g.place_name() != before) as u32;
    }
    assert!(crossings > 20, "{crossings}번 넘었다. 이름은 늘 지금 곳이다");
    assert_eq!(told, vec![MonsterPlace::Volcano]);
    // 정말로 돌아가면 다시 말한다
    let mut later = Vec::new();
    for _ in 0..60 * 5 {
        later.extend(entered(&step(&mut g, &walk(false))));
    }
    assert_eq!(later, vec![MonsterPlace::Mountain]);
}

// ---- 이름표와 다리 ----

#[test]
fn every_place_has_one_sign_and_only_sea_and_river_have_a_bridge() {
    for place in MonsterPlace::ALL {
        let (area, sign) = (place.area(), place.sign());
        assert!(sign.x >= area.x && sign.x + sign.w <= area.x + area.w && sign.y + sign.h == GROUND_Y, "{place:?}");
        let bridge = place.bridge();
        assert_eq!(bridge.is_some(), matches!(place, MonsterPlace::Sea | MonsterPlace::River));
        if let Some(bridge) = bridge {
            assert!(bridge.x > sign.x + sign.w + GATE_WIDTH && bridge.x + bridge.w < area.x + area.w);
            assert_eq!(bridge.y, GROUND_Y, "다리 윗면은 걷는 땅과 같다");
        }
    }
}

#[test]
fn the_hot_words_come_once_when_stepping_on_the_sea_bridge() {
    let mut g = arrived(1);
    g.combat.dokkaebis.list.truncate(1);
    let bridge = MonsterPlace::Sea.bridge().unwrap();
    stand_at(&mut g, bridge.x - 20.0);
    assert_eq!(hot_count(&step(&mut g, &still())), 0);
    let hp = g.combat.health.hp();
    // 끝에서 왔다 갔다 하고 점프도 한다
    let mut events = Vec::new();
    for frame in 0..60 * 20 {
        let input = PlayerInput { jump_pressed: frame % 50 == 0, ..walk(frame / 15 % 2 == 0) };
        events.extend(step(&mut g, &input));
    }
    assert_eq!(hot_count(&events), 1);
    let hot = events.iter().find(|e| matches!(e, MonsterWorldEvent::HotBridge { .. })).unwrap();
    assert_eq!(hot.texts(), ["앗 뜨거워!"]);
    assert_eq!(g.combat.health.hp(), hp, "체력은 그대로");
    // 멀리 갔다가 다시 올라서면 또 나온다
    stand_at(&mut g, bridge.x - 300.0);
    assert_eq!(hot_count(&step(&mut g, &still())), 0);
    stand_at(&mut g, bridge.x + 5.0);
    assert_eq!(hot_count(&step(&mut g, &still())), 1);
}

#[test]
fn jumping_over_the_bridge_is_not_stepping_on_it_until_landing() {
    let mut g = arrived(1);
    g.combat.dokkaebis.list.truncate(1);
    stand_at(&mut g, MonsterPlace::Sea.bridge().unwrap().x - 10.0);
    step(&mut g, &still());
    let mut events = step(&mut g, &PlayerInput { jump_pressed: true, ..walk(true) });
    for _ in 0..10 {
        events.extend(step(&mut g, &walk(true)));
    }
    assert!(!g.player.on_ground);
    assert_eq!(hot_count(&events), 0, "아직 하늘에 있다");
    for _ in 0..60 {
        events.extend(step(&mut g, &still()));
    }
    assert_eq!(hot_count(&events), 1);
}

#[test]
fn a_car_crosses_the_bridges_too_and_the_river_is_not_hot() {
    for place in [MonsterPlace::Sea, MonsterPlace::River] {
        let mut g = arrived(1);
        g.combat.dokkaebis.list.truncate(1);
        g.gathering.bag.riding_car = true;
        let bridge = place.bridge().unwrap();
        stand_at(&mut g, bridge.x - 50.0);
        step(&mut g, &still());
        let mut events = Vec::new();
        for _ in 0..72 {
            events.extend(step(&mut g, &walk(true)));
        }
        assert!(player_x(&g) > bridge.x + bridge.w, "{}", player_x(&g));
        assert_eq!(hot_count(&events), (place == MonsterPlace::Sea) as usize);
    }
}

#[test]
fn the_only_thing_to_enter_is_the_shop_door() {
    let mut g = arrived(1);
    g.combat.dokkaebis.list.truncate(1);
    for place in MonsterPlace::ALL {
        for step in 0..192 {
            stand_at(&mut g, place.area().x + step as f32 * 10.0);
            match g.usable_in_reach() {
                None | Some(logic::game::Usable::Cube(_)) => {}
                // US-160부터 도깨비 상점에 들어간다
                Some(logic::game::Usable::DokkaebiShopDoor) => assert_eq!(place, MonsterPlace::Shop),
                other => panic!("{place:?}: {other:?}"),
            }
        }
    }
}

// ---- 도깨비와 큐브 나누기 ----

#[test]
fn sixty_dokkaebis_are_spread_over_all_five_places_and_all_come_closer() {
    let mut g = arrived(1);
    let count_in = |place| g.combat.dokkaebis.list.iter().filter(|d| MonsterPlace::at(d.rect().center().x) == place).count();
    let counts = MonsterPlace::ALL.map(count_in);
    println!("곳마다 도깨비 {counts:?}");
    assert_eq!(counts.iter().sum::<usize>(), 60);
    assert!(counts.iter().all(|count| (9..=14).contains(count)), "{counts:?}");
    let away = |g: &Game| -> Vec<f32> { g.combat.dokkaebis.list.iter().map(|d| shortest_dx(player_x(g), d.rect().center().x).abs()).collect() };
    let before = away(&g);
    for _ in 0..60 * 3 {
        step(&mut g, &still());
    }
    for (before, after) in before.iter().zip(away(&g)) {
        assert!(after < before - 60.0, "가장 먼 것도 걸어온다: {before} → {after}");
    }
}

#[test]
fn cubes_lie_in_three_different_places_away_from_signs_and_bridges() {
    let mut used = [0; 5];
    for seed in 0..500 {
        let g = arrived(seed);
        let mut places: Vec<usize> = g.cubes_here().iter().map(|c| MonsterPlace::at(c.center().x) as usize).collect();
        places.iter().for_each(|place| used[*place] += 1);
        places.sort_unstable();
        places.dedup();
        assert_eq!(places.len(), 3, "시드 {seed}");
        for cube in g.cubes_here() {
            for place in MonsterPlace::ALL {
                assert!(!really_overlaps(*cube, place.sign()), "시드 {seed}: 이름표");
                let over_bridge = place.bridge().map(|b| Rect::new(b.x, 0.0, b.w, GROUND_Y));
                assert!(!over_bridge.is_some_and(|b| really_overlaps(*cube, b)), "시드 {seed}: 다리");
            }
        }
    }
    assert!(used.iter().all(|count| *count > 200), "다섯 곳 모두 골고루: {used:?}");
}

// ---- `?qa` ----

#[test]
fn qa_moves_to_any_place_and_tells_it() {
    let mut g = Game::new(CharacterKind::Niro, 1);
    g.missions.turn_off_all();
    // 해변에서 눌러도 몬스터 세계로 들어가서 그곳에 선다
    for place in MonsterPlace::ALL.into_iter().rev() {
        assert!(g.go_to_monster_place(place));
        assert!(g.is_in_monster_world());
        assert_eq!(g.place_name(), place.name());
        assert_eq!(entered(&g.take_monster_world_events()).last(), Some(&place));
        assert_eq!(entered(&step(&mut g, &still())), vec![], "한 번만 말한다");
        assert!(!really_overlaps(g.player.rect(), place.sign()));
    }
    g.combat.health.lose_from_quiz(1000);
    assert!(!g.go_to_monster_place(MonsterPlace::Sea));
}

// ---- 재기 (숫자는 `--ignored --nocapture`로 본다) ----

#[test]
#[ignore = "잴 때만 돌린다"]
fn measure_how_long_the_far_ones_take_to_come() {
    let mut g = arrived(1);
    let mut near = 0;
    for frame in 0..60 * 200 {
        step(&mut g, &still());
        let now = g.combat.dokkaebis.list.iter().filter(|d| shortest_dx(player_x(&g), d.rect().center().x).abs() <= CUBE_CATCH_RANGE).count();
        if now / 4 > near / 4 {
            println!("{:.0}초: 큐브가 닿는 거리에 {now}마리", frame as f32 / 60.0);
        }
        near = near.max(now);
    }
    let furthest = g.combat.dokkaebis.list.iter().map(|d| shortest_dx(player_x(&g), d.rect().center().x).abs()).fold(0.0, f32::max);
    println!("200초 뒤 가장 먼 도깨비 {furthest:.0}픽셀");
}
