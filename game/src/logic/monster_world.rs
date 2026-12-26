//! 몬스터 세계 (US-153~155·157~159, D126~D134): 저승문 너머의 넓은 땅. 도깨비 60마리가 흩어져 있고, 아침이 오면 저절로 돌아온다.
//!
//! - 땅은 해변 맵처럼 옆으로 이어지고, 다섯 곳(`MonsterPlace`)으로 나뉜다. 곳은 모습뿐이라 아무것도 막지 않고, 들어갈 데는 도깨비 상점 문 하나다.
//! - 60마리가 모두 없어지면 돌아가는 문도 열린다.
//! - 들어갈 때마다 도깨비 골 큐브가 땅에 놓인다. 60마리가 모두 없어지면 하늘에서 광석이 떨어진다.
//! - 들어가고, 싸우고, 캐고, 돌아오는 때는 `Game`이 맡는다. 여기 있는 동안 원래 맵은 멈춘다.

use super::gate::{free_gate_rect, gate_rect_at, Gate};
use super::gathering::Material;
use super::monster::{free_ground_x, SeededRandom};
use super::world::{really_overlaps, shortest_dx, World};
use crate::config::{
    CUBE_CLEAR_AFTER_BRIDGE, CUBE_CLEAR_AROUND_ARRIVAL, CUBE_COUNT, CUBE_MINED_TEXT, CUBE_PLACE_LEFT_ROOM, CUBE_PLACE_RIGHT_ROOM, CUBE_SIZE,
    DIA_RARELITE_ARMOR_GOT_TEXT, DOKKAEBI_SHOP_DOOR_X, DOKKAEBI_WIDTH, GROUND_Y, HOUSE_DOOR_HEIGHT,
    HOUSE_DOOR_REACH, HOUSE_DOOR_WIDTH, HOT_SEA_TELL_AGAIN_DISTANCE, HOT_SEA_TEXT, MONSTER_BRIDGE_THICKNESS,
    MONSTER_PLACE_ENTERED_TEXTS, MONSTER_PLACE_NAMES, MONSTER_PLACE_TELL_AGAIN_DISTANCE, MONSTER_PLACE_WIDTH, MONSTER_RIVER_BRIDGE_LENGTH,
    MONSTER_RIVER_BRIDGE_X, MONSTER_SEA_BRIDGE_LENGTH, MONSTER_SEA_BRIDGE_X, MONSTER_SIGN_HEIGHT, MONSTER_SIGN_WIDTH, MONSTER_SIGN_X,
    MONSTER_WORLD_ALL_DEFEATED_TEXT, MONSTER_WORLD_ARRIVAL_X, MONSTER_WORLD_ARRIVED_TEXT, MONSTER_WORLD_CLEAR_AROUND,
    MONSTER_WORLD_DOKKAEBI_COUNT, MONSTER_WORLD_LEFT, MONSTER_WORLD_LEFT_BY_GATE_TEXT, MONSTER_WORLD_RETURNED_TEXT,
    MONSTER_WORLD_ROOSTER_TEXT, MONSTER_WORLD_WIDTH, ORE_RAIN_EACH, ORE_RAIN_FALL_SPEED, ORE_RAIN_GAP, ORE_RAIN_HEIGHT_STEP, ORE_RAIN_MIX,
    ORE_RAIN_SIZE, PLAYER_WIDTH, RETURN_GATE_DISTANCE, RETURN_GATE_OPENED_TEXT,
};
use macroquad::math::{Rect, Vec2};

/// 몬스터 세계의 다섯 곳, 왼쪽부터 오른쪽 차례 (US-154). 강 다음은 다시 도깨비산이다.
/// 화면은 `ALL`을 돌며 `area`·`sign`·`bridge`를 `nearest_copy`로 가까운 자리에 옮겨 그린다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MonsterPlace {
    /// 도깨비산. 여기에 도착한다.
    Mountain,
    Volcano,
    /// 도깨비 상점. 문(`dokkaebi_shop_door`)으로 들어가 물건을 산다 (US-160).
    Shop,
    /// 도깨비 바다. 다리에 올라서면 "앗 뜨거워!"
    Sea,
    River,
}

impl MonsterPlace {
    pub const ALL: [MonsterPlace; 5] =
        [MonsterPlace::Mountain, MonsterPlace::Volcano, MonsterPlace::Shop, MonsterPlace::Sea, MonsterPlace::River];

