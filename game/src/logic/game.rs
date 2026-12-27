//! 게임 한 판의 상태를 한데 묶는다: 플레이어, 맵, 낮/밤 시계, 코인, 지갑, 싸움(체력·레벨·몬스터).
//! Esc로 나갔다가 새 게임을 하면 `Game::new`로 새로 만든다.


use super::antenna::{is_free_spot, Antenna, AntennaPlace};
use super::boxes::{BoxEvent, BoxMonster, Boxes, Surprise, SurpriseItem};
use super::character::CharacterKind;
use super::citizen::Citizens;
use super::clock::{Clock, ClockEvent};
use super::coins::{Coins, Wallet};
use super::combat::{is_in_front_of_door, is_reached, is_reached_on_either_side, Combat, CombatEvent};
use super::crafting::Crafting;
use super::gate::{CantOpenGate, Gate};
use super::gathering::{Gathering, Material, Mineable};
use super::math::{MathQuiz, MathResult};
use super::miss::Miss;
use super::monster::SeededRandom;
use super::monster_world::{dokkaebi_shop_door, dokkaebi_spots, free_spot_to_return, MonsterPlace, MonsterWorld, MonsterWorldEvent, RainOre};
use super::mission::{Mission, MissionEvent, MissionKind, Missions};
use super::player::{Facing, Player, PlayerInput};
use super::postbox::{CantOpenMap, MapView, Paper};
use super::practice::{practice_spawn_x, PracticeEvent, PracticeMonster};
use super::settings::Settings;
use super::tutorial::{Tutorial, TutorialEvent, TutorialFacts};
use super::shop::{sell_price, Armor, BuyRow, CantBuy, CantSell, CantUse, Pocket, Potion, SellRow, Shop, ShopEvent, ShopItem, ShopKind, SELLABLE};
use super::weapon::{Weapon, WeaponEvent, Weapons};
use super::world::{really_overlaps, shortest_dx, World};
use crate::config::{
    ANTENNA_BUTTON_TEXT, ANTENNA_HOW_FIRST_DAY_TEXT, ANTENNA_HOW_TEXT, LETTER_FIRST_DAY, POSTBOX_BUTTON_TEXT, ANTENNA_HINT_RANGE, ANTENNA_IN_NORMAL_PLAY, ANTENNA_QA_DISTANCE, ANTENNA_QA_TRIES, ANTENNA_SIZE,
    DOKKAEBI_COIN_DROP, DOKKAEBI_HAT_QA_COUNT, DOKKAEBI_QA_SPAWN_DISTANCE, PLAYER_CLUB_COINS, GATE_ENTER_BUTTON_TEXT, GATE_FIRST_DAY,
    MONSTER_PLACE_QA_X, MONSTER_WORLD_ARRIVAL_X, MONSTER_WORLD_QA_SECONDS_BEFORE_MORNING, MONSTER_WORLD_RETURN_SAFE_SECONDS,
    CUBE_CATCH_MOST, CUBE_CATCH_RANGE, CUBE_COUNT, CUBE_SEED_MIX, DEV_FAST_FORWARD_SCALE, ENDER_FRUIT_EATEN_IN_MONSTER_WORLD_TEXT,
    ENDER_FRUIT_EATEN_TEXT, MONSTER_WORLD_BORDER_X, MONSTER_WORLD_FAST_FORWARD_SCALE,
    CAVE_AWAY_Y, CAVE_ENTER_BUTTON_TEXT, CAVE_ENTRANCE_X, CAVE_EXIT_BUTTON_TEXT, CAVE_NAME, CAVE_OPEN_AT_NIGHT, CRAFTING_PAUSES_GAME,
    DAYS_TO_CLEAR, MATH_ITEMS_PER_QUESTION, MINE_BUTTON_TEXT, MINE_REACH, PLAYER_HEIGHT, PLAYER_SPAWN_X,
    PLAYER_WIDTH, GUN_REACH_MAX_FROM_FRONT, SCORE_PER_COIN, SCORE_PER_LEVEL_UP, SCORE_PER_MONSTER, WORKBENCH_BUTTON_TEXT, HEALTH_POTION_HEAL,
    HOUSE_DOOR_BUTTON_TEXT, PLAYER_WALK_SPEED, SHOP_PAUSES_GAME, CAR_SPEED_MULTIPLIER, DIAMOND_PICKAXE_SLAM_DIAMONDS,
    DIAMOND_PICKAXE_SLAM_DIAMONDS_TEXT, DIAMOND_PICKAXE_SLAM_SCORE, ENDER_FRUIT_SLAM_DIAMONDS, ENDER_FRUIT_SLAM_DIAMONDS_TEXT,
    ENDER_FRUIT_SLAM_SCORE, SLAM_BEACH_LEFT, SLAM_BEACH_RIGHT, SYRINGE_GUN_SCORE, MISSION_FAIL_HP_LOSS, MISSION_REWARD_COINS,
    QUIZ_WAIT_AFTER_DAY_MISSION_FAIL_SECONDS, PHYSICS_STEP_SECONDS, PRACTICE_STEP_LIMIT,
};
use macroquad::math::{Rect, Vec2};

/// 화면(로건)이 보고 팝업·소리를 낼 일.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GameEvent {
    /// 밤이 시작됐다.
    NightStarted,
    /// 밤을 버티고 새 날 아침이 왔다.
    DayStarted { day_number: u32 },
    /// 코인을 주웠다 (`count`개, 보통 1).
    CoinsPicked { count: u32 },
    /// 몬스터·체력·레벨에 생긴 일.
    Combat(CombatEvent),
    /// 미스를 찾았다 (`MISS_FOUND_TEXT`). `at`은 미스가 있던 몸 가운데. 무기가 떨어지기 시작한다.
    MissFound { at: Vec2 },
    /// 새 무기를 주웠다 (`Weapon::picked_text`). 이미 가진 무기를 또 주우면 오지 않는다.
    WeaponPicked { kind: Weapon },
    /// 폭발형 시민이 터졌다 (`CITIZEN_POP_TEXT`). `at`은 시민 몸 가운데.
    CitizenPopped { at: Vec2 },
    /// 버틴 날이 `DAYS_TO_CLEAR`가 되어 게임을 클리어했다 (`GAME_CLEAR_TEXT`). 한 판에 한 번만 온다.
    GameCleared,
}

/// 캐기·동굴·제작대에서 생긴 일. `GameEvent`와 따로 `Game::take_gather_events`로 받는다.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GatherEvent {
    /// 다 캤다 (`Material::mined_text`). `at`은 캔 것의 가운데다. 동굴 안이면 동굴 좌표다.
    Mined { what: Material, at: Vec2 },
    /// 동굴에 들어갔다.
    CaveEntered,
    /// 출구로 나왔다.
    CaveLeft,
    /// 밤이 되어 입구 앞으로 나왔다 (`CAVE_NIGHT_OUT_TEXT`).
    PushedOutOfCave,
    /// 밤이라 들어가지 못했다 (`CAVE_CLOSED_TEXT`).
    CaveClosed,
    /// 제작대를 열었다.
    CraftingOpened,
    /// 안테나를 주웠다 (`ANTENNA_FOUND_TEXT`, US-151). `at`은 안테나 가운데다. 동굴 안이면 동굴 좌표다.
    AntennaPicked { at: Vec2 },
    /// 안테나를 쓴 다음 날 아침, 새 안테나가 생겼다 (`ANTENNA_NEW_TEXT`, US-163). 어디인지는 지도와 "삐삐"가 알려 준다.
    AntennaAppeared,
    /// 저승문이 열렸다 (`GATE_OPENED_TEXT`, US-152). `at`은 문 가운데다.
    GateOpened { at: Vec2 },
    /// 아침이 되어 저승문이 닫혔다. `at`은 문이 있던 가운데다.
    GateClosed { at: Vec2 },
    /// 우체통 편지를 처음 읽고 닫았다 (`LETTER_RECEIVED_TEXT`, US-148). 지도가 가방에 생겼다. 한 판에 한 번만 온다.
    LetterReceived,
}

/// 바다에 쿵 하는 힘 (임시-42). 둘 다 있으면 엔더열매가 먼저 쓰인다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlamPower {
    EnderFruit,
    DiamondPickaxe,
}

impl SlamPower {
    /// 쿵 하면 얻는 다이아몬드 수.
    pub fn diamonds(self) -> u32 {
        match self {
            SlamPower::EnderFruit => ENDER_FRUIT_SLAM_DIAMONDS,
            SlamPower::DiamondPickaxe => DIAMOND_PICKAXE_SLAM_DIAMONDS,
        }
    }

    /// 몬스터가 1마리 이상 쓰러졌을 때 점수에 한 번 더하는 수 (임시-47).
    pub fn score(self) -> u32 {
        match self {
            SlamPower::EnderFruit => ENDER_FRUIT_SLAM_SCORE,
            SlamPower::DiamondPickaxe => DIAMOND_PICKAXE_SLAM_SCORE,
        }
    }

    /// "다이아몬드를 10개 얻었어요!" 같은 문구.
    pub fn diamonds_text(self) -> &'static str {
        match self {
            SlamPower::EnderFruit => ENDER_FRUIT_SLAM_DIAMONDS_TEXT,
            SlamPower::DiamondPickaxe => DIAMOND_PICKAXE_SLAM_DIAMONDS_TEXT,
        }
    }
}

/// 새 조합 물건(자동차, 주사기총, 엔더열매, 다이아래더라이트 곡괭이)에 생긴 일. `Game::take_item_events`로 받는다.
/// 쓰러진 몬스터마다의 "쓰러졌어요"는 따로 `GameEvent::Combat(ZombieDefeated / SkeletonDefeated)`로 온다.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ItemEvent {
    /// 06:00가 되어 자동차에서 내렸다 (`CAR_OFF_TEXT`).
    CarOff,
    /// 주사기총을 쐈다. `at`은 주인공 몸 가운데, `monsters`는 쓰러진 수 (1 이상). 주사기총은 없어졌다.
    SyringeGunFired { at: Vec2, monsters: u32 },
    /// 엔더열매를 먹었다 (`ENDER_FRUIT_EATEN_TEXT`). 엔더열매 힘이 생겼다.
    EnderFruitEaten { at: Vec2 },
    /// 힘이 있는데 또 먹으려 했다 (`ENDER_FRUIT_ALREADY_EATEN_TEXT`). 개수는 그대로다.
    EnderFruitAlreadyEaten,
    /// 바다에 쿵 했다 (`SLAM_TEXT`, 화면 흔들기). `diamonds`개를 얻었다 (`SlamPower::diamonds_text`).
    /// `power`가 `DiamondPickaxe`면 곡괭이가 없어졌다 (`DIAMOND_PICKAXE_GONE_TEXT`). `monsters`는 쓰러진 수 (0일 수 있다).
    Slammed { power: SlamPower, at: Vec2, monsters: u32, diamonds: u32 },
}

impl ItemEvent {
    /// `EnderFruitEaten`의 글. 해변은 바닷가로 가라고 하고, 몬스터 세계는 어디서나 되니 그 자리에서 하라고 한다 (BUG-050).
    pub fn ender_fruit_eaten_text(at: Vec2) -> &'static str {
        if at.x > MONSTER_WORLD_BORDER_X {
            ENDER_FRUIT_EATEN_IN_MONSTER_WORLD_TEXT
        } else {
            ENDER_FRUIT_EATEN_TEXT
        }
    }
}

/// E 키와 캐기 버튼으로 쓰는 것 (임시-17, 임시-36). 번호는 `gathering.trees`·`gathering.ore_lumps` 순서다.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Usable {
    Tree(usize),
    OreLump(usize),
    CaveEntrance,
    CaveExit,
    Workbench,
    /// 집 문 (상점, 임시-22).
    HouseDoor,
    /// 놓여 있는 안테나 (US-151). 자리는 `Game::antenna_here`.
    Antenna,
    /// 열린 저승문의 입구 (US-153). 자리는 `Game::gate_here`의 `Gate::door`.
    Gate,
    /// 몬스터 세계의 도깨비 골 큐브 (US-155). 번호는 `Game::cubes_here` 순서다.
    Cube(usize),
    /// 몬스터 세계의 돌아가는 문 (US-159). 자리는 `Game::return_gate_here`의 `Gate::door`.
    ReturnGate,
    /// 몬스터 세계의 도깨비 상점 문 (US-160). 자리는 `monster_world::dokkaebi_shop_door`.
    DokkaebiShopDoor,
    /// 귀요미 우체통 (US-148). 자리는 `Game::postbox`.
    Postbox,
}

impl Usable {
    /// 폰 버튼에 쓰는 글 (임시-36).
    pub fn button_text(self) -> &'static str {
        match self {
            Usable::Tree(_) | Usable::OreLump(_) | Usable::Cube(_) => MINE_BUTTON_TEXT,
            Usable::CaveEntrance => CAVE_ENTER_BUTTON_TEXT,
            Usable::CaveExit => CAVE_EXIT_BUTTON_TEXT,
            Usable::Workbench => WORKBENCH_BUTTON_TEXT,
            Usable::HouseDoor | Usable::DokkaebiShopDoor => HOUSE_DOOR_BUTTON_TEXT,
            Usable::Antenna => ANTENNA_BUTTON_TEXT,
            Usable::Postbox => POSTBOX_BUTTON_TEXT,
            Usable::Gate | Usable::ReturnGate => GATE_ENTER_BUTTON_TEXT,
        }
    }
}

pub struct Game {
    pub player: Player,
    pub world: World,
    pub clock: Clock,
    pub coins: Coins,
    pub wallet: Wallet,
    pub combat: Combat,
    /// 미스. 긴 맵에만 있고, M1 연습 맵은 None이다.
    pub miss: Option<Miss>,
    pub weapons: Weapons,
    pub citizens: Citizens,
    /// 미스의 수학 문제 (US-074~076). 열려 있는 동안 게임 속 시간이 모두 멈춘다.
    pub math: MathQuiz,
    cleared: bool,
    /// 나무, 광석 덩이, 재료와 곡괭이 (`gathering.bag`).
    pub gathering: Gathering,
    pub crafting: Crafting,
    /// 주인공이 동굴 안이면 true. 이때 `player`는 `cave_world` 좌표다.
    pub in_cave: bool,
    pub cave_world: World,
    /// E 키나 캐기 버튼을 누르고 있으면 true. 화면이 `update` 전에 프레임마다 채운다.
    pub mine_held: bool,
    mine_was_held: bool,
    gather_events: Vec<GatherEvent>,
    /// 상점 화면과 산 물건 (포션 개수, 스케이트, 갑옷). 열려 있는 동안 게임 속 시간이 모두 멈춘다 (임시-24).
    pub shop: Shop,
    shop_events: Vec<ShopEvent>,
    item_events: Vec<ItemEvent>,
    /// 주사기총처럼 `update` 밖에서 생긴 일 (몬스터 쓰러짐). 다음 `update`가 맨 앞에 돌려준다.
    waiting_events: Vec<GameEvent>,
    /// 부술 수 있는 상자와 상자에서 나온 깜짝 아이템 (D87, US-089). 부서진 상자는 `world.obstacles`에서 빠진다.
    pub boxes: Boxes,
    box_events: Vec<BoxEvent>,
    /// 깜짝 미션 (D81, D103, US-084~086). 화면은 `mission_now`와 `take_mission_events`를 쓴다.
    pub missions: Missions,
    /// 18:00 낮 미션 실패 글을 보여 주는 동안 남은 실제 초 (BUG-034). 0보다 크면 퀴즈를 열기 전에 기다리는 중이다.
    quiz_wait_seconds: f32,
    /// 튜토리얼 말풍선 규칙 (US-119·120). 시작은 `start_tutorial`, 건너뛰기는 `skip_tutorial`, 일어난 일은 `take_tutorial_events`.
    pub tutorial: Tutorial,
    tutorial_events: Vec<TutorialEvent>,
    /// 연습용 몬스터 (US-124). 밤 몬스터 목록(`combat`)과 따로다: 코인·경험치·킬 수·미션에 들지 않는다.
    pub practice: Option<PracticeMonster>,
    practice_events: Vec<PracticeEvent>,
    /// 이번 프레임에 연습용 몬스터를 맞혔다 (튜토리얼 ②를 위해 `update`가 읽고 지운다)
    practice_hit_flag: bool,
    /// 이 판의 안테나 (US-151). 주우면 `gathering.bag.has_antenna`가 true가 되고, 지도(US-149)에 그리려고 자리는 남겨 둔다.
    /// 안 주운 것만 볼 때는 `unpicked_antenna`를 쓴다. M1 연습 맵과 줍지 않고 가방에 넣은 `?qa`에서는 None이다.
    antenna: Option<Antenna>,
    /// 안테나 자리만 뽑는 주사위 (US-163). 생길 때마다 이어서 굴려서 자리가 매번 다르다.
    antenna_random: SeededRandom,
    /// 안테나를 쓴 날 (US-163). 다음 날이 되면 새 안테나가 생기고 None이 된다.
    antenna_used_day: Option<u32>,
    /// 바로 전에 쓴 안테나가 있던 구역. 새 안테나는 여기에 안 생긴다. 어디서 주웠는지 모르면 (`?qa`) None이다.
    last_antenna_place: Option<AntennaPlace>,
    /// false면 안테나가 보이지도 주워지지도 않는다. 시작 값은 `ANTENNA_IN_NORMAL_PLAY`.
    antenna_is_on: bool,
    /// 열린 저승문 (US-152). 화면과 규칙은 `gate_here`로 본다.
    gate: Option<Gate>,
    /// 주인공이 몬스터 세계에 있으면 Some (US-153). 이때 `player`는 `monster_world.ground` 좌표이고 원래 맵은 멈춰 있다. `in_cave`와 함께일 수 없다.
    monster_world: Option<MonsterWorld>,
    monster_world_events: Vec<MonsterWorldEvent>,
    /// 마지막으로 몬스터 세계에 들어간 밤 (며칠째). 60마리를 다 잡아야 아침 전에 나올 수 있으니, 같은 밤에 또 들어가면 이미 다 잡은 곳이다 (US-159).
    /// 다녀온 밤에는 못 끝낸 밤 미션의 벌도 없다 (D131).
    monster_world_night: Option<u32>,
    /// 큐브 자리만 뽑는 주사위 (US-155). 몬스터 세계에 들어갈 때만 굴린다.
    cube_random: SeededRandom,
    /// 펴서 보고 있는 편지나 지도 (US-148·149). Some이면 게임 속 시간이 모두 멈춘다.
    open_paper: Option<Paper>,
}

