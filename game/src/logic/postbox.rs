//! 귀요미 우체통의 편지와 지도 (US-148·149, D138).
//!
//! - 우체통은 집 앞에 하나 있고 (`World::postbox`), 처음 편지를 읽고 닫으면 지도가 가방에 생긴다.
//! - 편지나 지도를 펴면 상점처럼 게임이 멈춘다. 열고 닫기는 `Game`이 맡는다.

use super::antenna::AntennaPlace;
use crate::config::{ANTENNA_FOUND_TEXT, MAP_ANTENNA_ALL_USED_TEXT, MAP_ANTENNA_TEXTS, MAP_ANTENNA_TOMORROW_TEXT, MAP_IN_MONSTER_WORLD_TEXT, MAP_NO_MAP_TEXT};

/// 지금 펴서 보고 있는 종이. 한 번에 하나만 편다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Paper {
    Letter,
    Map,
}

/// 지도를 펼 수 없는 이유.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CantOpenMap {
    /// 아직 편지를 안 읽어서 지도가 없다
    NoMap,
    /// 몬스터 세계에 있다
    InMonsterWorld,
}

impl CantOpenMap {
    pub fn text(self) -> &'static str {
        match self {
            CantOpenMap::NoMap => MAP_NO_MAP_TEXT,
            CantOpenMap::InMonsterWorld => MAP_IN_MONSTER_WORLD_TEXT,
        }
    }
}

/// 지도에 그릴 것. 자리는 맵 왼쪽 끝(해변)이 0, 오른쪽 끝(집)이 1이다.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MapView {
    /// 내 자리 (몸 가운데). 동굴 안이면 동굴 입구다.
    pub player: f32,
    /// 안테나가 있는 자리, 주웠으면 있던 자리. 동굴이면 동굴 입구다. 어디서 주웠는지 모르면 (`?qa`) None이다.
    pub antenna: Option<f32>,
    /// 안테나가 있는(있던) 구역
    pub antenna_place: Option<AntennaPlace>,
    /// 안테나를 주웠으면 true: 초록 체크를 그린다.
    pub antenna_found: bool,
    /// 안테나를 써서 다음 날 아침을 기다리는 중이면 true (US-163). 이때 `antenna`는 None이라 표시가 없다.
    pub antenna_used: bool,
    /// 마지막 날이면 true: 안테나를 써도 새것이 나오지 않는다.
    pub is_last_day: bool,
}

impl MapView {
    /// "안테나는 해변에 있어요!", "안테나를 찾았어요!", "내일 아침에 새 안테나가 나와요!", "안테나를 다 썼어요!" 가운데 하나.
    pub fn text(&self) -> &'static str {
        match self.antenna_place {
            _ if self.antenna_found => ANTENNA_FOUND_TEXT,
            _ if self.antenna_used && self.is_last_day => MAP_ANTENNA_ALL_USED_TEXT,
            _ if self.antenna_used => MAP_ANTENNA_TOMORROW_TEXT,
            Some(place) => MAP_ANTENNA_TEXTS[place as usize],
            None => "",
        }
    }
}
