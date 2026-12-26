//! 상점 (US-062, US-070, US-071, US-072): 집에 들어가 코인으로 물건을 사고, 금·은·동을 판다.
//! 몬스터 세계의 도깨비 상점(US-160)도 같은 상점이고 파는 물건만 다르다 (`ShopKind`).
//! 산 물건(포션 개수, 스케이트, 갑옷, 도깨비 감투)도 여기 둔다. 코인·무기·가방과 함께 쓰는 일은 `Game::buy`, `Game::sell`이 한다.

use super::gathering::Material;
use crate::config::{
    COPPER_SELL_PRICE, DOKKAEBI_HAT_HELP_TEXT, DOKKAEBI_HAT_NAME, DOKKAEBI_HAT_PRICE, DOKKAEBI_HAT_SECONDS, DOKKAEBI_HAT_WARNING_SECONDS,
    PLAYER_CLUB_HELP_TEXT, PLAYER_CLUB_NAME, PLAYER_CLUB_PRICE, SHOP_ALREADY_OWNED_TEXT, USE_HAT_ALREADY_ON_TEXT, DIAMOND_ARMOR_NAME, DIA_RARELITE_ARMOR_SECONDS, ENDER_FRUIT_ALREADY_EATEN_TEXT, USE_HEALTH_FULL_TEXT, USE_NONE_LEFT_TEXT,
    SHOP_BETTER_ARMOR_ON_TEXT, USE_ALREADY_WEARING_TEXT, USE_NO_DOKKAEBI_NEAR_TEXT, USE_ONLY_IN_MONSTER_WORLD_TEXT,
    USE_NO_MONSTER_NEAR_TEXT, USE_NO_MONSTER_ON_SCREEN_TEXT, DIAMOND_ARMOR_PRICE, DIAMOND_ARMOR_SECONDS, GOLD_SELL_PRICE, HEALTH_POTION_NAME,
    HEALTH_POTION_PRICE, POISON_POTION_NAME, POISON_POTION_PRICE, RAINBOW_ARMOR_NAME, RAINBOW_ARMOR_PRICE, RAINBOW_ARMOR_SECONDS,
    SHOP_ALREADY_HAVE_TEXT, SHOP_NONE_TO_SELL_TEXT, SHOP_NOT_ENOUGH_COINS_TEXT, SILVER_SELL_PRICE, SKATES_NAME, SKATES_PRICE,
    SKATES_MORNINGS_WHEN_WORN_AT_NIGHT, SKATES_MORNINGS_WHEN_WORN_BY_DAY, SKATES_SPEED_MULTIPLIER,
};
use macroquad::math::Vec2;

/// 상점에서 파는 물건.
/// 칼·도끼·총은 팔지 않는다 (부모님 결정 2026-11-14): 도깨비 방망이가 아닌 무기는 미스·필드에서만 얻는다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShopItem {
    HealthPotion,
    PoisonPotion,
    Skates,
    RainbowArmor,
    DiamondArmor,
    /// 도깨비 방망이 (US-160). 도깨비 상점에서만 판다.
    DokkaebiClub,
    /// 도깨비 감투 (US-161). 도깨비 상점에서만 판다.
    DokkaebiHat,
}

/// 어느 상점인지. 파는 물건만 다르고 멈춤·사기·팔기는 같다.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ShopKind {
    /// 해변 집 (US-062)
    #[default]
    House,
    /// 몬스터 세계의 도깨비 상점 (US-160)
    Dokkaebi,
}

impl ShopKind {
    /// 이 상점이 파는 물건, 화면에 보여 주는 순서.
    pub fn items(self) -> &'static [ShopItem] {
        match self {
            ShopKind::House => &ShopItem::ALL,
            ShopKind::Dokkaebi => &[ShopItem::DokkaebiClub, ShopItem::DokkaebiHat],
        }
    }
}

impl ShopItem {
    /// 집 상점의 물건, 화면에 보여 주는 순서. 도깨비 상점은 `ShopKind::items`로 본다.
    pub const ALL: [ShopItem; 5] = [
        ShopItem::HealthPotion,
        ShopItem::PoisonPotion,
        ShopItem::Skates,
        ShopItem::RainbowArmor,
        ShopItem::DiamondArmor,
    ];

