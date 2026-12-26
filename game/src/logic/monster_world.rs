//! 몬스터 세계 (US-153·US-157, D126~D130): 저승문 너머의 넓은 땅. 도깨비 60마리가 흩어져 있고, 아침이 오면 저절로 돌아온다.
//!
//! - 땅은 해변 맵처럼 옆으로 이어진다. 상자·집·동굴·미스·시민은 없다.
//! - 들어가고, 싸우고, 돌아오는 때는 `Game`이 맡는다. 여기 있는 동안 원래 맵은 멈춘다.

use super::monster::free_ground_x;
use super::world::{shortest_dx, World};
use crate::config::{
    DOKKAEBI_WIDTH, MONSTER_WORLD_ALL_DEFEATED_TEXT, MONSTER_WORLD_ARRIVAL_X, MONSTER_WORLD_ARRIVED_TEXT, MONSTER_WORLD_CLEAR_AROUND,
    MONSTER_WORLD_DOKKAEBI_COUNT, MONSTER_WORLD_RETURNED_TEXT, MONSTER_WORLD_ROOSTER_TEXT, MONSTER_WORLD_WIDTH, PLAYER_WIDTH,
};
use macroquad::math::Vec2;

/// 화면(로건)이 보고 글·소리·하얀 화면을 낼 일. `Game::take_monster_world_events`로 받는다.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MonsterWorldEvent {
    /// 저승문으로 들어와 도착했다. `at`은 도착한 몸 가운데 (몬스터 세계 좌표).
    Arrived { at: Vec2 },
    /// 도깨비 60마리가 모두 없어졌다. 한 번 들어가면 많아야 한 번 온다. `at`은 주인공 몸 가운데.
    AllDefeated { at: Vec2 },
    /// 아침이 되어 원래 맵으로 돌아왔다. `at`은 돌아온 몸 가운데 (원래 맵 좌표).
    Returned { at: Vec2 },
}

impl MonsterWorldEvent {
    /// 차례로 보여 줄 글.
    pub fn texts(self) -> &'static [&'static str] {
        match self {
            MonsterWorldEvent::Arrived { .. } => &[MONSTER_WORLD_ARRIVED_TEXT],
            MonsterWorldEvent::AllDefeated { .. } => &[MONSTER_WORLD_ALL_DEFEATED_TEXT],
            MonsterWorldEvent::Returned { .. } => &[MONSTER_WORLD_ROOSTER_TEXT, MONSTER_WORLD_RETURNED_TEXT],
        }
    }
}

/// 지금 들어가 있는 몬스터 세계. 도깨비들은 `Combat::dokkaebis`에 있다.
pub struct MonsterWorld {
    pub ground: World,
    /// 저승문을 연 자리 (원래 맵의 몸 가운데 x). 여기로 돌아온다.
    pub opened_from_x: f32,
    /// 모두 잡았다고 이미 알렸으면 true.
    pub all_defeated_told: bool,
}

impl MonsterWorld {
    pub fn new(opened_from_x: f32) -> MonsterWorld {
        MonsterWorld { ground: World::monster_world(), opened_from_x, all_defeated_told: false }
    }
}

/// 도깨비들이 처음 서 있는 자리 (몸 가운데 x). 도착 자리 둘레만 비우고 온 땅에 고르게 흩어져 있다.
pub fn dokkaebi_spots() -> Vec<f32> {
    let empty = MONSTER_WORLD_CLEAR_AROUND + DOKKAEBI_WIDTH / 2.0;
    let between = (MONSTER_WORLD_WIDTH - empty * 2.0) / (MONSTER_WORLD_DOKKAEBI_COUNT - 1) as f32;
    (0..MONSTER_WORLD_DOKKAEBI_COUNT).map(|i| MONSTER_WORLD_ARRIVAL_X + empty + i as f32 * between).collect()
}

/// 원래 맵에서 `from_x`에 가장 가까운, 몸이 들어가는 빈 땅 (몸 가운데 x). 상자·바위·구멍을 피한다.
pub fn free_spot_to_return(map: &World, from_x: f32) -> f32 {
    let wanted = from_x - PLAYER_WIDTH / 2.0;
    let left = free_ground_x(wanted, -1.0, PLAYER_WIDTH, map);
    let right = free_ground_x(wanted, 1.0, PLAYER_WIDTH, map);
    let nearest = if shortest_dx(wanted, left).abs() < shortest_dx(wanted, right).abs() { left } else { right };
    nearest + PLAYER_WIDTH / 2.0
}
