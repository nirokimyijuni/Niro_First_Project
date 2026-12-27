//! M13 안테나 완료 조건 시험 (엘리): 시작 자리에서 걷기와 점프만으로 뽑힌 자리까지 가서 줍는다 (US-151).

#[path = "../src/config.rs"]
mod config;
#[allow(dead_code)]
#[path = "../src/logic/mod.rs"]
mod logic;

use config::*;
use logic::antenna::{Antenna, AntennaPlace};
use logic::character::CharacterKind;
use logic::game::{Game, Usable};
use logic::player::PlayerInput;
use logic::world::World;

const FRAME: f32 = 1.0 / 60.0;
const WALK_SEEDS: u32 = 300;
/// 낮(300초) 안에 닿아야 한다. 넘으면 실패로 끝난다.
const MAX_FRAMES: usize = 60 * 280;

/// 한 방향으로 걷는다. 앞이 막혀 제자리면 뛴다. `wanted`를 쓸 수 있게 되면 걸린 초를 돌려준다.
fn walk_until(g: &mut Game, wanted: Usable, right: bool) -> Option<f32> {
    let mut last_x = f32::NAN;
    for frame in 0..MAX_FRAMES {
        // 상자 끝에서 미끄러지는 중에는 다음 프레임에 멀어질 수 있어서 땅에 선 뒤에 누른다
        let on_ground = g.player.pos.y + PLAYER_HEIGHT >= GROUND_Y;
        if on_ground && g.usable_in_reach() == Some(wanted) {
            return Some(frame as f32 * FRAME);
        }
        let stuck = (g.player.pos.x - last_x).abs() < 0.5;
        last_x = g.player.pos.x;
        // 퀴즈가 열리면 게임이 멈추므로 닫는다
        if g.math.is_open() {
            g.math.answer_right();
            g.math.wait_after_answer(MATH_RIGHT_SHOW_SECONDS + 1.0);
        }
        g.update(&PlayerInput { left: !right, right, jump_pressed: stuck, attack_pressed: false }, FRAME);
    }
    None
}

fn tap(g: &mut Game) {
    for held in [true, false] {
        g.mine_held = held;
        g.update(&PlayerInput::default(), FRAME);
    }
}

#[test]
fn antenna_can_be_reached_on_foot_from_the_start_in_the_first_day() {
    let mut counts = [0; 5];
    let mut longest = 0.0_f32;
    for seed in 0..WALK_SEEDS {
        let antenna = Antenna::at_random_spot(&World::long_map(seed), &World::cave(), None, &mut Antenna::dice(seed));
        for right in [true, false] {
            let mut g = Game::new(CharacterKind::Niro, seed);
            g.turn_on_antenna();
            let mut seconds = 0.0;
            if antenna.place == AntennaPlace::Cave {
                seconds += walk_until(&mut g, Usable::CaveEntrance, right).unwrap_or_else(|| panic!("시드 {seed}: 동굴 입구에 못 갔다"));
                tap(&mut g);
                assert!(g.in_cave, "시드 {seed}: 낮이라 동굴에 들어간다");
            }
            let to_right = antenna.place != AntennaPlace::Cave && right || antenna.place == AntennaPlace::Cave;
            seconds += walk_until(&mut g, Usable::Antenna, to_right)
                .unwrap_or_else(|| panic!("시드 {seed} {:?} x {} 오른쪽 {right}: 못 갔다", antenna.place, antenna.rect.x));
            tap(&mut g);
            assert!(g.gathering.bag.has_antenna, "시드 {seed} {:?} {:?} 플레이어 {:?} 쓸 것 {:?} 문제 {} 끝 {}", antenna.place, antenna.rect, g.player.rect(), g.usable_in_reach(), g.math.is_open(), g.is_over());
            assert_eq!(g.clock.day_number(), 1);
            assert!(!g.clock.is_night());
            longest = longest.max(seconds);
        }
        counts[antenna.place as usize] += 1;
        if seed < 60 {
            println!("SEED {seed} {:?} {}", antenna.place, antenna.rect.center().x);
        }
    }
    println!("구역별 {counts:?}, 가장 오래 걸린 {longest:.1}초");
    assert!(counts.iter().all(|n| *n > 20), "{counts:?}");
}
