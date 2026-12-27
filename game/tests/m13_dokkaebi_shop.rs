//! M13 도깨비 상점 시험 (수산나, US-160·161): 상점 문, 도깨비 방망이, 도깨비 감투.

#[path = "../src/config.rs"]
#[allow(dead_code)]
mod config;
#[allow(dead_code)]
#[path = "../src/logic/mod.rs"]
mod logic;

use config::*;
use logic::boxes::SurpriseItem;
use logic::character::CharacterKind;
use logic::combat::CombatEvent;
use logic::dokkaebi::DokkaebiState;
use logic::game::{Game, GameEvent, Usable};
use logic::mission::MissionKind;
use logic::monster::Zombie;
use logic::monster_world::{dokkaebi_shop_door, MonsterPlace, MonsterWorldEvent};
use logic::player::{Facing, PlayerInput};
use logic::shop::{CantBuy, CantUse, Potion, ShopEvent, ShopItem, ShopKind};
use logic::skeleton::{Projectile, ProjectileKind, Skeleton, SkeletonStage};
use logic::weapon::{Weapon, WeaponLevels, Weapons};
use logic::world::{really_overlaps, shortest_dx, World};
use macroquad::math::vec2;

const FRAME: f32 = 1.0 / 60.0;
/// 시민과 미스에서 먼 해변 자리.
const QUIET_SPOT: f32 = 2200.0;

fn still() -> PlayerInput {
    PlayerInput::default()
}

fn attack() -> PlayerInput {
    PlayerInput { attack_pressed: true, ..Default::default() }
}

fn stand_at(g: &mut Game, center_x: f32) {
    g.player.pos = vec2(center_x - PLAYER_WIDTH / 2.0, GROUND_Y - PLAYER_HEIGHT);
    g.player.vel = vec2(0.0, 0.0);
}

fn player_x(g: &Game) -> f32 {
    g.player.rect().center().x
}

fn run(g: &mut Game, seconds: f32) -> Vec<GameEvent> {
    let frames = (seconds / FRAME).round() as usize;
    (0..frames).flat_map(|_| g.update(&still(), FRAME)).collect()
}

fn press_use(g: &mut Game) {
    g.mine_held = false;
    g.update(&still(), FRAME);
    g.mine_held = true;
    g.update(&still(), FRAME);
    g.mine_held = false;
}

/// 몬스터 세계에 막 도착한 2일째 밤.
fn arrived() -> Game {
    let mut g = Game::new(CharacterKind::Niro, 1);
    g.missions.turn_off_all();
    assert!(g.go_to_monster_world());
    g.take_monster_world_events();
    g
}

/// 도깨비 상점 문 앞. 도깨비는 60마리 그대로다.
fn at_shop_door() -> Game {
    let mut g = arrived();
    assert!(g.go_to_dokkaebi_shop_door());
    g
}

fn in_shop() -> Game {
    let mut g = at_shop_door();
    press_use(&mut g);
    assert!(g.shop.is_open());
    g.take_shop_events();
    g
}

/// 해변의 밤. 저절로 나오는 몬스터는 없고, 시험이 놓은 것만 있다.
fn quiet_night() -> Game {
    let mut g = Game::new(CharacterKind::Niro, 1);
    g.missions.turn_off_all();
    g.world.obstacles.clear();
    g.clock.update(DAY_SECONDS + 1.0);
    stand_at(&mut g, QUIET_SPOT);
    // 첫 차례를 흘려보내고 나온 것을 치운다. 다음 차례는 `ZOMBIE_SPAWN_SECONDS` 뒤다.
    g.update(&still(), FRAME);
    g.combat.zombies.list.clear();
    g.combat.skeletons.clear();
    assert!(!g.math.is_open());
    g
}

fn with_club(mut g: Game) -> Game {
    assert!(g.give_dokkaebi_club());
    g.player.facing = Facing::Right;
    g
}

fn with_hat_on(mut g: Game) -> Game {
    assert!(g.put_hats_in_bag());
    assert!(g.wear_hat());
    g.take_shop_events();
    g
}

fn coins_told(events: &[GameEvent]) -> Vec<u32> {
    let told = |e: &GameEvent| match e {
        GameEvent::Combat(CombatEvent::MonsterTurnedIntoCoins { count, .. }) => Some(*count),
        _ => None,
    };
    events.iter().filter_map(told).collect()
}

fn hurt_count(events: &[GameEvent]) -> usize {
    events.iter().filter(|e| matches!(e, GameEvent::Combat(CombatEvent::PlayerHurt { .. }))).count()
}

// ---- 상점 문 ----

