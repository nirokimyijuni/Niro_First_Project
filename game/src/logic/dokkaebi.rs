//! 도깨비 (US-147, D118): 느리게 걸어와서 가까워지면 방망이를 들었다가 내리친다.
//!
//! - 뿔에 닿으면 체력이 줄지 않고 (`DOKKAEBI_HORN_ATTACK` 0), 방망이에 맞으면 줄어든다 (`DOKKAEBI_CLUB_ATTACK` 1).
//! - 방망이는 들어 올리는 동안 도깨비가 멈춰 서서, 플레이어가 피할 틈이 있다.
//! - 일반 맵의 밤 몬스터에 섞이지 않는다. 몬스터 세계(US-153)에 들어갈 때 60마리가 한꺼번에 나오고
//!   (`Combat::meet_dokkaebis`), `?qa`는 해변에 불러낸다 (`Game::spawn_dokkaebi_near_player`).
//! - 서로 `DOKKAEBI_MIN_GAP`보다 가까이 서지 않고 (겹치지만 완전히 포개지지는 않는다, D142), 방망이는 한 번에 `DOKKAEBI_MAX_CLUBS_UP`마리까지만 든다.
//! - 맞고 쓰러지는 일과 플레이어 체력은 `combat.rs`가 맡는다.

use super::combat::CombatEvent;
use super::monster::{monster_hp_on_day, walk_x, Poison};
use super::player::Facing;
use super::world::{really_overlaps, shortest_dx, World};
use crate::config::{
    DOKKAEBI_CLUB_REACH, DOKKAEBI_CLUB_REST_SECONDS, DOKKAEBI_CLUB_START_DISTANCE, DOKKAEBI_CLUB_WINDUP_SECONDS,
    DOKKAEBI_GAP_SPARE, DOKKAEBI_LOOK_HOLD_SECONDS, DOKKAEBI_MAX_CLUBS_UP, DOKKAEBI_MIN_GAP, DOKKAEBI_HEIGHT, DOKKAEBI_HIT_FLASH_SECONDS, DOKKAEBI_HP, DOKKAEBI_HP_GROWS_WITH_DAYS, DOKKAEBI_WALK_SPEED, DOKKAEBI_WIDTH,
};
use macroquad::math::{Rect, Vec2};

/// 도깨비가 지금 무엇을 하는지. 화면은 이것을 보고 그림을 고른다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DokkaebiState {
    /// 플레이어 쪽으로 느리게 걷는 중
    Walking,
    /// 방망이를 들어 올리는 중. 멈춰 서 있고 끝나는 순간 내리친다.
    RaisingClub,
    /// 방금 내리쳤고 숨을 돌리는 중. 방망이는 아래에 있고 멈춰 서 있다.
    Resting,
}

pub struct Dokkaebi {
    /// 도깨비 네모의 왼쪽 위 모서리.
    pub pos: Vec2,
    pub hp: u32,
    pub state: DokkaebiState,
    /// 바라보는 쪽 (플레이어 쪽). 방망이는 이쪽으로 나간다.
    pub facing: Facing,
    /// 독약 포션의 독 (US-071).
    pub poison: Poison,
    /// 걷고 싶지만 앞이 막혔거나 차례를 기다리느라 제자리에 서 있으면 true. 화면은 걷는 그림 대신 선 그림을 쓴다.
    /// 그림이 움찔하지 않게 한 번 바뀌면 `DOKKAEBI_LOOK_HOLD_SECONDS` 동안은 그대로다. 걷는 규칙은 이것을 보지 않는다.
    pub is_waiting: bool,
    /// 멈추지 않고 이어서 걸은 시간.
    seconds_walked: f32,
    /// `is_waiting`이 바뀐 뒤 지난 시간.
    seconds_since_look_changed: f32,
    seconds_in_state: f32,
    hit_flash_seconds_left: f32,
}

