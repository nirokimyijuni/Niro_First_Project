//! 코인 그림(D11)과 주울 때 반짝 효과. 코인이 있는 곳·주운 개수는 logic(coins)이 정하고,
//! 여기서는 보여 주기만 한다. 위아래로 둥실 뜨는 것도 그림만 움직인다 (줍는 네모는 그대로).

use super::places::near_view;
use super::text::TextPainter;
use crate::logic::coins::Coins;
use crate::logic::world::{nearest_copy, shortest_dx};
use macroquad::prelude::*;

const GOLD: Color = Color::new(1.0, 0.80, 0.16, 1.0);
const GOLD_DARK: Color = Color::new(0.72, 0.48, 0.05, 1.0);
const GOLD_INNER: Color = Color::new(1.0, 0.88, 0.36, 1.0);
const SHINE: Color = Color::new(1.0, 1.0, 0.92, 0.9);
/// 밤에 코인 둘레에 은은한 빛 (어두워도 잘 보이게)
const NIGHT_GLOW: Color = Color::new(1.0, 0.85, 0.30, 0.28);
/// "+1" 글자 색
const POP_TEXT: Color = Color::new(1.0, 0.86, 0.22, 1.0);

/// 코인이 위아래로 떠 있는 폭 (픽셀)과 빠르기
const BOB_HEIGHT: f32 = 3.0;
const BOB_SPEED: f32 = 3.0;
/// 반짝 효과가 보이는 시간 (초). 빨리감기와 상관없이 진짜 시간으로 흐른다.
const POP_SECONDS: f32 = 0.8;
/// "+1"이 떠오르는 높이 (픽셀)
const POP_RISE: f32 = 40.0;
/// 몬스터가 떨어뜨린 코인: 그림 반지름, "+1"이 코인 오른쪽으로 비킨 거리, 처음 바닥선(코인 가운데에서 아래로), 떠오르는 높이.
/// 머리 위 "도깨비가 쓰러졌어요" 글과 겹치지 않게 옆에서 조금만 떠오른다.
const DROP_RADIUS: f32 = 14.0;
const DROP_TEXT_RIGHT: f32 = 38.0;
const DROP_TEXT_BELOW: f32 = 24.0;
const DROP_RISE: f32 = 24.0;

/// 몬스터가 동전으로 변할 때 (US-160): 자리에서 퐁 튀어 올랐다가 주인공에게 날아온다. 전체 초, 튀어 오르는 몫, 튀는 폭과 높이.
const FLY_SECONDS: f32 = 1.2;
const FLY_POP_SHARE: f32 = 0.5;
const FLY_POP_WIDTH: f32 = 62.0;
const FLY_POP_HEIGHT: f32 = 84.0;
const FLY_RADIUS: f32 = 11.0;
/// 한 마리에서 보이는 동전 수와 한꺼번에 나는 동전 수의 상한. 지갑에 들어가는 개수는 logic이 벌써 정했다.
const FLY_EACH: u32 = 6;
const FLY_MOST: usize = 48;
/// 이만큼 가까이에서 거의 같이 변했으면 "+10" 글을 따로 쓰지 않고 더해서 하나로 보인다.
const FLY_WORDS_GAP: f32 = 90.0;
const FLY_WORDS_JOIN_SECONDS: f32 = 0.4;
/// "+10"이 뜨는 자리: 몬스터 몸 가운데에서 아래로 (머리 위 "쓰러졌어요"와 겹치지 않게)
const FLY_WORDS_BELOW: f32 = 22.0;