#[test]
fn the_door_is_where_the_picture_is_and_nothing_covers_it() {
    let door = dokkaebi_shop_door();
    assert_eq!((door.x, door.x + door.w, door.y, door.y + door.h), (24_276.0, 24_344.0, 328.0, 440.0));
    assert_eq!(MonsterPlace::at(door.center().x), MonsterPlace::Shop);
    for seed in 0..300 {
        let mut g = Game::new(CharacterKind::Niro, seed);
        g.missions.turn_off_all();
        assert!(g.go_to_monster_world());
        assert!(g.cubes_here().iter().all(|cube| !really_overlaps(*cube, door)), "시드 {seed}: 큐브");
    }
}

#[test]
fn the_return_gate_never_covers_the_door() {
    let door = dokkaebi_shop_door();
    let area = MonsterPlace::Shop.area();
    for seed in 0..20 {
        for step in 0..150 {
            let mut g = Game::new(CharacterKind::Niro, seed);
            g.missions.turn_off_all();
            assert!(g.go_to_monster_world());
            stand_at(&mut g, area.x - 500.0 + step as f32 * 10.0);
            assert!(g.defeat_all_dokkaebis());
            let gate = g.return_gate_here().unwrap();
            assert!(!really_overlaps(gate.rect, door), "시드 {seed}, {step}");
            // 문 앞에 서면 돌아가는 문이 아니라 상점이 눌린다
            stand_at(&mut g, door.center().x);
            assert_eq!(g.usable_in_reach(), Some(Usable::DokkaebiShopDoor), "시드 {seed}, {step}");
        }
    }
}

#[test]
fn the_shop_opens_with_sixty_left_and_time_stops() {
    let mut g = at_shop_door();
    assert_eq!(g.combat.dokkaebis.list.len(), 60);
    assert_eq!(g.usable_in_reach(), Some(Usable::DokkaebiShopDoor));
    assert_eq!(Usable::DokkaebiShopDoor.button_text(), "들어가기");
    press_use(&mut g);
    assert!(g.shop.is_open());
    assert_eq!(g.shop.kind(), ShopKind::Dokkaebi);
    assert_eq!(g.take_shop_events(), vec![ShopEvent::Opened]);

    let clock = g.clock.seconds_left_in_phase();
    let spots: Vec<f32> = g.combat.dokkaebis.list.iter().map(|d| d.pos.x).collect();
    run(&mut g, 5.0);
    assert_eq!(g.clock.seconds_left_in_phase(), clock);
    assert_eq!(g.combat.dokkaebis.list.iter().map(|d| d.pos.x).collect::<Vec<_>>(), spots);
    g.close_shop();
    assert!(g.is_in_monster_world());
    assert_eq!(player_x(&g), dokkaebi_shop_door().center().x, "문 앞에 그대로");
}

#[test]
fn the_door_opens_only_right_in_front_of_it() {
    let mut g = at_shop_door();
    let door = dokkaebi_shop_door();
    for (x, reached) in [
        (door.x - HOUSE_DOOR_REACH, true),
        (door.x + door.w + HOUSE_DOOR_REACH, true),
        (door.x - HOUSE_DOOR_REACH - 2.0, false),
        (door.x + door.w + HOUSE_DOOR_REACH + 2.0, false),
    ] {
        stand_at(&mut g, x);
        assert_eq!(g.usable_in_reach() == Some(Usable::DokkaebiShopDoor), reached, "{x}");
    }
}

#[test]
fn coming_out_a_raised_club_goes_on_from_where_it_stopped_like_the_house_shop() {
    let mut g = at_shop_door();
    g.combat.dokkaebis.list.truncate(1);
    g.combat.dokkaebis.list[0].pos.x = player_x(&g) + PLAYER_WIDTH / 2.0 + 10.0;
    g.update(&still(), FRAME);
    assert_eq!(g.combat.dokkaebis.list[0].state, DokkaebiState::RaisingClub);
    press_use(&mut g);
    assert!(g.shop.is_open());
    let raised = g.combat.dokkaebis.list[0].club_raise_progress();
    let hp = g.combat.health.hp();
    run(&mut g, 10.0);
    assert_eq!((g.combat.dokkaebis.list[0].club_raise_progress(), g.combat.health.hp()), (raised, hp), "안에서는 멈춰 있다");
    g.close_shop();
    // 나온 순간에는 안 맞고, 들던 방망이의 남은 시간만큼 피할 틈이 있다
    let left = (1.0 - raised) * DOKKAEBI_CLUB_WINDUP_SECONDS;
    assert!(left > 0.4);
    assert_eq!(hurt_count(&run(&mut g, left - 0.1)), 0);
    assert_eq!(hurt_count(&run(&mut g, 0.2)), 1);
}

// ---- 물건 목록 ----