impl Game {
    /// 고른 캐릭터로 새 게임. 1일째 낮, 코인 0개, 상자마다 코인 하나, 맨손.
    /// `seed`가 같으면 상자 배치, 미스 자리, 나오는 몬스터, 나오는 쪽, 날아오르는 좀비가 늘 똑같다.
    pub fn new(kind: CharacterKind, seed: u32) -> Game {
        Game::on_world(kind, seed, World::long_map(seed))
    }

    /// 정해진 맵으로 새 게임. 테스트는 `World::m1()`을 넣어 상자 자리를 고정한다.
    pub fn on_world(kind: CharacterKind, seed: u32, world: World) -> Game {
        let spawn = Vec2::new(PLAYER_SPAWN_X, world.ground_y - PLAYER_HEIGHT);
        let cave_world = World::cave();
        let mut antenna_random = Antenna::dice(seed);
        let mut missions = Missions::new(seed);
        // 미스가 없는 M1 연습 맵에는 미스 찾기 미션이 나오지 않는다.
        if !world.is_long_map() {
            missions.turned_on.retain(|kind| *kind != MissionKind::FindMiss);
        }
        // 새 게임을 시작하면 1일째 낮 미션이 바로 나온다 (임시-49).
        missions.give_day_mission(1);
        Game {
            missions,
            quiz_wait_seconds: 0.0,
            tutorial: Tutorial::new(),
            tutorial_events: Vec::new(),
            practice: None,
            practice_events: Vec::new(),
            practice_hit_flag: false,
            antenna: world.is_long_map().then(|| Antenna::at_random_spot(&world, &cave_world, None, &mut antenna_random)),
            antenna_random,
            antenna_used_day: None,
            last_antenna_place: None,
            antenna_is_on: ANTENNA_IN_NORMAL_PLAY,
            gate: None,
            monster_world: None,
            monster_world_events: Vec::new(),
            monster_world_night: None,
            cube_random: SeededRandom::new(seed ^ CUBE_SEED_MIX),
            open_paper: None,
            gathering: Gathering::on_world(&world, &cave_world, seed),
            crafting: Crafting::default(),
            in_cave: false,
            cave_world,
            mine_held: false,
            mine_was_held: false,
            gather_events: Vec::new(),
            shop: Shop::default(),
            shop_events: Vec::new(),
            item_events: Vec::new(),
            waiting_events: Vec::new(),
            player: Player::new(kind, spawn),
            coins: Coins::on_boxes(&world),
            boxes: Boxes::on_world(&world, seed),
            box_events: Vec::new(),
            miss: world.is_long_map().then(|| Miss::new(seed)),
            weapons: Weapons::new(seed),
            citizens: Citizens::on_world(&world, seed),
            math: MathQuiz::new(seed),
            cleared: false,
            world,
            clock: Clock::new(),
            wallet: Wallet::new(),
            combat: Combat::new(seed),
        }
    }

    /// 지금 `update_with_time_scale`에 넣을 시계 배속. 빨리감기가 꺼져 있으면 어디서나 1이고,
    /// 켜져 있으면 몬스터 세계에서만 천천히 간다 (D132). 화면이 갑옷 남은 시간을 실제 시간으로 바꿀 때도 이것을 쓴다.
    pub fn time_scale(&self, fast_forward: bool) -> f32 {
        if !fast_forward {
            1.0
        } else if self.is_in_monster_world() {
            MONSTER_WORLD_FAST_FORWARD_SCALE
        } else {
            DEV_FAST_FORWARD_SCALE
        }
    }

    /// 한 프레임 진행. 빨리감기와 같은 길을 `time_scale` 1로 지난다.
    /// 쓰러지거나 클리어한 뒤에는 시계·플레이어·코인·좀비 모두 멈춘다 (US-043, US-068).
    pub fn update(&mut self, input: &PlayerInput, dt: f32) -> Vec<GameEvent> {
        self.update_with_time_scale(input, dt, 1.0)
    }

    /// 빨리감기 한 프레임: 걷기·점프·몬스터는 진짜 시간 `dt`, 시계와 코인은 `dt × time_scale`로 흘린다 (D13).
    /// 수학 문제가 열려 있으면 결과 글 시간만 흐르고 나머지는 모두 멈춘다 (임시-31). 빨리감기여도 같다.
    /// 제작대·상점·편지·지도가 열려 있으면 모두 멈춘다 (임시-18, 임시-37: 18:00도 오지 않는다).
    pub fn update_with_time_scale(&mut self, input: &PlayerInput, dt: f32, time_scale: f32) -> Vec<GameEvent> {
        let mut events = std::mem::take(&mut self.waiting_events);
        let crafting = self.crafting.is_open();
        let shopping = self.shop.is_open();
        if self.is_over() || (crafting && CRAFTING_PAUSES_GAME) || (shopping && SHOP_PAUSES_GAME) || self.open_paper.is_some() {
            self.forget_mining();
            return events;
        }
        if self.math.is_open() {
            self.forget_mining();
            self.update_combat(input, dt, &mut events);
            return events;
        }
        if self.is_waiting_to_open_quiz() {
            self.forget_mining();
            self.wait_then_open_night_quiz(dt);
            return events;
        }
        let world_dt = dt * time_scale;
        // 감투 시간은 실제 시간이다: 빨리감기 배수를 곱하지 않고, 위에서 멈춘 동안에는 줄지 않는다 (US-161).
        self.shop_events.extend(self.shop.wear_hat(dt));
        self.combat.player_is_hidden = self.shop.is_hat_on();
        let stand_still = PlayerInput::default();
        let input = if crafting || shopping { &stand_still } else { input };

        self.player.walk_speed = self.walk_speed();
        let (x_before, was_on_ground, was_in_cave) = (self.player.pos.x, self.player.on_ground, self.in_cave);
        let ground = match &self.monster_world {
            Some(monster_world) => &monster_world.ground,
            None if self.in_cave => &self.cave_world,
            None => &self.world,
        };
        self.player.update(input, dt, ground);
        // 튜토리얼이 보는 값: 걸은 거리와 점프 시작 (US-119)
        let walked = if was_in_cave == self.in_cave { shortest_dx(x_before, self.player.pos.x).abs() } else { 0.0 };
        let jumped = input.jump_pressed && was_on_ground && !self.player.on_ground;

        let mut morning_came = false;
        for clock_event in self.clock.update(world_dt) {
            let happened = match clock_event {
                ClockEvent::NightStarted => {
                    // 연습용 몬스터는 밤이 오기 전에 반드시 사라진다 (US-124). 퀴즈가 열려도 남지 않게 여기서 치운다.
                    self.remove_practice_monster();
                    // 18:00: 낮 미션을 먼저 끝내고 잠깐 퀴즈를 연다 (임시-49).
                    // 실패했으면 실패 글을 먼저 보여 주고 퀴즈는 조금 뒤에 연다 (BUG-034).
                    if self.end_day_mission(&mut events) && !self.is_over() {
                        self.quiz_wait_seconds = QUIZ_WAIT_AFTER_DAY_MISSION_FAIL_SECONDS;
                    }
                    GameEvent::NightStarted
                }
                ClockEvent::DayStarted { day_number } => {
                    // 06:00: 밤 미션을 먼저 끝내고 체력을 채운다 (임시-49, D27). 그다음 새 낮 미션.
                    self.end_night_mission_and_start_day(day_number, &mut events);
                    // 스케이트는 산 뒤 처음 오는 06:00에 벗겨진다 (임시-25).
                    if self.shop.take_off_skates() {
                        self.shop_events.push(ShopEvent::SkatesOff);
                    }
                    // 자동차도 탄 뒤 처음 오는 06:00에 내린다 (임시-41).
                    if std::mem::replace(&mut self.gathering.bag.riding_car, false) {
                        self.item_events.push(ItemEvent::CarOff);
                    }
                    // 부서진 상자는 06:00에 돌아오고, 금 간 상자는 새것이 된다 (임시-67).
                    self.boxes.morning_came();
                    morning_came = true;
                    GameEvent::DayStarted { day_number }
                }
            };
            events.push(happened);
        }

        // 아침이 오면 저절로 돌아온다 (US-157). 싸움(update_combat)보다 먼저라서 체력 채우기와 7일째 클리어는 원래 맵에서 평소처럼 한 번 일어난다.
        // `?qa`가 시계만 넘겨도 낮에는 남아 있지 않는다.
        if self.is_in_monster_world() && (morning_came || !self.clock.is_night()) {
            self.return_in_the_morning();
        }
        self.close_gate_after_its_night();
        self.put_new_antenna_the_next_day();

        // 갑옷 시간은 게임 속 시간이다: 빨리감기 배수만큼 빨리 준다 (임시-26).
        if self.shop.wear_armor(world_dt) {
            self.shop_events.push(ShopEvent::ArmorOff);
        }
        self.combat.health.set_armored(self.shop.armor().is_some());

        // 밤 문제(update_combat)보다 먼저 입구 앞으로 나온다 (임시-37).
        if self.in_cave && !self.cave_is_open() {
            self.leave_cave();
            self.gather_events.push(GatherEvent::PushedOutOfCave);
        }

        if !self.is_in_monster_world() {
            let picked = self.coins.update(world_dt, self.body_on_map());
            if picked > 0 {
                self.wallet.add(picked);
                events.push(GameEvent::CoinsPicked { count: picked });
                self.count_for_mission(MissionKind::Coins, picked);
            }
        }

        let monsters_before = self.combat.monsters_given_experience;
        let events_before = events.len();
        self.update_combat(input, dt, &mut events);
        let monsters = self.combat.monsters_given_experience - monsters_before;
        self.count_for_mission(MissionKind::Monsters, monsters);
        let miss_found = events[events_before..].iter().filter(|e| matches!(e, GameEvent::MissFound { .. })).count();
        self.count_for_mission(MissionKind::FindMiss, miss_found as u32);
        if !self.is_in_monster_world() {
            self.update_boxes(dt);
        }
        let mined_before = self.count_mined_events();
        self.update_gathering(dt, &mut events);
        let mined = self.count_mined_events() > mined_before;
        self.update_tutorial(dt, walked, jumped, mined, miss_found > 0);
        self.give_night_mission_after_quiz();
        events
    }

    /// 지금 하는 중인 미션 (US-086). 화면 위쪽 진행 글은 `progress_text()`.
    /// 체력 지키기는 `count`가 지금 체력이다. 미션이 없거나, 성공·실패로 끝났거나, 판이 끝났으면 None이다.
    pub fn mission_now(&self) -> Option<Mission> {
        if self.is_over() {
            return None;
        }
        self.missions.going_kind()?;
        let mut mission = *self.missions.current()?;
        if mission.kind == MissionKind::KeepHealth {
            mission.count = self.combat.health.hp();
        }
        Some(mission)
    }

    /// 지난번 뒤로 생긴 미션 일(나옴, 성공, 실패)을 모두 받는다. 화면이 `update` 뒤에 부른다.
    pub fn take_mission_events(&mut self) -> Vec<MissionEvent> {
        self.missions.take_events()
    }

    /// 미션 `kind`를 `amount`만큼 했다 (임시-52). N이 되는 순간 성공하고 코인 `MISSION_REWARD_COINS`를 준다.
    /// 지갑은 `COIN_MAX`에서 멈추지만 점수의 "획득한 동전 수"에는 다 센다 (D103).
    /// 몬스터 세계에 있는 동안 미션은 멈춰 있어서 세지 않는다 (임시-222).
    fn count_for_mission(&mut self, kind: MissionKind, amount: u32) {
        if self.is_in_monster_world() || self.is_over() || !self.missions.add(kind, amount) {
            return;
        }
        self.wallet.add(MISSION_REWARD_COINS);
        self.coins.count_mission_reward(MISSION_REWARD_COINS);
    }

    /// 18:00: 하는 중인 낮 미션은 실패로 끝나고 체력이 준다 (D103). 판이 끝났으면 아무 일도 없다.
    /// 낮 미션이 실패했으면 true.
    fn end_day_mission(&mut self, events: &mut Vec<GameEvent>) -> bool {
        if self.is_over() || !self.missions.end_day_mission() {
            return false;
        }
        self.lose_health_for_failed_mission(events);
        true
    }

    /// 18:00 낮 미션 실패 글을 보여 주느라 퀴즈 열기를 기다리는 중이면 true (BUG-034).
    /// 이동안 시계·몬스터·주인공은 퀴즈가 열린 것처럼 멈춰 있다.
    pub fn is_waiting_to_open_quiz(&self) -> bool {
        self.quiz_wait_seconds > 0.0
    }

    /// 기다리는 시간을 실제 `dt`만큼 흘리고, 다 되면 18:00 잠깐 퀴즈를 연다 (BUG-034).
    fn wait_then_open_night_quiz(&mut self, dt: f32) {
        self.quiz_wait_seconds -= dt;
        if self.quiz_wait_seconds > 0.0 {
            return;
        }
        self.quiz_wait_seconds = 0.0;
        if !self.is_over() {
            self.math.add_waiting();
            self.math.open_next_waiting();
        }
    }

    /// 06:00: 밤 미션을 끝낸다. 체력 지키기는 체력이 다시 차기 전의 체력으로 본다.
    /// 실패하면 체력이 준다. 몬스터 세계에 다녀온 밤이면 (문으로 먼저 나왔어도) 못 끝낸 미션은 벌 없이 조용히 끝난다 (부모님 결정 2026-12-26). 7일째 클리어 아침에는 줄이지 않는다 (니로 임시). 성공하면 코인을 준다.
    /// 그다음 쓰러지지 않았고 클리어 아침이 아니면 새 낮 미션을 낸다.
    fn end_night_mission_and_start_day(&mut self, day_number: u32, events: &mut Vec<GameEvent>) {
        if self.is_over() {
            return;
        }
        let clear_morning = day_number.saturating_sub(1) >= DAYS_TO_CLEAR;
        if self.monster_world_night == Some(day_number.saturating_sub(1)) {
            self.missions.forget_unfinished_night_mission(self.combat.health.hp());
        }
        match self.missions.end_night_mission(self.combat.health.hp()) {
            Some(true) => {
                self.wallet.add(MISSION_REWARD_COINS);
                self.coins.count_mission_reward(MISSION_REWARD_COINS);
            }
            Some(false) if !clear_morning => self.lose_health_for_failed_mission(events),
            _ => {}
        }
        if !self.is_over() && !clear_morning {
            self.missions.give_day_mission(day_number);
        }
    }