impl Dokkaebi {
    /// 땅 위 `x`에 서 있는 1일째 도깨비 (체력 `DOKKAEBI_HP`).
    #[cfg(test)] // 게임은 날을 알려 주는 `new_on_day`를 쓰고, 이것은 시험만 쓴다.
    pub fn new(x: f32, ground_y: f32) -> Dokkaebi {
        Dokkaebi::new_on_day(1, x, ground_y)
    }

    /// 땅 위 `x`에 서 있는 `day`일째(1부터) 도깨비. 체력은 나올 때 정해진다 (`DOKKAEBI_HP_GROWS_WITH_DAYS`).
    pub fn new_on_day(day: u32, x: f32, ground_y: f32) -> Dokkaebi {
        let hp = if DOKKAEBI_HP_GROWS_WITH_DAYS { monster_hp_on_day(DOKKAEBI_HP, day) } else { DOKKAEBI_HP };
        Dokkaebi {
            pos: Vec2::new(x, ground_y - DOKKAEBI_HEIGHT),
            hp,
            state: DokkaebiState::Walking,
            facing: Facing::Right,
            poison: Poison::default(),
            is_waiting: false,
            seconds_walked: 0.0,
            seconds_since_look_changed: DOKKAEBI_LOOK_HOLD_SECONDS,
            seconds_in_state: 0.0,
            hit_flash_seconds_left: 0.0,
        }
    }

    /// 도깨비 몸(뿔 포함)이 차지하는 네모 (왼쪽 위 기준).
    pub fn rect(&self) -> Rect {
        Rect::new(self.pos.x, self.pos.y, DOKKAEBI_WIDTH, DOKKAEBI_HEIGHT)
    }

    /// 방망이가 내리쳐 닿는 네모. 몸 가운데에서 몸 앞 `DOKKAEBI_CLUB_REACH`까지이고 키는 몸과 같다.
    /// 몸 가운데부터라서 도깨비와 똑같은 자리에 겹쳐 서도 맞는다.
    fn club_rect(&self) -> Rect {
        let middle = self.rect().center().x;
        let length = DOKKAEBI_WIDTH / 2.0 + DOKKAEBI_CLUB_REACH;
        let x = if self.facing == Facing::Right { middle } else { middle - length };
        Rect::new(x, self.pos.y, length, DOKKAEBI_HEIGHT)
    }

    /// 방망이 효과가 보일 자리: 몸 앞에서 방망이가 닿는 거리의 가운데.
    fn club_spot(&self) -> Vec2 {
        let forward = if self.facing == Facing::Right { 1.0 } else { -1.0 };
        self.rect().center() + Vec2::new(forward * (DOKKAEBI_WIDTH + DOKKAEBI_CLUB_REACH) / 2.0, 0.0)
    }

    /// 방망이를 드는 중이면 0(막 들기 시작) ~ 1(내리치기 직전). 아니면 0. 화면이 방망이 각도를 정할 때 쓴다.
    pub fn club_raise_progress(&self) -> f32 {
        if self.state != DokkaebiState::RaisingClub {
            return 0.0;
        }
        (self.seconds_in_state / DOKKAEBI_CLUB_WINDUP_SECONDS).clamp(0.0, 1.0)
    }

    /// 막 맞아서 반짝여야 하면 true.
    pub fn is_flashing(&self) -> bool {
        self.hit_flash_seconds_left > 0.0
    }

    /// 공격을 맞아 체력이 `attack`만큼 준다.
    pub fn take_hit(&mut self, attack: u32) {
        self.hp = self.hp.saturating_sub(attack);
        self.hit_flash_seconds_left = DOKKAEBI_HIT_FLASH_SECONDS;
    }

    fn change_state(&mut self, state: DokkaebiState) {
        self.state = state;
        self.seconds_in_state = 0.0;
        // 방망이를 들거나 쉴 때는 다른 그림이라, 다시 걸을 때 처음부터 고른다.
        self.is_waiting = false;
        self.seconds_walked = 0.0;
        self.seconds_since_look_changed = DOKKAEBI_LOOK_HOLD_SECONDS;
    }