    /// 가격 (코인).
    pub fn price(self) -> u32 {
        match self {
            ShopItem::HealthPotion => HEALTH_POTION_PRICE,
            ShopItem::PoisonPotion => POISON_POTION_PRICE,
            ShopItem::Skates => SKATES_PRICE,
            ShopItem::RainbowArmor => RAINBOW_ARMOR_PRICE,
            ShopItem::DiamondArmor => DIAMOND_ARMOR_PRICE,
            ShopItem::DokkaebiClub => PLAYER_CLUB_PRICE,
            ShopItem::DokkaebiHat => DOKKAEBI_HAT_PRICE,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            ShopItem::HealthPotion => HEALTH_POTION_NAME,
            ShopItem::PoisonPotion => POISON_POTION_NAME,
            ShopItem::Skates => SKATES_NAME,
            ShopItem::RainbowArmor => RAINBOW_ARMOR_NAME,
            ShopItem::DiamondArmor => DIAMOND_ARMOR_NAME,
            ShopItem::DokkaebiClub => PLAYER_CLUB_NAME,
            ShopItem::DokkaebiHat => DOKKAEBI_HAT_NAME,
        }
    }

    /// 상점과 가방에 보여 줄 한 줄 설명. 도깨비 상점 물건에만 있다.
    pub fn description(self) -> Option<&'static str> {
        match self {
            ShopItem::DokkaebiClub => Some(PLAYER_CLUB_HELP_TEXT),
            ShopItem::DokkaebiHat => Some(DOKKAEBI_HAT_HELP_TEXT),
            _ => None,
        }
    }
}

/// 가방에 넣고 들고 다니다 쓰는 포션 (US-071).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Potion {
    Health,
    Poison,
}

/// 입으면 무적인 갑옷 (US-070).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Armor {
    Rainbow,
    Diamond,
    /// 다이아레어라이트 갑옷 (US-158). 팔지 않고 도깨비 60마리 상으로만 얻는다.
    DiaRarelite,
}

impl Armor {
    /// 무적 시간 (게임 속 초, 임시-26).
    pub fn seconds(self) -> f32 {
        match self {
            Armor::Rainbow => RAINBOW_ARMOR_SECONDS,
            Armor::Diamond => DIAMOND_ARMOR_SECONDS,
            Armor::DiaRarelite => DIA_RARELITE_ARMOR_SECONDS,
        }
    }
}

/// 살 수 없는 이유.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CantBuy {
    NotEnoughCoins,
    AlreadyHave,
    /// 도깨비 방망이를 벌써 가졌거나, 도깨비 감투가 가방에 있거나 쓰고 있다 (US-160·161)
    AlreadyOwned,
    /// 입고 있는 다이아레어라이트 갑옷이 이 갑옷보다 오래 남았다 (US-158)
    BetterArmorOn,
}

impl CantBuy {
    pub fn text(self) -> &'static str {
        match self {
            CantBuy::NotEnoughCoins => SHOP_NOT_ENOUGH_COINS_TEXT,
            CantBuy::AlreadyHave => SHOP_ALREADY_HAVE_TEXT,
            CantBuy::AlreadyOwned => SHOP_ALREADY_OWNED_TEXT,
            CantBuy::BetterArmorOn => SHOP_BETTER_ARMOR_ON_TEXT,
        }
    }
}

/// 손에 들지 않고 바로 쓰는 물건 (부모님 결정 2026-11-14): 포션 둘, 주사기총, 엔더열매.
/// 개수는 `Game::pocket_count`, 쓸 수 없는 이유는 `Game::why_cant_use`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pocket {
    Potion(Potion),
    SyringeGun,
    EnderFruit,
}

impl Pocket {
    /// 표시판·가방 순서 (왼쪽부터)
    pub const ALL: [Pocket; 4] = [Pocket::Potion(Potion::Health), Pocket::Potion(Potion::Poison), Pocket::SyringeGun, Pocket::EnderFruit];
}

