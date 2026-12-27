//! M13 일반 플레이 시험 (수산나, US-162, D136): `?qa` 단축 없이 규칙만으로 새 게임부터 7일째 클리어까지 간다.
//! 새 게임 → 안테나 줍기 → 2일째 밤 → 문 열기 → 들어가기 → 60마리 → 상 → 도깨비 상점 → 돌아오기 → 클리어.
//! 놀이 로봇은 버튼(걷기·점프·공격·쓰기)과 가방·상점 칸만 쓰고, 처음부터 켜져 있는 빨리감기(D33) 그대로 논다.
//! 퀴즈는 늘 맞힌다. 안테나와 도깨비 자리는 알고 간다 (자리를 모르는 아이는 `measure_seeking_without_knowing`으로 따로 잰다).

#[path = "../src/config.rs"]
#[allow(dead_code)]
mod config;
#[allow(dead_code)]
#[path = "../src/logic/mod.rs"]
mod logic;

use config::*;
use logic::antenna::AntennaPlace;
use logic::character::CharacterKind;
use logic::game::{Game, GatherEvent, Usable};
use logic::gathering::Material;
use logic::monster_world::MonsterWorldEvent;
use logic::player::{Facing, PlayerInput};
use logic::shop::{Potion, ShopItem, ShopKind};
use logic::weapon::Weapon;
use logic::world::shortest_dx;

const FRAME: f32 = 1.0 / 60.0;
/// 한 판에 허락하는 가장 많은 프레임: 실제 60분. 넘으면 실패다. (몬스터 세계에 밤마다 끝까지 있어도 약 35분)
const RUN_FRAMES: usize = 60 * 60 * 60;
/// 1초에 다섯 번 누른다.
const PRESS_EVERY: usize = 12;
/// 몸 가운데끼리 이만큼 가까우면 맨손도 닿는다. 멈춰서 때린다.
const HIT_DISTANCE: f32 = 100.0;
/// 낮이 이만큼(게임 속 초) 남으면 광석 캐기를 그치고 집에 가서 팔고 산다.
const GO_HOME_SECONDS: f32 = 150.0;

/// 한 판을 하면서 적어 둔 것.
#[derive(Debug, Default)]
struct Diary {
    /// 처음 주운 날
    antenna_picked_day: Option<u32>,
    /// 주운 안테나 수. 문을 열 때마다 사라져서 다시 찾는다 (D140)
    antennas_picked: u32,
    /// 처음 주울 때 밤이었는지
    antenna_picked_at_night: bool,
    /// 처음 들어간 밤, 18:00부터 들어갈 때까지 시계가 간 실제 초 (퀴즈가 떠 있는 동안은 시계가 멈춘다)
    first_entry: Option<(u32, f32)>,
    entered: u32,
    finished_nights: u32,
    left_by_gate: u32,
    returned_in_the_morning: u32,
    club_bought_day: Option<u32>,
    hats_bought: u32,
    opened_dokkaebi_shop: u32,
}

struct Robot {
    g: Game,
    goes_to_monster_world: bool,
    frame: usize,
    last_x: f32,
    /// 마지막으로 집 상점에 간 날
    shopped_day: u32,
    diary: Diary,
}

impl Robot {
    fn new(seed: u32, goes_to_monster_world: bool) -> Robot {
        let g = Game::new(CharacterKind::Niro, seed);
        Robot { g, goes_to_monster_world, frame: 0, last_x: f32::NAN, shopped_day: 0, diary: Diary::default() }
    }

    fn x(&self) -> f32 {
        self.g.player.rect().center().x
    }

    /// `x`들 가운데 가장 가까운 곳까지의 거리 (오른쪽이 +).
    fn nearest(&self, spots: impl Iterator<Item = f32>) -> Option<f32> {
        spots.map(|x| shortest_dx(self.x(), x)).min_by(|a, b| a.abs().total_cmp(&b.abs()))
    }