    /// 미션 실패: 체력 `MISSION_FAIL_HP_LOSS`. 갑옷이어도 준다 (수학 문제와 같다). 0이면 보통 쓰러짐과 같다.
    fn lose_health_for_failed_mission(&mut self, events: &mut Vec<GameEvent>) {
        let before = self.combat.health.hp();
        self.combat.health.lose_from_quiz(MISSION_FAIL_HP_LOSS);
        let hp_left = self.combat.health.hp();
        events.push(GameEvent::Combat(CombatEvent::PlayerHurt { amount: before - hp_left, hp_left }));
        if self.combat.health.is_down() {
            self.citizens.stop_walkers();
            events.push(GameEvent::Combat(CombatEvent::PlayerDown));
        }
    }

    /// 밤에 잠깐 퀴즈가 닫혀 있으면 그 밤의 밤 미션을 낸다 (임시-49). 같은 밤에 두 번 내지 않는다.
    fn give_night_mission_after_quiz(&mut self) {
        if self.is_over() || !self.clock.is_night() || self.math.is_open() || self.is_waiting_to_open_quiz() || self.is_in_monster_world() {
            return;
        }
        self.missions.give_night_mission(self.clock.day_number());
    }

    /// 공격 버튼을 처리하고 몬스터·미스·무기·시민 시간을 `dt`만큼 흘린다. 시계가 움직인 뒤에 불러야
    /// 이번 프레임의 낮/밤을 본다. 빨리감기여도 `dt`는 진짜 시간이다 (D13: 빨라지는 건 시계·코인뿐).
    /// 빨리감기도 이 함수를 지나서, 클리어와 수학 문제 열기도 여기서 본다.
    pub fn update_combat(&mut self, input: &PlayerInput, dt: f32, events: &mut Vec<GameEvent>) {
        if self.cleared {
            return;
        }
        // 날이 지날수록 몬스터가 많아진다 (상자 몬스터도 같은 상한).
        self.combat.day_number = self.clock.day_number();
        if self.math.is_open() {
            self.wait_after_math_answer(dt, events);
            return;
        }
        // 밤 문제는 첫 몬스터보다 먼저 연다 (BUG-025): 18:00 프레임에는 몬스터를 움직이지 않는다.
        // 낮 미션 실패로 쓰러졌으면 문제를 열지 않는다.
        if events.contains(&GameEvent::NightStarted) && !self.is_over() {
            // 낮 미션 실패 글을 먼저 보여 주는 중이면 문제는 나중에 열고, 몬스터도 움직이지 않는다 (BUG-034).
            if self.is_waiting_to_open_quiz() {
                return;
            }
            self.math.add_waiting();
            self.math.open_next_waiting();
            if self.math.is_open() {
                return;
            }
        }
        if self.is_in_monster_world() {
            self.fight_in_monster_world(input, dt, events);
            return;
        }
        let player_rect = self.body_on_map();
        if input.attack_pressed {
            let reach = self.attack_reach();
            let hits = self.combat.attack_with(player_rect, self.player.facing, self.weapons.held_attack(), reach);
            let hit_practice = self.hit_practice_monster(player_rect, reach);
            // 닿는 몬스터가 있으면 몬스터만 맞고 상자는 그대로다 (임시-64).
            let hit_a_monster = hit_practice || hits.iter().any(|hit| {
                matches!(
                    hit,
                    CombatEvent::ZombieHit { .. }
                        | CombatEvent::ZombieDefeated { .. }
                        | CombatEvent::SkeletonHit { .. }
                        | CombatEvent::SkeletonDefeated { .. }
                        | CombatEvent::DokkaebiHit { .. }
                        | CombatEvent::DokkaebiDefeated { .. }
                )
            });
            self.pay_for_defeated(&hits, self.weapons.held(), events);
            events.extend(hits.into_iter().map(GameEvent::Combat));
            if !hit_a_monster {
                self.attack_box(player_rect, events);
            }
            let facing = self.player.facing;
            let knocked_down = self.citizens.knock_down_reached(|body| is_reached(player_rect, facing, reach, body));
            events.extend(knocked_down.into_iter().map(|at| GameEvent::Combat(CombatEvent::CitizenDefeated { at })));
        }
        // 동굴 안에 있는 동안 몬스터(상자 몬스터도)는 모두 멈춘다 (부모님 결정 2026-11-14, REVIEW-021 2번).
        if !self.in_cave {
            let happened = self.combat.update(dt, self.clock.is_night(), player_rect, &self.world);
            self.pay_for_defeated(&happened, Weapon::Hands, events);
            events.extend(happened.into_iter().map(GameEvent::Combat));
        }
        self.update_practice_monster(dt, player_rect);
        if !self.combat.health.is_down() {
            self.update_miss_and_weapons(dt, events);
            self.update_citizens(dt, events);
        }
        // 펑으로도 쓰러질 수 있어서 시민을 움직인 뒤에 다시 본다.
        if self.combat.health.is_down() {
            self.citizens.stop_walkers();
        } else {
            self.citizens.walk(dt, &self.world);
        }

        // 싸움이 끝난 뒤에 본다: 같은 순간 쓰러졌으면 쓰러짐이 먼저다.
        if !self.combat.health.is_down() && self.clock.nights_survived() >= DAYS_TO_CLEAR {
            self.cleared = true;
            events.push(GameEvent::GameCleared);
        }

        // 판이 끝난 순간(쓰러짐·클리어)과 동굴 안에서는 문제를 내지 않는다 (임시-37).
        if !self.is_over() && !self.in_cave {
            self.math.open_next_waiting();
        }
    }

    /// 결과 글 시간을 흘린다. 틀린 문제가 닫히는 순간 체력이 준다. 0이면 보통 쓰러짐과 같다 (부모님 답).
    /// 무적 시간은 생기지 않는다. 기다리는 문제가 있으면 다음 프레임에 연다.
    fn wait_after_math_answer(&mut self, dt: f32, events: &mut Vec<GameEvent>) {
        // 수학과 영어가 줄이는 체력이 다를 수 있어서 닫기 전에 본다.
        let hp_loss = self.math.wrong_hp_loss();
        if self.math.wait_after_answer(dt) != Some(MathResult::Wrong) {
            return;
        }
        let before = self.combat.health.hp();
        self.combat.health.lose_from_quiz(hp_loss);
        let hp_left = self.combat.health.hp();
        events.push(GameEvent::Combat(CombatEvent::PlayerHurt { amount: before - hp_left, hp_left }));
        if self.combat.health.is_down() {
            self.citizens.stop_walkers();
            events.push(GameEvent::Combat(CombatEvent::PlayerDown));
        }
    }

    /// 지금 공격이 앞쪽으로 닿는 거리. 총은 첫 벽에서 막히고, 맨손·칼·도끼는 그대로다.
    /// 화면은 `attack_box_with_range(몸, facing, 이 값)`으로 빛줄기 길이를 그린다.
    pub fn attack_reach(&self) -> f32 {
        let held = self.weapons.held();
        if held == Weapon::Gun {
            // 총 범위 상한(480)은 몸 가운데에서 잰 화면 끝이라, 몸 앞 끝에서는 몸 폭의 절반만큼 짧다 (US-129).
            let reach = self.weapons.held_range().min(GUN_REACH_MAX_FROM_FRONT);
            self.here().clear_reach(self.player.rect(), self.player.facing, reach)
        } else {
            self.weapons.held_range()
        }
    }

    /// 클리어했으면 true. 쓰러짐은 `combat.health.is_down()`이고, 둘이 함께 true인 일은 없다.
    pub fn is_cleared(&self) -> bool {
        self.cleared
    }

    /// 쓰러졌거나 클리어해서 판이 끝났으면 true.
    pub fn is_over(&self) -> bool {
        self.cleared || self.combat.health.is_down()
    }

    /// 이번 판 점수: 주운 코인 + 레벨업 횟수 + 해치운 몬스터 (D64). 가중치는 config에 있다.
    pub fn score(&self) -> u32 {
        self.coins.picked_total * SCORE_PER_COIN
            + (self.combat.level - 1) * SCORE_PER_LEVEL_UP
            + self.combat.monsters_defeated * SCORE_PER_MONSTER
    }

    /// 카메라 왼쪽 끝 x. 로건은 그릴 때 월드 x에서 이 값을 뺀다.
    /// 동굴 안이면 동굴 화면이라 늘 0이다. 몬스터 세계에서는 `MONSTER_WORLD_LEFT` 근처의 큰 값이다.
    pub fn camera_left(&self) -> f32 {
        self.here().camera_left(self.player.rect().center().x)
    }