/// 쓰는 물건을 쓸 수 없는 이유 (부모님 결정 2026-11-15). 화면은 `text()`를 안내 글로 보인다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CantUse {
    /// 하나도 없다
    NoneLeft,
    /// 체력 포션: 체력이 가득하다
    HealthFull,
    /// 독약 포션: `POISON_RANGE` 안에 몬스터가 없다
    NoMonsterNear,
    /// 주사기총: 화면에 몬스터가 없다 (동굴 안 포함)
    NoMonsterOnScreen,
    /// 엔더열매: 힘이 벌써 있다
    AlreadyEaten,
    /// 도깨비 골 큐브: 몬스터 세계가 아니다
    OnlyInMonsterWorld,
    /// 도깨비 골 큐브: `CUBE_CATCH_RANGE` 안에 도깨비가 없다
    NoDokkaebiNear,
    /// 다이아레어라이트 갑옷: 벌써 입고 있다
    AlreadyWearing,
    /// 도깨비 감투: 벌써 쓰고 있다
    HatAlreadyOn,
}

impl CantUse {
    pub fn text(self) -> &'static str {
        match self {
            CantUse::NoneLeft => USE_NONE_LEFT_TEXT,
            CantUse::HealthFull => USE_HEALTH_FULL_TEXT,
            CantUse::NoMonsterNear => USE_NO_MONSTER_NEAR_TEXT,
            CantUse::NoMonsterOnScreen => USE_NO_MONSTER_ON_SCREEN_TEXT,
            CantUse::AlreadyEaten => ENDER_FRUIT_ALREADY_EATEN_TEXT,
            CantUse::OnlyInMonsterWorld => USE_ONLY_IN_MONSTER_WORLD_TEXT,
            CantUse::NoDokkaebiNear => USE_NO_DOKKAEBI_NEAR_TEXT,
            CantUse::AlreadyWearing => USE_ALREADY_WEARING_TEXT,
            CantUse::HatAlreadyOn => USE_HAT_ALREADY_ON_TEXT,
        }
    }
}

/// 팔 수 없는 이유.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CantSell {
    /// 가진 것이 0개다. 철광석처럼 팔지 않는 것도 이것이다.
    NoneToSell,
}

impl CantSell {
    pub fn text(self) -> &'static str {
        match self {
            CantSell::NoneToSell => SHOP_NONE_TO_SELL_TEXT,
        }
    }
}

/// 상점 화면의 사기 줄 하나.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BuyRow {
    pub item: ShopItem,
    pub name: &'static str,
    pub price: u32,
    pub can_buy: bool,
    /// 살 수 없으면 그 이유 (`text()`로 문구).
    pub reason: Option<CantBuy>,
}

/// 상점 화면의 팔기 줄 하나.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SellRow {
    pub material: Material,
    pub name: &'static str,
    pub price: u32,
    /// 가방에 가진 개수.
    pub count: u32,
    pub can_sell: bool,
    pub reason: Option<CantSell>,
}

/// 파는 광물, 팔기 줄 순서 (임시-38). 철광석은 없다.
pub const SELLABLE: [Material; 3] = [Material::Gold, Material::Silver, Material::Copper];

/// 광물 파는 값. 팔지 않는 것은 None이다.
pub fn sell_price(material: Material) -> Option<u32> {
    match material {
        Material::Gold => Some(GOLD_SELL_PRICE),
        Material::Silver => Some(SILVER_SELL_PRICE),
        Material::Copper => Some(COPPER_SELL_PRICE),
        // 새 광물은 팔지 않는다 (임시-48, 아직 묻지 않았음).
        Material::Wood | Material::Iron | Material::Ruby | Material::Emerald | Material::Diamond => None,
    }
}

/// 상점에서 생긴 일과 산 물건을 쓴 일. `Game::take_shop_events`로 받는다 (GameEvent와 따로).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ShopEvent {
    /// 집 문이나 도깨비 상점 문으로 들어갔다. 어느 상점인지는 `Shop::kind`.
    Opened,
    /// 체력 포션을 썼다. `at`은 주인공 몸 가운데, `healed`는 찬 체력.
    HealthPotionUsed { at: Vec2, healed: u32 },
    /// 독약 포션을 뿌렸다 (초록 구름). `at`은 주인공 몸 가운데, `monsters`는 독에 걸린 몬스터 수.
    PoisonSprayed { at: Vec2, monsters: u32 },
    /// 06:00가 되어 스케이트가 벗겨졌다.
    SkatesOff,
    /// 갑옷 시간이 끝났다.
    ArmorOff,
    /// 도깨비 감투를 썼다 (`DOKKAEBI_HAT_ON_TEXT`). `at`은 주인공 몸 가운데.
    HatPutOn { at: Vec2 },
    /// 감투가 `DOKKAEBI_HAT_WARNING_SECONDS`초 뒤에 사라진다 (`DOKKAEBI_HAT_ALMOST_OFF_TEXT`). 감투마다 한 번 온다.
    HatAlmostOff,
    /// 감투가 사라졌고 몬스터가 다시 본다 (`DOKKAEBI_HAT_OFF_TEXT`).
    HatOff,
}