    /// 이번 `step`초에 걸었는지 서 있었는지 보고 `is_waiting`을 정한다 (REVIEW-039 4번).
    /// 바뀐 지 얼마 안 되었으면 그대로 두고, 선 그림에서 걷는 그림으로는 그만큼 이어서 걸었을 때만 바꾼다.
    fn choose_look(&mut self, step: f32, stood_still: bool) {
        self.seconds_walked = if stood_still { 0.0 } else { self.seconds_walked + step };
        self.seconds_since_look_changed += step;
        let may_change = self.seconds_since_look_changed >= DOKKAEBI_LOOK_HOLD_SECONDS;
        let walked_enough = self.seconds_walked >= DOKKAEBI_LOOK_HOLD_SECONDS;
        let wants_change = if self.is_waiting { walked_enough } else { stood_still };
        if may_change && wants_change {
            self.is_waiting = !self.is_waiting;
            self.seconds_since_look_changed = 0.0;
        }
    }

    /// 플레이어를 못 볼 때 (도깨비 감투, US-161): 제자리에 서 있고, 들던 방망이는 내리치지 않고 내린다.
    fn stand_still(&mut self, step: f32) {
        self.hit_flash_seconds_left = (self.hit_flash_seconds_left - step).max(0.0);
        if self.state != DokkaebiState::Walking {
            self.change_state(DokkaebiState::Walking);
        }
        self.choose_look(step, true);
    }

    /// 플레이어가 방망이를 들기 시작할 만큼 가까우면 true (몸 앞뒤 `DOKKAEBI_CLUB_START_DISTANCE` 안, 같은 높이).
    fn player_is_close(&self, player_rect: Rect) -> bool {
        let body = self.rect();
        let zone = Rect::new(
            body.x - DOKKAEBI_CLUB_START_DISTANCE,
            body.y,
            body.w + DOKKAEBI_CLUB_START_DISTANCE * 2.0,
            body.h,
        );
        really_overlaps(zone, player_rect)
    }

    /// 혼자 있을 때의 `step_among`.
    #[cfg(test)]
    fn step(&mut self, step: f32, player_rect: Rect, world: &World, events: &mut Vec<CombatEvent>) -> bool {
        let alone = Orders { goal_x: player_rect.center().x, make_room: false, may_raise_club: true };
        self.step_among(step, player_rect, alone, world, events)
    }

    /// 짧은 시간 `step` 동안 움직이기. 이번에 방망이를 내리쳤고 그게 플레이어에게 닿았으면 `ClubStruck`을 `events`에 넣고
    /// true를 돌려준다. (닿지 않아도 내리친 순간은 `ClubStruck`이 온다. `hit_player`로 구별한다.)
    fn step_among(&mut self, step: f32, player_rect: Rect, orders: Orders, world: &World, events: &mut Vec<CombatEvent>) -> bool {
        self.hit_flash_seconds_left = (self.hit_flash_seconds_left - step).max(0.0);
        self.seconds_in_state += step;
        let player_x = player_rect.center().x;

        match self.state {
            DokkaebiState::Walking => {
                self.facing = if shortest_dx(self.rect().center().x, player_x) < 0.0 { Facing::Left } else { Facing::Right };
                let is_close = !orders.make_room && self.player_is_close(player_rect);
                if is_close && orders.may_raise_club {
                    self.change_state(DokkaebiState::RaisingClub);
                } else if is_close {
                    self.choose_look(step, true);
                } else {
                    let longest_move = DOKKAEBI_WALK_SPEED * step;
                    let x_before = self.pos.x;
                    self.pos.x = walk_x(self.rect(), orders.goal_x, longest_move, world);
                    self.choose_look(step, shortest_dx(x_before, self.pos.x).abs() < longest_move / 2.0);
                }
                false
            }
            DokkaebiState::RaisingClub => {
                if self.seconds_in_state < DOKKAEBI_CLUB_WINDUP_SECONDS {
                    return false;
                }
                let hit_player = really_overlaps(self.club_rect(), player_rect);
                events.push(CombatEvent::DokkaebiClubStruck { at: self.club_spot(), hit_player });
                self.change_state(DokkaebiState::Resting);
                hit_player
            }
            DokkaebiState::Resting => {
                if self.seconds_in_state >= DOKKAEBI_CLUB_REST_SECONDS {
                    self.change_state(DokkaebiState::Walking);
                }
                false
            }
        }
    }
}