    /// 주인공이 있는 장소 이름.
    pub fn place_name(&self) -> &'static str {
        if self.in_cave {
            return CAVE_NAME;
        }
        self.here().place_name_at(self.player.rect().center().x)
    }

    /// 주인공이 지금 걷는 곳: 몬스터 세계면 그 땅, 동굴 안이면 `cave_world`, 아니면 `world`.
    pub fn here(&self) -> &World {
        if let Some(monster_world) = &self.monster_world {
            &monster_world.ground
        } else if self.in_cave {
            &self.cave_world
        } else {
            &self.world
        }
    }

    /// W 키나 바꾸기 버튼을 "새로" 눌렀을 때 부른다 (US-053).
    /// 순서: 맨손 → 칼 → 도끼 → 총 → 도깨비 방망이 → 맨손. 없는 무기는 건너뛴다.
    /// 포션·주사기총·엔더열매는 손에 들지 않고 따로 쓴다 (부모님 결정 2026-11-14).
    pub fn switch_weapon(&mut self) {
        let choices: Vec<Weapon> = Weapon::ORDER.into_iter().filter(|w| self.weapons.has(*w)).collect();
        let now = choices.iter().position(|w| *w == self.weapons.held()).unwrap_or(0);
        self.weapons.hold(choices[(now + 1) % choices.len()]);
    }

    /// 가진 무기가 있으면 true. 폰 바꾸기 버튼은 이때만 보인다.
    pub fn can_switch(&self) -> bool {
        !self.weapons.owned().is_empty()
    }

    /// 지금 걷는 빠르기 (초당 픽셀). 자동차를 타면 자동차 빠르기만 쓰고 스케이트와 겹쳐 곱하지 않는다 (임시-41).
    pub fn walk_speed(&self) -> f32 {
        if self.gathering.bag.riding_car {
            PLAYER_WALK_SPEED * CAR_SPEED_MULTIPLIER
        } else {
            PLAYER_WALK_SPEED * self.shop.walk_speed_multiplier()
        }
    }

    /// 주사기총 쏘기 (US-083, 임시-46). 포션처럼 손에 들지 않고 따로 쓴다 (부모님 결정 2026-11-14).
    /// 화면 안 몬스터가 모두 쓰러지고 주사기총이 하나 줄어든다: `ItemEvent::SyringeGunFired`, true.
    /// 쓰러진 몬스터마다의 `GameEvent::Combat`은 다음 `update`가 돌려준다. 경험치는 없다.
    /// 화면에 몬스터가 없거나(동굴 안 포함), 주사기총이 없거나, 상점·제작대·문제 창이 열렸거나, 판이 끝났으면 false이고 그대로다.
    pub fn fire_syringe_gun(&mut self) -> bool {
        if self.gathering.bag.syringe_guns == 0 || !self.can_use_potion_now() {
            return false;
        }
        let mut swept = Vec::new();
        let monsters = self.sweep_monsters_on_screen(&mut swept);
        if monsters == 0 {
            return false;
        }
        self.waiting_events.extend(swept);
        self.gathering.bag.syringe_guns -= 1;
        self.combat.add_sweep_score(SYRINGE_GUN_SCORE);
        self.item_events.push(ItemEvent::SyringeGunFired { at: self.player.rect().center(), monsters });
        true
    }

    /// 엔더열매 먹기 (US-081). 포션처럼 손에 들지 않고 따로 쓴다 (부모님 결정 2026-11-14).
    /// 힘이 생기고 하나 준다: `ItemEvent::EnderFruitEaten`, true.
    /// 힘이 벌써 있으면 `ItemEvent::EnderFruitAlreadyEaten`이고 개수 그대로 false.
    /// 엔더열매가 없거나, 상점·제작대·문제 창이 열렸거나, 판이 끝났으면 아무 일 없이 false.
    pub fn eat_ender_fruit(&mut self) -> bool {
        if self.gathering.bag.ender_fruits == 0 || !self.can_use_potion_now() {
            return false;
        }
        let bag = &mut self.gathering.bag;
        if bag.has_ender_power {
            self.item_events.push(ItemEvent::EnderFruitAlreadyEaten);
            return false;
        }
        bag.ender_fruits -= 1;
        bag.has_ender_power = true;
        self.item_events.push(ItemEvent::EnderFruitEaten { at: self.player.rect().center() });
        true
    }

    /// 지금 화면 안 몬스터를 모두 쓰러뜨리고 그 수를 돌려준다 (임시-43). 동굴 안이면 0이다.
    fn sweep_monsters_on_screen(&mut self, events: &mut Vec<GameEvent>) -> u32 {
        if self.in_cave {
            return 0;
        }
        let swept = self.combat.sweep_monsters_on_screen(self.camera_left());
        let monsters = swept.len() as u32;
        events.extend(swept.into_iter().map(GameEvent::Combat));
        monsters
    }

    /// 여기서 쿵을 할 수 있으면 그 힘 (임시-42): 긴 맵 해변 모래밭(몸 가운데 x가 `SLAM_BEACH_LEFT`~`SLAM_BEACH_RIGHT`)이고,
    /// 엔더열매 힘이나 다이아래더라이트 곡괭이가 있고, E 키로 쓸 다른 것(`usable_in_reach`)이 닿지 않을 때.
    /// 둘 다 있으면 엔더열매가 먼저다. 폰 쿵 버튼(`SLAM_BUTTON_TEXT`)과 머리 위 E는 Some일 때만 보인다.
    /// 쿵은 E 키나 캐기 버튼(`mine_held`)을 새로 누르면 일어난다. 몬스터 세계에서는 어디서나 된다 (US-153).
    pub fn slam_power_here(&self) -> Option<SlamPower> {
        if self.is_over() || self.a_window_is_open() || self.in_cave {
            return None;
        }
        if self.usable_in_reach().is_some() {
            return None;
        }
        if !self.is_in_monster_world() {
            if !self.world.is_long_map() {
                return None;
            }
            let x = self.player.rect().center().x.rem_euclid(self.world.width);
            if !(SLAM_BEACH_LEFT..=SLAM_BEACH_RIGHT).contains(&x) {
                return None;
            }
        }
        let bag = &self.gathering.bag;
        if bag.has_ender_power {
            Some(SlamPower::EnderFruit)
        } else if bag.has_diamond_pickaxe {
            Some(SlamPower::DiamondPickaxe)
        } else {
            None
        }
    }

    /// 바다에 쿵 (US-081, US-082): 화면 안 몬스터가 모두 쓰러지고 다이아몬드를 얻는다. 몬스터가 없어도 쓰인다.
    /// 엔더열매 힘이나 다이아래더라이트 곡괭이가 없어진다. 점수는 몬스터가 1마리 이상일 때만 (임시-47).
    fn slam(&mut self, power: SlamPower, events: &mut Vec<GameEvent>) {
        let monsters = self.sweep_monsters_on_screen(events);
        let bag = &mut self.gathering.bag;
        match power {
            SlamPower::EnderFruit => bag.has_ender_power = false,
            SlamPower::DiamondPickaxe => bag.has_diamond_pickaxe = false,
        }
        for _ in 0..power.diamonds() {
            bag.add(Material::Diamond);
        }
        if monsters > 0 {
            self.combat.add_sweep_score(power.score());
        }
        let at = self.player.rect().center();
        self.item_events.push(ItemEvent::Slammed { power, at, monsters, diamonds: power.diamonds() });
    }

    /// 쌓인 무기 강화 소식을 꺼내 간다 (`WeaponEvent::Upgraded`, D115). 화면이 "+n"과 반짝이를 그린다.
    pub fn take_weapon_events(&mut self) -> Vec<WeaponEvent> {
        self.weapons.take_events()
    }

    /// 지난번 뒤로 생긴 자동차·주사기총·엔더열매·쿵 일을 모두 받는다. 화면이 `update` 뒤에 부른다.
    pub fn take_item_events(&mut self) -> Vec<ItemEvent> {
        std::mem::take(&mut self.item_events)
    }

    /// 지금 포션·주사기총·엔더열매를 쓸 수 있는 때인지: 판이 끝났거나, 상점·제작대·수학 문제·편지·지도 창이 열려 있으면 false.
    fn can_use_potion_now(&self) -> bool {
        !self.is_over() && !self.a_window_is_open()
    }

    /// 수학 문제, 제작대, 상점, 편지, 지도 가운데 하나라도 열려 있으면 true.
    fn a_window_is_open(&self) -> bool {
        self.math.is_open() || self.crafting.is_open() || self.shop.is_open() || self.open_paper.is_some()
    }

    /// 포션 키(R·T)나 폰 포션 버튼을 눌렀을 때 부른다 (US-071, 부모님 결정: 포션은 다른 키로 먹는다).
    /// 체력 포션: 체력이 가득이면 안 쓰인다. 독약 포션: 200픽셀 안에 몬스터가 없으면 안 쓰인다.
    /// 쓰였으면 하나 줄고 `ShopEvent`가 생기고 true. 안 쓰였으면 개수 그대로 false.
    /// 손에 든 무기는 바뀌지 않는다.
    pub fn use_potion(&mut self, potion: Potion) -> bool {
        if self.shop.potions(potion) == 0 || !self.can_use_potion_now() {
            return false;
        }
        let at = self.player.rect().center();
        let used = match potion {
            Potion::Health => {
                let healed = self.combat.health.heal(HEALTH_POTION_HEAL);
                (healed > 0).then_some(ShopEvent::HealthPotionUsed { at, healed })
            }
            Potion::Poison => {
                let monsters = if self.in_cave { 0 } else { self.combat.spray_poison(at) };
                (monsters > 0).then_some(ShopEvent::PoisonSprayed { at, monsters })
            }
        };
        let Some(event) = used else {
            return false;
        };
        self.shop_events.push(event);
        self.shop.take_potion(potion);
        true
    }

    /// 쓰는 물건의 가진 개수. 0이면 표시판에 안 나온다.
    pub fn pocket_count(&self, pocket: Pocket) -> u32 {
        let bag = &self.gathering.bag;
        match pocket {
            Pocket::Potion(potion) => self.shop.potions(potion),
            Pocket::SyringeGun => bag.syringe_guns,
            Pocket::EnderFruit => bag.ender_fruits,
        }
    }

    /// 쓰는 물건을 지금 쓸 수 없는 이유 (부모님 결정 2026-11-15). 쓸 수 있으면 None이다.
    /// 상점·제작대·문제 창이 열렸거나 판이 끝났을 때도 None이다: 그때는 안내 글 없이 아무 일도 없다.
    /// `use_potion`·`fire_syringe_gun`·`eat_ender_fruit`과 같은 규칙이다.
    pub fn why_cant_use(&self, pocket: Pocket) -> Option<CantUse> {
        if !self.can_use_potion_now() {
            return None;
        }
        if self.pocket_count(pocket) == 0 {
            return Some(CantUse::NoneLeft);
        }
        let at = self.player.rect().center();
        match pocket {
            Pocket::Potion(Potion::Health) if self.combat.health.hp() >= self.combat.health.max_hp() => Some(CantUse::HealthFull),
            Pocket::Potion(Potion::Poison) if self.in_cave || self.combat.count_monsters_in_poison_range(at) == 0 => {
                Some(CantUse::NoMonsterNear)
            }
            Pocket::SyringeGun if self.in_cave || self.combat.count_monsters_on_screen(self.camera_left()) == 0 => {
                Some(CantUse::NoMonsterOnScreen)
            }
            Pocket::EnderFruit if self.gathering.bag.has_ender_power => Some(CantUse::AlreadyEaten),
            _ => None,
        }
    }

    /// 상점 물건을 살 수 없는 이유. 살 수 있으면 None이다.
    /// 신고 있는 스케이트는 다시 사지 않는다. 포션은 언제나 또 살 수 있고, 갑옷은 더 오래 남은 다이아레어라이트 갑옷을 입고 있을 때만 못 산다.
    pub fn why_cant_buy(&self, item: ShopItem) -> Option<CantBuy> {
        let already_owned = match item {
            ShopItem::DokkaebiClub => self.weapons.has(Weapon::DokkaebiClub),
            ShopItem::DokkaebiHat => self.shop.hats() > 0 || self.shop.is_hat_on(),
            _ => false,
        };
        let already_have = item == ShopItem::Skates && self.shop.has_skates();
        let has_better_armor = match item {
            ShopItem::RainbowArmor => self.shop.has_better_armor_than(Armor::Rainbow),
            ShopItem::DiamondArmor => self.shop.has_better_armor_than(Armor::Diamond),
            _ => false,
        };
        if already_have {
            Some(CantBuy::AlreadyHave)
        } else if already_owned {
            Some(CantBuy::AlreadyOwned)
        } else if has_better_armor {
            Some(CantBuy::BetterArmorOn)
        } else if self.wallet.coins() < item.price() {
            Some(CantBuy::NotEnoughCoins)
        } else {
            None
        }
    }

    /// 열려 있는 상점의 사기 줄들 (`ShopKind::items` 순서).
    pub fn buy_rows(&self) -> Vec<BuyRow> {
        self.shop
            .kind()
            .items()
            .iter()
            .map(|&item| {
                let reason = self.why_cant_buy(item);
                BuyRow { item, name: item.name(), price: item.price(), can_buy: reason.is_none(), reason }
            })
            .collect()
    }

    /// 물건을 산다. 못 사면 코인도 물건도 그대로다.
    /// 포션은 가방에 넣고, 스케이트와 갑옷은 바로 입는다. 도깨비 방망이는 손에 들고 감투는 가방에 넣는다.
    /// 산 물건은 수학 문제 "아이템"으로 세지 않는다 (임시). 점수도 줄지 않는다 (US-069).
    pub fn buy(&mut self, item: ShopItem) -> Result<(), CantBuy> {
        if let Some(reason) = self.why_cant_buy(item) {
            return Err(reason);
        }
        self.wallet.spend(item.price());
        match item {
            ShopItem::HealthPotion => self.shop.add_potion(Potion::Health),
            ShopItem::PoisonPotion => self.shop.add_potion(Potion::Poison),
            ShopItem::Skates => self.shop.put_on_skates_when(self.clock.is_night()),
            ShopItem::RainbowArmor => self.shop.put_on_armor(Armor::Rainbow),
            ShopItem::DiamondArmor => self.shop.put_on_armor(Armor::Diamond),
            ShopItem::DokkaebiClub => self.weapons.add_bought(Weapon::DokkaebiClub),
            ShopItem::DokkaebiHat => self.shop.add_hat(),
        }
        self.combat.health.set_armored(self.shop.armor().is_some());
        Ok(())
    }

    /// 광물을 팔 수 없는 이유. 팔 수 있으면 None이다. 철광석·나무는 팔지 않아서 `NoneToSell`이다.
    /// 코인이 `COIN_MAX`를 넘게 되어도 판다. 지갑이 `COIN_MAX`에서 멈춘다 (부모님 결정).
    pub fn why_cant_sell(&self, material: Material) -> Option<CantSell> {
        if sell_price(material).is_none() || self.gathering.bag.count(material) == 0 {
            return Some(CantSell::NoneToSell);
        }
        None
    }

    /// 상점 화면의 팔기 줄들: 금, 은, 동 (임시-38).
    pub fn sell_rows(&self) -> Vec<SellRow> {
        SELLABLE
            .into_iter()
            .map(|material| {
                let reason = self.why_cant_sell(material);
                let price = sell_price(material).unwrap_or(0);
                let count = self.gathering.bag.count(material);
                SellRow { material, name: material.name(), price, count, can_sell: reason.is_none(), reason }
            })
            .collect()
    }

    /// 광물 하나를 판다. 돌려주는 값: 지갑에 실제로 들어간 코인.
    /// 판 코인은 점수의 "주운 코인"(`coins.picked_total`)에 넣지 않는다 (니로 해석, US-069).
    pub fn sell(&mut self, material: Material) -> Result<u32, CantSell> {
        if let Some(reason) = self.why_cant_sell(material) {
            return Err(reason);
        }
        self.gathering.bag.take_one(material);
        Ok(self.wallet.add(sell_price(material).unwrap_or(0)))
    }

    /// 상점 화면을 닫는다 (Esc, 나가기 버튼). 문 앞에 그대로 서 있고, 멈춘 때부터 이어진다.
    pub fn close_shop(&mut self) {
        self.shop.close();
    }

    /// 지난번 뒤로 생긴 상점·포션·스케이트·갑옷 일을 모두 받는다. 화면이 `update` 뒤에 부른다.
    pub fn take_shop_events(&mut self) -> Vec<ShopEvent> {
        std::mem::take(&mut self.shop_events)
    }

    /// 지난번 뒤로 생긴 캐기·동굴·제작대 일을 모두 받는다. 화면이 `update` 뒤에 부른다.
    pub fn take_gather_events(&mut self) -> Vec<GatherEvent> {
        std::mem::take(&mut self.gather_events)
    }

    /// 캐는 중이면 0~1. 머리 위 표시에 쓴다. 캐지 않으면 None이다.
    pub fn mining_progress(&self) -> Option<f32> {
        self.gathering.progress()
    }

    /// 지금 E 키나 캐기 버튼을 누르면 쓸 것: 몸 양쪽(등 뒤 포함) `MINE_REACH` 안에서 가장 가까운 하나 (임시-16, 임시-36).
    /// 집 문과 도깨비 상점 문, 우체통은 바로 앞에 섰을 때다 (`is_in_front_of_door`, 부모님 결정 2026-11-15).
    /// 거리가 같으면 바라보는 쪽을 먼저 쓴다.
    /// 판이 끝났거나 창이 열려 있으면 None이다. 폰 버튼은 Some일 때만 보인다 (글은 `button_text`).
    pub fn usable_in_reach(&self) -> Option<Usable> {
        if self.is_over() || self.a_window_is_open() {
            return None;
        }
        let ready = |list: &[Mineable]| -> Vec<(usize, Rect)> {
            list.iter().enumerate().filter(|(_, m)| m.is_ready()).map(|(index, m)| (index, m.rect)).collect()
        };
        let mut spots: Vec<(Usable, Rect)> = Vec::new();
        if self.is_in_monster_world() {
            spots.extend(self.cubes_here().iter().enumerate().map(|(i, rect)| (Usable::Cube(i), *rect)));
            spots.extend(self.return_gate_here().map(|gate| (Usable::ReturnGate, gate.door())));
            spots.push((Usable::DokkaebiShopDoor, dokkaebi_shop_door()));
        } else if self.in_cave {
            spots.push((Usable::CaveExit, self.cave_world.cave_exit()));
            spots.extend(ready(&self.gathering.ore_lumps).into_iter().map(|(i, rect)| (Usable::OreLump(i), rect)));
        } else {
            spots.extend(self.world.cave_entrance().map(|rect| (Usable::CaveEntrance, rect)));
            spots.extend(self.world.workbench().map(|rect| (Usable::Workbench, rect)));
            spots.extend(self.world.house_door().map(|rect| (Usable::HouseDoor, rect)));
            spots.extend(ready(&self.gathering.trees).into_iter().map(|(i, rect)| (Usable::Tree(i), rect)));
            spots.extend(self.gate_here().map(|gate| (Usable::Gate, gate.door())));
            spots.extend(self.postbox().filter(|_| self.letter_has_come()).map(|rect| (Usable::Postbox, rect)));
        }
        spots.extend(self.antenna_here().map(|rect| (Usable::Antenna, rect)));
        let body = self.player.rect();
        let dx = |rect: &Rect| shortest_dx(body.center().x, rect.center().x);
        let is_behind = |rect: &Rect| match self.player.facing {
            Facing::Right => dx(rect) < 0.0,
            Facing::Left => dx(rect) > 0.0,
        };
        let is_reached = |thing: &Usable, rect: &Rect| match thing {
            Usable::HouseDoor | Usable::DokkaebiShopDoor | Usable::Postbox => is_in_front_of_door(body, *rect),
            _ => is_reached_on_either_side(body, MINE_REACH, *rect),
        };
        spots
            .into_iter()
            .filter(|(thing, rect)| is_reached(thing, rect))
            .min_by(|(_, a), (_, b)| dx(a).abs().total_cmp(&dx(b).abs()).then(is_behind(a).cmp(&is_behind(b))))
            .map(|(thing, _)| thing)
    }

    /// 동굴에 있어도 되는 때인지 (임시-13).
    fn cave_is_open(&self) -> bool {
        CAVE_OPEN_AT_NIGHT || !self.clock.is_night()
    }

    /// 맵의 코인·미스·시민·몬스터가 보는 주인공 몸. 동굴이나 몬스터 세계에 있으면 먼 하늘이라 아무것도 닿지 않는다.
    fn body_on_map(&self) -> Rect {
        if self.in_cave || self.is_in_monster_world() {
            Rect::new(CAVE_ENTRANCE_X, CAVE_AWAY_Y, PLAYER_WIDTH, PLAYER_HEIGHT)
        } else {
            self.player.rect()
        }
    }

    fn use_thing(&mut self, thing: Usable) {
        match thing {
            Usable::Tree(index) | Usable::OreLump(index) | Usable::Cube(index) => self.gathering.start_mining(index),
            Usable::CaveEntrance if self.cave_is_open() => {
                self.in_cave = true;
                let exit_x = self.cave_world.cave_exit().center().x;
                self.put_player_on_ground(exit_x);
                self.player.facing = Facing::Right;
                self.gather_events.push(GatherEvent::CaveEntered);
            }
            Usable::CaveEntrance => self.gather_events.push(GatherEvent::CaveClosed),
            Usable::CaveExit => {
                self.leave_cave();
                self.gather_events.push(GatherEvent::CaveLeft);
            }
            Usable::Workbench => {
                self.crafting.open();
                self.gather_events.push(GatherEvent::CraftingOpened);
            }
            // 낮에도 밤에도 들어간다 (임시-24).
            Usable::HouseDoor => self.open_shop(ShopKind::House),
            // 도깨비가 남아 있어도 들어간다 (US-160).
            Usable::DokkaebiShopDoor => self.open_shop(ShopKind::Dokkaebi),
            Usable::Antenna => self.pick_antenna(),
            Usable::Postbox => {
                self.open_letter();
            }
            Usable::Gate => self.enter_monster_world(),
            Usable::ReturnGate => self.leave_monster_world(|at| MonsterWorldEvent::LeftByGate { at }),
        }
    }

    fn open_shop(&mut self, kind: ShopKind) {
        self.shop.open_kind(kind);
        self.shop_events.push(ShopEvent::Opened);
    }

    fn leave_cave(&mut self) {
        self.in_cave = false;
        self.gathering.stop_mining();
        self.put_player_on_ground(CAVE_ENTRANCE_X);
    }

    /// 몸 가운데가 `center_x`이도록 땅에 세운다. 동굴과 맵의 땅 높이는 같다.
    fn put_player_on_ground(&mut self, center_x: f32) {
        self.player.pos = Vec2::new(center_x - self.player.size.x / 2.0, self.world.ground_y - self.player.size.y);
        self.player.vel = Vec2::ZERO;
    }

    /// 멈춘 동안: 캐던 것은 멈추고, 그동안 누르고 있던 버튼은 "새로 누름"으로 치지 않는다.
    fn forget_mining(&mut self) {
        self.gathering.stop_mining();
        self.mine_was_held = self.mine_held;
    }

    /// 캐기 버튼을 처리하고 나무와 덩이 시간(실제 시간)을 흘린다. 싸움이 끝난 뒤에 불러야 이번 프레임에 맞은 것을 본다.
    /// 시작은 "새로" 눌렀을 때뿐이라 꾹 누르고 있으면 다음 것을 캐지 않는다.
    /// 캐기와 곡괭이는 수학 문제 "아이템"으로 세지 않는다 (임시-37).
    fn update_gathering(&mut self, dt: f32, happened: &mut Vec<GameEvent>) {
        if !self.is_in_monster_world() {
            self.gathering.grow_back(dt);
        }
        let newly_pressed = self.mine_held && !self.mine_was_held;
        self.mine_was_held = self.mine_held;

        let got_hurt = happened.iter().any(|e| matches!(e, GameEvent::Combat(CombatEvent::PlayerHurt { .. })));
        // 큐브는 도깨비가 몰려오는 가운데 캐므로 맞아도 이어서 캔다 (US-155). 몬스터 세계에서 캘 것은 큐브뿐이다.
        let hit_stops_mining = got_hurt && !self.is_in_monster_world();
        if !self.mine_held || hit_stops_mining || self.is_over() || self.math.is_open() {
            self.gathering.stop_mining();
            return;
        }
        // 해변에서 E 키·쿵 버튼을 새로 누르면 쿵 (임시-42). 다른 쓸 것이 닿으면 그것이 먼저라 쿵이 없다.
        if let Some(power) = self.slam_power_here().filter(|_| newly_pressed) {
            self.slam(power, happened);
            return;
        }
        if newly_pressed {
            if let Some(thing) = self.usable_in_reach() {
                self.use_thing(thing);
                if !matches!(thing, Usable::Tree(_) | Usable::OreLump(_) | Usable::Cube(_)) {
                    return;
                }
            }
        }
        let body = self.player.rect();
        if let Some(monster_world) = &mut self.monster_world {
            if let Some(at) = self.gathering.keep_mining_cube(dt, &mut monster_world.cubes, body) {
                self.monster_world_events.push(MonsterWorldEvent::CubeMined { at });
            }
            return;
        }
        let mined = self.gathering.keep_mining(dt, self.in_cave, body);
        if let Some((what, at)) = mined {
            self.gather_events.push(GatherEvent::Mined { what, at });
            // 다 캔 것만 센다. 어떤 광물이 나와도 1이다 (임시-52).
            let kind = if self.in_cave { MissionKind::Ores } else { MissionKind::Trees };
            self.count_for_mission(kind, 1);
        }
    }

    /// 지난번 뒤로 생긴 상자 일(금 감, 부서짐, 깜짝 아이템, 와우!, 공격!, 도끼 안내)을 모두 받는다.
    /// 화면이 `update` 뒤에 부른다. 상자에서 나온 몬스터의 `ZombieAppeared`·`SkeletonAppeared`는 `GameEvent::Combat`으로도 온다.
    pub fn take_box_events(&mut self) -> Vec<BoxEvent> {
        std::mem::take(&mut self.box_events)
    }

    /// 공격 버튼으로 상자를 친다 (임시-63, 임시-64). 몬스터가 맞지 않았을 때만 부른다.
    /// 도끼나 도깨비 방망이면 바라보는 쪽 가장 가까운 상자 하나가 맞는다. 다른 것이면 상자는 그대로이고 처음 한 번만 도끼 안내가 나온다.
    fn attack_box(&mut self, body: Rect, events: &mut Vec<GameEvent>) {
        if self.in_cave {
            return;
        }
        let facing = self.player.facing;
        let held = self.weapons.held();
        let Some(index) = self.boxes.box_in_reach(body, facing, Weapon::Axe.range()) else {
            return;
        };
        if !held.breaks_boxes() {
            if self.boxes.take_need_axe_hint() {
                self.box_events.push(BoxEvent::NeedAxe { at: self.boxes.list[index].rect.center() });
            }
            return;
        }
        let at = self.boxes.list[index].rect.center();
        if self.boxes.hit(index) {
            self.break_box(index, events);
        } else {
            self.box_events.push(BoxEvent::Cracked { index, at, cracks: self.boxes.list[index].cracks() });
        }
    }

    /// 상자 `index`가 부서졌다: 맵에서 빠지고 (길·총·몬스터 나오는 자리에서 없는 것, D48·D66·D62),
    /// 위에 있던 코인·무기·아이템은 땅으로 떨어진다 (임시-66). 그다음 깜짝 아이템이나 몬스터가 나올 수 있다 (둘이 함께는 없다).
    /// 점수와 수학 문제 아이템 수는 늘지 않는다.
    pub(crate) fn break_box(&mut self, index: usize, events: &mut Vec<GameEvent>) {
        let rect = self.boxes.list[index].rect;
        self.boxes.mark_broken(index);
        self.world.obstacles.retain(|obstacle| *obstacle != rect);
        if let Some(coin) = self.coins.list.get_mut(index) {
            coin.fall_to_ground(self.world.ground_y);
        }
        self.land_things_again();
        self.box_events.push(BoxEvent::Broken { index, at: rect.center() });

        match self.boxes.dice.roll_surprise() {
            Surprise::Item => {
                let have: Vec<SurpriseItem> = SurpriseItem::ALL.into_iter().filter(|item| self.has_the_only_one(*item)).collect();
                let item = self.boxes.dice.roll_item(&have);
                let at = self.boxes.drop_item(item, rect, &self.world);
                self.box_events.push(BoxEvent::ItemDropped { item, at });
                if item.is_very_strong() {
                    self.box_events.push(BoxEvent::Wow { at: self.player.rect().center() });
                }
            }
            Surprise::Monster => {
                let monster = self.boxes.dice.roll_monster();
                if let Some(appeared) = self.combat.spawn_from_box(rect.center().x, self.world.ground_y, monster) {
                    let at = match appeared {
                        CombatEvent::ZombieAppeared { at } | CombatEvent::SkeletonAppeared { at, .. } => at,
                        _ => rect.center(),
                    };
                    let monster = if matches!(appeared, CombatEvent::SkeletonAppeared { .. }) {
                        BoxMonster::Skeleton
                    } else {
                        BoxMonster::Zombie
                    };
                    events.push(GameEvent::Combat(appeared));
                    self.box_events.push(BoxEvent::MonsterJumpedOut { monster, at });
                }
            }
            Surprise::Nothing => {}
        }
    }

    /// 상자가 빠지거나 돌아온 뒤: 땅의 무기와 깜짝 아이템이 멈출 곳을 다시 정한다. 공중에 뜨거나 상자에 묻히지 않는다.
    fn land_things_again(&mut self) {
        for weapon in &mut self.weapons.dropped {
            weapon.land_again(&self.world);
        }
        for dropped in &mut self.boxes.items {
            dropped.land_again(&self.world);
        }
    }

    /// 이미 가진 "하나뿐인 것"이면 true (임시-65): 칼, 도끼, 총, 신고 있는 스케이트, 타고 있는 자동차,
    /// 다이아래더라이트 곡괭이, 지금 입고 있는 갑옷. 포션·엔더열매·주사기총은 가지고 있어도 또 나온다.
    /// 갑옷은 입고 있는 것만 빠진다 (무지개를 입으면 다이아 갑옷은 나온다).
    fn has_the_only_one(&self, item: SurpriseItem) -> bool {
        let bag = &self.gathering.bag;
        match item {
            SurpriseItem::Sword => self.weapons.has(Weapon::Sword),
            SurpriseItem::Axe => self.weapons.has(Weapon::Axe),
            SurpriseItem::Gun => self.weapons.has(Weapon::Gun),
            SurpriseItem::Skates => self.shop.has_skates(),
            SurpriseItem::Car => bag.riding_car,
            SurpriseItem::DiamondPickaxe => bag.has_diamond_pickaxe,
            SurpriseItem::RainbowArmor => self.shop.armor() == Some(Armor::Rainbow),
            SurpriseItem::DiamondArmor => self.shop.armor() == Some(Armor::Diamond),
            SurpriseItem::HealthPotion | SurpriseItem::PoisonPotion | SurpriseItem::SyringeGun | SurpriseItem::EnderFruit => false,
        }
    }

    /// 주운 깜짝 아이템을 상점에서 산 것·만든 것과 똑같이 넣는다. 무기는 손에 든다 (미스 무기처럼).
    /// 스케이트·갑옷은 바로 신고 입고, 자동차는 바로 탄다. 이미 가진 하나뿐인 것이거나 입은 갑옷이 더 좋으면 그대로다.
    fn get_surprise_item(&mut self, item: SurpriseItem) {
        let bag = &mut self.gathering.bag;
        match item {
            SurpriseItem::Sword | SurpriseItem::Axe | SurpriseItem::Gun => {
                let weapon = match item {
                    SurpriseItem::Sword => Weapon::Sword,
                    SurpriseItem::Axe => Weapon::Axe,
                    _ => Weapon::Gun,
                };
                if !self.weapons.has(weapon) {
                    self.weapons.add_bought(weapon);
                }
            }
            SurpriseItem::HealthPotion => self.shop.add_potion(Potion::Health),
            SurpriseItem::PoisonPotion => self.shop.add_potion(Potion::Poison),
            SurpriseItem::Skates => self.shop.put_on_skates_when(self.clock.is_night()),
            SurpriseItem::RainbowArmor | SurpriseItem::DiamondArmor => {
                let armor = if item == SurpriseItem::RainbowArmor { Armor::Rainbow } else { Armor::Diamond };
                if !self.shop.has_better_armor_than(armor) {
                    self.shop.put_on_armor(armor);
                }
            }
            SurpriseItem::SyringeGun => bag.syringe_guns += 1,
            SurpriseItem::EnderFruit => bag.ender_fruits += 1,
            SurpriseItem::Car => bag.riding_car = true,
            SurpriseItem::DiamondPickaxe => bag.has_diamond_pickaxe = true,
        }
        self.combat.health.set_armored(self.shop.armor().is_some());
    }

    /// 상자 시간을 흘린다: 06:00 뒤 자리가 빈 상자는 돌아오고 (임시-67), 깜짝 아이템은 떨어지고 주워진다.
    /// 판이 끝났으면 멈춘다.
    fn update_boxes(&mut self, dt: f32) {
        if self.is_over() {
            return;
        }
        for index in self.boxes.waiting_for_space() {
            let rect = self.boxes.list[index].rect;
            let someone_there = really_overlaps(rect, self.body_on_map())
                || self.combat.any_monster_touches(rect)
                || self.citizens.list.iter().any(|citizen| really_overlaps(citizen.rect, rect))
                || self.citizens.walkers.iter().any(|walker| really_overlaps(walker.rect, rect));
            if someone_there {
                continue;
            }
            self.boxes.stand_again(index);
            self.world.obstacles.push(rect);
            if let Some(coin) = self.coins.list.get_mut(index) {
                coin.go_back_on_box();
            }
            self.land_things_again();
            self.box_events.push(BoxEvent::CameBack { index });
        }
        for item in self.boxes.update_items(dt, self.body_on_map()) {
            self.get_surprise_item(item);
            self.box_events.push(BoxEvent::ItemPicked { item });
        }
    }

    fn update_miss_and_weapons(&mut self, dt: f32, events: &mut Vec<GameEvent>) {
        let player_rect = self.body_on_map();
        if let Some(miss) = &mut self.miss {
            miss.wait_to_come_back(dt, player_rect, &self.world);
            if miss.is_hiding() && really_overlaps(miss.rect(&self.world), player_rect) {
                let at = miss.rect(&self.world).center();
                miss.get_found();
                events.push(GameEvent::MissFound { at });
                self.weapons.drop_one(at.x, &self.world);
            }
        }
        let count_before = self.weapons.picked_up_count;
        let picked = self.weapons.update(dt, player_rect);
        // 이미 가진 무기를 또 주워도 아이템 1개다. `MATH_ITEMS_PER_QUESTION`번째마다 문제가 나온다.
        for count in count_before + 1..=self.weapons.picked_up_count {
            if count % MATH_ITEMS_PER_QUESTION == 0 {
                self.math.add_waiting();
            }
        }
        events.extend(picked.into_iter().map(|kind| GameEvent::WeaponPicked { kind }));
    }

    fn update_citizens(&mut self, dt: f32, events: &mut Vec<GameEvent>) {
        let player_rect = self.body_on_map();
        for citizen in &mut self.citizens.list {
            let touched = really_overlaps(citizen.rect, player_rect) || self.combat.any_monster_touches(citizen.rect);
            if citizen.update(dt, touched) {
                let at = citizen.rect.center();
                events.push(GameEvent::CitizenPopped { at });
                let happened = self.combat.citizen_blast(at, player_rect);
                events.extend(happened.into_iter().map(GameEvent::Combat));
            }
        }
    }
}