/// 금색 동그라미 코인 하나: 진한 금색 테두리 → 금색 → 안쪽 동그라미 → 반짝 하이라이트.
/// `darkness`(0 낮 ~ 1 밤)가 크면 조금만 어두워지고 둘레가 은은히 빛난다.
pub fn draw_coin(center: Vec2, radius: f32, darkness: f32, time: f32) {
    let d = darkness.clamp(0.0, 1.0);
    let dim = |c: Color| Color::new(c.r * (1.0 - 0.2 * d), c.g * (1.0 - 0.2 * d), c.b * (1.0 - 0.1 * d), c.a);
    if d > 0.0 {
        draw_circle(center.x, center.y, radius * 1.6, Color { a: NIGHT_GLOW.a * d, ..NIGHT_GLOW });
    }
    draw_circle(center.x, center.y, radius, dim(GOLD_DARK));
    draw_circle(center.x, center.y, radius * 0.82, dim(GOLD));
    draw_circle_lines(center.x, center.y, radius * 0.55, (radius * 0.1).max(1.0), dim(GOLD_DARK));
    draw_circle(center.x, center.y, radius * 0.45, dim(GOLD_INNER));
    // 왼쪽 위 하이라이트
    draw_circle(center.x - radius * 0.35, center.y - radius * 0.35, radius * 0.18, SHINE);
    // 가끔 반짝: 오른쪽 위에 네 갈래 별이 커졌다 작아진다
    let twinkle = ((time * 2.2).sin() * 0.5 + 0.5).powi(4);
    if twinkle > 0.05 {
        let p = center + vec2(radius * 0.6, -radius * 0.6);
        let len = radius * 0.7 * twinkle;
        let c = Color { a: twinkle, ..SHINE };
        draw_line(p.x - len, p.y, p.x + len, p.y, 2.0, c);
        draw_line(p.x, p.y - len, p.x, p.y + len, 2.0, c);
    }
}

/// 맵 위 코인 전부. 보이는(`is_visible`) 코인만 `view_x`(화면 가운데)에 가장 가까운 자리에 그린다.
pub fn draw_coins(coins: &Coins, darkness: f32, time: f32, view_x: f32) {
    for (i, coin) in coins.list.iter().enumerate() {
        if !coin.is_visible() {
            continue;
        }
        let t = time + i as f32 * 0.9;
        let bob = (t * BOB_SPEED).sin() * BOB_HEIGHT;
        let center = nearest_copy(coin.rect, view_x).center() + vec2(0.0, bob);
        draw_coin(center, coin.rect.w.min(coin.rect.h) / 2.0, darkness, t);
    }
}

/// 코인을 주운 자리에 잠깐 보이는 반짝 효과와 "+1".
#[derive(Default)]
pub struct CoinPops {
    /// (자리, 지난 시간)
    list: Vec<(Vec2, f32)>,
    /// 몬스터가 떨어뜨린 코인: (떨어진 자리, 개수, 지난 시간). 맵 코인과 달리 코인 그림도 함께 그린다.
    drops: Vec<(Vec2, u32, f32)>,
    /// 몬스터가 변한 동전 하나하나: (변한 자리, 튀는 쪽 -1~1, 지난 시간)
    flying: Vec<(Vec2, f32, f32)>,
    /// 그 위의 "+10": (자리, 개수, 지난 시간)
    turned: Vec<(Vec2, u32, f32)>,
}

/// 튀어 올랐다가 `to`로 날아가는 동전의 자리. `t`: 0 시작 ~ 1 도착.
fn flying_at(from: Vec2, side: f32, to: Vec2, t: f32) -> Vec2 {
    let up = (t / FLY_POP_SHARE).min(1.0);
    let top = from + vec2(side * FLY_POP_WIDTH, -FLY_POP_HEIGHT * (1.0 - 0.35 * side.abs())) * (1.0 - (1.0 - up) * (1.0 - up));
    let go = ((t - FLY_POP_SHARE) / (1.0 - FLY_POP_SHARE)).clamp(0.0, 1.0);
    top.lerp(to, go * go)
}