/// 도깨비 하나가 이번 걸음에 지킬 것. `Dokkaebis`가 양옆 도깨비를 보고 정한다.
#[derive(Debug, Clone, Copy)]
struct Orders {
    /// 몸 가운데가 갈 곳. 앞이 비었으면 플레이어 자리, 막혔으면 앞 도깨비에서 간격만큼 떨어진 곳이다.
    goal_x: f32,
    /// 옆 도깨비와 너무 가까워서 물러날 차례면 true. 물러나는 동안은 방망이를 들지 않는다.
    make_room: bool,
    /// 방망이를 든 도깨비가 아직 `DOKKAEBI_MAX_CLUBS_UP`마리보다 적으면 true.
    may_raise_club: bool,
}

impl Orders {
    /// 자리는 모두 플레이어에서 잰 거리다 (왼쪽이 음수). `left`와 `right`는 바로 옆 도깨비.
    /// 너무 가까운 둘 가운데 플레이어에게서 먼 쪽이 물러난다.
    fn beside_neighbors(place: f32, left: Option<f32>, right: Option<f32>, player_x: f32, may_raise_club: bool) -> Orders {
        let keep = DOKKAEBI_MIN_GAP + DOKKAEBI_GAP_SPARE;
        let leftmost = left.map_or(f32::NEG_INFINITY, |left| left + keep);
        let rightmost = right.map_or(f32::INFINITY, |right| right - keep);
        let is_left_of_player = place < 0.0;
        let make_room = if is_left_of_player {
            right.is_some_and(|right| right - place < DOKKAEBI_MIN_GAP)
        } else {
            left.is_some_and(|left| place - left < DOKKAEBI_MIN_GAP)
        };
        let goal = if make_room && is_left_of_player {
            rightmost
        } else if make_room {
            leftmost
        } else if leftmost <= rightmost {
            0.0_f32.clamp(leftmost, rightmost)
        } else {
            place
        };
        Orders { goal_x: player_x + goal, make_room, may_raise_club }
    }
}

/// 맵에 있는 도깨비 전부.
pub struct Dokkaebis {
    pub list: Vec<Dokkaebi>,
}

impl Dokkaebis {
    pub fn new() -> Dokkaebis {
        Dokkaebis { list: Vec::new() }
    }

    /// 짧은 시간 `step` 동안 모두 움직인다. 방망이에 맞은 플레이어가 있으면 true (맞은 방망이 수가 아니라 있고 없고).
    pub fn step(&mut self, step: f32, player_rect: Rect, world: &World, events: &mut Vec<CombatEvent>) -> bool {
        let player_x = player_rect.center().x;
        let place_of = |dokkaebi: &Dokkaebi| shortest_dx(player_x, dokkaebi.rect().center().x);
        // 왼쪽부터 줄을 세우면 바로 옆 도깨비만 보면 된다. 하나씩 차례로 움직여서 둘이 함께 다가가 겹치는 일이 없다.
        let mut line: Vec<(f32, usize)> = self.list.iter().enumerate().map(|(index, d)| (place_of(d), index)).collect();
        line.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let mut clubs_up = self.clubs_up();
        let mut player_was_hit = false;
        for i in 0..line.len() {
            let (place, index) = line[i];
            let left = i.checked_sub(1).map(|i| line[i].0);
            let right = line.get(i + 1).map(|next| next.0);
            let orders = Orders::beside_neighbors(place, left, right, player_x, clubs_up < DOKKAEBI_MAX_CLUBS_UP);
            let dokkaebi = &mut self.list[index];
            let was_walking = dokkaebi.state == DokkaebiState::Walking;
            player_was_hit |= dokkaebi.step_among(step, player_rect, orders, world, events);
            if was_walking && dokkaebi.state == DokkaebiState::RaisingClub {
                clubs_up += 1;
            }
            line[i].0 = place_of(dokkaebi);
        }
        player_was_hit
    }

