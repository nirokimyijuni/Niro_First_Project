//! 안테나 (US-151, D123·D124): 새 게임마다 맵이나 동굴 어딘가에 하나 놓여 있고, 주우면 가방에 들어간다.
//! 저승문을 열면 사라지고, 다음 날 아침 다른 구역에 새 안테나가 생긴다 (US-163, D140).
//!
//! - 자리는 게임 시드로 만든 안테나 주사위로 생길 때마다 뽑고, 쓸 때까지 그대로다. 먼저 구역을 고르게 뽑고, 그 안에서 자리를 뽑는다.
//! - 동굴에서는 광석 덩이 사이 틈 하나를 고르게 뽑는다 (BUG-047).
//! - 집 안에는 안 나온다 (아이 결정). 집 그림에 가리는 곳도 피한다.
//! - 켜고 끄기, 줍기, 가방에 넣기는 `Game`이 맡는다.

use super::monster::SeededRandom;
use super::world::World;
use crate::config::{
    ANTENNA_CLEAR_AROUND, ANTENNA_FALLBACK_X, ANTENNA_HIDE_SPOT_WIDTH, ANTENNA_HOUSE_LEFT, ANTENNA_HOUSE_RIGHT, ANTENNA_SEED_MIX,
    ANTENNA_SIZE, ANTENNA_SPOT_TRIES, CITIZEN_WIDTH, CITIZEN_XS, HIDE_SPOTS, ORE_LUMP_HEIGHT, ORE_LUMP_WIDTH, ORE_LUMP_XS,
    PLAYER_SPAWN_X, PLAYER_WIDTH, SCREEN_WIDTH,
};
use macroquad::math::Rect;

/// 안테나가 있는 구역. 앞의 넷은 `PLACE_NAMES`와 같은 순서다. 지도(US-149)는 이것을 보고 글을 만든다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AntennaPlace {
    Beach,
    Volcano,
    Mountain,
    /// 집 바깥 근처. 집 안이 아니다.
    NearHome,
    /// 동굴 안. 자리는 동굴 좌표다.
    Cave,
}

impl AntennaPlace {
    pub const ALL: [AntennaPlace; 5] =
        [AntennaPlace::Beach, AntennaPlace::Volcano, AntennaPlace::Mountain, AntennaPlace::NearHome, AntennaPlace::Cave];

    /// 이 구역의 왼쪽 끝 x. 구역마다 화면 하나 폭이고, 동굴은 동굴 좌표라 0이다.
    fn left(self) -> f32 {
        if self == AntennaPlace::Cave {
            0.0
        } else {
            self as usize as f32 * SCREEN_WIDTH
        }
    }
}

/// 아직 줍지 않은 안테나. 캐릭터를 막지 않는다.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Antenna {
    pub place: AntennaPlace,
    /// 차지하는 네모 (왼쪽 위 기준). `place`가 `Cave`면 동굴 좌표다.
    pub rect: Rect,
}

impl Antenna {
    /// 안테나 자리만 뽑는 주사위. 같은 시드면 늘 같은 차례로 나온다. 상자·몬스터·문제 뽑기와는 따로 굴린다.
    pub fn dice(seed: u32) -> SeededRandom {
        SeededRandom::new(seed ^ ANTENNA_SEED_MIX)
    }

    /// 주사위 `random`으로 새 자리를 뽑는다. `last_place`(바로 전 안테나의 구역)에는 놓지 않는다 (D140).
    /// `ANTENNA_SPOT_TRIES`번 안에 빈자리를 못 찾으면 `ANTENNA_FALLBACK_X`에 놓는다.
    pub fn at_random_spot(world: &World, cave: &World, last_place: Option<AntennaPlace>, random: &mut SeededRandom) -> Antenna {
        let places: Vec<AntennaPlace> = AntennaPlace::ALL.into_iter().filter(|place| Some(*place) != last_place).collect();
        let place = places[((random.next_unit() * places.len() as f32) as usize).min(places.len() - 1)];
        if place == AntennaPlace::Cave {
            let gaps = cave_gaps(cave);
            let gap = ((random.next_unit() * gaps.len() as f32) as usize).min(gaps.len() - 1);
            return Antenna::standing_at(cave, true, gaps[gap]);
        }
        for _ in 0..ANTENNA_SPOT_TRIES {
            let center_x = place.left() + ANTENNA_SIZE / 2.0 + random.next_unit() * (SCREEN_WIDTH - ANTENNA_SIZE);
            if is_free_spot(world, false, center_x) {
                return Antenna::standing_at(world, false, center_x);
            }
        }
        Antenna::standing_at(world, false, ANTENNA_FALLBACK_X)
    }