/// 상점 화면과 산 물건. 새 게임을 하면 새로 만든다 (저장은 M9).
#[derive(Debug, Clone, Default)]
pub struct Shop {
    is_open: bool,
    kind: ShopKind,
    health_potions: u32,
    poison_potions: u32,
    skates_on: bool,
    /// 스케이트가 벗겨질 때까지 남은 06:00 수.
    skate_mornings_left: u32,
    armor: Option<Armor>,
    armor_seconds_left: f32,
    /// 가방에 있는 도깨비 감투 수.
    hats: u32,
    /// 쓴 감투가 사라질 때까지 남은 실제 초. 안 썼으면 0.
    hat_seconds_left: f32,
}

impl Shop {
    pub fn is_open(&self) -> bool {
        self.is_open
    }

    /// 집 상점을 연다. 게임은 `open_kind`를 쓰고, 이것은 시험이 쓴다.
    #[allow(dead_code)]
    pub fn open(&mut self) {
        self.open_kind(ShopKind::House);
    }

    pub fn open_kind(&mut self, kind: ShopKind) {
        self.kind = kind;
        self.is_open = true;
    }

    /// 열려 있는 상점. 닫혀 있으면 마지막에 연 상점이다.
    pub fn kind(&self) -> ShopKind {
        self.kind
    }

    pub fn close(&mut self) {
        self.is_open = false;
    }

    /// 가방에 있는 포션 개수.
    pub fn potions(&self, potion: Potion) -> u32 {
        match potion {
            Potion::Health => self.health_potions,
            Potion::Poison => self.poison_potions,
        }
    }

    pub fn add_potion(&mut self, potion: Potion) {
        *self.potion_count(potion) += 1;
    }

    /// 포션 하나를 쓴다. 없으면 그대로다.
    pub fn take_potion(&mut self, potion: Potion) {
        let count = self.potion_count(potion);
        *count = count.saturating_sub(1);
    }

    fn potion_count(&mut self, potion: Potion) -> &mut u32 {
        match potion {
            Potion::Health => &mut self.health_potions,
            Potion::Poison => &mut self.poison_potions,
        }
    }

    pub fn has_skates(&self) -> bool {
        self.skates_on
    }

    /// 낮에 신는다: 다음 06:00에 벗겨진다.
    pub fn put_on_skates(&mut self) {
        self.put_on_skates_when(false);
    }

    /// 스케이트를 신는다. 밤(18:00~06:00)에 신으면 하루 더 지난 06:00에 벗겨진다 (부모님 결정 2026-11-21).
    pub fn put_on_skates_when(&mut self, at_night: bool) {
        self.skates_on = true;
        self.skate_mornings_left =
            if at_night { SKATES_MORNINGS_WHEN_WORN_AT_NIGHT } else { SKATES_MORNINGS_WHEN_WORN_BY_DAY };
    }

    /// 06:00에 부른다. 벗을 아침이 되었으면 벗고 true. 아직이면 남은 아침만 하나 줄고 false.
    pub fn take_off_skates(&mut self) -> bool {
        if !self.skates_on {
            return false;
        }
        self.skate_mornings_left = self.skate_mornings_left.saturating_sub(1);
        if self.skate_mornings_left > 0 {
            return false;
        }
        self.skates_on = false;
        true
    }

    /// 걷는 빠르기에 곱하는 수: 스케이트를 신으면 `SKATES_SPEED_MULTIPLIER`, 아니면 1.
    pub fn walk_speed_multiplier(&self) -> f32 {
        if self.skates_on {
            SKATES_SPEED_MULTIPLIER
        } else {
            1.0
        }
    }

    /// 입고 있는 갑옷.
    pub fn armor(&self) -> Option<Armor> {
        self.armor
    }

    /// 갑옷 남은 시간 (게임 속 초). 안 입었으면 0이다.
    pub fn armor_seconds_left(&self) -> f32 {
        self.armor_seconds_left
    }

