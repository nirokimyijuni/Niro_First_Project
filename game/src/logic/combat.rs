//! 싸움 규칙: 플레이어 체력(D2), 공격, 몬스터 내보내기, 맞기, 경험치와 레벨(D35), 아침 회복(D27).
//!
//! `Combat` 하나가 체력과 좀비·스켈레톤을 함께 들고 있다. 결과는 `CombatEvent`로 돌려주고,
//! 화면(로건)이 그걸 보고 "쓰러졌어요", "펑!" 같은 표시와 소리를 낸다.

use super::boxes::BoxMonster;
use super::dokkaebi::{Dokkaebi, Dokkaebis};
use super::monster::{pick_left_side, spawn_x_on_side, SeededRandom, Zombie, Zombies};
use super::player::Facing;
use super::skeleton::{ProjectileKind, Skeleton, SkeletonStage, Skeletons};
use super::world::{nearest_copy, really_overlaps, shortest_dx, World};
use crate::config::{
    BOX_MONSTER_WAIT_SECONDS, CITIZEN_BLAST_DAMAGE, CITIZEN_BLAST_RANGE, EXPERIENCE_PER_DEFEAT, EXPERIENCE_PER_LEVEL, FORGET_DISTANCE,
    HOUSE_DOOR_REACH, MONSTERS_PER_SPAWN, MONSTERS_PER_SPAWN_MORE_EVERY_DAYS, MONSTERS_PER_SPAWN_MOST, MONSTER_MAX_MORE_PER_DAY,
    COMBAT_STEP_LIMIT, DOKKAEBI_CLUB_ATTACK, DOKKAEBI_HORN_ATTACK, DOKKAEBI_MAX_ON_SCREEN, DOKKAEBI_WIDTH, MONSTER_MAX_MOST, MONSTER_MAX_ON_SCREEN, PHYSICS_STEP_SECONDS,
    PLAYER_ATTACK_RANGE, PLAYER_HP_PER_LEVEL, POISON_DAMAGE, POISON_RANGE, PLAYER_HURT_INVINCIBLE_SECONDS, PLAYER_START_HP, SCREEN_WIDTH,
    SKELETON_SPAWN_CHANCE, SKELETON_WIDTH, SPAWN_SECONDS_SHORTER_PER_DAY, SPAWN_SECONDS_SHORTEST, ZOMBIE_ATTACK, ZOMBIE_FLOAT_CHANCE, ZOMBIE_MAX_ON_SCREEN,
    ZOMBIE_SPAWN_SECONDS, ZOMBIE_WIDTH,
};
use macroquad::math::{Rect, Vec2};

/// 화면(로건)이 보고 표시·소리를 낼 일. `at`은 몬스터(또는 화살·총알) 몸 가운데.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CombatEvent {
    /// 화면 끝에 좀비가 나타났다.
    ZombieAppeared { at: Vec2 },
    /// 공격이 맞았고 좀비는 아직 서 있다.
    ZombieHit { at: Vec2, hp_left: u32 },
    /// 공격으로 좀비가 쓰러졌다 ("쓰러졌어요"). 경험치를 준다.
    ZombieDefeated { at: Vec2 },
    /// 날아오른 좀비가 팔을 내려 펑 터졌다 ("펑!"). 경험치는 없다.
    ZombiePopped { at: Vec2 },
    /// 화면 끝에 스켈레톤이 나타났다.
    SkeletonAppeared { at: Vec2, stage: SkeletonStage },
    /// 공격이나 튕겨 온 화살·총알에 맞았고 스켈레톤은 아직 서 있다.
    SkeletonHit { at: Vec2, hp_left: u32 },
    /// 스켈레톤이 쓰러졌다 ("쓰러졌어요"). 경험치를 준다.
    SkeletonDefeated { at: Vec2 },
    /// 튕겨 오는 공격을 피해 스켈레톤이 뛰어올랐다.
    SkeletonDodged { at: Vec2 },
    /// 도깨비가 나타났다 (몬스터 세계나 `?qa`에서 불러냈을 때만).
    DokkaebiAppeared { at: Vec2 },
    /// 공격이 맞았고 도깨비는 아직 서 있다.
    DokkaebiHit { at: Vec2, hp_left: u32 },
    /// 도깨비가 쓰러졌다 ("도깨비가 쓰러졌어요"). 경험치를 주고, 코인은 `Game`이 떨어뜨린다.
    DokkaebiDefeated { at: Vec2 },
    /// 쓰러진 도깨비가 코인 `count`개를 떨어뜨렸고 이미 지갑에 들어왔다. `at`은 쓰러진 자리 (몸 가운데).
    /// 도깨비마다 하나씩 온다. 맵의 코인을 주운 `GameEvent::CoinsPicked`는 함께 오지 않는다.
    DokkaebiCoinsDropped { at: Vec2, count: u32 },
    /// 도깨비 방망이로 쓰러뜨린 몬스터가 동전 `count`개로 변했고 이미 지갑에 들어왔다 (US-160). `at`은 쓰러진 자리 (몸 가운데).
    /// 몬스터마다 하나씩 `…Defeated`와 함께 오고, 도깨비여도 `DokkaebiCoinsDropped`는 오지 않는다.
    MonsterTurnedIntoCoins { at: Vec2, count: u32 },
    /// 도깨비가 방망이를 내리쳤다. `at`은 방망이가 닿는 자리, 플레이어에게 닿았으면 `hit_player`
    /// (맞았어도 무적 시간이면 체력은 안 준다). 바로 뒤에 맞았을 때만 `PlayerHurt`가 온다.
    DokkaebiClubStruck { at: Vec2, hit_player: bool },
    /// 폭발 시민이 공격에 맞아 쓰러졌다. 펑도 경험치도 없다.
    CitizenDefeated { at: Vec2 },
    /// 절반 스켈레톤의 손이 플레이어에게 맞았다. 바로 뒤에 `PlayerHurt`가 온다.
    SkeletonHandHit { at: Vec2 },
    /// 스켈레톤이 화살이나 총알을 쐈다.
    ProjectileFired { at: Vec2, kind: ProjectileKind },
    /// 화살이나 총알이 상자에 맞아 튕겼다.
    ProjectileBounced { at: Vec2 },
    /// 경험치가 차서 레벨이 올랐다 ("레벨 업!"). `level`은 새 레벨.
    LevelUp { level: u32 },
    /// 플레이어가 몬스터에게 맞아 체력이 줄었다.
    PlayerHurt { amount: u32, hp_left: u32 },
    /// 체력이 0이 되어 쓰러졌다 (게임오버). 한 판에 한 번만 온다.
    PlayerDown,
    /// 아침이 오거나 (D27) 레벨이 올라서 체력이 다시 찼다.
    HealthRefilled,
}