    /// 땅 위 `center_x`에 놓인 안테나. 구역은 자리를 보고 정한다.
    pub fn standing_at(ground: &World, in_cave: bool, center_x: f32) -> Antenna {
        let place = if in_cave { AntennaPlace::Cave } else { AntennaPlace::ALL[ground.place_index_at(center_x)] };
        Antenna { place, rect: ground.thing_on_ground(center_x, ANTENNA_SIZE, ANTENNA_SIZE) }
    }
}

/// 안테나를 놓아도 되는 자리인지: 양옆 `ANTENNA_CLEAR_AROUND` 안에 가리거나 막는 것이 없다.
pub fn is_free_spot(ground: &World, in_cave: bool, center_x: f32) -> bool {
    let room = ANTENNA_SIZE / 2.0 + ANTENNA_CLEAR_AROUND;
    let taken = if in_cave { taken_in_cave(ground) } else { taken_on_map(ground) };
    taken.iter().all(|&(left, right)| center_x + room <= left || right <= center_x - room)
}

/// 동굴에서 안테나를 놓는 자리들 (가운데 x): 광석 덩이 사이 틈마다 한가운데와, 마지막 덩이와 오른쪽 끝 사이.
/// 출구와 첫 덩이 사이는 폰 조이스틱에 가려서 쓰지 않는다 (BUG-047).
fn cave_gaps(cave: &World) -> Vec<f32> {
    let next_lefts = ORE_LUMP_XS.iter().skip(1).map(|x| x - ORE_LUMP_WIDTH / 2.0).chain([cave.width]);
    ORE_LUMP_XS.iter().zip(next_lefts).map(|(x, next_left)| (x + ORE_LUMP_WIDTH / 2.0 + next_left) / 2.0).collect()
}

/// 동굴에서 이미 다른 것이 있는 구간들 (왼쪽 x, 오른쪽 x): 출구와 광석 덩이.
fn taken_in_cave(cave: &World) -> Vec<(f32, f32)> {
    let lumps = ORE_LUMP_XS.iter().map(|x| cave.thing_on_ground(*x, ORE_LUMP_WIDTH, ORE_LUMP_HEIGHT));
    lumps.chain([cave.cave_exit()]).map(|r| (r.x, r.x + r.w)).collect()
}

/// 맵에서 이미 다른 것이 있는 구간들 (왼쪽 x, 오른쪽 x). 나뭇가지 발판과 산꼭대기 숨는 곳처럼
/// 위에 떠 있는 것은 땅을 막거나 가리지 않아서, 그 밑은 빈자리다 (캐릭터도 걸어서 지나간다).
fn taken_on_map(world: &World) -> Vec<(f32, f32)> {
    let around = |x: &f32, width: f32| (x - width / 2.0, x + width / 2.0);
    let solids = world.obstacles.iter().copied().filter(|r| r.y + r.h >= world.ground_y).chain(world.hole());
    let things = world.trees().into_iter().chain(world.workbench()).chain(world.cave_entrance()).chain(world.house_door());
    solids
        .chain(things)
        .map(|r| (r.x, r.x + r.w))
        .chain(HIDE_SPOTS.iter().filter(|(_, _, height)| *height == 0.0).map(|(_, x, _)| around(x, ANTENNA_HIDE_SPOT_WIDTH)))
        .chain(CITIZEN_XS.iter().map(|x| around(x, CITIZEN_WIDTH)))
        .chain([(ANTENNA_HOUSE_LEFT, ANTENNA_HOUSE_RIGHT), (PLAYER_SPAWN_X, PLAYER_SPAWN_X + PLAYER_WIDTH)])
        .collect()
}