    fn frame(&mut self, input: PlayerInput, press_use: bool) {
        self.frame += 1;
        self.last_x = self.g.player.pos.x;
        self.g.mine_held = press_use;
        let scale = self.g.time_scale(true);
        self.g.update_with_time_scale(&input, FRAME, scale);
        for event in self.g.take_gather_events() {
            if matches!(event, GatherEvent::AntennaPicked { .. }) {
                self.diary.antennas_picked += 1;
                if self.diary.antenna_picked_day.is_none() {
                    self.diary.antenna_picked_day = Some(self.g.clock.day_number());
                    self.diary.antenna_picked_at_night = self.g.clock.is_night();
                }
            }
        }
        for event in self.g.take_monster_world_events() {
            match event {
                MonsterWorldEvent::Arrived { .. } => {
                    self.diary.entered += 1;
                    let night_seconds = (NIGHT_SECONDS - self.g.clock.seconds_left_in_phase()) / DEV_FAST_FORWARD_SCALE;
                    self.diary.first_entry.get_or_insert((self.g.clock.day_number(), night_seconds));
                }
                MonsterWorldEvent::AllDefeated { .. } => self.diary.finished_nights += 1,
                MonsterWorldEvent::LeftByGate { .. } => self.diary.left_by_gate += 1,
                MonsterWorldEvent::Returned { .. } => self.diary.returned_in_the_morning += 1,
                _ => {}
            }
        }
    }

    fn walk(&mut self, dx: f32) {
        // 앞이 막혀 제자리면 뛴다
        let stuck = (self.g.player.pos.x - self.last_x).abs() < 0.5;
        self.frame(PlayerInput { left: dx < 0.0, right: dx > 0.0, jump_pressed: stuck, attack_pressed: false }, false);
    }

    /// 땅에 서서 캐기 버튼을 꾹 누른다. 맞거나 뛰어올라 멈췄으면 뗐다가 다시 누른다.
    fn mine(&mut self) {
        let press = self.g.player.on_ground && !(self.g.mine_held && self.g.mining_progress().is_none());
        self.frame(PlayerInput::default(), press);
    }

    /// `dx`만큼 떨어진 `thing`으로 가서, 쓸 수 있게 되면 한 번 누른다.
    fn go_and_use(&mut self, dx: f32, thing: Usable) {
        let on_ground = self.g.player.pos.y + PLAYER_HEIGHT >= GROUND_Y - 0.5;
        if on_ground && self.g.usable_in_reach() == Some(thing) {
            self.frame(PlayerInput::default(), false);
            self.frame(PlayerInput::default(), true);
        } else {
            self.walk(dx);
        }
    }

    /// 앞의 적에게 가서, 손이 닿으면 멈춰 서서 때린다.
    fn fight(&mut self, dx: f32) {
        if dx.abs() >= HIT_DISTANCE {
            return self.walk(dx);
        }
        // 때리기 바로 앞 프레임에만 돌아본다. 양쪽에 있을 때 두리번거리기만 하지 않게.
        let step = self.frame % PRESS_EVERY;
        let turn = step == PRESS_EVERY - 1 && (self.g.player.facing == Facing::Right) != (dx > 0.0);
        let attack_pressed = step == 0;
        self.frame(PlayerInput { left: turn && dx < 0.0, right: turn && dx > 0.0, jump_pressed: false, attack_pressed }, false);
    }

    /// 한 번 고른 일을 한다 (한두 프레임).
    fn step(&mut self) {
        if self.g.math.is_open() {
            self.g.math.answer_right();
            return self.frame(PlayerInput::default(), false);
        }
        if self.g.shop.is_open() {
            return self.shop();
        }
        let hurt = self.g.combat.health.hp() * 2 <= self.g.combat.health.max_hp();
        if hurt && self.g.shop.potions(Potion::Health) > 0 {
            self.g.use_potion(Potion::Health);
        }
        if self.g.is_in_monster_world() {
            return self.play_in_monster_world();
        }
        if self.goes_to_monster_world {
            if !self.g.gathering.bag.has_antenna && self.walk_to_antenna() {
                return;
            }
            if self.diary.entered < self.g.clock.day_number().saturating_sub(GATE_FIRST_DAY - 1) && self.go_through_gate() {
                return;
            }
        }
        self.play_on_the_beach();
    }

