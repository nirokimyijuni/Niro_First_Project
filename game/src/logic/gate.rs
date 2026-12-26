//! 저승문 (US-152, D121~D125): 2일째 밤부터 안테나를 쓰면 바로 옆 땅에 열리고, 아침에 닫힌다.
//!
//! - 문은 아무것도 막지 않고, 몬스터가 부수지 못한다.
//! - 언제 열고 닫는지는 `Game`이 맡는다. 들어가면 몬스터 세계다 (`monster_world.rs`).

use super::world::{really_overlaps, World};
use crate::config::{
    ANTENNA_HOUSE_LEFT, ANTENNA_HOUSE_RIGHT, GATE_ALREADY_OPEN_TEXT, GATE_DAYTIME_TEXT, GATE_DISTANCE, GATE_DOOR_HEIGHT,
    GATE_DOOR_WIDTH,
    GATE_FIRST_NIGHT_TEXT, GATE_HEIGHT, GATE_INSIDE_TEXT, GATE_NO_ANTENNA_TEXT, GATE_SEARCH_STEP, GATE_SEARCH_TRIES, GATE_WIDTH,
};
use macroquad::math::Rect;

/// 열린 저승문. 몬스터 세계의 돌아가는 문(US-159)도 모양과 크기가 같아서 이것을 쓴다.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gate {
    /// 문이 차지하는 네모 (맵 좌표, 왼쪽 위 기준). 보통 땅 위에 서고, 빈자리가 없으면 연 사람 발밑(상자나 산꼭대기 위)에 선다. 이음매 너머는 `nearest_copy`·`really_overlaps`로 본다.
    pub rect: Rect,
    /// 안테나를 쓴 자리 (몸 가운데 x). 돌아올 때(US-157) 쓴다.
    pub opened_from_x: f32,
    /// 몇 일째 밤에 열었는지. 그 밤이 지나면 닫힌다.
    pub night_of_day: u32,
}

/// 저승문을 열 수 없는 이유.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CantOpenGate {
    /// 안테나가 가방에 없다
    NoAntenna,
    /// 동굴 안이거나 집 안(상점)이다
    Inside,
    /// 낮이다
    Daytime,
    /// `GATE_FIRST_DAY`일째 밤이 아직 안 됐다
    FirstNight,
    /// 이 밤에 연 문이 아직 있다
    AlreadyOpen,
}

impl CantOpenGate {
    #[cfg(test)]
    pub const ALL: [CantOpenGate; 5] =
        [CantOpenGate::NoAntenna, CantOpenGate::Inside, CantOpenGate::Daytime, CantOpenGate::FirstNight, CantOpenGate::AlreadyOpen];

    pub fn text(self) -> &'static str {
        match self {
            CantOpenGate::NoAntenna => GATE_NO_ANTENNA_TEXT,
            CantOpenGate::Inside => GATE_INSIDE_TEXT,
            CantOpenGate::Daytime => GATE_DAYTIME_TEXT,
            CantOpenGate::FirstNight => GATE_FIRST_NIGHT_TEXT,
            CantOpenGate::AlreadyOpen => GATE_ALREADY_OPEN_TEXT,
        }
    }
}

impl Gate {
    /// 하얀 입구의 네모. 문 네모의 가운데에 있고 바닥이 같다. 들어가기는 이것으로 본다.
    pub fn door(&self) -> Rect {
        let bottom = self.rect.y + self.rect.h;
        Rect::new(self.rect.center().x - GATE_DOOR_WIDTH / 2.0, bottom - GATE_DOOR_HEIGHT, GATE_DOOR_WIDTH, GATE_DOOR_HEIGHT)
    }

    /// 몸이 `body`인 플레이어가 여는 문. 오른쪽 바로 옆부터 오른쪽·왼쪽을 번갈아 조금씩 멀리 찾아보고,
    /// `GATE_SEARCH_TRIES`번 안에 빈자리가 없으면 쓴 자리에 연다 (아이 결정: 아무 데서나 열린다).
    /// 쓴 자리에서는 발밑 높이에 세운다: 산꼭대기에서 써도 바위 속에 묻히지 않는다.
    pub fn beside_player(world: &World, body: Rect, night_of_day: u32) -> Gate {
        let player_x = body.center().x;
        let things = things_to_keep_clear(world);
        let rect = free_gate_rect(world, player_x, GATE_DISTANCE, &things)
            .unwrap_or_else(|| Rect { y: top_under_feet(world, body) - GATE_HEIGHT, ..gate_rect_at(world, player_x) });
        Gate { rect, opened_from_x: player_x, night_of_day }
    }
}

/// 가운데가 `center_x`이고 땅에 선 문의 네모.
pub(super) fn gate_rect_at(world: &World, center_x: f32) -> Rect {
    let rect = world.thing_on_ground(center_x, GATE_WIDTH, GATE_HEIGHT);
    Rect { x: world.keep_on_map(rect.x, GATE_WIDTH), ..rect }
}

/// `things`와 겹치지 않는 문 자리. `player_x`에서 `first_distance`만큼 떨어진 곳부터 오른쪽·왼쪽을 번갈아 조금씩 멀리,
/// `GATE_SEARCH_TRIES`번 찾아본다. 저승문과 돌아가는 문(US-159)이 같이 쓴다.
pub(super) fn free_gate_rect(world: &World, player_x: f32, first_distance: f32, things: &[Rect]) -> Option<Rect> {
    (0..GATE_SEARCH_TRIES)
        .map(|step| first_distance + step as f32 * GATE_SEARCH_STEP)
        .flat_map(|away| [player_x + away, player_x - away])
        .map(|center_x| gate_rect_at(world, center_x))
        .find(|rect| !things.iter().any(|thing| really_overlaps(*rect, *thing)))
}

/// 발밑에서 가장 가까운 윗면의 y. 머리 위의 나뭇가지는 세지 않는다.
fn top_under_feet(world: &World, body: Rect) -> f32 {
    let below = Rect::new(body.x, body.y + body.h, body.w, world.ground_y);
    let tops = world.obstacles.iter().filter(|b| b.y >= below.y && really_overlaps(**b, below)).map(|b| b.y);
    tops.fold(world.floor_y_under(body), f32::min)
}

/// 문이 가리면 안 되는 것들: 상자·바위·나뭇가지·구멍, 나무, 제작대, 동굴 입구, 집.
/// 큰 돌(미스가 숨는 배경)과 시민은 넣지 않는다: 다 피하면 해변과 화산에 문 놓을 자리가 거의 없다.
fn things_to_keep_clear(world: &World) -> Vec<Rect> {
    let mut things: Vec<Rect> =
        world.monster_walls().chain(world.trees()).chain(world.workbench()).chain(world.cave_entrance()).collect();
    if world.is_long_map() {
        let house_width = ANTENNA_HOUSE_RIGHT - ANTENNA_HOUSE_LEFT;
        things.push(world.thing_on_ground(ANTENNA_HOUSE_LEFT + house_width / 2.0, house_width, GATE_HEIGHT));
    }
    things
}
