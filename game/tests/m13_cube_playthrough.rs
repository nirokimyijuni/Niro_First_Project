//! M13 큐브와 60마리 상을 처음부터 끝까지 해 보는 시험 (엘리): 단축 없이 맨손, 레벨 1로 들어가 하룻밤(D132, 약 300초)에 할 만한지.
//! 8살 아이처럼 한다: 1초에 두세 번 누르고, 큐브를 캐면 바로 쓰고, 앞의 도깨비는 멈춰서 때린다. 피하거나 물약을 쓰지 않는다.

#[path = "../src/config.rs"]
#[allow(dead_code)]
mod config;
#[allow(dead_code)]
#[path = "../src/logic/mod.rs"]
mod logic;


use logic::character::CharacterKind;
use logic::game::Game;
use logic::player::PlayerInput;
use logic::world::shortest_dx;

const FRAME: f32 = 1.0 / 60.0;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Way {
    /// 큐브로만 걸어가고 그동안은 때리지 않는다. 큐브가 없어지면 때린다.
    CubesFirst,
    /// 큐브로 가다가 손이 닿는 도깨비가 있으면 멈춰서 때린다.
    FightOnTheWay,
    /// 큐브를 아예 안 쓰고 때리기만 한다.
    OnlyFight,
}

#[derive(Debug)]
struct Night {
    seconds: f32,
    fell: bool,
    armor: u32,
    caught: u32,
    lowest_hp_share: f32,
}

fn play(seed: u32, way: Way, press_every: usize) -> Night {
    let mut g = Game::new(CharacterKind::Niro, seed);
    g.missions.turn_off_all();
    assert!(g.go_to_monster_world());
    let mut lowest: f32 = 1.0;
    let mut frame = 0;
    // 하룻밤은 약 300초. 넉넉히 330초에서 끊는다.
    while frame < 60 * 330 && g.is_in_monster_world() && !g.combat.health.is_down() && g.gathering.bag.dia_rarelite_armors == 0 {
        frame += 1;
        let x = g.player.rect().center().x;
        let nearest = |spots: Vec<f32>| spots.into_iter().map(|s| shortest_dx(x, s)).min_by(|a, b| a.abs().total_cmp(&b.abs()));
        let cube = nearest(g.cubes_here().iter().map(|c| c.center().x).collect());
        let enemy = nearest(g.combat.dokkaebis.list.iter().map(|d| d.rect().center().x).collect());
        let press = frame % press_every == 0;
        // 캔 큐브는 1초쯤 뒤에 쓴다
        if g.gathering.bag.cubes > 0 && frame % 60 == 0 {
            g.use_cube();
        }
        let cube = cube.filter(|_| way != Way::OnlyFight);
        let close = enemy.filter(|dx| dx.abs() < 55.0);
        let mut input = PlayerInput::default();
        g.mine_held = false;
        match (cube, close) {
            (Some(dx), _) if dx.abs() < 20.0 => g.mine_held = true,
            (Some(dx), None) => (input.right, input.left) = (dx > 0.0, dx < 0.0),
            (Some(dx), Some(_)) if way == Way::CubesFirst => (input.right, input.left) = (dx > 0.0, dx < 0.0),
            (_, Some(dx)) => {
                // 도깨비 쪽을 보고 때린다
                let turn = press_every > 1 && frame % press_every == press_every - 1;
                (input.right, input.left) = (turn && dx > 0.0, turn && dx < 0.0);
                input.attack_pressed = press;
            }
            (None, None) => {
                if let Some(dx) = enemy {
                    (input.right, input.left) = (dx > 0.0, dx < 0.0);
                }
            }
        }
        g.update(&input, FRAME);
        lowest = lowest.min(g.combat.health.hp() as f32 / g.combat.health.max_hp() as f32);
    }
    Night {
        seconds: frame as f32 / 60.0,
        fell: g.combat.health.is_down(),
        armor: g.gathering.bag.dia_rarelite_armors,
        caught: g.gathering.bag.caught_dokkaebis,
        lowest_hp_share: lowest,
    }
}