    /// 안테나로 간다. 지금은 갈 수 없으면(밤의 동굴) false.
    fn walk_to_antenna(&mut self) -> bool {
        if let Some(antenna) = self.g.antenna_here() {
            let dx = shortest_dx(self.x(), antenna.center().x);
            self.go_and_use(dx, Usable::Antenna);
            return true;
        }
        if self.g.antenna_place() != Some(AntennaPlace::Cave) || self.g.clock.is_night() {
            return false;
        }
        let dx = shortest_dx(self.x(), CAVE_ENTRANCE_X);
        self.go_and_use(dx, Usable::CaveEntrance);
        true
    }

    /// 밤이면 가방에서 안테나를 써서 문을 열고 들어간다. 아직 못 가는 때면 false.
    fn go_through_gate(&mut self) -> bool {
        if self.g.gate_here().is_none() && !self.g.use_antenna() {
            return false;
        }
        let door = self.g.gate_here().expect("방금 열렸다").door();
        let dx = shortest_dx(self.x(), door.center().x);
        self.go_and_use(dx, Usable::Gate);
        true
    }

    /// 두 상점에서: 금·은·동을 모두 팔고, 살 수 있는 것을 산다.
    fn shop(&mut self) {
        for material in [Material::Gold, Material::Silver, Material::Copper] {
            // 지갑이 5,000에서 멈추니 넘치지 않을 때만 판다
            for _ in 0..self.g.gathering.bag.count(material) {
                if self.g.wallet.coins() < COIN_MAX {
                    let _ = self.g.sell(material);
                }
            }
        }
        if self.g.shop.kind() == ShopKind::Dokkaebi {
            self.diary.opened_dokkaebi_shop += 1;
            if self.g.buy(ShopItem::DokkaebiClub).is_ok() {
                self.diary.club_bought_day = Some(self.g.clock.day_number());
            }
            self.diary.hats_bought += self.g.buy(ShopItem::DokkaebiHat).is_ok() as u32;
        } else {
            // 다이아몬드 갑옷은 빨리감기로 실제 72초라 하룻밤을 덮는다
            if self.g.shop.armor().is_none() && self.g.clock.seconds_left_in_phase() < GO_HOME_SECONDS {
                let _ = self.g.buy(ShopItem::DiamondArmor);
            }
            self.shopped_day = self.g.clock.day_number();
            for _ in self.g.shop.potions(Potion::Health)..3 {
                let _ = self.g.buy(ShopItem::HealthPotion);
            }
        }
        self.g.close_shop();
    }

    fn play_in_monster_world(&mut self) {
        // 큐브는 캔 뒤 1초쯤 안에 쓴다
        if self.g.gathering.bag.cubes > 0 && self.frame % 60 == 0 {
            self.g.use_cube();
        }
        let enemy = self.nearest(self.g.combat.dokkaebis.list.iter().map(|d| d.rect().center().x));
        if let Some(enemy) = enemy {
            let cube = self.nearest(self.g.cubes_here().iter().map(|c| c.center().x));
            return match cube {
                Some(dx) if dx.abs() < 20.0 => self.mine(),
                Some(dx) if enemy.abs() >= HIT_DISTANCE => self.walk(dx),
                _ => self.fight(enemy),
            };
        }
        // 다 잡았다: 갑옷을 입고, 광석을 줍고, 상점에 갔다가 돌아가는 문으로 나온다
        if self.g.gathering.bag.dia_rarelite_armors > 0 {
            self.g.wear_dia_rarelite_armor();
        }
        if let Some(dx) = self.nearest(self.g.rain_ores_here().iter().map(|ore| ore.rect.center().x)) {
            return if dx.abs() < 4.0 { self.frame(PlayerInput::default(), false) } else { self.walk(dx) };
        }
        if self.diary.opened_dokkaebi_shop < self.diary.finished_nights {
            let dx = shortest_dx(self.x(), logic::monster_world::dokkaebi_shop_door().center().x);
            return self.go_and_use(dx, Usable::DokkaebiShopDoor);
        }
        let door = self.g.return_gate_here().expect("다 잡으면 열려 있다").door();
        let dx = shortest_dx(self.x(), door.center().x);
        self.go_and_use(dx, Usable::ReturnGate);
    }