impl CoinPops {
    /// 이번 프레임에 주운 코인 자리에 효과를 띄운다.
    /// `visible_before`: 업데이트 전에 각 코인이 보였는지. `picked`: logic이 알려 준 주운 개수.
    /// 보이던 코인이 사라졌으면 그 자리에. 그래도 모자라면(다시 생기자마자 주운 경우)
    /// 플레이어와 가장 가까운 안 보이는 코인 자리에.
    pub fn spawn_for_picks(&mut self, visible_before: &[bool], coins: &Coins, picked: u32, player_center: Vec2) {
        let mut left = picked;
        for (coin, was_visible) in coins.list.iter().zip(visible_before) {
            if left > 0 && *was_visible && !coin.is_visible() {
                self.list.push((coin.rect.center(), 0.0));
                left -= 1;
            }
        }
        if left > 0 {
            let distance = |at: &Vec2| vec2(shortest_dx(player_center.x, at.x), at.y - player_center.y).length();
            let nearest = coins
                .list
                .iter()
                .filter(|c| !c.is_visible())
                .map(|c| c.rect.center())
                .min_by(|a, b| distance(a).total_cmp(&distance(b)));
            if let Some(pos) = nearest {
                for _ in 0..left {
                    self.list.push((pos, 0.0));
                }
            }
        }
    }

    /// 몬스터가 `at`(쓰러진 몸 가운데)에 코인 `count`개를 떨어뜨렸다 (US-147).
    pub fn spawn_drop(&mut self, at: Vec2, count: u32) {
        self.drops.push((at, count, 0.0));
    }

    /// 몬스터가 `at`(쓰러진 몸 가운데)에서 동전 `count`개로 변했다 (US-160).
    pub fn spawn_turned(&mut self, at: Vec2, count: u32) {
        let shown = count.min(FLY_EACH).min((FLY_MOST - self.flying.len().min(FLY_MOST)) as u32);
        for i in 0..shown {
            let side = if shown > 1 { i as f32 / (shown - 1) as f32 * 2.0 - 1.0 } else { 0.0 };
            self.flying.push((at, side, 0.0));
        }
        let near = |(spot, _, age): &&mut (Vec2, u32, f32)| shortest_dx(spot.x, at.x).abs() < FLY_WORDS_GAP && *age < FLY_WORDS_JOIN_SECONDS;
        match self.turned.iter_mut().find(near) {
            Some((_, total, _)) => *total += count,
            None => self.turned.push((at, count, 0.0)),
        }
    }

    /// 나는 동전 수와 "+10" 글들의 개수 (시험용).
    #[cfg(test)]
    pub fn turned(&self) -> (usize, Vec<u32>) {
        (self.flying.len(), self.turned.iter().map(|(_, count, _)| *count).collect())
    }

    /// 지금 보이는 떨어진 코인의 자리와 개수 (시험용).
    #[cfg(test)]
    pub fn drops(&self) -> Vec<(Vec2, u32)> {
        self.drops.iter().map(|(at, count, _)| (*at, *count)).collect()
    }

    /// 진짜 흐른 시간 `dt`만큼 효과를 진행하고, 끝난 효과는 지운다.
    pub fn update(&mut self, dt: f32) {
        for (_, age) in &mut self.list {
            *age += dt;
        }
        self.list.retain(|(_, age)| *age < POP_SECONDS);
        for (_, _, age) in &mut self.drops {
            *age += dt;
        }
        self.drops.retain(|(_, _, age)| *age < POP_SECONDS);
        self.flying.iter_mut().for_each(|(_, _, age)| *age += dt);
        self.flying.retain(|(_, _, age)| *age < FLY_SECONDS);
        self.turned.iter_mut().for_each(|(_, _, age)| *age += dt);
        self.turned.retain(|(_, _, age)| *age < FLY_SECONDS);
    }