    /// 갑옷을 입는다. 입고 있었으면 새 갑옷으로 바뀌고 시간도 새 갑옷의 시간으로 다시 시작한다.
    pub fn put_on_armor(&mut self, armor: Armor) {
        self.armor = Some(armor);
        self.armor_seconds_left = armor.seconds();
    }

    /// 입고 있는 다이아레어라이트 갑옷이 새로 얻을 `armor`보다 오래 남았으면 true: 바꾸면 손해라서 바꾸지 않는다 (US-158).
    /// 상점 갑옷끼리는 늘 새것으로 바뀐다 (D92).
    pub fn has_better_armor_than(&self, armor: Armor) -> bool {
        self.armor == Some(Armor::DiaRarelite) && armor.seconds() < self.armor_seconds_left
    }

    /// 갑옷 시간을 게임 속 `game_dt`초 흘린다. 이번에 끝났으면 true.
    pub fn wear_armor(&mut self, game_dt: f32) -> bool {
        if self.armor.is_none() {
            return false;
        }
        self.armor_seconds_left = (self.armor_seconds_left - game_dt.max(0.0)).max(0.0);
        if self.armor_seconds_left > 0.0 {
            return false;
        }
        self.armor = None;
        true
    }

    /// 가방에 있는 도깨비 감투 수. 쓰고 있는 것은 세지 않는다.
    pub fn hats(&self) -> u32 {
        self.hats
    }

    pub fn add_hat(&mut self) {
        self.hats += 1;
    }

    /// 쓴 감투가 사라질 때까지 남은 실제 초. 빨리감기 배수로 나누지 않는다. 안 썼으면 0이다.
    pub fn hat_seconds_left(&self) -> f32 {
        self.hat_seconds_left
    }

    pub fn is_hat_on(&self) -> bool {
        self.hat_seconds_left > 0.0
    }

    /// 감투 하나를 쓴다. 없거나 벌써 쓰고 있으면 그대로 false.
    pub fn put_on_hat(&mut self) -> bool {
        if self.hats == 0 || self.is_hat_on() {
            return false;
        }
        self.hats -= 1;
        self.hat_seconds_left = DOKKAEBI_HAT_SECONDS;
        true
    }

    /// 감투 시간을 실제 `dt`초 흘린다. 이번에 끝났으면 `HatOff`, 곧 끝날 때가 되었으면 `HatAlmostOff`.
    pub fn wear_hat(&mut self, dt: f32) -> Option<ShopEvent> {
        let before = self.hat_seconds_left;
        if before <= 0.0 {
            return None;
        }
        self.hat_seconds_left = (before - dt.max(0.0)).max(0.0);
        if self.hat_seconds_left <= 0.0 {
            Some(ShopEvent::HatOff)
        } else if before > DOKKAEBI_HAT_WARNING_SECONDS && self.hat_seconds_left <= DOKKAEBI_HAT_WARNING_SECONDS {
            Some(ShopEvent::HatAlmostOff)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prices_are_what_the_child_chose() {
        let prices: Vec<u32> = ShopItem::ALL.iter().map(|item| item.price()).collect();
        assert_eq!(prices, vec![100, 100, 200, 500, 1000], "칼·도끼·총은 팔지 않는다");
    }

    #[test]
    fn iron_and_wood_are_not_for_sale() {
        assert_eq!(sell_price(Material::Iron), None);
        assert_eq!(sell_price(Material::Wood), None);
        assert_eq!(SELLABLE.map(sell_price), [Some(1000), Some(500), Some(200)]);
    }

    #[test]
    fn armor_runs_out_and_new_armor_restarts_the_time() {
        let mut shop = Shop::default();
        shop.put_on_armor(Armor::Diamond);
        assert!(!shop.wear_armor(DIAMOND_ARMOR_SECONDS - 1.0));
        shop.put_on_armor(Armor::Rainbow);
        assert_eq!(shop.armor_seconds_left(), RAINBOW_ARMOR_SECONDS, "새 갑옷의 시간으로 다시 시작");
        assert!(!shop.wear_armor(RAINBOW_ARMOR_SECONDS - 0.5));
        assert!(shop.wear_armor(1.0), "끝난 순간 한 번 true");
        assert_eq!(shop.armor(), None);
        assert!(!shop.wear_armor(1.0));
    }
}