/// 튜토리얼 말풍선(US-119·120)과 연습용 몬스터(US-124). 화면은 아래 함수만 부르고 읽는다.
impl Game {
    /// 튜토리얼을 시작한다. 이미 본 사람(`settings.tutorial_done`)이나 안내 없음(`?qa`, `no_guide`)이면 시작하지 않고 false.
    /// 새 판 맨 처음 한 번 부른다. 시작하면 말풍선 ①이 나온다.
    pub fn start_tutorial(&mut self, settings: &Settings, no_guide: bool) -> bool {
        let event = self.tutorial.start(settings, no_guide);
        self.tutorial_events.extend(event);
        event.is_some()
    }

    /// 건너뛰기. 말풍선이 모두 끝나고 연습용 몬스터도 사라진다. 진행 중이 아니면 false.
    pub fn skip_tutorial(&mut self) -> bool {
        let Some(event) = self.tutorial.skip() else {
            return false;
        };
        self.tutorial_events.push(event);
        self.practice = None;
        true
    }

    /// 지난번 뒤로 생긴 튜토리얼 일을 모두 받는다. `Finished`·`Skipped`가 오면
    /// `self.tutorial.settings_after(&settings)`를 저장한다.
    pub fn take_tutorial_events(&mut self) -> Vec<TutorialEvent> {
        std::mem::take(&mut self.tutorial_events)
    }

    /// 지난번 뒤로 생긴 연습용 몬스터 일을 모두 받는다.
    pub fn take_practice_events(&mut self) -> Vec<PracticeEvent> {
        std::mem::take(&mut self.practice_events)
    }

    /// 1일째 낮이고 동굴 밖이면 연습용 몬스터를 내보내도 된다.
    fn practice_allowed_now(&self) -> bool {
        self.clock.day_number() == 1 && !self.clock.is_night() && !self.in_cave && !self.is_over()
    }

    /// 연습용 몬스터를 플레이어 앞에 내보낸다. 이미 있거나 낮이 아니거나 자리가 없으면 false.
    /// 튜토리얼 ②가 시작될 때 `update`가 알아서 부른다 (화면이 직접 부를 일은 없다).
    pub fn spawn_practice_monster(&mut self) -> bool {
        if self.practice.is_some() || !self.practice_allowed_now() {
            return false;
        }
        let Some(x) = practice_spawn_x(self.player.rect(), self.player.facing, &self.world) else {
            return false;
        };
        let monster = PracticeMonster::new(x, self.world.ground_y);
        self.practice_events.push(PracticeEvent::Appeared { at: monster.rect().center() });
        self.practice = Some(monster);
        true
    }

    /// 공격이 연습용 몬스터에 닿았으면 한 번 맞힌다 (무기 힘과 상관없이 1번). 맞혔으면 true.
    fn hit_practice_monster(&mut self, player_rect: Rect, reach: f32) -> bool {
        if self.combat.health.is_down() {
            return false;
        }
        let facing = self.player.facing;
        let Some(monster) = self.practice.as_mut().filter(|m| is_reached(player_rect, facing, reach, m.rect())) else {
            return false;
        };
        let at = monster.rect().center();
        if monster.take_hit() {
            self.practice = None;
            self.practice_events.push(PracticeEvent::Defeated { at });
        } else {
            self.practice_events.push(PracticeEvent::Hit { at, hp_left: monster.hp });
        }
        self.practice_hit_flag = true;
        true
    }

