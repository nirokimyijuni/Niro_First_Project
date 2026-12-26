//! 몬스터 세계 (US-153·155·157·158, D126~D132): 저승문 너머의 넓은 땅. 도깨비 60마리가 흩어져 있고, 아침이 오면 저절로 돌아온다.
//!
//! - 땅은 해변 맵처럼 옆으로 이어진다. 상자·집·동굴·미스·시민은 없다.
//! - 들어갈 때마다 도깨비 골 큐브가 땅에 놓인다. 60마리가 모두 없어지면 하늘에서 광석이 떨어진다.
//! - 들어가고, 싸우고, 캐고, 돌아오는 때는 `Game`이 맡는다. 여기 있는 동안 원래 맵은 멈춘다.

use super::gathering::Material;
use super::monster::{free_ground_x, SeededRandom};
use super::world::{really_overlaps, shortest_dx, World};
use crate::config::{
    CUBE_CLEAR_AROUND_ARRIVAL, CUBE_COUNT, CUBE_MINED_TEXT, CUBE_MIN_GAP, CUBE_SIZE, DIA_RARELITE_ARMOR_GOT_TEXT, DOKKAEBI_WIDTH,
    MONSTER_WORLD_ALL_DEFEATED_TEXT, MONSTER_WORLD_ARRIVAL_X, MONSTER_WORLD_ARRIVED_TEXT, MONSTER_WORLD_CLEAR_AROUND,
    MONSTER_WORLD_DOKKAEBI_COUNT, MONSTER_WORLD_RETURNED_TEXT, MONSTER_WORLD_ROOSTER_TEXT, MONSTER_WORLD_WIDTH, ORE_RAIN_EACH,
    ORE_RAIN_FALL_SPEED, ORE_RAIN_GAP, ORE_RAIN_HEIGHT_STEP, ORE_RAIN_MIX, ORE_RAIN_SIZE, PLAYER_WIDTH,
};
use macroquad::math::{Rect, Vec2};

/// 화면(로건)이 보고 글·소리·하얀 화면을 낼 일. `Game::take_monster_world_events`로 받는다.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MonsterWorldEvent {
    /// 저승문으로 들어와 도착했다. `at`은 도착한 몸 가운데 (몬스터 세계 좌표).
    Arrived { at: Vec2 },
    /// 도깨비 골 큐브를 다 캤고 가방에 들어왔다. `at`은 큐브가 있던 가운데.
    CubeMined { at: Vec2 },
    /// 큐브를 썼다. `at`은 주인공 몸 가운데, `caught`는 들어간 도깨비 수 (1 이상).
    /// 바로 뒤에 `DokkaebiCaught`가 그 수만큼, 가까운 도깨비부터 온다.
    CubeUsed { at: Vec2, caught: u32 },
    /// 도깨비 하나가 큐브에 들어갔다. `at`은 도깨비가 있던 몸 가운데. 화면은 여기서 큐브로 빨려 드는 모습을 그린다.
    DokkaebiCaught { at: Vec2 },
    /// 도깨비 60마리가 모두 없어졌다. 한 번 들어가면 많아야 한 번 온다. `at`은 주인공 몸 가운데.
    /// 이때 광석이 떨어지기 시작하고(`Game::rain_ores_here`) 다이아레어라이트 갑옷 한 벌이 가방에 들어왔다.
    AllDefeated { at: Vec2 },
    /// 떨어진 광석 하나를 주워 가방에 넣었다. `at`은 광석 가운데.
    OrePicked { what: Material, at: Vec2 },
    /// 아침이 되어 못 주운 광석 `count`개(1 이상)가 가방에 들어왔다. 바로 뒤에 `Returned`가 온다.
    LeftOresPutInBag { count: u32 },
    /// 아침이 되어 원래 맵으로 돌아왔다. `at`은 돌아온 몸 가운데 (원래 맵 좌표).
    Returned { at: Vec2 },
}

impl MonsterWorldEvent {
    /// 차례로 보여 줄 글. 글이 없는 일은 빈 목록이다.
    pub fn texts(self) -> &'static [&'static str] {
        match self {
            MonsterWorldEvent::Arrived { .. } => &[MONSTER_WORLD_ARRIVED_TEXT],
            MonsterWorldEvent::CubeMined { .. } => &[CUBE_MINED_TEXT],
            MonsterWorldEvent::AllDefeated { .. } => &[MONSTER_WORLD_ALL_DEFEATED_TEXT, DIA_RARELITE_ARMOR_GOT_TEXT],
            MonsterWorldEvent::Returned { .. } => &[MONSTER_WORLD_ROOSTER_TEXT, MONSTER_WORLD_RETURNED_TEXT],
            MonsterWorldEvent::CubeUsed { .. }
            | MonsterWorldEvent::DokkaebiCaught { .. }
            | MonsterWorldEvent::OrePicked { .. }
            | MonsterWorldEvent::LeftOresPutInBag { .. } => &[],
        }
    }
}

/// 하늘에서 떨어지는 중이거나 땅에 놓인 광석 하나 (US-158). 맞아도 다치지 않고, 땅에 닿은 뒤 몸이 닿으면 줍는다.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RainOre {
    pub what: Material,
    /// 차지하는 네모 (왼쪽 위 기준, 몬스터 세계 좌표).
    pub rect: Rect,
}