    /// 원래 맵: 낮에는 동굴에서 광석을 캐서 저녁에 집에서 팔고 갑옷과 포션을 산다. 밤에는 싸운다. 두 로봇이 똑같이 한다.
    fn play_on_the_beach(&mut self) {
        let evening = self.g.clock.is_night() || self.g.clock.seconds_left_in_phase() < GO_HOME_SECONDS;
        if self.g.in_cave {
            let ready = |lump: &&logic::gathering::Mineable| lump.is_ready();
            let ore = self.nearest(self.g.gathering.ore_lumps.iter().filter(ready).map(|lump| lump.rect.center().x));
            return match ore.filter(|_| !evening) {
                Some(dx) if dx.abs() < 10.0 => self.mine(),
                Some(dx) => self.walk(dx),
                None => self.go_and_use(shortest_dx(self.x(), self.g.cave_world.cave_exit().center().x), Usable::CaveExit),
            };
        }
        let zombies = self.g.combat.zombies.list.iter().map(|z| z.rect().center().x);
        let skeletons = self.g.combat.skeletons.list.iter().map(|s| s.rect().center().x);
        if let Some(dx) = self.nearest(zombies.chain(skeletons)) {
            return self.fight(dx);
        }
        if evening && !self.g.clock.is_night() && self.shopped_day != self.g.clock.day_number() {
            return self.go_and_use(shortest_dx(self.x(), HOUSE_DOOR_X), Usable::HouseDoor);
        }
        if !evening && self.g.gathering.ore_lumps.iter().any(|lump| lump.is_ready()) {
            return self.go_and_use(shortest_dx(self.x(), CAVE_ENTRANCE_X), Usable::CaveEntrance);
        }
        self.frame(PlayerInput::default(), false);
    }

    fn play_until(mut self, over: fn(&Robot) -> bool) -> Robot {
        for _ in 0..RUN_FRAMES {
            if self.g.is_over() || over(&self) {
                return self;
            }
            self.step();
        }
        panic!("{RUN_FRAMES}프레임 안에 안 끝났다: {:?} {}일째", self.diary, self.g.clock.day_number());
    }

    fn play_to_the_end(self) -> Robot {
        self.play_until(|_| false)
    }
}

// ---- 처음부터 끝까지 ----

/// 안테나 구역 다섯 가지가 모두 들어가는 시드들. 구역마다, 로봇이 1일째 밤을 넘기는 첫 시드 하나씩.
/// (로봇은 피하지 않고 싸운다. 시드 0~299에서 1일째에 쓰러진 판은 안테나를 찾으러 가면 35/300, 안 가면 7/300이다.)
fn one_seed_for_each_place() -> Vec<u32> {
    let is_good = |seed: &u32, wanted: AntennaPlace| {
        let robot = Robot::new(*seed, true);
        robot.g.antenna_place() == Some(wanted) && !robot.play_until(|r| r.g.clock.day_number() > 1).g.is_over()
    };
    AntennaPlace::ALL.into_iter().map(|wanted| (1..200).find(|seed| is_good(seed, wanted)).expect("200개 안에 있다")).collect()
}

#[test]
fn a_new_game_goes_through_the_monster_world_to_the_clear_without_qa() {
    for seed in one_seed_for_each_place() {
        let robot = Robot::new(seed, true).play_to_the_end();
        let (g, diary) = (&robot.g, &robot.diary);
        println!("시드 {seed}: {diary:?} 코인 {} 레벨 {}", g.wallet.coins(), g.combat.level);
        assert!(g.is_cleared(), "시드 {seed}: {}일째 쓰러짐 {diary:?}", g.clock.day_number());
        assert!(g.clock.nights_survived() >= DAYS_TO_CLEAR);
        assert!(diary.antennas_picked >= diary.entered && diary.entered > 1, "시드 {seed}: 밤마다 새로 찾았다 (D140) {diary:?}");
        assert!(diary.first_entry.is_some_and(|(day, _)| day >= GATE_FIRST_DAY), "시드 {seed}: {diary:?}");
        assert!(diary.finished_nights > 0 && diary.left_by_gate > 0, "시드 {seed}: {diary:?}");
        assert!(diary.club_bought_day.is_some() && g.weapons.has(Weapon::DokkaebiClub), "시드 {seed}: {diary:?}");
        assert!(diary.hats_bought > 0, "시드 {seed}: {diary:?}");
    }
}