    /// 몬스터 세계 좌표 `x`가 있는 곳. 이음매 너머의 x도 된다.
    pub fn at(x: f32) -> MonsterPlace {
        let from_left = (x - MONSTER_WORLD_LEFT).rem_euclid(MONSTER_WORLD_WIDTH);
        let index = (from_left / MONSTER_PLACE_WIDTH) as usize;
        MonsterPlace::ALL[index.min(MonsterPlace::ALL.len() - 1)]
    }

    pub fn name(self) -> &'static str {
        MONSTER_PLACE_NAMES[self as usize]
    }

    /// 땅 위의 이 곳 전체.
    pub fn area(self) -> Rect {
        Rect::new(MONSTER_WORLD_LEFT + self as usize as f32 * MONSTER_PLACE_WIDTH, 0.0, MONSTER_PLACE_WIDTH, GROUND_Y)
    }

    /// 이름표가 서는 네모.
    pub fn sign(self) -> Rect {
        let center = self.area().x + MONSTER_SIGN_X;
        Rect::new(center - MONSTER_SIGN_WIDTH / 2.0, GROUND_Y - MONSTER_SIGN_HEIGHT, MONSTER_SIGN_WIDTH, MONSTER_SIGN_HEIGHT)
    }

    /// 물 위의 다리 (바다와 강에만). 윗면이 걷는 땅과 같은 높이고, 다리 아래가 물이다.
    pub fn bridge(self) -> Option<Rect> {
        let (from_left, length) = match self {
            MonsterPlace::Sea => (MONSTER_SEA_BRIDGE_X, MONSTER_SEA_BRIDGE_LENGTH),
            MonsterPlace::River => (MONSTER_RIVER_BRIDGE_X, MONSTER_RIVER_BRIDGE_LENGTH),
            _ => return None,
        };
        Some(Rect::new(self.area().x + from_left, GROUND_Y, length, MONSTER_BRIDGE_THICKNESS))
    }

    /// 큐브 가운데가 놓일 수 있는 범위 (왼쪽 x, 오른쪽 x). 이름표·다리와 도착 자리 둘레를 피한다.
    fn cube_range(self) -> (f32, f32) {
        let area = self.area();
        let after_sign = area.x + CUBE_PLACE_LEFT_ROOM;
        let left = match self.bridge() {
            Some(bridge) => bridge.x + bridge.w + CUBE_CLEAR_AFTER_BRIDGE,
            None if self == MonsterPlace::Mountain => after_sign.max(MONSTER_WORLD_ARRIVAL_X + CUBE_CLEAR_AROUND_ARRIVAL),
            None => after_sign,
        };
        (left, area.x + area.w - CUBE_PLACE_RIGHT_ROOM)
    }
}

/// 도깨비 상점 문이 차지하는 네모 (몬스터 세계 좌표, US-160). 크기는 집 문과 같다.
pub fn dokkaebi_shop_door() -> Rect {
    let center = MonsterPlace::Shop.area().x + DOKKAEBI_SHOP_DOOR_X;
    Rect::new(center - HOUSE_DOOR_WIDTH / 2.0, GROUND_Y - HOUSE_DOOR_HEIGHT, HOUSE_DOOR_WIDTH, HOUSE_DOOR_HEIGHT)
}

/// 화면(로건)이 보고 글·소리·하얀 화면을 낼 일. `Game::take_monster_world_events`로 받는다.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MonsterWorldEvent {
    /// 저승문으로 들어와 도착했다. `at`은 도착한 몸 가운데 (몬스터 세계 좌표).
    Arrived { at: Vec2 },
    /// `place`에 들어섰다 (US-154). 도착할 때도 `Arrived` 바로 뒤에 한 번 온다. 경계에서 왔다 갔다 해도 되풀이되지 않는다. `at`은 몸 가운데.
    PlaceEntered { place: MonsterPlace, at: Vec2 },
    /// 뜨거운 바다의 다리에 올라섰다 (US-154). 글뿐이고 체력은 줄지 않는다. `at`은 몸 가운데.
    HotBridge { at: Vec2 },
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
    /// 돌아가는 문이 열렸다 (US-159). `AllDefeated` 바로 뒤에 온다. `at`은 문 가운데. 같은 밤에 다시 들어왔을 때는 이미 열려 있어서 오지 않는다.
    ReturnGateOpened { at: Vec2 },
    /// 떨어진 광석 하나를 주워 가방에 넣었다. `at`은 광석 가운데.
    OrePicked { what: Material, at: Vec2 },
    /// 돌아올 때(아침이나 문) 못 주운 광석 `count`개(1 이상)가 가방에 들어왔다. 바로 뒤에 `Returned`나 `LeftByGate`가 온다.
    LeftOresPutInBag { count: u32 },
    /// 아침이 되어 원래 맵으로 돌아왔다. `at`은 돌아온 몸 가운데 (원래 맵 좌표).
    Returned { at: Vec2 },
    /// 돌아가는 문으로 나왔다 (US-159). 원래 세상의 밤이 이어진다. `at`은 돌아온 몸 가운데 (원래 맵 좌표).
    LeftByGate { at: Vec2 },
}