/// 플레이어 체력.
pub struct PlayerHealth {
    hp: u32,
    max_hp: u32,
    invincible_seconds_left: f32,
    /// 갑옷을 입었으면 true (US-070). 이 동안 무엇에 맞아도 체력이 줄지 않는다. `Game`이 상점 갑옷을 보고 채운다.
    armored: bool,
}

impl PlayerHealth {
    pub fn new() -> PlayerHealth {
        PlayerHealth { hp: PLAYER_START_HP, max_hp: PLAYER_START_HP, invincible_seconds_left: 0.0, armored: false }
    }

    /// 갑옷을 입거나 벗는다.
    pub fn set_armored(&mut self, on: bool) {
        self.armored = on;
    }

    /// 체력 포션 (임시-27): `amount`만큼 차고 최대 체력을 넘지 않는다. 돌려주는 값: 실제로 찬 체력.
    pub fn heal(&mut self, amount: u32) -> u32 {
        if self.is_down() {
            return 0;
        }
        let healed = amount.min(self.max_hp - self.hp);
        self.hp += healed;
        healed
    }

    pub fn hp(&self) -> u32 {
        self.hp
    }

    pub fn max_hp(&self) -> u32 {
        self.max_hp
    }

    pub fn is_down(&self) -> bool {
        self.hp == 0
    }

    /// 맞은 뒤 다시 안 맞는 시간이면 true. 이 동안 캐릭터가 깜빡인다.
    pub fn is_invincible(&self) -> bool {
        self.invincible_seconds_left > 0.0
    }

    fn can_be_hit(&self) -> bool {
        !self.is_invincible() && !self.is_down() && !self.armored
    }

    /// 수학 문제를 틀렸을 때: `amount`만큼 준다. 0이면 쓰러진다. 무적 시간은 생기지 않는다 (D67, 부모님 답).
    pub fn lose_from_quiz(&mut self, amount: u32) {
        self.hp = self.hp.saturating_sub(amount);
    }

    /// `seconds`초 동안 다치지 않는다. 더 길게 남은 무적 시간은 줄지 않는다.
    pub fn stay_safe_for(&mut self, seconds: f32) {
        self.invincible_seconds_left = self.invincible_seconds_left.max(seconds);
    }

    /// `amount`만큼 맞는다. `can_be_hit`일 때만 부른다.
    fn take_hit(&mut self, amount: u32) {
        self.hp = self.hp.saturating_sub(amount);
        self.invincible_seconds_left = PLAYER_HURT_INVINCIBLE_SECONDS;
    }
}

impl Default for PlayerHealth {
    fn default() -> PlayerHealth {
        PlayerHealth::new()
    }
}

/// 플레이어 앞쪽의 맨손 공격이 닿는 네모. 높이는 플레이어 키만큼.
pub fn attack_box(player_rect: Rect, facing: Facing) -> Rect {
    attack_box_with_range(player_rect, facing, PLAYER_ATTACK_RANGE)
}

/// 플레이어 앞쪽 `range`까지 닿는 네모 (US-053: 무기마다 다르다).
pub fn attack_box_with_range(player_rect: Rect, facing: Facing, range: f32) -> Rect {
    let x = match facing {
        Facing::Right => player_rect.x + player_rect.w,
        Facing::Left => player_rect.x - range,
    };
    Rect::new(x, player_rect.y, range, player_rect.h)
}

/// 몸이 겹쳐 있어도 등 뒤는 맞지 않게, 가운데가 바라보는 쪽에 있는지 본다.
fn is_in_front(player_rect: Rect, facing: Facing, target: Rect) -> bool {
    match facing {
        Facing::Right => target.center().x >= player_rect.center().x,
        Facing::Left => target.center().x <= player_rect.center().x,
    }
}

/// 공격 범위 안이고 바라보는 쪽에 있으면 맞는다. 이음매 너머도 닿는다.
pub fn is_reached(player_rect: Rect, facing: Facing, range: f32, target: Rect) -> bool {
    let target = nearest_copy(target, player_rect.center().x);
    attack_box_with_range(player_rect, facing, range).overlaps(&target) && is_in_front(player_rect, facing, target)
}