#[test]
fn nothing_is_left_when_a_new_game_starts() {
    // 문을 열고, 다녀와서, 물건을 다 가진 판
    let seed = one_seed_for_each_place()[0];
    let mut robot = Robot::new(seed, true).play_until(|r| r.diary.left_by_gate > 0);
    robot.g.gathering.bag.cubes += 1;
    let g = &robot.g;
    assert!(!g.is_over() && g.is_waiting_for_new_antenna() && g.weapons.has(Weapon::DokkaebiClub));
    assert!(g.shop.hats() > 0 && g.shop.armor().is_some() && g.gate_here().is_some());

    // "다시 하기"와 "처음으로"는 `Game::new`로 판을 새로 만든다 (main.rs의 play_scene)
    let mut g = Game::new(CharacterKind::Niro, seed);
    let bag = &g.gathering.bag;
    assert!(!bag.has_antenna && !g.is_waiting_for_new_antenna());
    assert_eq!((bag.cubes, bag.caught_dokkaebis, bag.dia_rarelite_armors), (0, 0, 0));
    assert!(!g.weapons.has(Weapon::DokkaebiClub) && g.shop.hats() == 0 && !g.is_hidden_from_monsters() && g.shop.armor().is_none());
    assert!(g.gate_here().is_none() && g.return_gate_here().is_none() && g.cubes_here().is_empty() && g.rain_ores_here().is_empty());
    assert!(!g.is_in_monster_world() && g.combat.dokkaebis.list.is_empty());
    assert!(g.antenna_place().is_some(), "안테나는 다시 놓여 있다");
    assert!(!g.use_antenna() && g.take_monster_world_events().is_empty());
}

// ---- 안테나 찾기와 2일째 밤 ----

/// 몬스터 세계에 처음 들어가거나, 쓰러지거나, 3일째가 될 때까지 한 판들.
fn first_two_days(seeds: std::ops::Range<u32>) -> Vec<Robot> {
    seeds.map(|seed| Robot::new(seed, true).play_until(|r| r.diary.entered > 0 || r.g.clock.day_number() > 2)).collect()
}

/// 자리를 알고 가면 어느 시드든 1일째 낮(빨리감기로 실제 30초)에 줍고, 2일째 밤이 되자마자 들어간다.
#[test]
fn the_antenna_is_picked_on_day_one_and_the_gate_is_entered_on_the_second_night() {
    let mut entered = 0;
    for (seed, robot) in first_two_days(0..40).iter().enumerate() {
        let diary = &robot.diary;
        assert_eq!((diary.antenna_picked_day, diary.antenna_picked_at_night), (Some(1), false), "시드 {seed}");
        let Some((day, seconds)) = diary.first_entry else {
            assert!(robot.g.is_over() && robot.g.clock.day_number() == 1, "시드 {seed}: 1일째 밤을 넘겼는데 못 들어갔다 {diary:?}");
            continue;
        };
        assert_eq!(day, 2, "시드 {seed}");
        assert!(seconds < 10.0, "시드 {seed}: 실제 {seconds:.1}초");
        entered += 1;
    }
    assert!(entered >= 30, "{entered}/40");
}

// ---- 안테나를 안 주우면 전과 같다 ----