    /// `player`는 주인공 몸 가운데 (맵 좌표). 몬스터가 변한 동전이 그리로 날아온다.
    pub fn draw(&self, text: &TextPainter, view_x: f32, player: Vec2) {
        for (from, side, age) in &self.flying {
            let from = vec2(near_view(view_x, from.x), from.y);
            draw_coin(flying_at(from, *side, player, age / FLY_SECONDS), FLY_RADIUS, 0.0, *age);
        }
        for (at, count, age) in &self.turned {
            let t = (age / FLY_SECONDS).clamp(0.0, 1.0);
            let at = vec2(near_view(view_x, at.x), at.y + FLY_WORDS_BELOW - DROP_RISE * t);
            text.centered(&format!("+{count}"), at.x, at.y, 34.0, Color { a: ((1.0 - t) * 3.0).min(1.0), ..POP_TEXT });
        }
        for (pos, age) in &self.list {
            let pos = vec2(near_view(view_x, pos.x), pos.y);
            let t = (age / POP_SECONDS).clamp(0.0, 1.0);
            let fade = 1.0 - t;
            draw_sparkles(pos, t);
            text.centered("+1", pos.x, pos.y - 14.0 - POP_RISE * t, 30.0, Color { a: fade, ..POP_TEXT });
        }
        for (at, count, age) in &self.drops {
            let at = vec2(near_view(view_x, at.x), at.y);
            let t = (age / POP_SECONDS).clamp(0.0, 1.0);
            draw_sparkles(at, t);
            draw_coin(at, DROP_RADIUS, 0.0, *age);
            let fade = ((1.0 - t) * 3.0).min(1.0);
            text.centered(&format!("+{count}"), at.x + DROP_TEXT_RIGHT, at.y + DROP_TEXT_BELOW - DROP_RISE * t, 30.0, Color { a: fade, ..POP_TEXT });
        }
    }
}

/// 동그랗게 퍼지는 반짝이 8개. `t`: 0 시작 ~ 1 끝.
fn draw_sparkles(pos: Vec2, t: f32) {
    let fade = 1.0 - t;
    for i in 0..8 {
        let a = i as f32 / 8.0 * std::f32::consts::TAU;
        let p = pos + vec2(a.cos(), a.sin()) * (8.0 + 30.0 * t);
        draw_circle(p.x, p.y, 3.5 * fade + 1.0, Color { a: fade, ..GOLD_INNER });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::logic::coins::Coins;
    use crate::logic::world::World;

    #[test]
    fn pop_appears_where_a_visible_coin_was_picked() {
        let world = World::m1();
        let mut coins = Coins::on_boxes(&world);
        let before: Vec<bool> = coins.list.iter().map(|c| c.is_visible()).collect();
        let picked = coins.update(0.0, coins.list[1].rect);
        assert_eq!(picked, 1);
        let mut pops = CoinPops::default();
        pops.spawn_for_picks(&before, &coins, picked, Vec2::ZERO);
        assert_eq!(pops.list.len(), 1);
        assert_eq!(pops.list[0].0, coins.list[1].rect.center());
    }

    #[test]
    fn monster_turned_into_coins_flies_to_the_player() {
        let (from, player) = (vec2(300.0, 400.0), vec2(100.0, 410.0));
        assert_eq!(flying_at(from, 1.0, player, 0.0), from);
        assert!(flying_at(from, 1.0, player, FLY_POP_SHARE).y < from.y - 30.0, "먼저 퐁 튀어 오른다");
        assert!(flying_at(from, 1.0, player, 1.0).distance(player) < 0.01, "주인공에게 온다");
        let mut pops = CoinPops::default();
        pops.spawn_turned(from, 10);
        assert_eq!(pops.turned(), (FLY_EACH as usize, vec![10]));
        pops.update(FLY_SECONDS + 0.01);
        assert_eq!(pops.turned(), (0, vec![]));
    }

    #[test]
    fn many_monsters_at_once_stay_within_the_limit() {
        let mut pops = CoinPops::default();
        for i in 0..60 {
            pops.spawn_turned(vec2(300.0 + (i % 3) as f32 * 10.0, 400.0), 10);
        }
        assert_eq!(pops.turned(), (FLY_MOST, vec![600]), "동전은 상한까지, 글은 하나로 더해서");
        pops.spawn_turned(vec2(700.0, 400.0), 10);
        assert_eq!(pops.turned().1, vec![600, 10], "멀리 있으면 따로");
    }

    #[test]
    fn pops_go_away_after_a_moment() {
        let mut pops = CoinPops::default();
        pops.list.push((Vec2::ZERO, 0.0));
        pops.update(POP_SECONDS / 2.0);
        assert_eq!(pops.list.len(), 1);
        pops.update(POP_SECONDS);
        assert_eq!(pops.list.len(), 0);
    }
}