/// 집 문 바로 앞에 섰는지 (부모님 결정 2026-11-15): 몸 가운데가 문 폭 안이거나 문 좌우 `HOUSE_DOOR_REACH` 안.
/// 바라보는 쪽은 상관없다. 이음매 너머도 본다.
pub fn is_in_front_of_door(player_rect: Rect, door: Rect) -> bool {
    let door = nearest_copy(door, player_rect.center().x);
    let x = player_rect.center().x;
    door.x - HOUSE_DOOR_REACH <= x && x <= door.x + door.w + HOUSE_DOOR_REACH
}

/// 몸 가운데가 `at`에서 `POISON_RANGE` 안이면 true (독약 포션 거리). 이음매 너머도 닿는다.
fn is_body_in_poison_range(body: Rect, at: Vec2) -> bool {
    nearest_copy(body, at.x).center().distance(at) <= POISON_RANGE
}

/// 몸이 화면(`screen_left` ~ `screen_left + SCREEN_WIDTH`)에 조금이라도 보이면 true. 이음매 너머도 본다.
fn is_body_on_screen(body: Rect, screen_left: f32) -> bool {
    let body = nearest_copy(body, screen_left + SCREEN_WIDTH / 2.0);
    body.x + body.w > screen_left && body.x < screen_left + SCREEN_WIDTH
}

/// 바라보는 쪽과 등 뒤 모두, 몸 양옆 `range` 안에 닿는지 (캐기·쓰기, 임시-16, 임시-36). 이음매 너머도 닿는다.
pub fn is_reached_on_either_side(player_rect: Rect, range: f32, target: Rect) -> bool {
    let target = nearest_copy(target, player_rect.center().x);
    let both_sides = Rect::new(player_rect.x - range, player_rect.y, player_rect.w + range * 2.0, player_rect.h);
    both_sides.overlaps(&target)
}

/// 그날 몬스터가 나오는 정도 (날이 지날수록 많아진다, [임시] 부모님 요청 2026-11-21). 숫자는 config에 있다.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MonstersOnDay {
    /// 다음 차례까지 (초).
    pub spawn_seconds: f32,
    /// 한 차례에 나오는 수.
    pub per_spawn: usize,
    /// 좀비와 스켈레톤을 합쳐 함께 있을 수 있는 수.
    pub max_on_screen: usize,
    /// 좀비만 함께 있을 수 있는 수.
    pub max_zombies: usize,
}

impl MonstersOnDay {
    /// `day`일째(1부터) 값. 1일째는 `ZOMBIE_SPAWN_SECONDS`·`MONSTERS_PER_SPAWN`·`MONSTER_MAX_ON_SCREEN`·`ZOMBIE_MAX_ON_SCREEN` 그대로다.
    pub fn for_day(day: u32) -> MonstersOnDay {
        let days_after_first = day.max(1) - 1;
        let spawn_seconds =
            (ZOMBIE_SPAWN_SECONDS - SPAWN_SECONDS_SHORTER_PER_DAY * days_after_first as f32).max(SPAWN_SECONDS_SHORTEST);
        let per_spawn =
            (MONSTERS_PER_SPAWN + (days_after_first / MONSTERS_PER_SPAWN_MORE_EVERY_DAYS) as usize).min(MONSTERS_PER_SPAWN_MOST);
        let max_on_screen =
            (MONSTER_MAX_ON_SCREEN + MONSTER_MAX_MORE_PER_DAY * days_after_first as usize).min(MONSTER_MAX_MOST);
        let max_zombies = ZOMBIE_MAX_ON_SCREEN * max_on_screen / MONSTER_MAX_ON_SCREEN;
        MonstersOnDay { spawn_seconds, per_spawn, max_on_screen, max_zombies }
    }
}

/// 한 판의 싸움 상태. 새 게임을 하면 새로 만든다.
pub struct Combat {
    pub health: PlayerHealth,
    pub zombies: Zombies,
    pub skeletons: Skeletons,
    /// 도깨비 (US-147). 밤 몬스터 규칙으로는 나오지 않고 `spawn_dokkaebi`로만 나온다. 일반 몬스터 마릿수에 들지 않는다.
    pub dokkaebis: Dokkaebis,
    /// 플레이어 레벨이자 몬스터 레벨 (D3: 같이 오른다). 1부터.
    pub level: u32,
    /// 지금 레벨에서 모은 경험치. `EXPERIENCE_PER_LEVEL`이 되면 레벨이 오르고 0으로 돌아간다.
    pub experience: u32,
    /// 이번 판에 해치운 몬스터 수 (D64). 경험치를 준 몬스터만 센다.
    pub monsters_defeated: u32,
    /// 경험치를 준 몬스터 수 (깜짝 미션 "몬스터 물리치기", 임시-52). 한꺼번에 쓰러뜨리기 점수는 들지 않는다.
    pub monsters_given_experience: u32,
    /// 나올 차례에 스켈레톤이 나올 확률. 테스트는 0으로 두어 좀비만 있는 밤을 만든다.
    pub skeleton_chance: f32,
    /// 지금 며칠째인지 (1부터). 날이 지날수록 몬스터가 많아진다 (`MonstersOnDay`). `Game`이 시계를 보고 채운다.
    pub day_number: u32,
    /// 도깨비 감투를 써서 몬스터가 플레이어를 못 보면 true (US-161). 다가오지도 때리지도 않고, 날아오던 화살은 몸을 지나간다.
    /// `Game`이 감투를 보고 채운다. 폭발 시민의 펑은 몬스터가 아니라서 그대로 맞는다.
    pub player_is_hidden: bool,
    seconds_to_next_spawn: f32,
    random: SeededRandom,
    was_night: bool,
}