/// 안테나가 맵에 남아 있는 판과 없어진 판에서 똑같이 걷고 뛰고 때리며 이틀을 지내면 똑같은 일이 일어난다.
#[test]
fn an_unpicked_antenna_changes_nothing() {
    const TWO_DAYS: usize = (2.0 * (DAY_SECONDS + NIGHT_SECONDS) / DEV_FAST_FORWARD_SCALE / FRAME) as usize;
    for seed in 0..10 {
        let results = [false, true].map(|gone| {
            let mut g = Game::new(CharacterKind::Niro, seed);
            // 두 판 모두 안테나 앞에 한 번 서고, 한 판만 줍는다. 그리고 시작 자리로 돌아온다.
            let start = g.player.pos;
            g.in_cave = g.antenna_place() == Some(AntennaPlace::Cave);
            g.player.pos.x = g.antenna_here().expect("여기 있다").center().x - PLAYER_WIDTH / 2.0;
            for held in [gone, false] {
                g.mine_held = held;
                g.update(&PlayerInput::default(), FRAME);
            }
            g.take_gather_events();
            (g.in_cave, g.player.pos) = (false, start);
            assert_eq!(g.antenna_place().is_none(), gone);

            let mut told = String::new();
            for frame in 0..TWO_DAYS {
                g.math.answer_right();
                // 다치지 않게 두어 끝까지 본다
                g.combat.health.stay_safe_for(1.0);
                let right = frame / 600 % 3 != 0;
                let input = PlayerInput { left: !right, right, jump_pressed: frame % 37 == 0, attack_pressed: frame % 23 == 0 };
                told += &format!("{:?}{:?}", g.update_with_time_scale(&input, FRAME, DEV_FAST_FORWARD_SCALE), g.take_mission_events());
            }
            assert!(g.clock.day_number() >= 2 && !told.is_empty(), "시간이 흘렀다");
            (told, g.player.pos, g.wallet.coins(), g.score(), g.combat.health.hp())
        });
        assert!(results[0] == results[1], "시드 {seed}");
    }
}

// ---- 숫자를 재는 시험 ----

fn average(numbers: impl Iterator<Item = u32>) -> f32 {
    let all: Vec<u32> = numbers.collect();
    all.iter().sum::<u32>() as f32 / all.len().max(1) as f32
}

#[test]
#[ignore = "숫자를 재는 시험. 필요할 때만 --ignored --nocapture"]
fn measure_first_two_days() {
    const SEEDS: u32 = 300;
    let mut places = [0; 5];
    (0..SEEDS).for_each(|seed| places[Game::new(CharacterKind::Niro, seed).antenna_place().unwrap() as usize] += 1);
    println!("구역 (해변, 화산, 산, 집 근처, 동굴) 시드 {SEEDS}개: {places:?}");
    let robots = first_two_days(0..SEEDS);
    let on_day_one = robots.iter().filter(|r| r.diary.antenna_picked_day == Some(1) && !r.diary.antenna_picked_at_night).count();
    let mut entries: Vec<f32> = robots.iter().filter_map(|r| r.diary.first_entry).filter(|(day, _)| *day == 2).map(|(_, s)| s).collect();
    entries.sort_by(f32::total_cmp);
    println!("1일째 낮에 주움 {on_day_one}, 2일째 밤에 들어감 {}, 쓰러짐 {}", entries.len(), robots.iter().filter(|r| r.g.is_over()).count());
    println!("18:00부터 들어갈 때까지 실제 초: 가운데 {:.1}, 가장 김 {:.1}", entries[entries.len() / 2], entries[entries.len() - 1]);
}