#[test]
fn each_shop_sells_its_own_things() {
    let g = in_shop();
    let rows: Vec<ShopItem> = g.buy_rows().iter().map(|row| row.item).collect();
    assert_eq!(rows, vec![ShopItem::DokkaebiClub, ShopItem::DokkaebiHat]);
    assert_eq!((ShopItem::DokkaebiClub.price(), ShopItem::DokkaebiHat.price()), (3000, 2000));
    assert_eq!(g.sell_rows().len(), 3, "금·은·동은 여기서도 판다");

    let mut house = Game::new(CharacterKind::Niro, 1);
    stand_at(&mut house, HOUSE_DOOR_X);
    press_use(&mut house);
    assert_eq!(house.shop.kind(), ShopKind::House);
    let rows: Vec<ShopItem> = house.buy_rows().iter().map(|row| row.item).collect();
    assert_eq!(rows, ShopItem::ALL.to_vec());
    assert!(!rows.contains(&ShopItem::DokkaebiClub) && !rows.contains(&ShopItem::DokkaebiHat));
    // 상자와 미스에서도 안 나온다
    assert_eq!(SurpriseItem::ALL.len(), 12);
    let world = World::long_map(1);
    for seed in 0..50 {
        let mut weapons = Weapons::new(seed);
        for _ in 0..20 {
            weapons.drop_one(500.0, &world);
        }
        assert!(weapons.dropped.iter().all(|d| d.kind != Weapon::DokkaebiClub));
    }
}

#[test]
fn the_house_shop_is_the_house_shop_again_after_the_dokkaebi_shop() {
    let mut g = in_shop();
    g.close_shop();
    g.shop.open();
    assert_eq!(g.shop.kind(), ShopKind::House);
    assert_eq!(g.buy_rows().len(), 5);
}

#[test]
fn the_club_costs_3000_once() {
    let mut g = in_shop();
    g.wallet.add(2999);
    assert_eq!(g.buy(ShopItem::DokkaebiClub), Err(CantBuy::NotEnoughCoins));
    assert_eq!((g.wallet.coins(), g.weapons.has(Weapon::DokkaebiClub)), (2999, false));
    g.wallet.add(COIN_MAX);
    g.weapons.add_bought(Weapon::Axe);
    assert_eq!(g.buy(ShopItem::DokkaebiClub), Ok(()));
    assert_eq!(g.wallet.coins(), 2000);
    assert_eq!(g.weapons.held(), Weapon::DokkaebiClub);
    assert!(g.weapons.has(Weapon::Axe), "도끼는 그대로 있다");
    g.wallet.add(COIN_MAX);
    assert_eq!(g.buy(ShopItem::DokkaebiClub), Err(CantBuy::AlreadyOwned));
    assert_eq!(CantBuy::AlreadyOwned.text(), "벌써 있어요");
    assert_eq!(g.wallet.coins(), COIN_MAX);
    assert_eq!(g.weapons.picked_up_count, 0, "수학 문제 아이템으로 세지 않는다");
    assert_eq!(ShopItem::DokkaebiClub.description(), Some("쓰러진 몬스터가 동전으로 변해요"));
}

#[test]
fn the_hat_costs_2000_and_only_one_at_a_time() {
    let mut g = in_shop();
    g.wallet.add(1999);
    assert_eq!(g.buy(ShopItem::DokkaebiHat), Err(CantBuy::NotEnoughCoins));
    g.wallet.add(COIN_MAX);
    assert_eq!(g.buy(ShopItem::DokkaebiHat), Ok(()));
    assert_eq!((g.wallet.coins(), g.shop.hats()), (3000, 1));
    assert_eq!(g.buy(ShopItem::DokkaebiHat), Err(CantBuy::AlreadyOwned));
    assert!(!g.wear_hat(), "상점 안에서는 못 쓴다");
    g.close_shop();
    assert!(g.wear_hat());
    assert_eq!(g.shop.hats(), 0);
    assert_eq!(g.why_cant_buy(ShopItem::DokkaebiHat), Some(CantBuy::AlreadyOwned), "쓰고 있는 동안");
    run(&mut g, DOKKAEBI_HAT_SECONDS + 0.5);
    assert_eq!(g.why_cant_buy(ShopItem::DokkaebiHat), None, "사라진 뒤에는 또 산다");
}

// ---- 방망이 ----

#[test]
fn the_club_is_a_new_slot_as_strong_as_a_plain_axe() {
    let club = Weapon::DokkaebiClub;
    assert_eq!((club.attack(), club.range()), (AXE_ATTACK, AXE_RANGE));
    assert_eq!(club.attack(), 3);
    let mut levels = WeaponLevels::with_counts(5, 5, 5);
    assert_eq!(levels.upgrade(club), None);
    assert_eq!((levels.level(club), levels.attack(club)), (0, 3));

    let mut g = with_club(quiet_night());
    g.weapons.add_bought(Weapon::Axe);
    g.switch_weapon();
    assert_eq!(g.weapons.held(), club, "바꾸기로 고른다");
    g.switch_weapon();
    assert_eq!(g.weapons.held(), Weapon::Hands);
}