impl Combat {
    /// `seed`가 같으면 나오는 몬스터와 나오는 쪽, 날아오르는 좀비가 늘 똑같다.
    /// 처음에는 몬스터가 없고, 밤이 되면 첫 몬스터가 바로 나온다.
    pub fn new(seed: u32) -> Combat {
        Combat {
            health: PlayerHealth::new(),
            zombies: Zombies::new(),
            skeletons: Skeletons::new(),
            dokkaebis: Dokkaebis::new(),
            level: 1,
            experience: 0,
            monsters_defeated: 0,
            monsters_given_experience: 0,
            skeleton_chance: SKELETON_SPAWN_CHANCE,
            day_number: 1,
            player_is_hidden: false,
            seconds_to_next_spawn: 0.0,
            random: SeededRandom::new(seed),
            was_night: false,
        }
    }

    /// 한 프레임 진행. 쓰러진 뒤에는 아무것도 움직이지 않는다 (US-043).
    pub fn update(&mut self, dt: f32, is_night: bool, player_rect: Rect, world: &World) -> Vec<CombatEvent> {
        let mut events = Vec::new();
        if self.health.is_down() {
            return events;
        }

        if self.was_night && !is_night {
            self.zombies.list.clear();
            self.skeletons.clear();
            self.seconds_to_next_spawn = 0.0;
            self.health.hp = self.health.max_hp;
            events.push(CombatEvent::HealthRefilled);
        }
        self.was_night = is_night;

        // 시간을 잘게 나눠서 움직인다 → 프레임이 길어도 몬스터나 화살이 상자를 뚫지 않는다.
        let mut time_left = dt.max(0.0);
        // 횟수 제한: 한도(COMBAT_STEP_LIMIT)에 걸리면 남은 시간은 버린다 (inf·아주 큰 dt에서도 끝난다).
        for _ in 0..COMBAT_STEP_LIMIT {
            if !(time_left > 0.0) || self.health.is_down() {
                break;
            }
            let step = time_left.min(PHYSICS_STEP_SECONDS);
            self.health.invincible_seconds_left = (self.health.invincible_seconds_left - step).max(0.0);
            self.hurt_poisoned_monsters(step, &mut events);
            // 밤에만 화면 밖에서 나온다. 낮에는 상자에서 나온 몬스터만 있다 (임시-69: 낮에도 나온다).
            if is_night {
                self.spawn_monster_when_ready(step, player_rect, world, &mut events);
            }
            let seen_x = (!self.player_is_hidden).then_some(player_rect.center().x);
            self.zombies.step(step, seen_x, world, &mut events);
            let defeated = self.skeletons.step(step, seen_x, world, &mut events);
            self.gain_experience(defeated, &mut events);
            self.defeat_skeletons_touching(player_rect, &mut events);
            if !self.player_is_hidden {
                self.get_hurt_by_touching_zombie(player_rect, &mut events);
                self.get_hurt_by_skeletons(player_rect, &mut events);
            }
            self.step_dokkaebis(step, player_rect, world, &mut events);
            time_left -= step;
        }
        self.forget_far_monsters(player_rect.center().x);
        events
    }

    /// 몬스터 세계에 들어왔다 (US-153): `centers` 자리마다 도깨비가 하나씩 서 있다. 전에 있던 도깨비는 없어진다.
    pub fn meet_dokkaebis(&mut self, centers: &[f32], ground_y: f32) {
        let day = self.day_number;
        self.dokkaebis.list = centers.iter().map(|x| Dokkaebi::new_on_day(day, x - DOKKAEBI_WIDTH / 2.0, ground_y)).collect();
        // 몬스터 세계는 밤에만 있다. 돌아온 아침에 `update`가 체력 채우기와 밤 몬스터 치우기를 한다.
        self.was_night = true;
    }

    /// 몬스터 세계에서의 한 프레임: 도깨비만 움직인다. 원래 맵의 좀비·스켈레톤과 나오는 차례는 그대로 멈춰 있다.
    pub fn update_only_dokkaebis(&mut self, dt: f32, player_rect: Rect, ground: &World) -> Vec<CombatEvent> {
        let mut events = Vec::new();
        let mut time_left = dt.max(0.0);
        // `update`와 같은 횟수 제한이다.
        for _ in 0..COMBAT_STEP_LIMIT {
            if time_left <= 0.0 || self.health.is_down() {
                break;
            }
            let step = time_left.min(PHYSICS_STEP_SECONDS);
            self.health.invincible_seconds_left = (self.health.invincible_seconds_left - step).max(0.0);
            self.hurt_poisoned_dokkaebis(step, &mut events);
            self.step_dokkaebis(step, player_rect, ground, &mut events);
            time_left -= step;
        }
        events
    }

    /// 임시-3: 뒤에 남은 몬스터가 마릿수를 채우지 않게 조용히 치운다. 경험치는 없다.
    fn forget_far_monsters(&mut self, player_x: f32) {
        self.zombies.list.retain(|z| shortest_dx(player_x, z.rect().center().x).abs() <= FORGET_DISTANCE);
        self.skeletons.forget_far_away(player_x);
        self.dokkaebis.forget_far_away(player_x);
    }