/// 가만히 서서 `wait`초 모은 뒤, 때리면서 가장 가까운 도깨비 몸속까지 걸어 들어간다 (겹쳐 서는 D142가 가장 잘 드러난다).
fn walk_into_the_crowd(seed: u32, wait: usize, press_every: usize) -> (Night, usize) {
    let mut g = Game::new(CharacterKind::Niro, seed);
    g.missions.turn_off_all();
    assert!(g.go_to_monster_world());
    let (mut lowest, mut most_hit, mut frame) = (1.0_f32, 0, 0);
    while frame < 60 * 330 && g.is_in_monster_world() && !g.combat.health.is_down() && !g.combat.dokkaebis.list.is_empty() {
        frame += 1;
        let x = g.player.rect().center().x;
        let enemy = g.combat.dokkaebis.list.iter().map(|d| shortest_dx(x, d.rect().center().x)).min_by(|a, b| a.abs().total_cmp(&b.abs()));
        let mut input = PlayerInput::default();
        if let Some(dx) = enemy.filter(|_| frame > wait * 60) {
            (input.right, input.left) = (dx > 10.0, dx < -10.0);
            input.attack_pressed = frame % press_every == 0;
        }
        let events = g.update(&input, FRAME);
        let hit = |e: &&logic::game::GameEvent| {
            use logic::combat::CombatEvent::{DokkaebiDefeated, DokkaebiHit};
            matches!(e, logic::game::GameEvent::Combat(DokkaebiHit { .. } | DokkaebiDefeated { .. }))
        };
        most_hit = most_hit.max(events.iter().filter(hit).count());
        lowest = lowest.min(g.combat.health.hp() as f32 / g.combat.health.max_hp() as f32);
    }
    let bag = &g.gathering.bag;
    let night = Night { seconds: frame as f32 / 60.0, fell: g.combat.health.is_down(), armor: bag.dia_rarelite_armors, caught: bag.caught_dokkaebis, lowest_hp_share: lowest };
    (night, most_hit)
}

#[test]
#[ignore = "숫자를 재는 시험. 필요할 때만 --ignored --nocapture"]
fn measure_walking_into_the_crowd() {
    for wait in [0, 30, 60, 120] {
        let nights: Vec<(Night, usize)> = (1..=20).map(|seed| walk_into_the_crowd(seed, wait, 30)).collect();
        println!(
            "{wait}초 모은 뒤 걸어 들어가기 (30프레임마다): 상 {}/20, 쓰러짐 {}, 걸린 초 평균 {:.0}, 가장 낮은 체력 {:.2}, 한 번에 맞은 가장 많은 수 {}",
            nights.iter().filter(|n| n.0.armor == 1).count(),
            nights.iter().filter(|n| n.0.fell).count(),
            nights.iter().map(|n| n.0.seconds).sum::<f32>() / 20.0,
            nights.iter().map(|n| n.0.lowest_hp_share).fold(1.0, f32::min),
            nights.iter().map(|n| n.1).max().unwrap(),
        );
    }
}

#[test]
#[ignore = "숫자를 재는 시험. 필요할 때만 --ignored --nocapture"]
fn measure_nights() {
    for way in [Way::CubesFirst, Way::FightOnTheWay, Way::OnlyFight] {
        for press_every in [20, 30] {
            let nights: Vec<Night> = (1..=20).map(|seed| play(seed, way, press_every)).collect();
            let won: Vec<f32> = nights.iter().filter(|n| n.armor == 1).map(|n| n.seconds).collect();
            println!(
                "{way:?} {press_every}프레임마다: 상 {}/20, 쓰러짐 {}, 걸린 초 {:?}, 가장 낮은 체력 {:.2}, 쓰러진 초 {:?}",
                won.len(),
                nights.iter().filter(|n| n.fell).count(),
                won.iter().map(|s| s.round() as i32).collect::<Vec<_>>(),
                nights.iter().map(|n| n.lowest_hp_share).fold(1.0, f32::min),
                nights.iter().filter(|n| n.fell).map(|n| (n.seconds.round() as i32, n.caught)).collect::<Vec<_>>()
            );
        }
    }
}

/// 어떤 방법으로 해도 하룻밤(약 300초) 안에 상을 받고 쓰러지지 않는다.
#[test]
fn a_bare_handed_child_can_finish_the_night_and_get_the_armor() {
    for way in [Way::CubesFirst, Way::FightOnTheWay, Way::OnlyFight] {
        for seed in 1..=5 {
            let night = play(seed, way, 30);
            assert!(!night.fell, "{way:?} {seed}: {night:?}");
            assert_eq!(night.armor, 1, "{way:?} {seed}: {night:?}");
            assert!(night.seconds < 300.0, "{way:?} {seed}: {night:?}");
            assert_eq!(night.caught > 0, way != Way::OnlyFight, "{way:?} {seed}: {night:?}");
        }
    }
}