#[test]
fn zombie_skeleton_and_dokkaebi_each_turn_into_exactly_ten_coins() {
    for kind in 0..3 {
        let mut g = with_club(quiet_night());
        let x = player_x(&g) + 30.0;
        match kind {
            0 => g.combat.zombies.list.push(Zombie::new(x, GROUND_Y, false)),
            1 => g.combat.skeletons.list.push(Skeleton::new(x, GROUND_Y, SkeletonStage::Normal)),
            _ => assert!(g.combat.spawn_dokkaebi(x + DOKKAEBI_WIDTH / 2.0, GROUND_Y).is_some()),
        }
        let (score, defeated) = (g.score(), g.combat.monsters_defeated);
        let events = g.update(&attack(), FRAME);
        assert_eq!(coins_told(&events), vec![10], "몬스터 {kind}: {events:?}");
        assert!(!events.iter().any(|e| matches!(e, GameEvent::Combat(CombatEvent::DokkaebiCoinsDropped { .. }))), "원래 코인 대신");
        assert_eq!(g.wallet.coins(), 10);
        assert_eq!(g.combat.monsters_defeated, defeated + 1);
        assert_eq!(g.score(), score + 10 * SCORE_PER_COIN + SCORE_PER_MONSTER);
    }
}

fn skeletons_defeated(events: &[GameEvent]) -> usize {
    events.iter().filter(|e| matches!(e, GameEvent::Combat(CombatEvent::SkeletonDefeated { .. }))).count()
}

/// D141: 스켈레톤은 몸에 닿아도 쓰러지지 않는다. 방망이를 들고 닿기만 해서는 동전도 없다.
#[test]
fn a_skeleton_touching_the_club_holder_neither_falls_nor_gives_coins() {
    for stage in [SkeletonStage::Normal, SkeletonStage::Half, SkeletonStage::Full] {
        let mut g = with_club(quiet_night());
        g.combat.health.stay_safe_for(5.0);
        g.combat.skeletons.list.push(Skeleton::new_on_day(5, player_x(&g), GROUND_Y, stage));
        let events = run(&mut g, 1.0);
        assert_eq!((skeletons_defeated(&events), coins_told(&events), g.wallet.coins()), (0, vec![], 0), "{stage:?}");
        assert!(!g.combat.skeletons.list.is_empty(), "{stage:?}");
    }
}

/// BUG-058: 실제 놀이처럼. 날마다, 단계마다, 한 마리나 뒤에 숨은 것까지 여러 마리를, 가만히 서서나 걸어가며 여러 번 때린다.
/// 걸을 때는 지나쳤으면 뒤돌아 온다 (닿아서는 안 쓰러지니까, D141).
#[test]
fn every_skeleton_beaten_with_the_club_pays_ten_coins() {
    for day in 1..=7 {
        for stage in [SkeletonStage::Normal, SkeletonStage::Half, SkeletonStage::Full] {
            for (many, walks) in [(1, false), (1, true), (3, false), (3, true)] {
                let name = format!("{day}일째 {stage:?} {many}마리 걷기 {walks}");
                let mut g = with_club(quiet_night());
                g.coins.list.clear(); // 걷다가 상자 위 코인을 줍지 않게
                // 다른 무기를 들었다가 방망이로 막 바꿨다
                g.weapons.hold(Weapon::Hands);
                g.weapons.hold(Weapon::DokkaebiClub);
                let x = player_x(&g);
                for i in 0..many {
                    g.combat.skeletons.list.push(Skeleton::new_on_day(day, x + 60.0 + i as f32 * 8.0, GROUND_Y, stage));
                }
                let (mut fell, mut coins) = (0, 0);
                for frame in 0..60 * 4 {
                    g.combat.health.stay_safe_for(1.0);
                    let nearest = g.combat.skeletons.list.iter().map(|s| s.rect().center().x - g.player.rect().center().x).min_by(|a, b| a.abs().total_cmp(&b.abs()));
                    let (left, right) = (walks && nearest.is_some_and(|dx| dx < -30.0), walks && nearest.is_none_or(|dx| dx > 30.0));
                    let input = PlayerInput { left, right, attack_pressed: frame % 12 == 0, ..Default::default() };
                    let events = g.update(&input, FRAME);
                    fell += skeletons_defeated(&events);
                    coins += coins_told(&events).len();
                }
                assert!(fell >= many, "{name}: {fell}");
                assert_eq!(coins, fell, "{name}");
                assert_eq!(g.wallet.coins(), coins as u32 * 10, "{name}");
            }
        }
    }
}