/// 지금 들어가 있는 몬스터 세계. 도깨비들은 `Combat::dokkaebis`에 있다.
pub struct MonsterWorld {
    pub ground: World,
    /// 저승문을 연 자리 (원래 맵의 몸 가운데 x). 여기로 돌아온다.
    pub opened_from_x: f32,
    /// 모두 잡았다고 이미 알리고 상을 주었으면 true.
    pub all_defeated_told: bool,
    /// 아직 캐지 않은 도깨비 골 큐브의 네모들.
    pub cubes: Vec<Rect>,
    /// 떨어지는 중이거나 아직 줍지 않은 광석들.
    pub ores: Vec<RainOre>,
}

impl MonsterWorld {
    /// `random`은 큐브 자리에만 쓴다.
    pub fn new(opened_from_x: f32, random: &mut SeededRandom) -> MonsterWorld {
        let ground = World::monster_world();
        let cubes = cube_spots(random)
            .into_iter()
            .map(|x| {
                let on_ground = ground.thing_on_ground(x, CUBE_SIZE, CUBE_SIZE);
                Rect { x: ground.wrap_x(on_ground.x), ..on_ground }
            })
            .collect();
        MonsterWorld { ground, opened_from_x, all_defeated_told: false, cubes, ores: Vec::new() }
    }

    /// 광석 비를 내린다: 7종이 `ORE_RAIN_EACH`개씩, `center_x` 둘레의 화면 위에서 떨어지기 시작한다.
    pub fn start_ore_rain(&mut self, center_x: f32) {
        let kinds: Vec<Material> = Material::ALL.into_iter().filter(|what| *what != Material::Wood).collect();
        let count = kinds.len() * ORE_RAIN_EACH;
        for i in 0..count {
            let from_middle = (i as f32 - (count - 1) as f32 / 2.0) * ORE_RAIN_GAP;
            let x = self.ground.wrap_x(center_x + from_middle - ORE_RAIN_SIZE / 2.0);
            let turn = i * ORE_RAIN_MIX % count;
            let y = -ORE_RAIN_SIZE - turn as f32 * ORE_RAIN_HEIGHT_STEP;
            self.ores.push(RainOre { what: kinds[i % kinds.len()], rect: Rect::new(x, y, ORE_RAIN_SIZE, ORE_RAIN_SIZE) });
        }
    }

    /// 광석을 `dt`초 떨어뜨리고, 땅에 놓인 것 가운데 `body`에 닿은 것을 빼서 돌려준다.
    pub fn drop_and_pick_ores(&mut self, dt: f32, body: Rect) -> Vec<RainOre> {
        let landing_y = self.ground.ground_y - ORE_RAIN_SIZE;
        let mut picked = Vec::new();
        self.ores.retain_mut(|ore| {
            ore.rect.y = (ore.rect.y + ORE_RAIN_FALL_SPEED * dt.max(0.0)).min(landing_y);
            let is_picked = ore.rect.y >= landing_y && really_overlaps(ore.rect, body);
            if is_picked {
                picked.push(*ore);
            }
            !is_picked
        });
        picked
    }
}

/// 도깨비들이 처음 서 있는 자리 (몸 가운데 x). 도착 자리 둘레만 비우고 온 땅에 고르게 흩어져 있다.
pub fn dokkaebi_spots() -> Vec<f32> {
    let empty = MONSTER_WORLD_CLEAR_AROUND + DOKKAEBI_WIDTH / 2.0;
    let between = (MONSTER_WORLD_WIDTH - empty * 2.0) / (MONSTER_WORLD_DOKKAEBI_COUNT - 1) as f32;
    (0..MONSTER_WORLD_DOKKAEBI_COUNT).map(|i| MONSTER_WORLD_ARRIVAL_X + empty + i as f32 * between).collect()
}

/// 큐브가 놓일 자리 (가운데 x). 도착 자리 둘레를 뺀 땅을 큐브 수만큼 똑같이 나누고 칸마다 하나씩 뽑는다.
/// 칸 끝에서 뽑지 않는 폭이 `CUBE_MIN_GAP`이라 어떻게 뽑아도 서로 그만큼 떨어진다.
fn cube_spots(random: &mut SeededRandom) -> Vec<f32> {
    let part = (MONSTER_WORLD_WIDTH - CUBE_CLEAR_AROUND_ARRIVAL * 2.0) / CUBE_COUNT as f32;
    let first = MONSTER_WORLD_ARRIVAL_X + CUBE_CLEAR_AROUND_ARRIVAL + CUBE_MIN_GAP / 2.0;
    (0..CUBE_COUNT).map(|i| first + i as f32 * part + random.next_unit() * (part - CUBE_MIN_GAP)).collect()
}

/// 원래 맵에서 `from_x`에 가장 가까운, 몸이 들어가는 빈 땅 (몸 가운데 x). 상자·바위·구멍을 피한다.
pub fn free_spot_to_return(map: &World, from_x: f32) -> f32 {
    let wanted = from_x - PLAYER_WIDTH / 2.0;
    let left = free_ground_x(wanted, -1.0, PLAYER_WIDTH, map);
    let right = free_ground_x(wanted, 1.0, PLAYER_WIDTH, map);
    let nearest = if shortest_dx(wanted, left).abs() < shortest_dx(wanted, right).abs() { left } else { right };
    nearest + PLAYER_WIDTH / 2.0
}