    /// 공격 버튼을 "새로" 눌렀을 때 한 번 부른다. `range` 안의 몬스터가 모두 체력 `attack`씩 줄어든다.
    pub fn attack_with(&mut self, player_rect: Rect, facing: Facing, attack: u32, range: f32) -> Vec<CombatEvent> {
        let mut events = Vec::new();
        if self.health.is_down() {
            return events;
        }
        let mut defeated = 0;
        self.zombies.list.retain_mut(|zombie| {
            let body = zombie.rect();
            if !is_reached(player_rect, facing, range, body) {
                return true;
            }
            zombie.take_hit(attack);
            if zombie.hp == 0 {
                events.push(CombatEvent::ZombieDefeated { at: body.center() });
                defeated += 1;
                return false;
            }
            events.push(CombatEvent::ZombieHit { at: body.center(), hp_left: zombie.hp });
            true
        });
        self.skeletons.list.retain_mut(|skeleton| {
            if !is_reached(player_rect, facing, range, skeleton.rect()) {
                return true;
            }
            events.push(skeleton.take_hit(attack));
            if skeleton.hp == 0 {
                defeated += 1;
            }
            skeleton.hp > 0
        });
        self.dokkaebis.list.retain_mut(|dokkaebi| {
            let body = dokkaebi.rect();
            if !is_reached(player_rect, facing, range, body) {
                return true;
            }
            dokkaebi.take_hit(attack);
            if dokkaebi.hp == 0 {
                events.push(CombatEvent::DokkaebiDefeated { at: body.center() });
                defeated += 1;
                return false;
            }
            events.push(CombatEvent::DokkaebiHit { at: body.center(), hp_left: dokkaebi.hp });
            true
        });
        self.gain_experience(defeated, &mut events);
        events
    }

    /// 몬스터 몸이 `area`에 닿았는지. 떠오른 좀비도 몸이 닿으면 닿은 것이다 (US-054).
    pub fn any_monster_touches(&self, area: Rect) -> bool {
        self.zombies.list.iter().any(|z| really_overlaps(z.rect(), area))
            || self.skeletons.list.iter().any(|s| really_overlaps(s.rect(), area))
            || self.dokkaebis.list.iter().any(|d| really_overlaps(d.rect(), area))
    }

    /// 시민이 `at`에서 펑 터진다: 가까운 플레이어는 체력이 줄고, 가까운 몬스터는 쓰러진다.
    /// 경험치는 없다 (임시-9).
    pub fn citizen_blast(&mut self, at: Vec2, player_rect: Rect) -> Vec<CombatEvent> {
        let mut events = Vec::new();
        let is_near = |body: Rect| nearest_copy(body, at.x).center().distance(at) <= CITIZEN_BLAST_RANGE;
        if is_near(player_rect) {
            self.hurt_player(CITIZEN_BLAST_DAMAGE, &mut events);
        }
        self.zombies.list.retain(|zombie| {
            let near = is_near(zombie.rect());
            if near {
                events.push(CombatEvent::ZombieDefeated { at: zombie.rect().center() });
            }
            !near
        });
        self.skeletons.list.retain(|skeleton| {
            let near = is_near(skeleton.rect());
            if near {
                events.push(CombatEvent::SkeletonDefeated { at: skeleton.rect().center() });
            }
            !near
        });
        self.dokkaebis.list.retain(|dokkaebi| {
            let near = is_near(dokkaebi.rect());
            if near {
                events.push(CombatEvent::DokkaebiDefeated { at: dokkaebi.rect().center() });
            }
            !near
        });
        events
    }

    /// 독약 포션 (임시-28): 몸 가운데가 `at`에서 `POISON_RANGE` 안인 몬스터가 독에 걸린다. 이음매 너머도 닿는다.
    /// 시민과 미스는 몬스터가 아니라서 아무 일이 없다. 돌려주는 값: 범위 안 몬스터 수 (0이면 아무 일도 없다).
    pub fn spray_poison(&mut self, at: Vec2) -> u32 {
        let is_near = |body: Rect| is_body_in_poison_range(body, at);
        let mut count = 0;
        for zombie in self.zombies.list.iter_mut().filter(|z| is_near(z.rect())) {
            zombie.poison.start();
            count += 1;
        }
        for skeleton in self.skeletons.list.iter_mut().filter(|s| is_near(s.rect())) {
            skeleton.poison.start();
            count += 1;
        }
        for dokkaebi in self.dokkaebis.list.iter_mut().filter(|d| is_near(d.rect())) {
            dokkaebi.poison.start();
            count += 1;
        }
        count
    }

    /// 독에 걸린 몬스터는 `POISON_TICK_SECONDS`마다 체력이 `POISON_DAMAGE` 준다. 쓰러지면 경험치를 준다.
    fn hurt_poisoned_monsters(&mut self, step: f32, events: &mut Vec<CombatEvent>) {
        let mut defeated = 0;
        self.zombies.list.retain_mut(|zombie| {
            if !zombie.poison.tick(step) {
                return true;
            }
            zombie.take_hit(POISON_DAMAGE);
            let at = zombie.rect().center();
            if zombie.hp == 0 {
                events.push(CombatEvent::ZombieDefeated { at });
                defeated += 1;
                return false;
            }
            events.push(CombatEvent::ZombieHit { at, hp_left: zombie.hp });
            true
        });
        self.skeletons.list.retain_mut(|skeleton| {
            if !skeleton.poison.tick(step) {
                return true;
            }
            events.push(skeleton.take_hit(POISON_DAMAGE));
            if skeleton.hp == 0 {
                defeated += 1;
            }
            skeleton.hp > 0
        });
        self.gain_experience(defeated, events);
        self.hurt_poisoned_dokkaebis(step, events);
    }