/// 자리를 모르고 한 방향으로 온 맵을 걷는 아이. 낮에 동굴 앞을 지나면 들어가서 끝까지 보고 나온다.
/// "못 찾음 2"(시드 100, 144)는 로봇이 안테나 옆 상자 위에서 되돌아가는 탓이다. 그 자리에서 누르면 주워진다.
#[test]
#[ignore = "숫자를 재는 시험. 필요할 때만 --ignored --nocapture"]
fn measure_seeking_without_knowing() {
    let mut found = Vec::new();
    for seed in 0..300 {
        for right in [true, false] {
            let mut r = Robot::new(seed, false);
            let place = r.g.antenna_place().unwrap();
            let mut cave_seen_day = 0;
            let mut cave_end_seen = false;
            for _ in 0..60 * 60 * 5 {
                if r.g.gathering.bag.has_antenna || r.g.is_over() || r.g.clock.day_number() > 3 {
                    break;
                }
                let usable = r.g.usable_in_reach();
                let day = r.g.clock.day_number();
                // 몬스터는 재지 않는다: 다치지 않게 두고 찾는 시간만 본다
                r.g.combat.health.stay_safe_for(1.0);
                if r.g.math.is_open() {
                    r.g.math.answer_right();
                    r.frame(PlayerInput::default(), false);
                } else if usable == Some(Usable::Antenna) {
                    r.go_and_use(1.0, Usable::Antenna);
                } else if r.g.in_cave {
                    cave_end_seen |= r.x() > SCREEN_WIDTH - 60.0;
                    if cave_end_seen { r.go_and_use(-1.0, Usable::CaveExit) } else { r.walk(1.0) }
                } else if usable == Some(Usable::CaveEntrance) && cave_seen_day != day && !r.g.clock.is_night() {
                    r.go_and_use(1.0, Usable::CaveEntrance);
                    if r.g.in_cave {
                        (cave_seen_day, cave_end_seen) = (day, false);
                    }
                } else {
                    r.walk(if right { 1.0 } else { -1.0 });
                }
            }
            found.push((place, r.diary.antenna_picked_day, r.diary.antenna_picked_at_night));
        }
    }
    let count = |day, night| found.iter().filter(|(_, d, n)| *d == Some(day) && *n == night).count();
    println!("모두 {}: 1일째 낮 {}, 1일째 밤 {}, 2일째 낮 {}, 2일째 밤 {}, 3일째 {}, 못 찾음 {}", found.len(), count(1, false), count(1, true), count(2, false), count(2, true), count(3, false) + count(3, true), found.iter().filter(|f| f.1.is_none()).count());
    let cave = |f: fn(&Option<u32>) -> bool| found.iter().filter(|(p, d, _)| *p == AntennaPlace::Cave && f(d)).count();
    println!("그중 동굴: 1일째 {}, 2일째 {}, 그 뒤나 못 찾음 {}", cave(|d| *d == Some(1)), cave(|d| *d == Some(2)), cave(|d| d.is_none_or(|d| d > 2)));
}

/// 멈추지 않고 가장 가까운 몬스터 몸속까지 걸어가며 때리는 아이가 첫 두 밤에 얼마나 쓰러지는지.
/// `old_touch`면 옛 규칙(D46: 닿은 스켈레톤이 쓰러지고 경험치를 준다)을 흉내 낸다 (D141로 뺀 것과 비교하려고).
#[test]
#[ignore = "숫자를 재는 시험. 필요할 때만 --ignored --nocapture"]
fn measure_a_child_who_walks_into_skeletons() {
    const SEEDS: u32 = 300;
    for old_touch in [true, false] {
        let (mut down, mut hurts, mut levels, mut fell_by_touch) = ([0, 0, 0], 0, 0, 0);
        for seed in 0..SEEDS {
            let mut g = Game::new(CharacterKind::Niro, seed);
            g.missions.turn_off_all();
            let mut last_x = f32::NAN;
            for frame in 0..60 * 60 * 20 {
                if g.is_over() || g.clock.day_number() > 2 {
                    break;
                }
                if g.math.is_open() {
                    g.math.answer_right();
                }
                let body = g.player.rect();
                if old_touch {
                    let before = g.combat.skeletons.list.len();
                    g.combat.skeletons.list.retain(|s| !logic::world::really_overlaps(s.rect(), body));
                    for _ in g.combat.skeletons.list.len()..before {
                        fell_by_touch += 1;
                        g.combat.experience += EXPERIENCE_PER_DEFEAT;
                        if g.combat.experience >= EXPERIENCE_PER_LEVEL {
                            g.combat.experience -= EXPERIENCE_PER_LEVEL;
                            g.combat.level_up();
                        }
                    }
                }
                let zombies = g.combat.zombies.list.iter().map(|z| z.rect().center().x);
                let monsters = zombies.chain(g.combat.skeletons.list.iter().map(|s| s.rect().center().x));
                let near = monsters.map(|x| shortest_dx(body.center().x, x)).min_by(|a, b| a.abs().total_cmp(&b.abs())).unwrap_or(0.0);
                let walks = near.abs() > 10.0;
                let input = PlayerInput { left: walks && near < 0.0, right: walks && near > 0.0, jump_pressed: walks && (body.x - last_x).abs() < 0.5, attack_pressed: frame % 20 == 0 };
                last_x = body.x;
                let scale = g.time_scale(true);
                let events = g.update_with_time_scale(&input, FRAME, scale);
                hurts += events.iter().filter(|e| matches!(e, logic::game::GameEvent::Combat(logic::combat::CombatEvent::PlayerHurt { .. }))).count();
            }
            if g.is_over() {
                down[(g.clock.day_number() as usize).min(2)] += 1;
            }
            levels += g.combat.level;
        }
        println!(
            "해변에서 걸어 들어가는 아이, 옛 규칙 {old_touch}: 1일째 쓰러짐 {}/{SEEDS}, 2일째 {}, 다친 횟수 한 판에 {:.1}, 레벨 {:.1}, 닿아서 쓰러진 스켈레톤 한 판에 {:.1}",
            down[1], down[2], hurts as f32 / SEEDS as f32, levels as f32 / SEEDS as f32, fell_by_touch as f32 / SEEDS as f32
        );
    }
}