#[test]
fn a_monster_that_still_stands_gives_nothing_yet() {
    let mut g = with_club(quiet_night());
    g.combat.zombies.list.push(Zombie::new_on_day(30, player_x(&g) + 30.0, GROUND_Y, false));
    assert!(g.combat.zombies.list[0].hp > 3);
    let events = g.update(&attack(), FRAME);
    assert_eq!((coins_told(&events), g.wallet.coins()), (vec![], 0));
}

#[test]
fn other_ways_to_defeat_are_as_before() {
    // 도끼
    let mut g = with_club(quiet_night());
    g.weapons.add_bought(Weapon::Axe);
    g.combat.zombies.list.push(Zombie::new(player_x(&g) + 30.0, GROUND_Y, false));
    assert_eq!(coins_told(&g.update(&attack(), FRAME)), vec![]);
    assert_eq!(g.wallet.coins(), 0);

    // 방망이를 들고 있어도 독, 주사기총, 큐브는 방망이가 아니다
    let mut g = with_club(arrived());
    g.shop.add_potion(Potion::Poison);
    g.combat.dokkaebis.list.truncate(1);
    g.combat.dokkaebis.list[0].pos.x = player_x(&g) + 120.0;
    g.combat.dokkaebis.list[0].hp = 1;
    assert!(g.use_potion(Potion::Poison));
    let events = run(&mut g, 3.0);
    assert_eq!((coins_told(&events), g.wallet.coins()), (vec![], DOKKAEBI_COIN_DROP));

    let mut g = with_club(arrived());
    g.gathering.bag.syringe_guns = 1;
    g.combat.dokkaebis.list[0].pos.x = player_x(&g) + 120.0;
    assert!(g.fire_syringe_gun());
    assert_eq!((coins_told(&run(&mut g, 0.1)), g.wallet.coins()), (vec![], 0));

    let mut g = with_club(arrived());
    assert!(g.put_cubes_in_bag());
    g.combat.dokkaebis.list[0].pos.x = player_x(&g) + 120.0;
    assert!(g.use_cube());
    assert_eq!((coins_told(&run(&mut g, 0.1)), g.wallet.coins()), (vec![], 0));
}

#[test]
fn sixty_at_once_pay_600_into_the_wallet_and_leave_nothing_on_the_ground() {
    let mut g = with_club(arrived());
    let x = player_x(&g);
    for d in &mut g.combat.dokkaebis.list {
        d.pos.x = x + 20.0;
        d.hp = 1;
    }
    let events = g.update(&attack(), FRAME);
    assert_eq!(coins_told(&events), vec![10; 60]);
    assert_eq!(g.wallet.coins(), 600);
    assert_eq!(g.coins.picked_total, 600);
    // 마지막 한 마리의 상과 문은 그대로
    let told = g.take_monster_world_events();
    assert_eq!(told.iter().filter(|e| matches!(e, MonsterWorldEvent::AllDefeated { .. })).count(), 1);
    assert_eq!(g.gathering.bag.dia_rarelite_armors, 1);
    assert_eq!(g.rain_ores_here().len(), 21);
    assert!(g.return_gate_here().is_some());
}

#[test]
fn the_wallet_stops_at_5000() {
    let mut g = with_club(quiet_night());
    g.wallet.add(4995);
    g.combat.zombies.list.push(Zombie::new(player_x(&g) + 30.0, GROUND_Y, false));
    assert_eq!(coins_told(&g.update(&attack(), FRAME)), vec![10]);
    assert_eq!(g.wallet.coins(), COIN_MAX);
}

#[test]
fn club_coins_count_for_the_coin_mission_on_the_map_but_not_in_the_monster_world() {
    let mut g = Game::new(CharacterKind::Niro, 1);
    g.missions.turned_on = vec![MissionKind::Coins];
    g.missions.give_day_mission(1);
    assert_eq!(g.mission_now().map(|m| m.kind), Some(MissionKind::Coins));
    g.world.obstacles.clear();
    stand_at(&mut g, QUIET_SPOT);
    let mut g = with_club(g);
    g.combat.zombies.list.push(Zombie::new(player_x(&g) + 30.0, GROUND_Y, false));
    g.update(&attack(), FRAME);
    assert!(g.mission_now().is_none(), "첫날 코인 10개 미션은 한 마리로 끝난다");
    assert_eq!(g.wallet.coins(), 10 + MISSION_REWARD_COINS);

    // 몬스터 세계: 코인은 들어오지만 하는 중인 미션의 수는 그대로다
    let mut g = with_club(arrived());
    g.missions.turned_on = vec![MissionKind::Coins];
    g.missions.give_day_mission(1);
    assert_eq!(g.mission_now().map(|m| (m.kind, m.count)), Some((MissionKind::Coins, 0)));
    g.combat.dokkaebis.list.truncate(2);
    g.combat.dokkaebis.list[0].pos.x = player_x(&g) + 20.0;
    g.combat.dokkaebis.list[0].hp = 1;
    assert_eq!(coins_told(&g.update(&attack(), FRAME)), vec![10]);
    assert_eq!(g.wallet.coins(), 10, "미션 상이 없다");
    assert_eq!(g.mission_now().map(|m| (m.kind, m.count)), Some((MissionKind::Coins, 0)));
}