    fn hurt_poisoned_dokkaebis(&mut self, step: f32, events: &mut Vec<CombatEvent>) {
        let mut defeated = 0;
        self.dokkaebis.list.retain_mut(|dokkaebi| {
            if !dokkaebi.poison.tick(step) {
                return true;
            }
            dokkaebi.take_hit(POISON_DAMAGE);
            let at = dokkaebi.rect().center();
            if dokkaebi.hp == 0 {
                events.push(CombatEvent::DokkaebiDefeated { at });
                defeated += 1;
                return false;
            }
            events.push(CombatEvent::DokkaebiHit { at, hp_left: dokkaebi.hp });
            true
        });
        self.gain_experience(defeated, events);
    }

    /// 주사기총·쿵 (임시-43): 몸이 화면(`screen_left` ~ `screen_left + SCREEN_WIDTH`)에 조금이라도 보이는
    /// 좀비와 스켈레톤이 모두 쓰러진다. 이음매 너머도 화면에 보이면 넣는다. 상자·벽에 막히지 않는다.
    /// 경험치를 주지 않고 "해치운 몬스터 수"에도 세지 않는다 (D80). 시민, 미스, 날아가는 화살·총알은 그대로다.
    pub fn sweep_monsters_on_screen(&mut self, screen_left: f32) -> Vec<CombatEvent> {
        let mut events = Vec::new();
        let on_screen = |body: Rect| is_body_on_screen(body, screen_left);
        self.zombies.list.retain(|zombie| {
            let hit = on_screen(zombie.rect());
            if hit {
                events.push(CombatEvent::ZombieDefeated { at: zombie.rect().center() });
            }
            !hit
        });
        self.skeletons.list.retain(|skeleton| {
            let hit = on_screen(skeleton.rect());
            if hit {
                events.push(CombatEvent::SkeletonDefeated { at: skeleton.rect().center() });
            }
            !hit
        });
        self.dokkaebis.list.retain(|dokkaebi| {
            let hit = on_screen(dokkaebi.rect());
            if hit {
                events.push(CombatEvent::DokkaebiDefeated { at: dokkaebi.rect().center() });
            }
            !hit
        });
        events
    }

    /// 독약을 뿌리면 걸릴 몬스터 수 (`spray_poison`과 같은 거리). 아무것도 바꾸지 않는다.
    pub fn count_monsters_in_poison_range(&self, at: Vec2) -> usize {
        self.monster_bodies().filter(|body| is_body_in_poison_range(*body, at)).count()
    }

    /// 화면에 보이는 몬스터 수 (`sweep_monsters_on_screen`과 같은 화면). 아무것도 바꾸지 않는다.
    pub fn count_monsters_on_screen(&self, screen_left: f32) -> usize {
        self.monster_bodies().filter(|body| is_body_on_screen(*body, screen_left)).count()
    }