    /// 플레이어를 못 보는 동안의 `step`: 모두 제자리에 서 있는다.
    pub fn stand_still(&mut self, step: f32) {
        for dokkaebi in &mut self.list {
            dokkaebi.stand_still(step);
        }
    }

    /// 지금 방망이를 들고 있는 도깨비 수.
    pub fn clubs_up(&self) -> usize {
        self.list.iter().filter(|d| d.state == DokkaebiState::RaisingClub).count()
    }

    /// `center_x`나, 거기서 `away`(-1 왼쪽, 1 오른쪽) 쪽으로 다른 도깨비와 간격이 나는 가장 가까운 자리.
    pub fn free_spot_from(&self, center_x: f32, away: f32) -> f32 {
        let is_free = |x: &f32| self.list.iter().all(|d| shortest_dx(*x, d.rect().center().x).abs() >= DOKKAEBI_MIN_GAP);
        // 한 마리는 많아야 세 자리를 막는다.
        let spots = (0..=self.list.len() * 3).map(|i| center_x + away * i as f32 * (DOKKAEBI_MIN_GAP + DOKKAEBI_GAP_SPARE));
        spots.clone().find(is_free).unwrap_or(center_x)
    }

    /// 뿔(몸)이 플레이어 몸에 닿았는지. 선으로만 닿은 건 뺀다.
    pub fn any_horn_touches(&self, player_rect: Rect) -> bool {
        self.list.iter().any(|d| really_overlaps(d.rect(), player_rect))
    }

    pub fn forget_far_away(&mut self, player_x: f32) {
        self.list.retain(|d| shortest_dx(player_x, d.rect().center().x).abs() <= crate::config::FORGET_DISTANCE);
    }
}