impl MonsterWorldEvent {
    /// 차례로 보여 줄 글. 글이 없는 일은 빈 목록이다.
    pub fn texts(self) -> &'static [&'static str] {
        match self {
            MonsterWorldEvent::Arrived { .. } => &[MONSTER_WORLD_ARRIVED_TEXT],
            MonsterWorldEvent::PlaceEntered { place, .. } => {
                let texts: &'static [&'static str] = &MONSTER_PLACE_ENTERED_TEXTS;
                &texts[place as usize..=place as usize]
            }
            MonsterWorldEvent::HotBridge { .. } => &[HOT_SEA_TEXT],
            MonsterWorldEvent::ReturnGateOpened { .. } => &[RETURN_GATE_OPENED_TEXT],
            MonsterWorldEvent::LeftByGate { .. } => &[MONSTER_WORLD_LEFT_BY_GATE_TEXT],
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
    /// 들어온 저승문. 연 자리(`opened_from_x`) 옆으로 돌아온다.
    pub came_through: Gate,
    /// 모두 잡았다고 이미 알리고 상을 주었으면 true.
    pub all_defeated_told: bool,
    /// 아직 캐지 않은 도깨비 골 큐브의 네모들.
    pub cubes: Vec<Rect>,
    /// 떨어지는 중이거나 아직 줍지 않은 광석들.
    pub ores: Vec<RainOre>,
    /// 열려 있는 돌아가는 문 (US-159).
    pub return_gate: Option<Gate>,
    /// 마지막으로 들어섰다고 알린 곳과 그때의 몸 가운데 x.
    told_place: MonsterPlace,
    told_place_x: f32,
    /// 바다 다리에 올라서면 "앗 뜨거워!"를 말할 차례면 true.
    may_say_hot: bool,
}

impl MonsterWorld {
    /// 그 밤에 처음 들어온 몬스터 세계. `random`은 큐브 자리에만 쓴다. `gate`는 들어온 저승문.
    pub fn new(gate: Gate, random: &mut SeededRandom) -> MonsterWorld {
        let ground = World::monster_world();
        let cubes = cube_spots(random).into_iter().map(|x| ground.thing_on_ground(x, CUBE_SIZE, CUBE_SIZE)).collect();
        MonsterWorld { cubes, ..MonsterWorld::empty(gate) }
    }

    /// 60마리를 다 잡고 문으로 나갔다가 같은 밤에 다시 들어온 몬스터 세계 (US-159): 큐브도 상도 없고, 도착 자리 가까이에 문이 열려 있다.
    pub fn already_finished(gate: Gate) -> MonsterWorld {
        let mut world = MonsterWorld { all_defeated_told: true, ..MonsterWorld::empty(gate) };
        world.open_return_gate(MONSTER_WORLD_ARRIVAL_X);
        world
    }

    fn empty(gate: Gate) -> MonsterWorld {
        MonsterWorld {
            ground: World::monster_world(),
            came_through: gate,
            all_defeated_told: false,
            cubes: Vec::new(),
            ores: Vec::new(),
            return_gate: None,
            told_place: MonsterPlace::at(MONSTER_WORLD_ARRIVAL_X),
            told_place_x: MONSTER_WORLD_ARRIVAL_X,
            may_say_hot: true,
        }
    }