/// 몬스터 세계에 안 가는 로봇이 1일째와 2일째에 얼마나 쓰러지는지 (D141로 스켈레톤이 닿아도 안 쓰러지게 되어 잰다).
#[test]
#[ignore = "숫자를 재는 시험. 필요할 때만 --ignored --nocapture"]
fn measure_the_first_two_nights_on_the_beach() {
    const SEEDS: u32 = 300;
    let robots: Vec<Robot> = (0..SEEDS).map(|seed| Robot::new(seed, false).play_until(|r| r.g.clock.day_number() > 2)).collect();
    let down_on = |day: u32| robots.iter().filter(|r| r.g.is_over() && r.g.clock.day_number() == day).count();
    println!("해변 {SEEDS}판: 1일째 쓰러짐 {}, 2일째 쓰러짐 {}, 레벨 {:.1}", down_on(1), down_on(2), average(robots.iter().map(|r| r.g.combat.level)));
}

#[test]
#[ignore = "숫자를 재는 시험. 필요할 때만 --ignored --nocapture"]
fn measure_whole_games_with_and_without_the_monster_world() {
    const SEEDS: std::ops::RangeInclusive<u32> = 1..=20;
    for goes in [false, true] {
        let robots: Vec<Robot> = SEEDS.map(|seed| Robot::new(seed, goes).play_to_the_end()).collect();
        let cleared = robots.iter().filter(|r| r.g.is_cleared()).count();
        let down: Vec<u32> = robots.iter().filter(|r| !r.g.is_cleared()).map(|r| r.g.clock.day_number()).collect();
        println!(
            "몬스터 세계 {goes}: 클리어 {cleared}/{}, 쓰러진 날 {down:?}, 점수 {:.0} (주운 코인 {:.0}, 몬스터 {:.0}), 레벨 {:.1}, 최대 체력 {:.0}, 지갑 {:.0}, 실제 분 {:.1}, 주운 안테나 {:.1}, 들어간 밤 {:.1}, 다 잡은 밤 {:.1}, 상점 산 날 {:?}, 감투 {:.1}",
            robots.len(),
            average(robots.iter().map(|r| r.g.score())),
            average(robots.iter().map(|r| r.g.coins.picked_total)),
            average(robots.iter().map(|r| r.g.combat.monsters_defeated)),
            average(robots.iter().map(|r| r.g.combat.level)),
            average(robots.iter().map(|r| r.g.combat.health.max_hp())),
            average(robots.iter().map(|r| r.g.wallet.coins())),
            average(robots.iter().map(|r| r.frame as u32)) / 3600.0,
            average(robots.iter().map(|r| r.diary.antennas_picked)),
            average(robots.iter().map(|r| r.diary.entered)),
            average(robots.iter().map(|r| r.diary.finished_nights)),
            robots.iter().filter_map(|r| r.diary.club_bought_day).collect::<Vec<_>>(),
            average(robots.iter().map(|r| r.diary.hats_bought)),
        );
    }
}