#[test]
fn the_club_breaks_boxes_like_an_axe() {
    let mut g = with_club(Game::new(CharacterKind::Niro, 1));
    g.missions.turn_off_all();
    let rect = g.boxes.list[0].rect;
    stand_at(&mut g, rect.x - PLAYER_WIDTH / 2.0 - 5.0);
    for _ in 0..20 {
        g.update(&attack(), FRAME);
        if !g.boxes.list[0].is_standing() {
            break;
        }
    }
    assert!(!g.boxes.list[0].is_standing());
}

// ---- 감투 ----

/// D139 (부모님 결정 2026-12-27): 감투가 너무 강해서 30초로 줄였다.
#[test]
fn the_hat_lasts_30_real_seconds_whatever_the_clock_speed() {
    assert_eq!(DOKKAEBI_HAT_SECONDS, 30.0);
    assert!(DOKKAEBI_HAT_HELP_TEXT.starts_with(&format!("{DOKKAEBI_HAT_SECONDS}초 동안")), "설명 글도 같은 시간");
    let lasts = DOKKAEBI_HAT_SECONDS as f64;
    for (name, mut g, scale) in [
        ("보통", quiet_night(), 1.0),
        ("빨리감기", quiet_night(), DEV_FAST_FORWARD_SCALE),
        ("몬스터 세계", arrived(), 1.0),
        ("몬스터 세계 빨리감기", arrived(), MONSTER_WORLD_FAST_FORWARD_SCALE),
    ] {
        g = with_hat_on(g);
        g.shop.put_on_armor(logic::shop::Armor::DiaRarelite); // 시민과 몬스터에 쓰러지지 않게
        let (mut played, mut ended_at, mut warned_at) = (0.0_f64, None, None);
        // 퀴즈가 여러 번 열려도 넉넉한 횟수
        for _ in 0..60 * (DOKKAEBI_HAT_SECONDS as usize + 100) {
            if g.math.is_open() {
                g.math = logic::math::MathQuiz::new(1);
            }
            let counts = !g.is_waiting_to_open_quiz();
            g.update_with_time_scale(&still(), FRAME, scale);
            played += if counts { FRAME as f64 } else { 0.0 };
            for event in g.take_shop_events() {
                match event {
                    ShopEvent::HatAlmostOff => warned_at = Some(played),
                    ShopEvent::HatOff => ended_at = Some(played),
                    _ => {}
                }
            }
            if ended_at.is_some() {
                break;
            }
        }
        assert!(!g.is_over(), "{name}");
        let ended_at = ended_at.unwrap_or_else(|| panic!("{name}: 끝나야 한다"));
        assert!((ended_at - lasts).abs() < 0.1, "{name}: {ended_at}");
        assert!((warned_at.unwrap() - (lasts -DOKKAEBI_HAT_WARNING_SECONDS as f64)).abs() < 0.1, "{name}");
        assert_eq!(g.shop.hat_seconds_left(), 0.0);
        assert!(!g.is_hidden_from_monsters());
    }
}

#[test]
fn the_hat_waits_while_the_game_is_paused() {
    let mut g = with_hat_on(quiet_night());
    let left = g.shop.hat_seconds_left();
    g.shop.open();
    run(&mut g, 3.0);
    g.close_shop();
    g.crafting.open();
    run(&mut g, 3.0);
    g.crafting.close();
    g.math.add_waiting();
    g.math.open_next_waiting();
    assert!(g.math.is_open());
    run(&mut g, 3.0);
    assert_eq!(g.shop.hat_seconds_left(), left);
}

#[test]
fn a_worn_hat_uses_one_and_cannot_be_put_on_twice() {
    let mut g = quiet_night();
    assert_eq!(g.why_cant_wear_hat(), Some(CantUse::NoneLeft));
    assert!(!g.wear_hat());
    assert!(g.put_hats_in_bag());
    assert_eq!(g.shop.hats(), 3);
    assert_eq!(g.why_cant_wear_hat(), None);
    assert!(g.wear_hat());
    assert!(matches!(g.take_shop_events()[..], [ShopEvent::HatPutOn { .. }]));
    assert!(g.is_hidden_from_monsters());
    run(&mut g, 1.0);
    let left = g.shop.hat_seconds_left();
    assert_eq!(g.why_cant_wear_hat(), Some(CantUse::HatAlreadyOn));
    assert!(!g.wear_hat());
    assert_eq!((g.shop.hats(), g.shop.hat_seconds_left()), (2, left));
    assert!(!Game::new(CharacterKind::Niro, 1).is_hidden_from_monsters(), "새 게임에는 없다");
}