    /// 공격이나 독으로 쓰러진 도깨비마다 코인 `DOKKAEBI_COIN_DROP`개가 지갑에 들어온다 (US-147).
    /// `weapon`이 도깨비 방망이면 그 대신 어느 몬스터든 하나에 `PLAYER_CLUB_COINS`개다 (US-160). 독처럼 무기로 때린 것이 아니면 맨손을 넣는다.
    /// 코인은 땅에 놓이지 않아서 쌓이지도 사라지지도 않는다. 자리는 `DokkaebiCoinsDropped`·`MonsterTurnedIntoCoins`로 알린다.
    /// 주운 것으로 세어 점수와 코인 미션에도 든다. 한꺼번에 쓰러뜨리기·큐브·시민 펑은 부르지 않는다.
    fn pay_for_defeated(&mut self, combat_events: &[CombatEvent], weapon: Weapon, events: &mut Vec<GameEvent>) {
        let with_club = weapon == Weapon::DokkaebiClub;
        let mut coins = 0;
        for event in combat_events {
            let told = match *event {
                CombatEvent::ZombieDefeated { at } | CombatEvent::SkeletonDefeated { at } | CombatEvent::DokkaebiDefeated { at } if with_club => {
                    coins += PLAYER_CLUB_COINS;
                    CombatEvent::MonsterTurnedIntoCoins { at, count: PLAYER_CLUB_COINS }
                }
                CombatEvent::DokkaebiDefeated { at } => {
                    coins += DOKKAEBI_COIN_DROP;
                    CombatEvent::DokkaebiCoinsDropped { at, count: DOKKAEBI_COIN_DROP }
                }
                _ => continue,
            };
            events.push(GameEvent::Combat(told));
        }
        if coins == 0 {
            return;
        }
        self.wallet.add(coins);
        self.coins.count_mission_reward(coins);
        self.count_for_mission(MissionKind::Coins, coins);
    }

    /// 도깨비를 플레이어 앞 `DOKKAEBI_QA_SPAWN_DISTANCE` 떨어진 땅에 불러낸다 (`?qa` 전용).
    /// 일반 플레이는 부르지 않으므로 도깨비가 나오지 않는다. 그 자리에 도깨비가 있으면 더 먼 빈자리에 선다 (BUG-043).
    /// 동굴이나 몬스터 세계에 있거나 판이 끝났거나 이미 가득이면 None이다.
    pub fn spawn_dokkaebi_near_player(&mut self) -> Option<CombatEvent> {
        if self.in_cave || self.is_in_monster_world() || self.is_over() {
            return None;
        }
        let player = self.player.rect();
        let forward = if self.player.facing == Facing::Left { -1.0 } else { 1.0 };
        let wanted = self.combat.dokkaebis.free_spot_from(player.center().x + forward * DOKKAEBI_QA_SPAWN_DISTANCE, forward);
        let wanted = self.world.wrap_x(wanted);
        self.combat.spawn_dokkaebi(wanted, self.world.ground_y)
    }

    /// 안테나를 켠다: 놓인 자리에 보이고 주울 수 있다. 일반 플레이는 처음부터 켜져 있다 (D136). `?qa`와 시험이 부른다.
    pub fn turn_on_antenna(&mut self) {
        self.antenna_is_on = true;
    }

    /// 주인공이 지금 있는 곳(맵이나 동굴)에 놓인 안테나의 네모. 화면은 이것이 Some일 때만 그린다.
    /// 꺼져 있거나, 이미 주웠거나, 다른 곳에 있으면 None이다.
    pub fn antenna_here(&self) -> Option<Rect> {
        let antenna = self.unpicked_antenna().filter(|_| !self.is_in_monster_world())?;
        ((antenna.place == AntennaPlace::Cave) == self.in_cave).then_some(antenna.rect)
    }

    /// 안테나가 어느 구역에 있는지 (지도 US-149가 쓴다). 꺼져 있거나 이미 주웠으면 None이다. 주웠는지는 `gathering.bag.has_antenna`.
    pub fn antenna_place(&self) -> Option<AntennaPlace> {
        self.unpicked_antenna().map(|antenna| antenna.place)
    }

    /// 켜져 있고 아직 안 주운 안테나. 하나뿐이라 가방에 있으면 맵에는 없다.
    fn unpicked_antenna(&self) -> Option<Antenna> {
        self.antenna.filter(|_| self.antenna_is_on && !self.gathering.bag.has_antenna)
    }

    /// 안 주운 안테나가 얼마나 가까운지 (US-162): 0이면 `ANTENNA_HINT_RANGE` 끝자락, 1이면 바로 앞이다.
    /// 안테나가 동굴 안에 있고 주인공이 밖이면 동굴 입구까지의 거리로 센다 (밤에도 같다).
    /// 멀거나, 주웠거나, 꺼져 있거나, 몬스터 세계에 있거나, 주인공만 동굴 안에 있으면 None이다.
    pub fn antenna_hint(&self) -> Option<f32> {
        let in_the_cave = self.antenna_place()? == AntennaPlace::Cave;
        let target = if in_the_cave && !self.in_cave && !self.is_in_monster_world() {
            self.world.cave_entrance()?
        } else {
            self.antenna_here()?
        };
        let away = shortest_dx(self.player.rect().center().x, target.center().x).abs();
        (away <= ANTENNA_HINT_RANGE).then_some(1.0 - away / ANTENNA_HINT_RANGE)
    }

    /// 안테나가 가방에 들어오고 맵에서 사라진다. 있던 자리는 지도가 기억한다.
    fn pick_antenna(&mut self) {
        if let Some(antenna) = self.unpicked_antenna() {
            self.gathering.bag.has_antenna = true;
            self.gather_events.push(GatherEvent::AntennaPicked { at: antenna.rect.center() });
        }
    }

    /// 안테나를 써서 다음 날 아침을 기다리는 중이면 true (US-163): 가방에도 맵에도 안테나가 없다.
    pub fn is_waiting_for_new_antenna(&self) -> bool {
        self.antenna_used_day.is_some()
    }

    /// 쓴 안테나가 가방에서 사라진다 (US-163). 있던 자리도 비워서 옛 안테나가 맵에 다시 나타나지 않는다.
    fn use_up_antenna(&mut self) {
        self.gathering.bag.has_antenna = false;
        self.last_antenna_place = self.antenna.take().map(|antenna| antenna.place);
        self.antenna_used_day = Some(self.clock.day_number());
    }

    /// 안테나를 쓴 다음 날이 되었으면 다른 구역에 새 안테나를 놓는다 (US-163). 주인공이 몬스터 세계에서 돌아온 뒤에 부른다.
    /// 날짜로 보아서 `?qa`가 시계만 넘겨도 생긴다. 판이 끝나는 아침에는 놓지 않는다.
    fn put_new_antenna_the_next_day(&mut self) {
        let next_day_came = self.antenna_used_day.is_some_and(|day| day < self.clock.day_number());
        let last_morning = self.clock.nights_survived() >= DAYS_TO_CLEAR;
        if !next_day_came || last_morning || self.is_over() || !self.world.is_long_map() {
            return;
        }
        // 부서졌다가 곧 돌아올 상자 자리에도 놓지 않는다.
        let World { width, ground_y, .. } = self.world;
        let boxes = self.boxes.list.iter().map(|the_box| the_box.rect);
        let with_every_box = World { width, ground_y, obstacles: self.world.obstacles.iter().copied().chain(boxes).collect() };
        self.antenna = Some(Antenna::at_random_spot(&with_every_box, &self.cave_world, self.last_antenna_place, &mut self.antenna_random));
        self.antenna_used_day = None;
        self.gather_events.push(GatherEvent::AntennaAppeared);
    }