    /// 좀비, 스켈레톤, 도깨비의 몸 상자.
    fn monster_bodies(&self) -> impl Iterator<Item = Rect> + '_ {
        self.zombies
            .list
            .iter()
            .map(|z| z.rect())
            .chain(self.skeletons.list.iter().map(|s| s.rect()))
            .chain(self.dokkaebis.list.iter().map(|d| d.rect()))
    }

    /// `at`에서 몸 가운데까지 `range` 안인 도깨비 번호, 가까운 순서. 이음매 너머도 본다.
    fn dokkaebis_near(&self, at: Vec2, range: f32) -> Vec<usize> {
        let distance = |body: Rect| nearest_copy(body, at.x).center().distance(at);
        let mut near: Vec<(f32, usize)> =
            self.dokkaebis.list.iter().enumerate().map(|(index, d)| (distance(d.rect()), index)).filter(|(away, _)| *away <= range).collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        near.into_iter().map(|(_, index)| index).collect()
    }

    /// `at` 둘레 `range` 안에 도깨비가 있으면 true.
    pub fn any_dokkaebi_near(&self, at: Vec2, range: f32) -> bool {
        !self.dokkaebis_near(at, range).is_empty()
    }

    /// 도깨비 골 큐브 (US-155): `at` 둘레 `range` 안의 도깨비를 가까운 순서로 `most`마리까지 없앤다.
    /// 돌려주는 값: 없어진 도깨비마다 있던 몸 가운데 (가까운 순서). 쓰러뜨린 것이 아니라서 경험치도 점수도 없다.
    pub fn catch_dokkaebis(&mut self, at: Vec2, range: f32, most: usize) -> Vec<Vec2> {
        let mut caught = self.dokkaebis_near(at, range);
        caught.truncate(most);
        let spots = caught.iter().map(|index| self.dokkaebis.list[*index].rect().center()).collect();
        let mut index = 0;
        self.dokkaebis.list.retain(|_| {
            index += 1;
            !caught.contains(&(index - 1))
        });
        spots
    }

    /// 도깨비 하나를 땅 위 가운데가 `center_x`인 곳에 불러낸다 (`?qa`). 몬스터 세계는 `meet_dokkaebis`가 한꺼번에 부른다. 밤 몬스터 규칙은 이걸 부르지 않는다.
    /// 쓰러졌거나 이미 `DOKKAEBI_MAX_ON_SCREEN`마리 있으면 None. 일반 몬스터 마릿수에는 들지 않는다.
    pub fn spawn_dokkaebi(&mut self, center_x: f32, ground_y: f32) -> Option<CombatEvent> {
        if self.health.is_down() || self.dokkaebis.list.len() >= DOKKAEBI_MAX_ON_SCREEN {
            return None;
        }
        let dokkaebi = Dokkaebi::new_on_day(self.day_number, center_x - DOKKAEBI_WIDTH / 2.0, ground_y);
        let at = dokkaebi.rect().center();
        self.dokkaebis.list.push(dokkaebi);
        Some(CombatEvent::DokkaebiAppeared { at })
    }

    /// 도깨비를 움직이고, 방망이에 맞았으면 `DOKKAEBI_CLUB_ATTACK`만큼 줄인다. 뿔에 닿는 건 `DOKKAEBI_HORN_ATTACK`(0)이라 아무 일이 없다.
    fn step_dokkaebis(&mut self, step: f32, player_rect: Rect, world: &World, events: &mut Vec<CombatEvent>) {
        if self.dokkaebis.list.is_empty() {
            return;
        }
        if self.player_is_hidden {
            self.dokkaebis.stand_still(step);
            return;
        }
        if self.dokkaebis.step(step, player_rect, world, events) {
            self.hurt_player(DOKKAEBI_CLUB_ATTACK, events);
        }
        if DOKKAEBI_HORN_ATTACK != 0 && self.dokkaebis.any_horn_touches(player_rect) {
            self.hurt_player(DOKKAEBI_HORN_ATTACK, events);
        }
    }

    /// 한꺼번에 쓰러뜨린 점수 (D80): "해치운 몬스터 수"에 `points`를 한 번 더한다. 경험치·레벨은 그대로다.
    pub fn add_sweep_score(&mut self, points: u32) {
        self.monsters_defeated += points;
    }

    /// 레벨이 1 오른다: 최대 체력 +5 (D2), 몬스터도 같이 (D3), 체력은 바로 다 찬다 (아이가 정함).
    /// 쓰러진 뒤에는 오르지 않는다: 체력이 차면 일어나 버린다.
    pub fn level_up(&mut self) {
        if self.health.is_down() {
            return;
        }
        self.level += 1;
        self.health.max_hp += PLAYER_HP_PER_LEVEL;
        self.health.hp = self.health.max_hp;
    }

    /// 몬스터 `defeated`마리를 쓰러뜨린 경험치. 펑 터진 좀비는 여기 오지 않는다 (US-045).
    fn gain_experience(&mut self, defeated: u32, events: &mut Vec<CombatEvent>) {
        if self.health.is_down() {
            return;
        }
        self.monsters_defeated += defeated;
        self.monsters_given_experience += defeated;
        for _ in 0..defeated {
            self.experience += EXPERIENCE_PER_DEFEAT;
            if self.experience >= EXPERIENCE_PER_LEVEL {
                self.experience = 0;
                self.level_up();
                events.push(CombatEvent::LevelUp { level: self.level });
                events.push(CombatEvent::HealthRefilled);
            }
        }
    }

    /// 좀비와 스켈레톤이 나오는 시간을 함께 센다. 화면이 꽉 차 있는 동안은 세지 않는다.
    fn spawn_monster_when_ready(&mut self, step: f32, player_rect: Rect, world: &World, events: &mut Vec<CombatEvent>) {
        if self.is_map_full() {
            return;
        }
        self.seconds_to_next_spawn -= step;
        if self.seconds_to_next_spawn > 0.0 {
            return;
        }
        let today = self.monsters_today();
        self.seconds_to_next_spawn += today.spawn_seconds;

        // 왼쪽·오른쪽 번갈아 나온다. 마릿수 상한에 닿으면 이번 차례는 거기까지다.
        let first_from_left = pick_left_side(&mut self.random);
        let mut taken = Vec::new();
        for turn in 0..today.per_spawn {
            if self.is_map_full() {
                break;
            }
            let from_left = first_from_left == (turn % 2 == 0);
            taken.extend(self.spawn_one_monster(from_left, player_rect, world, &taken, events));
        }
    }

    /// 부서진 상자에서 몬스터 하나가 나온다 (임시-69). 가운데가 `center_x`인 땅 위에 서서
    /// `BOX_MONSTER_WAIT_SECONDS`초 가만히 있다가 움직인다. 보통 몬스터와 같아서 쓰러지면 경험치를 준다.
    /// 몬스터가 그날 화면 최대 수(`MonstersOnDay`)만큼 있으면 나오지 않고 None이다. 좀비가 꽉 찼으면 좀비 대신 스켈레톤이 나온다.
    /// 스켈레톤은 지금 레벨의 단계로 나온다.
    pub fn spawn_from_box(&mut self, center_x: f32, ground_y: f32, wanted: BoxMonster) -> Option<CombatEvent> {
        if self.is_map_full() || self.health.is_down() {
            return None;
        }
        let zombies_full = self.are_zombies_full();
        if wanted == BoxMonster::Skeleton || zombies_full {
            let stage = SkeletonStage::for_level(self.level);
            let skeleton = Skeleton::waiting(self.day_number, center_x - SKELETON_WIDTH / 2.0, ground_y, stage, BOX_MONSTER_WAIT_SECONDS);
            let at = skeleton.rect().center();
            self.skeletons.list.push(skeleton);
            Some(CombatEvent::SkeletonAppeared { at, stage })
        } else {
            let will_float = self.random.next_unit() < ZOMBIE_FLOAT_CHANCE;
            let zombie = Zombie::waiting(self.day_number, center_x - ZOMBIE_WIDTH / 2.0, ground_y, will_float, BOX_MONSTER_WAIT_SECONDS);
            let at = zombie.rect().center();
            self.zombies.list.push(zombie);
            Some(CombatEvent::ZombieAppeared { at })
        }
    }

    /// 오늘 몬스터가 나오는 정도.
    pub fn monsters_today(&self) -> MonstersOnDay {
        MonstersOnDay::for_day(self.day_number)
    }

    fn is_map_full(&self) -> bool {
        self.zombies.list.len() + self.skeletons.list.len() >= self.monsters_today().max_on_screen
    }

    fn are_zombies_full(&self) -> bool {
        self.zombies.list.len() >= self.monsters_today().max_zombies
    }

    /// 좀비나 스켈레톤을 하나 뽑아 내보내고 나온 x를 돌려준다. 나올 자리가 없으면 이번 차례는 건너뛴다.
    fn spawn_one_monster(
        &mut self,
        from_left: bool,
        player_rect: Rect,
        world: &World,
        taken: &[f32],
        events: &mut Vec<CombatEvent>,
    ) -> Option<f32> {
        if self.are_zombies_full() || self.random.next_unit() < self.skeleton_chance {
            let stage = SkeletonStage::for_level(self.level);
            let x = spawn_x_on_side(from_left, player_rect, SKELETON_WIDTH, world, taken)?;
            let skeleton = Skeleton::new_on_day(self.day_number, x, world.ground_y, stage);
            events.push(CombatEvent::SkeletonAppeared { at: skeleton.rect().center(), stage });
            self.skeletons.list.push(skeleton);
            Some(x)
        } else {
            let x = spawn_x_on_side(from_left, player_rect, ZOMBIE_WIDTH, world, taken)?;
            let will_float = self.random.next_unit() < ZOMBIE_FLOAT_CHANCE;
            let zombie = Zombie::new_on_day(self.day_number, x, world.ground_y, will_float);
            events.push(CombatEvent::ZombieAppeared { at: zombie.rect().center() });
            self.zombies.list.push(zombie);
            Some(x)
        }
    }

    fn hurt_player(&mut self, amount: u32, events: &mut Vec<CombatEvent>) {
        if !self.health.can_be_hit() {
            return;
        }
        self.health.take_hit(amount);
        events.push(CombatEvent::PlayerHurt { amount, hp_left: self.health.hp });
        if self.health.is_down() {
            events.push(CombatEvent::PlayerDown);
        }
    }

    /// 주인공 몸에 닿은 스켈레톤은 단계와 체력에 상관없이 쓰러지고 경험치를 준다. 주인공은 다치지 않는다.
    /// 손 공격보다 먼저 본다 (D46).
    fn defeat_skeletons_touching(&mut self, player_rect: Rect, events: &mut Vec<CombatEvent>) {
        let mut defeated = 0;
        self.skeletons.list.retain(|skeleton| {
            let touched = really_overlaps(skeleton.rect(), player_rect);
            if touched {
                events.push(CombatEvent::SkeletonDefeated { at: skeleton.rect().center() });
                defeated += 1;
            }
            !touched
        });
        self.gain_experience(defeated, events);
    }

    fn get_hurt_by_touching_zombie(&mut self, player_rect: Rect, events: &mut Vec<CombatEvent>) {
        if self.zombies.any_walking_zombie_touches(player_rect) {
            self.hurt_player(ZOMBIE_ATTACK, events);
        }
    }

    fn get_hurt_by_skeletons(&mut self, player_rect: Rect, events: &mut Vec<CombatEvent>) {
        if let Some(attack) = self.skeletons.take_shots_hitting(player_rect) {
            self.hurt_player(attack, events);
        }
        if !self.health.can_be_hit() {
            return;
        }
        if let Some(skeleton) = self.skeletons.half_skeleton_reaching(player_rect) {
            let attack = skeleton.stage.attack();
            events.push(CombatEvent::SkeletonHandHit { at: skeleton.rect().center() });
            self.hurt_player(attack, events);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{GROUND_Y, PLAYER_HEIGHT, PLAYER_WIDTH, WORLD_WIDTH};

    /// 이상한 `dt`(무한대, 숫자 아님, 아주 큼, 음수)가 들어와도 끝나고 게임이 멀쩡하다 (시험이 멈추지 않게).
    #[test]
    fn strange_dt_still_ends() {
        let world = World { width: WORLD_WIDTH, ground_y: GROUND_Y, obstacles: vec![] };
        let player = Rect::new(500.0, GROUND_Y - PLAYER_HEIGHT, PLAYER_WIDTH, PLAYER_HEIGHT);
        for dt in [f32::INFINITY, f32::NAN, f32::MAX, -1.0] {
            let mut c = Combat::new(7);
            c.update(dt, true, player, &world);
            assert!(c.health.hp <= c.health.max_hp, "dt = {dt}");
            // 그 뒤에도 보통 프레임이 잘 돈다
            c.update(0.016, true, player, &world);
        }
    }
}