impl Default for Dokkaebis {
    fn default() -> Dokkaebis {
        Dokkaebis::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::*;
    use crate::logic::combat::Combat;
    use crate::logic::monster::SeededRandom;

    fn flat_world() -> World {
        World { width: WORLD_WIDTH, ground_y: GROUND_Y, obstacles: vec![] }
    }

    fn player_at(x: f32) -> Rect {
        Rect::new(x, GROUND_Y - PLAYER_HEIGHT, PLAYER_WIDTH, PLAYER_HEIGHT)
    }

    /// 도깨비를 `seconds`초 (횟수 제한이 있는 짧은 걸음으로) 움직인다.
    fn run(dokkaebi: &mut Dokkaebi, seconds: f32, player: Rect, world: &World) -> Vec<CombatEvent> {
        let mut events = Vec::new();
        for _ in 0..((seconds / 0.01) as usize + 1).min(5000) {
            dokkaebi.step(0.01, player, world, &mut events);
        }
        events
    }

    #[test]
    fn numbers_are_the_childs_and_slow() {
        assert_eq!(DOKKAEBI_HORN_ATTACK, 0);
        assert_eq!(DOKKAEBI_CLUB_ATTACK, 1);
        assert_eq!(DOKKAEBI_HP, 2);
        assert!(DOKKAEBI_WALK_SPEED < ZOMBIE_WALK_SPEED, "카스테라보다 느리다");
        assert!(DOKKAEBI_WALK_SPEED < SKELETON_WALK_SPEED);
        assert!(DOKKAEBI_WALK_SPEED < PLAYER_WALK_SPEED);
    }

    #[test]
    fn hp_is_two_on_day_one_and_grows_like_other_monsters() {
        assert_eq!(Dokkaebi::new(100.0, GROUND_Y).hp, 2);
        let day3 = Dokkaebi::new_on_day(3, 100.0, GROUND_Y).hp;
        assert_eq!(day3, monster_hp_on_day(DOKKAEBI_HP, 3));
        assert!(Dokkaebi::new_on_day(1000, 100.0, GROUND_Y).hp <= MONSTER_HP_MOST);
    }

    #[test]
    fn walks_slowly_toward_player_and_faces_them() {
        let world = flat_world();
        let player = player_at(900.0);
        let mut d = Dokkaebi::new(300.0, GROUND_Y);
        let before = d.pos.x;
        run(&mut d, 1.0, player, &world);
        let moved = d.pos.x - before;
        assert!(moved > 0.0 && moved <= DOKKAEBI_WALK_SPEED * 1.05, "1초에 걸은 거리 {moved}");
        assert_eq!(d.facing, Facing::Right);
        let mut left = Dokkaebi::new(900.0, GROUND_Y);
        run(&mut left, 0.1, player_at(300.0), &world);
        assert_eq!(left.facing, Facing::Left);
    }

    #[test]
    fn raises_club_when_close_then_strikes_then_rests_then_walks_again() {
        let world = flat_world();
        let mut d = Dokkaebi::new(500.0, GROUND_Y);
        let player = player_at(500.0 + DOKKAEBI_WIDTH + 10.0); // 코앞
        let mut events = Vec::new();
        d.step(0.01, player, &world, &mut events);
        assert_eq!(d.state, DokkaebiState::RaisingClub);
        assert!(events.is_empty());
        let x_when_raised = d.pos.x;
        for _ in 0..30 {
            d.step(0.01, player, &world, &mut events);
        }
        assert_eq!(d.pos.x, x_when_raised, "들어 올리는 동안은 멈춰 서 있다");
        assert!(d.club_raise_progress() > 0.0 && d.club_raise_progress() < 1.0);
        assert!(events.is_empty(), "아직 내리치지 않았다");
        let events = run(&mut d, DOKKAEBI_CLUB_WINDUP_SECONDS, player, &world);
        assert!(events.iter().any(|e| matches!(e, CombatEvent::DokkaebiClubStruck { hit_player: true, .. })));
        assert_eq!(d.state, DokkaebiState::Resting);
        // 쉬고 나면 다시 걷는다 (플레이어가 멀리 가 있으면 방망이는 다시 안 든다)
        run(&mut d, DOKKAEBI_CLUB_REST_SECONDS + 0.1, player_at(2000.0), &world);
        assert_eq!(d.state, DokkaebiState::Walking);
    }

    #[test]
    fn club_misses_when_player_stepped_away() {
        let world = flat_world();
        let mut d = Dokkaebi::new(500.0, GROUND_Y);
        let mut events = Vec::new();
        d.step(0.01, player_at(500.0 + DOKKAEBI_WIDTH + 10.0), &world, &mut events);
        // 들어 올리는 동안 플레이어가 도망간다
        let far = player_at(500.0 + DOKKAEBI_WIDTH + DOKKAEBI_CLUB_REACH + 100.0);
        let mut hit = false;
        for _ in 0..200 {
            hit |= d.step(0.01, far, &world, &mut events);
        }
        assert!(!hit);
        assert!(events.iter().any(|e| matches!(e, CombatEvent::DokkaebiClubStruck { hit_player: false, .. })));
    }

    #[test]
    fn club_hits_player_standing_in_the_middle_of_the_body() {
        let world = flat_world();
        for offset in [-3.0, -1.0, 0.0, 1.0, 3.0] {
            let mut d = Dokkaebi::new(500.0, GROUND_Y);
            let player = player_at(d.rect().center().x + offset - PLAYER_WIDTH / 2.0);
            let events = run(&mut d, DOKKAEBI_CLUB_WINDUP_SECONDS + 0.1, player, &world);
            let front = if offset < 0.0 { -1.0 } else { 1.0 };
            let spot = d.rect().center() + Vec2::new(front * (DOKKAEBI_WIDTH + DOKKAEBI_CLUB_REACH) / 2.0, 0.0);
            assert_eq!(events, vec![CombatEvent::DokkaebiClubStruck { at: spot, hit_player: true }], "가운데에서 {offset}픽셀");
        }
    }

    #[test]
    fn club_misses_player_who_slipped_behind() {
        let world = flat_world();
        let mut d = Dokkaebi::new(500.0, GROUND_Y);
        run(&mut d, 0.01, player_at(500.0 + DOKKAEBI_WIDTH + 10.0), &world);
        assert_eq!((d.state, d.facing), (DokkaebiState::RaisingClub, Facing::Right));
        let events = run(&mut d, DOKKAEBI_CLUB_WINDUP_SECONDS, player_at(500.0 - PLAYER_WIDTH), &world);
        assert!(matches!(events[..], [CombatEvent::DokkaebiClubStruck { hit_player: false, .. }]), "등 뒤는 안 맞는다: {events:?}");
    }

    // ---- Combat 안에서 ----

    fn spawn(combat: &mut Combat, x: f32) {
        combat.spawn_dokkaebi(x, GROUND_Y).expect("나와야 한다");
    }

    #[test]
    fn horn_touch_does_not_hurt() {
        let world = flat_world();
        let mut c = Combat::new(1);
        let hp = c.health.hp();
        // 몸이 겹쳐 있고 방망이는 이제 막 들기 시작해서 아직 내리치지 않았다: 뿔 닿음만 있다
        spawn(&mut c, 600.0);
        let player = player_at(600.0 + DOKKAEBI_WIDTH / 2.0 - PLAYER_WIDTH / 2.0);
        let events = c.update(0.016, false, player, &world);
        assert_eq!(c.health.hp(), hp, "뿔은 체력을 안 깎는다");
        assert!(!events.iter().any(|e| matches!(e, CombatEvent::PlayerHurt { .. })));
        assert!(!c.health.is_invincible(), "뿔 닿음은 무적 시간도 만들지 않는다");
    }

    #[test]
    fn club_costs_one_hp_then_invincible_time() {
        let world = flat_world();
        let mut c = Combat::new(1);
        let hp = c.health.hp();
        spawn(&mut c, 600.0);
        // 도깨비 바로 오른쪽 앞 (방망이가 닿는 자리)
        let player = player_at(600.0 + DOKKAEBI_WIDTH + 5.0);
        let mut hurt = None;
        for _ in 0..300 {
            for e in c.update(0.016, false, player, &world) {
                if let CombatEvent::PlayerHurt { amount, .. } = e {
                    hurt = Some(amount);
                }
            }
        }
        assert_eq!(hurt, Some(DOKKAEBI_CLUB_ATTACK));
        assert_eq!(c.health.hp(), hp - DOKKAEBI_CLUB_ATTACK);
    }

    #[test]
    fn hits_and_defeat_follow_monster_rules() {
        let mut c = Combat::new(1);
        let player = player_at(500.0);
        spawn(&mut c, 500.0 + PLAYER_WIDTH + 5.0);
        assert_eq!(c.dokkaebis.list[0].hp, 2);
        let events = c.attack_with(player, Facing::Right, 1, PLAYER_ATTACK_RANGE);
        assert!(matches!(events[0], CombatEvent::DokkaebiHit { hp_left: 1, .. }));
        assert!(c.dokkaebis.list[0].is_flashing());
        let events = c.attack_with(player, Facing::Right, 1, PLAYER_ATTACK_RANGE);
        assert!(events.iter().any(|e| matches!(e, CombatEvent::DokkaebiDefeated { .. })));
        assert!(c.dokkaebis.list.is_empty());
        assert_eq!(c.monsters_defeated, 1);
        assert_eq!(c.experience, EXPERIENCE_PER_DEFEAT);
        // 칼 두 방보다 센 공격은 한 번에
        spawn(&mut c, 500.0 + PLAYER_WIDTH + 5.0);
        let events = c.attack_with(player, Facing::Right, 5, PLAYER_ATTACK_RANGE);
        assert!(events.iter().any(|e| matches!(e, CombatEvent::DokkaebiDefeated { .. })));
        // 등 뒤는 맞지 않는다
        spawn(&mut c, 500.0 + PLAYER_WIDTH + 5.0);
        assert!(c.attack_with(player, Facing::Left, 5, PLAYER_ATTACK_RANGE).is_empty());
    }

    #[test]
    fn spawn_is_limited_and_never_comes_from_night_spawning() {
        let world = flat_world();
        let mut c = Combat::new(3);
        for i in 0..DOKKAEBI_MAX_ON_SCREEN {
            assert!(c.spawn_dokkaebi(100.0 + i as f32 * 100.0, GROUND_Y).is_some());
        }
        assert!(c.spawn_dokkaebi(900.0, GROUND_Y).is_none(), "화면 최대 수를 넘지 않는다");

        // 시드 여러 개: 밤에 오래 두어도 도깨비는 일반 규칙으로 나오지 않고, 좀비·스켈레톤은 평소처럼 나온다
        for seed in 0..20u32 {
            let mut night = Combat::new(seed);
            let player = player_at(1500.0);
            let mut others = 0;
            for _ in 0..400 {
                night.update(0.1, true, player, &world);
                others = others.max(night.zombies.list.len() + night.skeletons.list.len());
            }
            assert!(night.dokkaebis.list.is_empty(), "시드 {seed}");
            assert!(others > 0, "시드 {seed}: 밤 몬스터는 그대로 나온다");
        }
    }

    #[test]
    fn dokkaebi_do_not_use_up_night_monster_room() {
        let mut c = Combat::new(5);
        for i in 0..DOKKAEBI_MAX_ON_SCREEN {
            c.spawn_dokkaebi(100.0 + i as f32 * 100.0, GROUND_Y);
        }
        // 일반 몬스터 마릿수 상한은 도깨비가 있어도 그대로다
        assert!(c.spawn_from_box(1200.0, GROUND_Y, crate::logic::boxes::BoxMonster::Skeleton).is_some());
    }

    #[test]
    fn poison_citizen_blast_and_sweep_reach_dokkaebi_too() {
        let mut c = Combat::new(1);
        spawn(&mut c, 600.0);
        let at = c.dokkaebis.list[0].rect().center();
        assert_eq!(c.spray_poison(at), 1);
        // 독은 한 번에 `POISON_DAMAGE`씩, 횟수 제한 안에서 체력이 닳는다
        let world = flat_world();
        let player = player_at(100.0);
        let mut defeated = false;
        for _ in 0..2000 {
            let events = c.update(0.1, false, player, &world);
            if events.iter().any(|e| matches!(e, CombatEvent::DokkaebiDefeated { .. })) {
                defeated = true;
                break;
            }
        }
        assert!(defeated);

        let mut c = Combat::new(1);
        spawn(&mut c, 600.0);
        assert_eq!(c.count_monsters_on_screen(0.0), 1);
        let events = c.sweep_monsters_on_screen(0.0);
        assert!(matches!(events[0], CombatEvent::DokkaebiDefeated { .. }));
        assert_eq!(c.monsters_defeated, 0, "한꺼번에 쓰러뜨리기는 경험치도 점수도 없다");

        let mut c = Combat::new(1);
        spawn(&mut c, 600.0);
        let at = c.dokkaebis.list[0].rect().center();
        let events = c.citizen_blast(at, player_at(3000.0));
        assert!(matches!(events[0], CombatEvent::DokkaebiDefeated { .. }));
    }

    #[test]
    fn same_seed_same_walk() {
        let world = flat_world();
        let mut seeds = SeededRandom::new(9);
        for _ in 0..10 {
            let x = 200.0 + seeds.next_unit() * 1000.0;
            let player = player_at(200.0 + seeds.next_unit() * 1000.0);
            let (mut a, mut b) = (Dokkaebi::new(x, GROUND_Y), Dokkaebi::new(x, GROUND_Y));
            run(&mut a, 3.0, player, &world);
            run(&mut b, 3.0, player, &world);
            assert_eq!(a.pos, b.pos);
            assert_eq!(a.state, b.state);
        }
    }
}