#[test]
fn no_monster_comes_or_hits_while_hidden() {
    let mut g = with_hat_on(quiet_night());
    let x = player_x(&g);
    g.combat.zombies.list.push(Zombie::new(x - 20.0, GROUND_Y, false)); // 겹쳐 있다
    g.combat.zombies.list.push(Zombie::new(x + 300.0, GROUND_Y, false));
    let body = g.player.rect();
    g.combat.skeletons.list.push(Skeleton::new(body.x + body.w + 5.0, GROUND_Y, SkeletonStage::Half));
    g.combat.skeletons.list.push(Skeleton::new(x + 200.0, GROUND_Y, SkeletonStage::Normal));
    g.combat.skeletons.list.push(Skeleton::new(x - 200.0, GROUND_Y, SkeletonStage::Full));
    g.combat.spawn_dokkaebi(x + 60.0, GROUND_Y);
    g.combat.spawn_dokkaebi(x + 400.0, GROUND_Y);
    let spots = |g: &Game| -> Vec<f32> {
        let c = &g.combat;
        let zombies = c.zombies.list.iter().take(2).map(|z| z.pos.x);
        zombies.chain(c.skeletons.list.iter().take(3).map(|s| s.pos.x)).chain(c.dokkaebis.list.iter().map(|d| d.pos.x)).collect()
    };
    let (before, hp) = (spots(&g), g.combat.health.hp());
    let mut shots = 0;
    for _ in 0..60 * 8 {
        let events = g.update(&still(), FRAME);
        shots += events.iter().filter(|e| matches!(e, GameEvent::Combat(CombatEvent::ProjectileFired { .. } | CombatEvent::DokkaebiClubStruck { .. }))).count();
        assert_eq!(hurt_count(&events), 0);
    }
    assert_eq!((spots(&g), g.combat.health.hp(), shots), (before, hp, 0));
}

#[test]
fn a_raised_club_comes_down_softly_and_a_flying_arrow_passes_through() {
    let mut g = quiet_night();
    let x = player_x(&g);
    g.combat.spawn_dokkaebi(x + 50.0, GROUND_Y);
    run(&mut g, 0.4);
    assert_eq!(g.combat.dokkaebis.list[0].state, DokkaebiState::RaisingClub);
    let world = World { width: g.world.width, ground_y: GROUND_Y, obstacles: vec![] };
    g.combat.skeletons.projectiles.push(Projectile::new(x - 150.0, 1.0, ProjectileKind::Arrow, 2, &world));
    let hp = g.combat.health.hp();
    let mut g = with_hat_on(g);
    let events = run(&mut g, 1.0);
    assert!(!events.iter().any(|e| matches!(e, GameEvent::Combat(CombatEvent::DokkaebiClubStruck { .. }))));
    assert_ne!(g.combat.dokkaebis.list[0].state, DokkaebiState::RaisingClub);
    assert_eq!(g.combat.health.hp(), hp);
    assert!(g.combat.skeletons.projectiles.iter().all(|shot| shot.pos.x > x + 50.0), "몸을 지나갔다");
}

#[test]
fn hitting_monsters_does_not_take_the_hat_off() {
    let mut g = with_hat_on(with_club(arrived()));
    let x = player_x(&g);
    for (i, d) in g.combat.dokkaebis.list.iter_mut().take(4).enumerate() {
        d.pos.x = x + 20.0 + i as f32 * 10.0;
        d.hp = 7;
    }
    let (left, hp) = (g.shop.hat_seconds_left(), g.combat.health.hp());
    let mut events = Vec::new();
    for _ in 0..5 {
        events.extend(g.update(&attack(), FRAME));
        events.extend(run(&mut g, 1.0));
    }
    assert_eq!(coins_told(&events), vec![10; 4], "쓰러뜨렸다");
    assert_eq!((hurt_count(&events), g.combat.health.hp()), (0, hp));
    assert!(g.is_hidden_from_monsters());
    assert!((left - g.shop.hat_seconds_left() - 5.0).abs() < 0.2, "남은 시간이 그대로 이어진다");
}

#[test]
fn an_exploding_citizen_still_hurts_while_hidden() {
    let mut g = with_hat_on(quiet_night());
    let citizen = g.citizens.list[0].rect.center().x;
    stand_at(&mut g, citizen);
    let hp = g.combat.health.hp();
    let events = g.update(&still(), FRAME);
    assert_eq!(hurt_count(&events), 1, "펑은 몬스터가 아니라서 감투를 써도 맞는다");
    assert_eq!(g.combat.health.hp(), hp - CITIZEN_BLAST_DAMAGE);
    assert!(g.is_hidden_from_monsters(), "맞아도 감투는 그대로다");
}