    /// 몸 가운데가 `player_x`인 주인공 가까이에 돌아가는 문을 연다. 이름표·다리·큐브·도깨비 상점 문을 가리지 않는다. 문 가운데를 돌려준다.
    pub fn open_return_gate(&mut self, player_x: f32) -> Vec2 {
        let signs = MonsterPlace::ALL.into_iter().map(MonsterPlace::sign);
        // 다리는 걷는 땅 아래에 있어서, 그 위 하늘까지 비운다.
        let over_bridges = MonsterPlace::ALL.into_iter().filter_map(MonsterPlace::bridge).map(|b| Rect::new(b.x, 0.0, b.w, GROUND_Y));
        // 상점 문에 닿는 자리(문 좌우 `HOUSE_DOOR_REACH`)까지 비운다.
        let shop_door = dokkaebi_shop_door();
        let shop_front = Rect::new(shop_door.x - HOUSE_DOOR_REACH, shop_door.y, shop_door.w + HOUSE_DOOR_REACH * 2.0, shop_door.h);
        let things: Vec<Rect> = signs.chain(over_bridges).chain([shop_front]).chain(self.cubes.iter().copied()).collect();
        // `config`의 자리들로는 늘 빈자리가 있다. 없으면 가리더라도 옆에 연다: 문이 안 열리는 것보다 낫다.
        let rect = free_gate_rect(&self.ground, player_x, RETURN_GATE_DISTANCE, &things)
            .unwrap_or_else(|| gate_rect_at(&self.ground, player_x + RETURN_GATE_DISTANCE));
        self.return_gate = Some(Gate { rect, ..self.came_through });
        rect.center()
    }

    /// 주인공이 `body`에 있을 때 새로 알릴 일: 다른 곳에 들어섰다, 바다 다리에 올라섰다 (US-154).
    pub fn notice_place(&mut self, body: Rect, on_ground: bool) -> Vec<MonsterWorldEvent> {
        let at = body.center();
        let mut events = Vec::new();
        let moved = shortest_dx(self.told_place_x, at.x).abs();
        if MonsterPlace::at(at.x) != self.told_place && moved >= MONSTER_PLACE_TELL_AGAIN_DISTANCE {
            events.push(self.tell_place(at));
        }
        if let Some(bridge) = MonsterPlace::Sea.bridge() {
            let outside = shortest_dx(bridge.center().x, at.x).abs() - bridge.w / 2.0;
            if outside > HOT_SEA_TELL_AGAIN_DISTANCE {
                self.may_say_hot = true;
            } else if outside <= 0.0 && on_ground && self.may_say_hot {
                self.may_say_hot = false;
                events.push(MonsterWorldEvent::HotBridge { at });
            }
        }
        events
    }

    /// 몸 가운데 `at`이 있는 곳에 들어섰다고 알린다.
    pub fn tell_place(&mut self, at: Vec2) -> MonsterWorldEvent {
        self.told_place = MonsterPlace::at(at.x);
        self.told_place_x = at.x;
        MonsterWorldEvent::PlaceEntered { place: self.told_place, at }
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

/// 도깨비들이 처음 서 있는 자리 (몸 가운데 x). 도착 자리 둘레만 비우고 다섯 곳에 고르게 흩어져 있다.
pub fn dokkaebi_spots() -> Vec<f32> {
    let empty = MONSTER_WORLD_CLEAR_AROUND + DOKKAEBI_WIDTH / 2.0;
    let between = (MONSTER_WORLD_WIDTH - empty * 2.0) / (MONSTER_WORLD_DOKKAEBI_COUNT - 1) as f32;
    (0..MONSTER_WORLD_DOKKAEBI_COUNT).map(|i| MONSTER_WORLD_ARRIVAL_X + empty + i as f32 * between).collect()
}

/// 큐브가 놓일 자리 (가운데 x). 다섯 곳 가운데 서로 다른 곳을 뽑고, 곳마다 하나씩 `cube_range` 안에 놓는다.
/// 범위들이 `CUBE_MIN_GAP`보다 떨어져 있어서 어떻게 뽑아도 서로 그만큼 떨어진다.
fn cube_spots(random: &mut SeededRandom) -> Vec<f32> {
    let mut places = MonsterPlace::ALL.to_vec();
    (0..CUBE_COUNT.min(places.len()))
        .map(|_| {
            let pick = (random.next_unit() * places.len() as f32) as usize;
            let (left, right) = places.remove(pick.min(places.len() - 1)).cube_range();
            left + random.next_unit() * (right - left)
        })
        .collect()
}

/// 원래 맵에서 `from_x`에 가장 가까운, 몸이 들어가는 빈 땅 (몸 가운데 x). 상자·바위·구멍을 피한다.
pub fn free_spot_to_return(map: &World, from_x: f32) -> f32 {
    let wanted = from_x - PLAYER_WIDTH / 2.0;
    let left = free_ground_x(wanted, -1.0, PLAYER_WIDTH, map);
    let right = free_ground_x(wanted, 1.0, PLAYER_WIDTH, map);
    let nearest = if shortest_dx(wanted, left).abs() < shortest_dx(wanted, right).abs() { left } else { right };
    nearest + PLAYER_WIDTH / 2.0
}