    /// 안테나를 주운 뒤에 이어지는 글 (US-162). 저승문을 아직 열 수 없는 날이면 "내일 밤에"라고 한다.
    pub fn antenna_how_text(&self) -> &'static str {
        if self.clock.day_number() < GATE_FIRST_DAY {
            ANTENNA_HOW_FIRST_DAY_TEXT
        } else {
            ANTENNA_HOW_TEXT
        }
    }

    /// 귀요미 우체통의 네모 (US-148). 화면은 이것이 Some일 때만 그린다. 동굴과 몬스터 세계에서는 None이다.
    pub fn postbox(&self) -> Option<Rect> {
        self.here().postbox()
    }

    /// 편지가 올 날이 됐는지 (`LETTER_FIRST_DAY`).
    fn letter_has_come(&self) -> bool {
        self.clock.day_number() >= LETTER_FIRST_DAY
    }

    /// 아직 안 읽은 편지가 와 있으면 true: 화면이 우체통에 새 편지 표시를 그린다.
    pub fn has_new_letter(&self) -> bool {
        self.postbox().is_some() && self.letter_has_come() && !self.has_map() && !self.is_letter_open()
    }

    pub fn is_letter_open(&self) -> bool {
        self.open_paper == Some(Paper::Letter)
    }

    /// 편지를 편다. 우체통 앞에서 E 키나 "편지 보기" 버튼을 새로 누르면 `use_thing`이 부른다. 몇 번이든 다시 볼 수 있다.
    /// 우체통이 없는 곳이거나, 다른 창이 열렸거나, 판이 끝났으면 false다.
    pub fn open_letter(&mut self) -> bool {
        if !self.can_use_potion_now() || self.postbox().is_none() || !self.letter_has_come() {
            return false;
        }
        self.open_paper = Some(Paper::Letter);
        true
    }

    /// 편지를 닫는다. 처음이면 지도가 가방에 생기고 `GatherEvent::LetterReceived`가 온다.
    pub fn close_letter(&mut self) {
        if !self.is_letter_open() {
            return;
        }
        self.open_paper = None;
        if !self.has_map() {
            self.gathering.bag.has_map = true;
            self.gather_events.push(GatherEvent::LetterReceived);
        }
    }

    /// 지도가 가방에 있으면 true (US-149).
    pub fn has_map(&self) -> bool {
        self.gathering.bag.has_map
    }

    pub fn is_map_open(&self) -> bool {
        self.open_paper == Some(Paper::Map)
    }

    /// 지도를 지금 펼 수 없는 이유. 펼 수 있으면 None이다. 밤에도, 동굴 안에서도 펼 수 있다.
    /// 다른 창이 열렸거나 판이 끝났을 때도 None이다 (`why_cant_use`와 같다).
    pub fn why_cant_open_map(&self) -> Option<CantOpenMap> {
        if !self.can_use_potion_now() {
            None
        } else if !self.has_map() {
            Some(CantOpenMap::NoMap)
        } else if self.is_in_monster_world() {
            Some(CantOpenMap::InMonsterWorld)
        } else {
            None
        }
    }

    /// 가방에서 지도를 편다. 못 펴면 false다.
    pub fn open_map(&mut self) -> bool {
        if !self.can_use_potion_now() || self.why_cant_open_map().is_some() {
            return false;
        }
        self.open_paper = Some(Paper::Map);
        true
    }

    pub fn close_map(&mut self) {
        if self.is_map_open() {
            self.open_paper = None;
        }
    }

    /// 펴 놓은 지도에 그릴 것. 지도가 닫혀 있으면 None이다.
    pub fn map_view(&self) -> Option<MapView> {
        if !self.is_map_open() {
            return None;
        }
        // 동굴 안에 있는 것은 동굴 입구에 그린다.
        let on_map = |in_cave: bool, x: f32| self.world.wrap_x(if in_cave { CAVE_ENTRANCE_X } else { x }) / self.world.width;
        let antenna = self.antenna.filter(|_| self.antenna_is_on);
        Some(MapView {
            player: on_map(self.in_cave, self.player.rect().center().x),
            antenna: antenna.map(|a| on_map(a.place == AntennaPlace::Cave, a.rect.center().x)),
            antenna_place: antenna.map(|a| a.place),
            antenna_found: self.gathering.bag.has_antenna,
            antenna_used: self.is_waiting_for_new_antenna(),
            is_last_day: self.clock.day_number() >= DAYS_TO_CLEAR,
        })
    }

    /// 우체통 바로 앞으로 옮긴다 (`?qa` 전용). 동굴 안이면 먼저 나온다.
    /// 몬스터 세계에 있거나, 창이 열렸거나, 판이 끝났으면 아무 일 없이 false다.
    pub fn go_to_postbox(&mut self) -> bool {
        let Some(postbox) = self.world.postbox().filter(|_| self.can_use_potion_now() && !self.is_in_monster_world()) else {
            return false;
        };
        if self.in_cave {
            self.leave_cave();
        }
        self.gathering.stop_mining();
        self.put_player_on_ground(postbox.center().x);
        true
    }

    /// 편지를 읽지 않고 지도를 바로 가방에 넣는다 (`?qa` 전용). 편지는 읽은 것이 된다. 판이 끝났으면 아무 일 없이 false다.
    pub fn put_map_in_bag(&mut self) -> bool {
        if self.is_over() {
            return false;
        }
        self.gathering.bag.has_map = true;
        true
    }

    /// 안테나를 켜고 플레이어 앞 땅으로 옮긴다 (`?qa` 전용). 앞이 막혔으면 뒤에, 뒤도 막혔으면 조금 더 먼 빈자리에 놓는다.
    /// 이미 주웠거나 판이 끝났으면 아무 일 없이 false다.
    pub fn put_antenna_in_front_of_player(&mut self) -> bool {
        if self.gathering.bag.has_antenna || self.is_over() || self.is_in_monster_world() {
            return false;
        }
        self.turn_on_antenna();
        let ground = self.here();
        let x = self.player.rect().center().x;
        let forward = if self.player.facing == Facing::Left { -1.0 } else { 1.0 };
        let spots = (0..ANTENNA_QA_TRIES).flat_map(|step| {
            let away = forward * (ANTENNA_QA_DISTANCE + step as f32 * ANTENNA_SIZE);
            [x + away, x - away]
        });
        let on_map = |x: f32| ground.keep_on_map(x - ANTENNA_SIZE / 2.0, ANTENNA_SIZE) + ANTENNA_SIZE / 2.0;
        let free = spots.map(on_map).find(|x| is_free_spot(ground, self.in_cave, *x));
        self.antenna = Some(Antenna::standing_at(ground, self.in_cave, free.unwrap_or(x)));
        self.antenna_used_day = None;
        true
    }

    /// 지금 열려 있는 저승문. 화면은 이것이 Some일 때만 그린다. 연 밤이 지났거나 몬스터 세계에 있으면 None이다.
    pub fn gate_here(&self) -> Option<Gate> {
        self.open_gate().filter(|_| !self.is_in_monster_world())
    }

    /// 원래 맵에 열려 있는 저승문.
    fn open_gate(&self) -> Option<Gate> {
        // `?qa`가 시계만 넘겨도 어제 문이 남지 않게 날까지 본다.
        self.gate.filter(|gate| self.clock.is_night() && gate.night_of_day == self.clock.day_number())
    }

    /// 안테나를 쓰면 저승문이 안 열리는 이유. 열 수 있으면 None이다.
    /// 제작대·문제·편지·지도 창이 열렸거나 판이 끝났을 때도 None이다: 그때는 안내 글 없이 아무 일도 없다 (`why_cant_use`와 같다).
    pub fn why_cant_open_gate(&self) -> Option<CantOpenGate> {
        if self.is_over() || self.crafting.is_open() || self.math.is_open() || self.open_paper.is_some() {
            None
        } else if !self.gathering.bag.has_antenna {
            Some(CantOpenGate::NoAntenna)
        } else if self.in_cave || self.shop.is_open() || self.is_in_monster_world() {
            Some(CantOpenGate::Inside)
        } else if !self.clock.is_night() {
            Some(CantOpenGate::Daytime)
        } else if self.clock.day_number() < GATE_FIRST_DAY {
            // 날은 06:00에 바뀌어서 자정이 지난 새벽도 같은 날의 밤이다.
            Some(CantOpenGate::FirstNight)
        } else if self.gate_here().is_some() {
            Some(CantOpenGate::AlreadyOpen)
        } else {
            None
        }
    }

    /// 가방에서 안테나를 쓴다: 바로 옆에 저승문이 열린다. 문이 열리면 안테나는 사라지고 다음 날 아침 새것이 생긴다 (US-163).
    /// 안 열렸으면 안테나는 그대로고 false다.
    pub fn use_antenna(&mut self) -> bool {
        // 판이 끝났거나 창이 열려 있으면 이유 없이 아무 일도 없다 (`why_cant_open_gate`가 None을 준다).
        if !self.can_use_potion_now() || self.why_cant_open_gate().is_some() {
            return false;
        }
        let gate = Gate::beside_player(&self.world, self.player.rect(), self.clock.day_number());
        self.gate = Some(gate);
        self.use_up_antenna();
        self.gather_events.push(GatherEvent::GateOpened { at: gate.rect.center() });
        true
    }

    /// 연 밤이 지났으면 저승문을 치운다.
    fn close_gate_after_its_night(&mut self) {
        if self.open_gate().is_some() {
            return;
        }
        if let Some(gate) = self.gate.take() {
            self.gather_events.push(GatherEvent::GateClosed { at: gate.rect.center() });
        }
    }

    /// 안테나를 가지고 저승문을 열 수 있는 가장 가까운 밤으로 간다 (`?qa` 전용). 이미 그런 밤이면 시계는 그대로다.
    /// 다른 `?qa` 시간 단축처럼 시계만 넘긴다: 그 사이의 퀴즈와 미션은 오지 않는다. 판이 끝났으면 아무 일 없이 false다.
    pub fn go_to_gate_night_with_antenna(&mut self) -> bool {
        if self.is_over() || self.is_in_monster_world() {
            return false;
        }
        if self.in_cave {
            self.leave_cave();
        }
        if !self.gathering.bag.has_antenna {
            // 줍지 않고 받은 안테나라 있던 자리가 없다.
            self.antenna = None;
        }
        self.gathering.bag.has_antenna = true;
        self.antenna_used_day = None;
        // 하루는 낮과 밤 두 구간이라 1일째 아침부터 세어도 이만큼이면 된다.
        for _ in 0..GATE_FIRST_DAY * 2 {
            if self.clock.is_night() && self.clock.day_number() >= GATE_FIRST_DAY {
                break;
            }
            self.clock.update(self.clock.seconds_left_in_phase() + PHYSICS_STEP_SECONDS);
        }
        true
    }

    /// 주인공이 지금 몬스터 세계에 있으면 true. 땅은 `here()`(너비 `here().width`), 도깨비는 `combat.dokkaebis.list`다.
    pub fn is_in_monster_world(&self) -> bool {
        self.monster_world.is_some()
    }

    /// 지난번 뒤로 생긴 몬스터 세계 일(도착, 들어선 곳, 모두 잡음, 돌아옴 등)을 모두 받는다. 화면이 `update` 뒤에 부른다.
    pub fn take_monster_world_events(&mut self) -> Vec<MonsterWorldEvent> {
        std::mem::take(&mut self.monster_world_events)
    }

    /// 열린 저승문으로 들어간다. 문 앞에서 E 키나 "들어가기" 버튼을 새로 누르면 `use_thing`이 부른다. 문이 없으면 아무 일도 없다.
    /// 60마리를 다 잡고 나온 밤에 또 들어가면 도깨비·큐브·상은 없고 돌아가는 문만 있다 (US-159).
    fn enter_monster_world(&mut self) {
        let Some(gate) = self.gate_here() else {
            return;
        };
        let finished_tonight = self.monster_world_night == Some(gate.night_of_day);
        let (monster_world, dokkaebis) = if finished_tonight {
            (MonsterWorld::already_finished(gate), Vec::new())
        } else {
            (MonsterWorld::new(gate, &mut self.cube_random), dokkaebi_spots())
        };
        self.monster_world_night = Some(gate.night_of_day);
        self.gathering.stop_mining();
        self.combat.day_number = self.clock.day_number();
        self.combat.meet_dokkaebis(&dokkaebis, monster_world.ground.ground_y);
        self.monster_world = Some(monster_world);
        self.put_player_on_ground(MONSTER_WORLD_ARRIVAL_X);
        self.player.facing = Facing::Right;
        self.monster_world_events.push(MonsterWorldEvent::Arrived { at: self.player.rect().center() });
        self.tell_monster_place();
    }

    /// 지금 있는 곳에 들어섰다고 알린다 (`PlaceEntered`).
    fn tell_monster_place(&mut self) {
        let at = self.player.rect().center();
        if let Some(monster_world) = &mut self.monster_world {
            self.monster_world_events.push(monster_world.tell_place(at));
        }
    }

    /// 몬스터 세계에 열려 있는 돌아가는 문 (US-159). 화면은 이것이 Some일 때 저승문과 같은 그림을 그린다.
    pub fn return_gate_here(&self) -> Option<Gate> {
        self.monster_world.as_ref()?.return_gate
    }

    /// 아침이 되어 저절로 돌아온다 (US-157).
    fn return_in_the_morning(&mut self) {
        // 마지막 도깨비가 바로 앞 프레임의 쿵이나 주사기총으로 없어졌으면 상은 여기서 받는다. 이제 떠나니 돌아가는 문은 열지 않는다.
        self.reward_when_all_dokkaebis_are_gone();
        self.leave_monster_world(|at| MonsterWorldEvent::Returned { at });
    }

    /// 저승문을 열었던 자리로 돌아온다. 막혔으면 가장 가까운 빈 땅이고, 잠깐 다치지 않는다 (임시-226).
    /// 못 주운 광석은 가방에 들어온다 (US-158). `told`는 돌아온 자리로 만드는 마지막 소식이다.
    /// 시계와 체력, 멈춰 있던 원래 맵은 건드리지 않는다: 문으로 나왔으면 밤이 그대로 이어진다 (US-159).
    fn leave_monster_world(&mut self, told: fn(Vec2) -> MonsterWorldEvent) {
        let Some(monster_world) = self.monster_world.take() else {
            return;
        };
        for ore in &monster_world.ores {
            self.gathering.bag.add(ore.what);
        }
        if !monster_world.ores.is_empty() {
            self.monster_world_events.push(MonsterWorldEvent::LeftOresPutInBag { count: monster_world.ores.len() as u32 });
        }
        // 큐브를 캐던 번호로 원래 맵의 나무를 이어서 캐지 않고, 지금 누르고 있는 버튼이 돌아온 자리의 집 문이나 나무에 쓰이지 않게 한다.
        self.forget_mining();
        self.combat.dokkaebis.list.clear();
        self.put_player_on_ground(free_spot_to_return(&self.world, monster_world.came_through.opened_from_x));
        self.player.pos.x = self.world.wrap_x(self.player.pos.x);
        self.combat.health.stay_safe_for(MONSTER_WORLD_RETURN_SAFE_SECONDS);
        self.monster_world_events.push(told(self.player.rect().center()));
    }

    /// 몬스터 세계의 한 프레임: 공격과 도깨비, 떨어진 광석 줍기만 있다. 원래 맵의 몬스터·미스·무기·시민과 기다리는 문제는 그대로 멈춰 있다.
    fn fight_in_monster_world(&mut self, input: &PlayerInput, dt: f32, events: &mut Vec<GameEvent>) {
        let body = self.player.rect();
        let on_ground = self.player.on_ground;
        if let Some(monster_world) = &mut self.monster_world {
            self.monster_world_events.extend(monster_world.notice_place(body, on_ground));
        }
        let mut hits = Vec::new();
        if input.attack_pressed {
            hits = self.combat.attack_with(body, self.player.facing, self.weapons.held_attack(), self.attack_reach());
        }
        let mut happened = Vec::new();
        if let Some(monster_world) = &self.monster_world {
            happened = self.combat.update_only_dokkaebis(dt, body, &monster_world.ground);
        }
        self.pay_for_defeated(&hits, self.weapons.held(), events);
        self.pay_for_defeated(&happened, Weapon::Hands, events);
        events.extend(hits.into_iter().chain(happened).map(GameEvent::Combat));
        self.reward_and_open_return_gate();
        self.pick_rain_ores(dt);
    }

    /// 도깨비 60마리 상 (US-158): 잡았든 쓰러뜨렸든 모두 없어지면 한 번 들어온 동안 한 번만 광석 비가 내리고 갑옷이 가방에 들어온다.
    /// 이번에 상을 받았으면 true.
    fn reward_when_all_dokkaebis_are_gone(&mut self) -> bool {
        let all_gone = self.combat.dokkaebis.list.is_empty() && !self.combat.health.is_down();
        let at = self.player.rect().center();
        let Some(monster_world) = self.monster_world.as_mut().filter(|m| all_gone && !m.all_defeated_told) else {
            return false;
        };
        monster_world.all_defeated_told = true;
        monster_world.start_ore_rain(at.x);
        self.gathering.bag.dia_rarelite_armors += 1;
        self.monster_world_events.push(MonsterWorldEvent::AllDefeated { at });
        true
    }

    /// 60마리째가 없어진 순간: 상을 받고, 바로 가까이에 돌아가는 문이 열린다 (US-159).
    fn reward_and_open_return_gate(&mut self) {
        if !self.reward_when_all_dokkaebis_are_gone() {
            return;
        }
        let x = self.player.rect().center().x;
        if let Some(monster_world) = &mut self.monster_world {
            let at = monster_world.open_return_gate(x);
            self.monster_world_events.push(MonsterWorldEvent::ReturnGateOpened { at });
        }
    }

    /// 광석 비를 `dt`초 떨어뜨리고, 땅에 놓인 것에 닿으면 가방에 넣는다. 쓰러졌으면 멈춘다.
    fn pick_rain_ores(&mut self, dt: f32) {
        if self.combat.health.is_down() {
            return;
        }
        let body = self.player.rect();
        let Some(monster_world) = self.monster_world.as_mut() else {
            return;
        };
        for ore in monster_world.drop_and_pick_ores(dt, body) {
            self.gathering.bag.add(ore.what);
            self.monster_world_events.push(MonsterWorldEvent::OrePicked { what: ore.what, at: ore.rect.center() });
        }
    }

    /// 몬스터 세계 땅에 놓인 도깨비 골 큐브들의 네모. 몬스터 세계가 아니면 비어 있다.
    /// 땅이 옆으로 이어지니 화면은 `nearest_copy`로 가까운 자리에 그린다.
    pub fn cubes_here(&self) -> &[Rect] {
        self.monster_world.as_ref().map_or(&[], |monster_world| &monster_world.cubes)
    }

    /// 떨어지는 중이거나 땅에 놓인 광석들 (US-158). 화면은 큐브처럼 `nearest_copy`로 그린다.
    pub fn rain_ores_here(&self) -> &[RainOre] {
        self.monster_world.as_ref().map_or(&[], |monster_world| &monster_world.ores)
    }

    /// 도깨비 골 큐브를 지금 쓸 수 없는 이유 (US-155). 쓸 수 있으면 None이다.
    /// 창이 열렸거나 판이 끝났을 때도 None이다: 그때는 안내 글 없이 아무 일도 없다 (`why_cant_use`와 같다).
    pub fn why_cant_use_cube(&self) -> Option<CantUse> {
        if !self.can_use_potion_now() {
            None
        } else if self.gathering.bag.cubes == 0 {
            Some(CantUse::NoneLeft)
        } else if !self.is_in_monster_world() {
            Some(CantUse::OnlyInMonsterWorld)
        } else if !self.combat.any_dokkaebi_near(self.player.rect().center(), CUBE_CATCH_RANGE) {
            Some(CantUse::NoDokkaebiNear)
        } else {
            None
        }
    }

    /// 도깨비 골 큐브를 쓴다 (US-155): 둘레의 도깨비가 가까운 순서로 `CUBE_CATCH_MOST`마리까지 큐브에 들어가 가방에 모인다.
    /// 코인·경험치·점수는 없다. 쓰였으면 큐브가 하나 줄고 `CubeUsed`와 `DokkaebiCaught`들이 오고 true. 못 쓰면 그대로 false.
    pub fn use_cube(&mut self) -> bool {
        if !self.can_use_potion_now() || self.why_cant_use_cube().is_some() {
            return false;
        }
        let at = self.player.rect().center();
        let spots = self.combat.catch_dokkaebis(at, CUBE_CATCH_RANGE, CUBE_CATCH_MOST);
        let caught = spots.len() as u32;
        self.gathering.bag.cubes -= 1;
        self.gathering.bag.caught_dokkaebis += caught;
        self.monster_world_events.push(MonsterWorldEvent::CubeUsed { at, caught });
        self.monster_world_events.extend(spots.into_iter().map(|at| MonsterWorldEvent::DokkaebiCaught { at }));
        self.reward_and_open_return_gate();
        true
    }

    /// 가방의 다이아레어라이트 갑옷을 지금 입을 수 없는 이유 (US-158): 없거나, 벌써 입고 있다. 상점 갑옷을 입고 있으면 바꿔 입을 수 있다.
    /// 창이 열렸거나 판이 끝났을 때도 None이다 (`why_cant_use`와 같다).
    pub fn why_cant_wear_dia_rarelite_armor(&self) -> Option<CantUse> {
        if !self.can_use_potion_now() {
            None
        } else if self.shop.armor() == Some(Armor::DiaRarelite) {
            Some(CantUse::AlreadyWearing)
        } else if self.gathering.bag.dia_rarelite_armors == 0 {
            Some(CantUse::NoneLeft)
        } else {
            None
        }
    }

    /// 가방의 다이아레어라이트 갑옷을 입는다 (US-158). 상점 갑옷처럼 입고 있던 갑옷은 바뀌고 시간은 새로 시작한다.
    /// 입었으면 한 벌 줄고 true. 없거나, 벌써 입고 있거나, 창이 열렸거나 판이 끝났으면 그대로 false.
    pub fn wear_dia_rarelite_armor(&mut self) -> bool {
        if !self.can_use_potion_now() || self.why_cant_wear_dia_rarelite_armor().is_some() {
            return false;
        }
        self.gathering.bag.dia_rarelite_armors -= 1;
        self.shop.put_on_armor(Armor::DiaRarelite);
        self.combat.health.set_armored(true);
        true
    }

    /// 도깨비 감투를 지금 쓸 수 없는 이유 (US-161). 쓸 수 있으면 None이다. 어디서나, 낮에도 쓸 수 있다.
    /// 창이 열렸거나 판이 끝났을 때도 None이다 (`why_cant_use`와 같다).
    pub fn why_cant_wear_hat(&self) -> Option<CantUse> {
        if !self.can_use_potion_now() {
            None
        } else if self.shop.is_hat_on() {
            Some(CantUse::HatAlreadyOn)
        } else if self.shop.hats() == 0 {
            Some(CantUse::NoneLeft)
        } else {
            None
        }
    }

    /// 가방의 도깨비 감투를 쓴다 (US-161): `DOKKAEBI_HAT_SECONDS` 실제 초 동안 몬스터가 못 본다. 때려도 풀리지 않는다.
    /// 썼으면 하나 줄고 `ShopEvent::HatPutOn`이 오고 true. 못 쓰면 개수와 남은 시간 그대로 false.
    pub fn wear_hat(&mut self) -> bool {
        if !self.can_use_potion_now() || !self.shop.put_on_hat() {
            return false;
        }
        self.combat.player_is_hidden = true;
        self.shop_events.push(ShopEvent::HatPutOn { at: self.player.rect().center() });
        true
    }

    /// 감투를 쓰고 있어서 몬스터가 주인공을 못 보면 true. 화면은 이때 주인공을 반투명하게 그린다. 남은 시간은 `shop.hat_seconds_left()`.
    pub fn is_hidden_from_monsters(&self) -> bool {
        self.shop.is_hat_on()
    }

    /// 도깨비 방망이를 손에 든다 (`?qa` 전용). 벌써 있으면 들기만 한다. 판이 끝났으면 아무 일 없이 false다.
    pub fn give_dokkaebi_club(&mut self) -> bool {
        if self.is_over() {
            return false;
        }
        self.weapons.add_bought(Weapon::DokkaebiClub);
        true
    }

    /// 도깨비 감투 `DOKKAEBI_HAT_QA_COUNT`개를 가방에 넣는다 (`?qa` 전용). 판이 끝났으면 아무 일 없이 false다.
    pub fn put_hats_in_bag(&mut self) -> bool {
        if self.is_over() {
            return false;
        }
        for _ in 0..DOKKAEBI_HAT_QA_COUNT {
            self.shop.add_hat();
        }
        true
    }

    /// 도깨비 상점 문 바로 앞으로 옮긴다 (`?qa` 전용). 몬스터 세계가 아니면 먼저 들어간다. 막히는 때는 `go_to_monster_place`와 같다.
    pub fn go_to_dokkaebi_shop_door(&mut self) -> bool {
        if !self.go_to_monster_place(MonsterPlace::Shop) {
            return false;
        }
        self.put_player_on_ground(dokkaebi_shop_door().center().x);
        true
    }

    /// 큐브 `CUBE_COUNT`개를 가방에 넣는다 (`?qa` 전용). 판이 끝났으면 아무 일 없이 false다.
    pub fn put_cubes_in_bag(&mut self) -> bool {
        if self.is_over() {
            return false;
        }
        self.gathering.bag.cubes += CUBE_COUNT as u32;
        true
    }

    /// 몬스터 세계에서 가장 가까운 도깨비 한 마리만 남긴다 (`?qa` 전용). 없어진 도깨비는 잡은 것도 쓰러뜨린 것도 아니다.
    /// 몬스터 세계가 아니거나, 남은 도깨비가 없거나, 판이 끝났으면 아무 일 없이 false다.
    pub fn leave_only_one_dokkaebi(&mut self) -> bool {
        if !self.is_in_monster_world() || self.is_over() || self.combat.dokkaebis.list.is_empty() {
            return false;
        }
        let x = self.player.rect().center().x;
        let away = |body: Rect| shortest_dx(x, body.center().x).abs();
        let list = &mut self.combat.dokkaebis.list;
        list.sort_by(|a, b| away(a.rect()).total_cmp(&away(b.rect())));
        list.truncate(1);
        true
    }

    /// 남은 도깨비를 한꺼번에 없앤다 (`?qa` 전용). 상과 돌아가는 문까지 바로 온다. 없어진 도깨비는 잡은 것도 쓰러뜨린 것도 아니다.
    /// 몬스터 세계가 아니거나, 남은 도깨비가 없거나, 판이 끝났으면 아무 일 없이 false다.
    pub fn defeat_all_dokkaebis(&mut self) -> bool {
        if !self.is_in_monster_world() || self.is_over() || self.combat.dokkaebis.list.is_empty() {
            return false;
        }
        self.combat.dokkaebis.list.clear();
        self.reward_and_open_return_gate();
        true
    }

    /// 몬스터 세계의 `place`로 옮긴다 (`?qa` 전용). 몬스터 세계가 아니면 먼저 들어간다.
    /// 창이 열려 있거나 판이 끝났으면 아무 일 없이 false다.
    pub fn go_to_monster_place(&mut self, place: MonsterPlace) -> bool {
        if !self.can_use_potion_now() || !(self.is_in_monster_world() || self.go_to_monster_world()) {
            return false;
        }
        self.gathering.stop_mining();
        self.put_player_on_ground(place.area().x + MONSTER_PLACE_QA_X);
        self.tell_monster_place();
        true
    }

    /// 바로 몬스터 세계로 간다 (`?qa` 전용): 저승문을 열 수 있는 밤으로 가서, 문이 없으면 열고 들어간다.
    /// 창이 열려 있거나 판이 끝났거나 이미 거기 있으면 아무 일 없이 false다.
    /// 60마리를 다 잡고 나온 밤이면 진짜로 다시 들어갈 때처럼 도깨비가 없다. 다시 보려면 아침을 지나서 부른다.
    pub fn go_to_monster_world(&mut self) -> bool {
        if !self.can_use_potion_now() || self.is_waiting_to_open_quiz() || !self.go_to_gate_night_with_antenna() {
            return false;
        }
        if self.gate_here().is_none() {
            self.use_antenna();
        }
        self.enter_monster_world();
        self.is_in_monster_world()
    }

    /// 오늘 밤이 끝나는 06:00 바로 앞으로 시계만 옮긴다 (`?qa` 전용). 벌써 그만큼 가까우면 그대로다. 판이 끝났으면 false다.
    pub fn go_to_just_before_morning(&mut self) -> bool {
        if self.is_over() {
            return false;
        }
        if !self.clock.is_night() {
            self.clock.update(self.clock.seconds_left_in_phase() + PHYSICS_STEP_SECONDS);
        }
        self.clock.update((self.clock.seconds_left_in_phase() - MONSTER_WORLD_QA_SECONDS_BEFORE_MORNING).max(0.0));
        true
    }

    /// 연습용 몬스터를 치운다 (있었으면 `Vanished`가 온다).
    fn remove_practice_monster(&mut self) {
        if let Some(monster) = self.practice.take() {
            self.practice_events.push(PracticeEvent::Vanished { at: monster.rect().center() });
        }
    }

    /// 연습용 몬스터 시간을 흘린다:천천히 따라오고, 60초가 지나거나 밤이 되면 저절로 사라진다. 플레이어는 다치지 않는다.
    fn update_practice_monster(&mut self, dt: f32, player_rect: Rect) {
        let Some(monster) = self.practice.as_mut() else {
            return;
        };
        let mut gone = self.clock.is_night();
        if !gone && !self.in_cave && !self.combat.health.is_down() {
            let mut time_left = dt.max(0.0);
            // 아주 긴 프레임에도 횟수가 정해져 있다.
            for _ in 0..PRACTICE_STEP_LIMIT {
                if time_left <= 0.0 || gone {
                    break;
                }
                let step = time_left.min(PHYSICS_STEP_SECONDS);
                gone = monster.step(step, player_rect.center().x, &self.world);
                time_left -= step;
            }
        }
        if gone {
            self.practice_events.push(PracticeEvent::Vanished { at: monster.rect().center() });
            self.practice = None;
        }
    }

    fn count_mined_events(&self) -> usize {
        self.gather_events.iter().filter(|e| matches!(e, GatherEvent::Mined { .. })).count()
    }

    /// 이번 프레임에 일어난 일을 튜토리얼에 알린다. 말풍선 ②가 시작되면 연습용 몬스터를 내보낸다.
    fn update_tutorial(&mut self, dt: f32, walked: f32, jumped: bool, mined: bool, found_miss: bool) {
        let hit_practice = std::mem::take(&mut self.practice_hit_flag);
        let facts = TutorialFacts {
            walked,
            jumped,
            hit_practice,
            mined,
            found_miss,
            practice_present: self.practice.is_some(),
            practice_allowed: self.practice_allowed_now(),
        };
        for event in self.tutorial.update(dt, &facts) {
            if event == TutorialEvent::StepStarted(super::tutorial::TutorialStep::Attack) {
                self.spawn_practice_monster();
            }
            self.tutorial_events.push(event);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{COIN_RESPAWN_SECONDS, DAY_SECONDS, GROUND_Y, NIGHT_SECONDS, WORLD_WIDTH};
    use macroquad::math::Rect;

    const FRAME: f32 = 1.0 / 60.0;
    const SEED: u32 = 7;

    /// 상자 자리가 고정된 맵의 새 게임. 여기 규칙들은 랜덤 상자와 상관없다 (D36은 d36_random_boxes.rs).
    fn m1_game(kind: CharacterKind) -> Game {
        Game::on_world(kind, SEED, World::m1())
    }

    fn no_input() -> PlayerInput {
        PlayerInput::default()
    }

    fn run(game: &mut Game, input: PlayerInput, frames: usize) -> Vec<GameEvent> {
        let mut events = Vec::new();
        for _ in 0..frames {
            events.extend(game.update(&input, FRAME));
        }
        events
    }

    #[test]
    fn new_game_starts_fresh() {
        let g = m1_game(CharacterKind::Ellie);
        assert_eq!(g.player.kind, CharacterKind::Ellie);
        assert_eq!(g.clock.day_number(), 1);
        assert!(!g.clock.is_night());
        assert_eq!(g.wallet.coins(), 0);
        assert_eq!(g.coins.list.len(), g.world.obstacles.len());
        assert!(g.coins.list.iter().all(|c| c.is_visible()));
    }

    #[test]
    fn normal_play_has_no_dokkaebi_and_qa_can_call_one() {
        for seed in 0..5u32 {
            let mut g = Game::on_world(CharacterKind::Niro, seed, World::m1());
            run(&mut g, no_input(), 600);
            assert!(g.combat.dokkaebis.list.is_empty(), "시드 {seed}: 부르지 않으면 안 나온다");
        }
        let mut g = m1_game(CharacterKind::Niro);
        let appeared = g.spawn_dokkaebi_near_player();
        assert!(matches!(appeared, Some(CombatEvent::DokkaebiAppeared { .. })));
        assert_eq!(g.combat.dokkaebis.list.len(), 1);
        let dx = shortest_dx(g.player.rect().center().x, g.combat.dokkaebis.list[0].rect().center().x);
        assert!((dx.abs() - DOKKAEBI_QA_SPAWN_DISTANCE).abs() < 1.0);
    }

    #[test]
    fn defeating_dokkaebi_drops_coins_and_counts_score() {
        let mut g = m1_game(CharacterKind::Niro);
        let player = g.player.rect();
        let x = player.center().x + 70.0;
        g.combat.spawn_dokkaebi(x, g.world.ground_y);
        g.player.facing = Facing::Right;
        let coins_before = g.wallet.coins();
        let score_before = g.score();
        let attack = PlayerInput { attack_pressed: true, ..Default::default() };
        let mut defeated = false;
        for _ in 0..20 {
            let events = g.update(&attack, FRAME);
            defeated |= events.iter().any(|e| matches!(e, GameEvent::Combat(CombatEvent::DokkaebiDefeated { .. })));
            if defeated {
                break;
            }
            g.update(&no_input(), FRAME);
        }
        assert!(defeated, "맨손 몇 번에 쓰러진다");
        assert_eq!(g.wallet.coins(), coins_before + DOKKAEBI_COIN_DROP);
        assert!(g.score() >= score_before + DOKKAEBI_COIN_DROP * SCORE_PER_COIN + SCORE_PER_MONSTER);
    }

    /// 도깨비가 쓰러질 때까지 (많아야 `frames`번) 돌리고, 쓰러진 프레임의 이벤트를 돌려준다.
    fn run_until_dokkaebi_falls(g: &mut Game, input: PlayerInput, frames: usize) -> Vec<GameEvent> {
        for _ in 0..frames {
            let events = g.update(&input, FRAME);
            if events.iter().any(|e| matches!(e, GameEvent::Combat(CombatEvent::DokkaebiDefeated { .. }))) {
                return events;
            }
        }
        panic!("{frames}프레임 안에 도깨비가 쓰러져야 한다");
    }

    #[test]
    fn dokkaebi_coins_tell_where_each_one_fell() {
        let mut g = m1_game(CharacterKind::Niro);
        let x = g.player.rect().center().x;
        g.player.facing = Facing::Right;
        // 두 마리를 한 번에 쓰러뜨려도 코인 자리는 도깨비마다 따로 온다
        g.combat.spawn_dokkaebi(x + 60.0, g.world.ground_y);
        g.combat.spawn_dokkaebi(x + 75.0, g.world.ground_y);
        for dokkaebi in &mut g.combat.dokkaebis.list {
            dokkaebi.hp = 1;
        }
        let events = run_until_dokkaebi_falls(&mut g, PlayerInput { attack_pressed: true, ..Default::default() }, 1);
        let fell: Vec<Vec2> = events
            .iter()
            .filter_map(|e| if let GameEvent::Combat(CombatEvent::DokkaebiDefeated { at }) = e { Some(*at) } else { None })
            .collect();
        let dropped: Vec<(Vec2, u32)> = events
            .iter()
            .filter_map(|e| if let GameEvent::Combat(CombatEvent::DokkaebiCoinsDropped { at, count }) = e { Some((*at, *count)) } else { None })
            .collect();
        assert_eq!(fell.len(), 2);
        assert_eq!(dropped, fell.iter().map(|at| (*at, DOKKAEBI_COIN_DROP)).collect::<Vec<_>>(), "쓰러진 자리마다 코인");
        assert!(!events.iter().any(|e| matches!(e, GameEvent::CoinsPicked { .. })), "맵의 코인을 주운 것이 아니다");
        assert_eq!(g.wallet.coins(), 2 * DOKKAEBI_COIN_DROP);
    }

    #[test]
    fn dokkaebi_defeated_by_poison_drops_coins_too() {
        let mut g = m1_game(CharacterKind::Niro);
        let x = g.player.rect().center().x + DOKKAEBI_QA_SPAWN_DISTANCE;
        g.combat.spawn_dokkaebi(x, g.world.ground_y);
        let at = g.combat.dokkaebis.list[0].rect().center();
        assert_eq!(g.combat.spray_poison(at), 1);
        run_until_dokkaebi_falls(&mut g, no_input(), 3000);
        assert_eq!(g.wallet.coins(), DOKKAEBI_COIN_DROP);
    }

    #[test]
    fn walking_on_ground_does_not_pick_coins() {
        // 상자 옆을 땅으로 걷기만 하면 코인에 안 닿는다 (상자에 막힐 때까지 밀어 본다).
        let mut g = m1_game(CharacterKind::Niro);
        let events = run(&mut g, PlayerInput { right: true, ..Default::default() }, 120);
        assert!(g.player.on_ground);
        assert_eq!(g.wallet.coins(), 0);
        assert!(!events.iter().any(|e| matches!(e, GameEvent::CoinsPicked { .. })));
    }

    #[test]
    fn standing_on_a_box_touches_its_coin() {
        // 진짜 Player 움직임으로: 첫 상자 앞에서 점프해 올라서기.
        let mut g = m1_game(CharacterKind::Niro);
        let box_ = g.world.obstacles[0];
        g.player.pos.x = box_.x - 100.0;
        run(&mut g, no_input(), 10);

        g.update(&PlayerInput { right: true, jump_pressed: true, ..Default::default() }, FRAME);
        let mut events = Vec::new();
        for _ in 0..120 {
            let over_box = g.player.pos.x > box_.x && g.player.pos.x + g.player.size.x < box_.x + box_.w + 10.0;
            let input = if over_box { no_input() } else { PlayerInput { right: true, ..Default::default() } };
            events.extend(g.update(&input, FRAME));
        }
        assert!(g.player.on_ground);
        assert_eq!(g.player.pos.y + g.player.size.y, box_.y, "상자 위에 서 있다");
        assert_eq!(g.wallet.coins(), 1, "상자 위 코인을 주웠다");
        assert!(events.contains(&GameEvent::CoinsPicked { count: 1 }));
        assert!(!g.coins.list[0].is_visible());

        // 그대로 서 있으면 10초 뒤 다시 생기자마자 또 줍는다.
        run(&mut g, no_input(), ((COIN_RESPAWN_SECONDS + 0.5) / FRAME) as usize);
        assert_eq!(g.wallet.coins(), 2);
    }

    #[test]
    fn standing_still_on_box_coin_stays_at_most_one_per_10_seconds() {
        let mut g = m1_game(CharacterKind::Logan);
        let box_ = g.world.obstacles[0];
        // 상자 위에 떨어뜨린다.
        g.player.pos = Vec2::new(box_.x, box_.y - 200.0);
        run(&mut g, no_input(), (35.0 / FRAME) as usize); // 35초
        assert_eq!(g.player.pos.y + g.player.size.y, box_.y);
        assert_eq!(g.wallet.coins(), 4, "0초, 10초, 20초, 30초쯤에 하나씩");
    }

    #[test]
    fn clock_events_come_through_game() {
        // 벽 사이에 넣는다. 밤새 서 있으면 왼쪽 끝 몬스터가 찾아와 쓰러진다 (D36).
        let wall = |x| Rect::new(x, 0.0, 10.0, GROUND_Y);
        let walled = World { width: WORLD_WIDTH, ground_y: GROUND_Y, obstacles: vec![wall(100.0), wall(180.0)] };
        let mut g = Game::on_world(CharacterKind::Niro, SEED, walled);
        g.combat.skeleton_chance = 0.0; // 절반 스켈레톤의 손은 얇은 벽 너머로 닿는다
        let events = g.update(&no_input(), DAY_SECONDS);
        assert!(events.contains(&GameEvent::NightStarted));
        assert!(g.clock.is_night());
        // 1일째 낮 미션을 안 했으니 실패 글을 먼저 보여 주고 (BUG-034), 그 뒤 수학 문제가 열린다 (부모님 답).
        assert!(g.is_waiting_to_open_quiz());
        g.update(&no_input(), crate::config::QUIZ_WAIT_AFTER_DAY_MISSION_FAIL_SECONDS);
        // 맞히고 닫은 뒤에 밤을 보낸다.
        g.math.answer_right(); // 수학이든 영어든 (US-087)
        g.update(&no_input(), crate::config::MATH_RIGHT_SHOW_SECONDS);
        assert!(!g.math.is_open());
        let events = g.update(&no_input(), NIGHT_SECONDS);
        assert!(events.contains(&GameEvent::DayStarted { day_number: 2 }));
        assert_eq!(g.clock.nights_survived(), 1);
    }
}