#[test]
fn when_the_hat_ends_they_come_back_but_hit_one_at_a_time() {
    let mut g = with_hat_on(arrived());
    let x = player_x(&g);
    // 열 마리가 바로 옆에서 기다리고 있었다
    for (i, d) in g.combat.dokkaebis.list.iter_mut().take(10).enumerate() {
        d.pos.x = x + if i % 2 == 0 { 30.0 } else { -90.0 } + (i / 2) as f32 * if i % 2 == 0 { 62.0 } else { -62.0 };
    }
    let far = g.combat.dokkaebis.list.iter().map(|d| d.rect().center().x).find(|d| shortest_dx(x, *d).abs() > 900.0).unwrap();
    run(&mut g, DOKKAEBI_HAT_SECONDS - 0.5);
    assert!(g.combat.dokkaebis.list.iter().any(|d| d.rect().center().x == far), "감투를 쓴 동안 안 움직였다");
    let hp = g.combat.health.hp();
    let events = run(&mut g, 0.4);
    assert_eq!(hurt_count(&events), 0);
    let events = run(&mut g, PLAYER_HURT_INVINCIBLE_SECONDS);
    assert_eq!(hurt_count(&events), 1, "다시 때리지만 한 번뿐이다");
    assert_eq!(g.combat.health.hp(), hp - DOKKAEBI_CLUB_ATTACK);
    assert!(g.combat.dokkaebis.clubs_up() <= DOKKAEBI_MAX_CLUBS_UP);
    assert!(!g.combat.dokkaebis.list.iter().any(|d| d.rect().center().x == far), "먼 것도 다시 걸어온다");
}

#[test]
fn the_hat_goes_on_through_the_gates_and_the_cube_still_works() {
    let mut g = quiet_night();
    // 해변에서 쓰고 몬스터 세계로 들어간다
    assert!(g.go_to_gate_night_with_antenna());
    let mut g = with_hat_on(g);
    run(&mut g, 2.0);
    assert!(g.go_to_monster_world());
    assert!(g.is_hidden_from_monsters());
    let left = g.shop.hat_seconds_left();
    run(&mut g, 2.0);
    assert!((left - g.shop.hat_seconds_left() - 2.0).abs() < 0.05);

    g.put_cubes_in_bag();
    g.combat.dokkaebis.list[0].pos.x = player_x(&g) + 100.0;
    assert_eq!(g.why_cant_use_cube(), None);
    assert!(g.use_cube());

    assert!(g.defeat_all_dokkaebis());
    let gate = g.return_gate_here().unwrap().door().center().x;
    stand_at(&mut g, gate);
    press_use(&mut g);
    assert!(!g.is_in_monster_world());
    assert!(g.is_hidden_from_monsters());
}

// ---- 일반 플레이와 `?qa` ----

/// D136 (US-162): 일반 플레이에서도 몬스터 세계에 갈 수 있게 되어 이름을 바꿨다 (전: normal_play_never_sees_the_new_things).
#[test]
fn the_new_things_are_never_on_the_beach_map() {
    for seed in 0..5 {
        let mut g = Game::new(CharacterKind::Niro, seed);
        run(&mut g, 20.0);
        assert!(!g.weapons.has(Weapon::DokkaebiClub) && g.shop.hats() == 0 && !g.is_hidden_from_monsters());
        assert!(g.why_cant_open_gate().is_some(), "안테나를 안 주워서 문을 못 연다");
        for step in 0..(g.world.width / 40.0) as usize {
            stand_at(&mut g, step as f32 * 40.0);
            assert_ne!(g.usable_in_reach(), Some(Usable::DokkaebiShopDoor));
        }
    }
}

#[test]
fn qa_gives_the_things_and_goes_to_the_door() {
    let mut g = Game::new(CharacterKind::Niro, 1);
    g.missions.turn_off_all();
    assert!(g.go_to_dokkaebi_shop_door(), "해변에서 눌러도 간다");
    assert!(g.is_in_monster_world());
    assert_eq!(g.usable_in_reach(), Some(Usable::DokkaebiShopDoor));
    assert!(g.give_dokkaebi_club());
    assert_eq!(g.weapons.held(), Weapon::DokkaebiClub);
    assert!(g.put_hats_in_bag());
    assert_eq!(g.shop.hats(), 3);
    g.combat.health.lose_from_quiz(1000);
    assert!(!g.go_to_dokkaebi_shop_door() && !g.give_dokkaebi_club() && !g.put_hats_in_bag() && !g.wear_hat());
}
