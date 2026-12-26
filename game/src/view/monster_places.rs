//! 몬스터 세계 다섯 곳의 모습 (US-154, 로건): 산, 화산, 상점, 바다, 강. 이름과 순서는 아이 그림 목록, 자리는 logic의 `MonsterPlace`를 따른다.
//!
//! - 하늘은 모두 보랏빛이고 아래쪽과 산·땅 색만 곳마다 다르다. 색은 경계 양쪽에서 서서히 섞인다. 강 다음은 산이라 이음매도 같다.
//! - 화산과 상점 마을은 앞쪽 산처럼 절반 빠르기로 움직이고, 나머지는 땅과 같이 움직인다.
//! - 코드로만 그린다. 도깨비가 짙은 갈색이라 뒤에 오는 것은 밝게 둔다. 무서운 말과 모습은 넣지 않는다.

use super::hud::draw_pill;
use super::places::{draw_strip, hump};
use super::screen::{VIRTUAL_HEIGHT, VIRTUAL_WIDTH};
use super::sky::{hash, lerp, mix, ramp, with_alpha, Canvas, GpuCanvas, Tex};
use super::text::TextPainter;
use super::touch::draw_star;
use crate::config::{
    HOUSE_DOOR_HEIGHT, HOUSE_DOOR_WIDTH, MONSTER_PLACE_WIDTH, MONSTER_WORLD_FAR_MOUNTAIN_RGB, MONSTER_WORLD_GROUND_RGB,
    MONSTER_WORLD_LEFT, MONSTER_WORLD_MIST_RGB, MONSTER_WORLD_NEAR_MOUNTAIN_RGB, MONSTER_WORLD_SKY_BOTTOM_RGB,
};
use crate::logic::monster_world::MonsterPlace;
use crate::logic::world::{nearest_copy, shortest_dx};
use macroquad::prelude::*;

// ---- 색 ----

type Rgb = (u8, u8, u8);

/// 곳마다 [하늘 아래쪽, 뒤쪽 산, 앞쪽 산, 산 아래 안개, 땅]
const COLORS: [[Rgb; 5]; 5] = [
    [MONSTER_WORLD_SKY_BOTTOM_RGB, MONSTER_WORLD_FAR_MOUNTAIN_RGB, MONSTER_WORLD_NEAR_MOUNTAIN_RGB, MONSTER_WORLD_MIST_RGB, MONSTER_WORLD_GROUND_RGB],
    [(178, 108, 170), (130, 78, 148), (116, 64, 122), (214, 156, 178), (98, 54, 74)],
    [(152, 108, 188), (108, 84, 166), (94, 70, 144), (190, 158, 212), (92, 70, 96)],
    [(188, 118, 174), (134, 88, 162), (122, 78, 144), (230, 174, 180), (116, 76, 96)],
    [(126, 112, 206), (90, 90, 176), (74, 88, 156), (156, 162, 224), (48, 64, 102)],
];
/// 경계 양쪽으로 이만큼에 걸쳐 섞인다 (픽셀): 하늘과 산은 화면 전체가 함께 천천히, 땅은 그 자리에서
const VIEW_BLEND: f32 = 420.0;
const GROUND_BLEND: f32 = 150.0;

/// 어느 자리의 다섯 가지 색
#[derive(Clone, Copy)]
pub struct PlaceColors {
    pub sky: Color,
    pub far: Color,
    pub near: Color,
    pub mist: Color,
    pub ground: Color,
}

fn colors_at(x: f32, blend: f32) -> PlaceColors {
    let count = COLORS.len();
    let at = ((x - MONSTER_WORLD_LEFT) / MONSTER_PLACE_WIDTH).rem_euclid(count as f32);
    let edge = at.round();
    let t = ramp((at - edge) * MONSTER_PLACE_WIDTH, -blend, blend);
    let (before, after) = (COLORS[(edge as usize + count - 1) % count], COLORS[edge as usize % count]);
    let color = |i: usize| mix(rgb(before[i]), rgb(after[i]), t);
    PlaceColors { sky: color(0), far: color(1), near: color(2), mist: color(3), ground: color(4) }
}

fn rgb((r, g, b): Rgb) -> Color {
    Color::from_rgba(r, g, b, 255)
}

/// 화면 가운데가 `view_x`일 때 하늘·산 색
pub fn view_colors(view_x: f32) -> PlaceColors {
    colors_at(view_x, VIEW_BLEND)
}

/// 땅 위 `x`의 색
pub fn ground_colors_at(x: f32) -> PlaceColors {
    colors_at(x, GROUND_BLEND)
}

// ---- 도우미 ----

/// `left`~`right`에 세로 띠를 `steps`칸으로 잇는다. 윗선, 아랫선, 그 색은 x로 받는다.
pub(super) fn band(left: f32, right: f32, steps: u16, top: impl Fn(f32) -> f32, bottom: impl Fn(f32) -> f32, colors: impl Fn(f32) -> (Color, Color)) {
    let mut vertices = Vec::with_capacity(steps as usize * 2 + 2);
    let mut indices = Vec::with_capacity(steps as usize * 6);
    for i in 0..=steps {
        let x = lerp(left, right, i as f32 / steps as f32);
        let (upper, lower) = colors(x);
        vertices.push(Vertex::new(x, top(x), 0.0, 0.0, 0.0, upper));
        vertices.push(Vertex::new(x, bottom(x), 0.0, 0.0, 0.0, lower));
        if i > 0 {
            let b = (i - 1) * 2;
            indices.extend_from_slice(&[b, b + 1, b + 2, b + 1, b + 3, b + 2]);
        }
    }
    draw_mesh(&Mesh { vertices, indices, texture: None });
}

/// 이 곳의 왼쪽 끝이 지금 그려질 x (이음매 너머면 가까운 쪽으로 옮긴다)
fn left_edge(place: MonsterPlace, view_x: f32) -> f32 {
    nearest_copy(place.area(), view_x).x
}

/// 절반 빠르기로 움직이는 것의 x: 화면 가운데가 곳의 `from_left`에 오면 그것도 가운데에 온다.
fn half_speed_x(place: MonsterPlace, from_left: f32, view_x: f32) -> f32 {
    view_x + shortest_dx(view_x, place.area().x + from_left) * 0.5
}

fn on_screen(left: f32, right: f32, view_x: f32) -> bool {
    right > view_x - VIRTUAL_WIDTH / 2.0 && left < view_x + VIRTUAL_WIDTH / 2.0
}

/// 땅보다 뒤에 있는 것: 화산, 상점 마을, 바다, 강줄기. 카메라가 땅에 걸려 있을 때 산 다음에 그린다.
pub fn draw_behind_ground(canvas: &mut GpuCanvas, view_x: f32, ground_y: f32, time: f32) {
    draw_volcanoes(canvas, view_x, ground_y, time);
    draw_village(view_x, ground_y);
    draw_sea(canvas, view_x, ground_y, time);
    draw_river(view_x, ground_y, time);
}

/// 땅 위에 선 것: 물과 다리, 상점, 등불, 이름표. 땅 다음에 그린다.
pub fn draw_on_ground(canvas: &mut GpuCanvas, text: &TextPainter, view_x: f32, ground_y: f32, time: f32) {
    for place in MonsterPlace::ALL {
        if let Some(bridge) = place.bridge().map(|b| nearest_copy(b, view_x)).filter(|b| on_screen(b.x - 60.0, b.right() + 60.0, view_x)) {
            draw_water_under(place, bridge, time);
            draw_bridge(place, bridge);
        }
    }
    draw_shop(canvas, text, view_x, ground_y, time);
    for place in MonsterPlace::ALL {
        let sign = nearest_copy(place.sign(), view_x);
        if on_screen(sign.x, sign.right(), view_x) {
            draw_sign(text, place.name(), sign);
        }
    }
}

// ---- 이름표 ----

const SIGN_WOOD: Color = Color::new(0.96, 0.84, 0.60, 1.0);
const SIGN_EDGE: Color = Color::new(0.45, 0.28, 0.20, 1.0);
const SIGN_BOARD_HEIGHT: f32 = 58.0;
const SIGN_TEXT: f32 = 34.0;
/// 판을 logic의 네모보다 이만큼 위에 건다: 앞에 선 도깨비 머리가 이름을 안 가리고, 두 줄 큰 글과도 안 겹친다
const SIGN_LIFT: f32 = 26.0;

fn draw_sign(text: &TextPainter, name: &str, r: Rect) {
    let r = Rect { y: r.y - SIGN_LIFT, h: r.h + SIGN_LIFT, ..r };
    for x in [r.x + 26.0, r.right() - 38.0] {
        draw_rectangle(x, r.y + 10.0, 12.0, r.h - 10.0, SIGN_EDGE);
    }
    draw_pill(r.x, r.y, r.w, SIGN_BOARD_HEIGHT, SIGN_EDGE);
    draw_pill(r.x + 5.0, r.y + 5.0, r.w - 10.0, SIGN_BOARD_HEIGHT - 10.0, SIGN_WOOD);
    let size = SIGN_TEXT * ((r.w - 28.0) / text.width(name, SIGN_TEXT)).min(1.0);
    text.centered(name, r.center().x, r.y + SIGN_BOARD_HEIGHT / 2.0 + size * 0.36, size, WHITE);
}

// ---- 화산: 뾰족한 산, 꼭대기의 따뜻한 빛, 몽실몽실 연기 ----

/// (곳의 왼쪽 끝에서 꼭대기까지, 높이, 반폭, 연기 수)
const VOLCANOES: [(f32, f32, f32, u32); 3] = [(300.0, 158.0, 190.0, 3), (1620.0, 170.0, 200.0, 3), (960.0, 262.0, 330.0, 6)];
const VOLCANO_SLOPE: f32 = 1.35;
/// 꼭대기를 높이의 이 비율에서 평평하게 자른다
const VOLCANO_RIM: f32 = 0.87;
const VOLCANO_TOP: Color = Color::new(0.50, 0.24, 0.38, 1.0);
const WARM: Color = Color::new(1.0, 0.62, 0.28, 1.0);
const WARM_CORE: Color = Color::new(1.0, 0.90, 0.58, 1.0);
const PUFF: Color = Color::new(0.93, 0.86, 0.95, 1.0);

fn draw_volcanoes(canvas: &mut GpuCanvas, view_x: f32, ground_y: f32, time: f32) {
    let mist = view_colors(view_x).mist;
    for (which, (from_left, height, half_width, puffs)) in VOLCANOES.into_iter().enumerate() {
        let x = half_speed_x(MonsterPlace::Volcano, from_left, view_x);
        if !on_screen(x - half_width, x + half_width, view_x) {
            continue;
        }
        let rim = height * VOLCANO_RIM;
        let rim_y = ground_y - rim;
        let rim_half = half_width * (1.0 - VOLCANO_RIM.powf(1.0 / VOLCANO_SLOPE));
        let glow = vec2(half_width * 0.95, height * 0.95);
        canvas.image(Tex::Glow, Rect::new(x - glow.x / 2.0, rim_y - glow.y * 0.55, glow.x, glow.y), with_alpha(WARM, 0.75));
        let top = |at: f32| ground_y - hump(at, x, half_width, height, VOLCANO_SLOPE).min(rim);
        let shade = |at: f32| mix(mist, VOLCANO_TOP, ((ground_y - top(at)) / 130.0).min(1.0));
        band(x - half_width, x + half_width, 40, top, |_| ground_y, |at| (shade(at), mist));
        draw_ellipse(x, rim_y, rim_half + 2.0, rim_half * 0.20 + 2.0, 0.0, WARM);
        draw_ellipse(x, rim_y, rim_half * 0.68, rim_half * 0.12 + 1.0, 0.0, WARM_CORE);
        for i in 0..puffs {
            let age = (time * 0.07 + i as f32 / puffs as f32 + which as f32 * 0.3).fract();
            let size = rim_half * (1.4 + age * 2.4);
            let center = vec2(x + (age * 3.0 + i as f32).sin() * (4.0 + age * 26.0), rim_y - 10.0 - age * height * 0.36);
            let alpha = 0.6 * (1.0 - age) * ramp(age, 0.0, 0.12);
            canvas.image(Tex::Cloud(i as usize), Rect::new(center.x - size / 2.0, center.y - size * 0.3, size, size * 0.6), with_alpha(PUFF, alpha));
        }
    }
}

// ---- 상점: 뒤쪽 마을, 등불, 도깨비 가게 ----

/// 가게 문 가운데 (곳의 왼쪽 끝에서). 이름표(~290)와 큐브가 놓이는 곳(540~) 사이라 문 앞이 늘 비어 있다.
const SHOP_DOOR_X: f32 = 470.0;
const SHOP_WALL_HALF: f32 = 140.0;
const SHOP_WALL_HEIGHT: f32 = 152.0;
const SHOP_ROOF_HEIGHT: f32 = 66.0;
const SHOP_WALL: Color = Color::new(0.98, 0.88, 0.70, 1.0);
const SHOP_POST: Color = Color::new(0.72, 0.28, 0.26, 1.0);
const SHOP_ROOF: Color = Color::new(0.24, 0.42, 0.52, 1.0);
const SHOP_ROOF_LINE: Color = Color::new(0.16, 0.28, 0.38, 1.0);
const SHOP_DOOR: Color = Color::new(0.58, 0.36, 0.22, 1.0);
const SHOP_LINE: Color = Color::new(0.30, 0.18, 0.16, 1.0);
const LIT: Color = Color::new(1.0, 0.88, 0.50, 1.0);
const HORN: Color = Color::new(1.0, 0.84, 0.36, 1.0);
/// 다음 이야기(US-160)에서 문이 열리기 전까지 문에 거는 글
const NOT_OPEN_TEXT: &str = "준비 중이에요";
/// 마을 집들 (곳의 왼쪽 끝에서 가운데까지, 크기). 절반 빠르기로 움직인다.
const VILLAGE: [(f32, f32); 6] = [(180.0, 0.9), (560.0, 1.1), (900.0, 0.85), (1240.0, 1.15), (1540.0, 0.9), (1800.0, 1.0)];
/// 등불 기둥 (곳의 왼쪽 끝에서)
const LANTERN_POSTS: [f32; 4] = [760.0, 1080.0, 1400.0, 1720.0];
const LANTERN_POST_HEIGHT: f32 = 158.0;
const LANTERNS: [Color; 2] = [Color::new(0.98, 0.42, 0.36, 1.0), Color::new(1.0, 0.78, 0.30, 1.0)];

/// 상점 문의 네모 (`left`는 그려질 곳의 왼쪽 끝). 크기는 집 문과 같다.
fn shop_door(left: f32, ground_y: f32) -> Rect {
    Rect::new(left + SHOP_DOOR_X - HOUSE_DOOR_WIDTH / 2.0, ground_y - HOUSE_DOOR_HEIGHT, HOUSE_DOOR_WIDTH, HOUSE_DOOR_HEIGHT)
}

/// 기와지붕: 위가 좁고 처마 끝이 살짝 들린다. `eave_y`는 처마 y.
fn draw_tile_roof(x: f32, eave_y: f32, half_width: f32, height: f32, color: Color) {
    let curve = |at: f32| {
        let u = ((at - x).abs() / half_width).min(1.0);
        eave_y - height * (1.0 - ramp(u, 0.42, 1.0)) - height * 0.22 * ramp(u, 0.8, 1.0)
    };
    let under = |at: f32| eave_y - height * 0.14 * ((at - x).abs() / half_width).powi(4);
    band(x - half_width, x + half_width, 24, curve, under, |_| (color, color));
}

fn draw_village(view_x: f32, ground_y: f32) {
    let colors = view_colors(view_x);
    for (from_left, s) in VILLAGE {
        let x = half_speed_x(MonsterPlace::Shop, from_left, view_x);
        let (half, wall) = (46.0 * s, 52.0 * s);
        if !on_screen(x - half * 1.4, x + half * 1.4, view_x) {
            continue;
        }
        draw_rectangle(x - half, ground_y - wall, half * 2.0, wall, mix(colors.mist, SHOP_WALL, 0.25));
        for side in [-0.5, 0.5] {
            draw_rectangle(x + side * half - 8.0 * s, ground_y - wall * 0.72, 16.0 * s, 18.0 * s, LIT);
        }
        draw_tile_roof(x, ground_y - wall, half * 1.4, 34.0 * s, mix(colors.near, SHOP_ROOF, 0.35));
    }
}

fn draw_shop(canvas: &mut GpuCanvas, text: &TextPainter, view_x: f32, ground_y: f32, time: f32) {
    let left = left_edge(MonsterPlace::Shop, view_x);
    if !on_screen(left, left + MONSTER_PLACE_WIDTH, view_x) {
        return;
    }
    draw_lanterns(canvas, left, ground_y, time);

    let door = shop_door(left, ground_y);
    let x = door.center().x;
    let wall = Rect::new(x - SHOP_WALL_HALF, ground_y - SHOP_WALL_HEIGHT, SHOP_WALL_HALF * 2.0, SHOP_WALL_HEIGHT);
    canvas.image(Tex::Glow, Rect::new(x - 280.0, ground_y - 300.0, 560.0, 360.0), with_alpha(LIT, 0.35));
    draw_rectangle(wall.x, wall.y, wall.w, wall.h, SHOP_WALL);
    draw_rectangle(wall.x, ground_y - 16.0, wall.w, 16.0, mix(SHOP_WALL, SHOP_LINE, 0.45));
    for post in [wall.x, door.x - 16.0, door.right() + 4.0, wall.right() - 12.0] {
        draw_rectangle(post, wall.y, 12.0, wall.h, SHOP_POST);
    }
    for window_x in [wall.x + 24.0, door.right() + 28.0] {
        let w = Rect::new(window_x, wall.y + 54.0, 54.0, 50.0);
        draw_rectangle(w.x, w.y, w.w, w.h, LIT);
        draw_line(w.center().x, w.y, w.center().x, w.bottom(), 3.0, SHOP_DOOR);
        draw_line(w.x, w.center().y, w.right(), w.center().y, 3.0, SHOP_DOOR);
        draw_rectangle_lines(w.x, w.y, w.w, w.h, 6.0, SHOP_DOOR);
    }
    // 두 짝 문. 다음 이야기(US-160)에서 여기로 들어간다
    draw_rectangle(door.x, door.y, door.w, door.h, SHOP_DOOR);
    draw_line(x, door.y, x, door.bottom(), 3.0, SHOP_LINE);
    draw_rectangle_lines(door.x, door.y, door.w, door.h, 6.0, SHOP_LINE);
    for side in [-1.0, 1.0] {
        draw_circle(x + side * 9.0, door.y + 82.0, 4.5, HORN);
    }

    // 지붕, 도깨비 뿔 두 개, 지붕 가운데 동전 간판
    for side in [-1.0, 1.0] {
        let base = vec2(x + side * 52.0, wall.y - SHOP_ROOF_HEIGHT + 6.0);
        draw_triangle(base + vec2(-13.0, 0.0), base + vec2(13.0, 0.0), base + vec2(side * 10.0, -36.0), HORN);
    }
    let roof_half = SHOP_WALL_HALF + 42.0;
    draw_tile_roof(x, wall.y + 4.0, roof_half + 4.0, SHOP_ROOF_HEIGHT + 4.0, SHOP_ROOF_LINE);
    draw_tile_roof(x, wall.y, roof_half, SHOP_ROOF_HEIGHT, SHOP_ROOF);
    for i in -4..=4 {
        let at = i as f32 * 17.0;
        draw_line(x + at, wall.y - SHOP_ROOF_HEIGHT + 6.0, x + at * 1.5, wall.y - 8.0, 3.0, SHOP_ROOF_LINE);
    }
    let coin = vec2(x, wall.y - 32.0);
    draw_circle(coin.x, coin.y, 25.0, SHOP_LINE);
    draw_circle(coin.x, coin.y, 21.0, HORN);
    draw_star(coin, 13.0, 0.0, WHITE);

    // 문 위에 걸린 "준비 중이에요" 판. 앞에 선 도깨비 머리보다 위다
    let words = text.width(NOT_OPEN_TEXT, 24.0) + 26.0;
    let board = Rect::new(x - words / 2.0, door.y - 27.0, words, 36.0);
    for side in [-0.3, 0.3] {
        draw_line(x + side * words, wall.y, x + side * words, board.y + 4.0, 3.0, SHOP_LINE);
    }
    draw_pill(board.x, board.y, board.w, board.h, SHOP_LINE);
    draw_pill(board.x + 3.0, board.y + 3.0, board.w - 6.0, board.h - 6.0, SIGN_WOOD);
    text.centered(NOT_OPEN_TEXT, x, board.y + 27.0, 24.0, WHITE);
}

fn draw_lanterns(canvas: &mut GpuCanvas, left: f32, ground_y: f32, time: f32) {
    let top = ground_y - LANTERN_POST_HEIGHT;
    let mut from = vec2(left + SHOP_DOOR_X + SHOP_WALL_HALF, ground_y - SHOP_WALL_HEIGHT + 10.0);
    for (i, x) in LANTERN_POSTS.into_iter().enumerate() {
        let to = vec2(left + x, top);
        // 줄은 가운데가 조금 처지고 등불 셋이 달린다
        let on_rope = |t: f32| from.lerp(to, t) + vec2(0.0, (t * std::f32::consts::PI).sin() * 26.0);
        for step in 0..12 {
            let (a, b) = (on_rope(step as f32 / 12.0), on_rope((step + 1) as f32 / 12.0));
            draw_line(a.x, a.y, b.x, b.y, 2.5, SHOP_LINE);
        }
        for n in 1..=3 {
            let sway = (time * 1.1 + n as f32 + i as f32).sin() * 2.0;
            let c = on_rope(n as f32 / 4.0) + vec2(sway, 17.0);
            let color = LANTERNS[(i + n) % LANTERNS.len()];
            canvas.image(Tex::Glow, Rect::new(c.x - 42.0, c.y - 42.0, 84.0, 84.0), with_alpha(color, 0.55));
            draw_ellipse(c.x, c.y, 12.0, 14.0, 0.0, color);
            draw_ellipse(c.x, c.y, 5.5, 9.0, 0.0, WARM_CORE);
        }
        draw_rectangle(to.x - 5.0, top - 8.0, 10.0, LANTERN_POST_HEIGHT + 8.0, SHOP_POST);
        draw_circle(to.x, top - 10.0, 8.0, HORN);
        from = to;
    }
}

// ---- 바다: 따뜻한 주황색, 하얀 김, 나무다리 ----

/// 바다가 보이는 범위 (곳의 왼쪽 끝에서), 양 끝에서 옅어지는 폭, 수평선 높이 (땅 선에서 위로)
const SEA_FROM_TO: (f32, f32) = (300.0, 1900.0);
const SEA_FADE: f32 = 300.0;
const SEA_HEIGHT: f32 = 112.0;
const SEA_FAR: Color = Color::new(1.0, 0.80, 0.50, 1.0);
const SEA_NEAR: Color = Color::new(1.0, 0.60, 0.28, 1.0);
const SEA_DEEP: Color = Color::new(0.90, 0.44, 0.22, 1.0);
const SEA_SHINE: Color = Color::new(1.0, 0.96, 0.80, 1.0);

/// 땅 위 `x` 뒤로 바다가 보이는 진하기 (0~1)
fn sea_amount(x: f32) -> f32 {
    let from_left = x - left_edge(MonsterPlace::Sea, x);
    ramp(from_left, SEA_FROM_TO.0, SEA_FROM_TO.0 + SEA_FADE) * (1.0 - ramp(from_left, SEA_FROM_TO.1 - SEA_FADE, SEA_FROM_TO.1))
}

fn draw_sea(canvas: &mut GpuCanvas, view_x: f32, ground_y: f32, time: f32) {
    let left = left_edge(MonsterPlace::Sea, view_x);
    let (from, to) = (left + SEA_FROM_TO.0, left + SEA_FROM_TO.1);
    if !on_screen(from, to, view_x) {
        return;
    }
    let top = ground_y - SEA_HEIGHT;
    let faded = |color: Color| move |x: f32| with_alpha(color, sea_amount(x));
    draw_strip(view_x - VIRTUAL_WIDTH / 2.0, |_| top, |_| ground_y, faded(SEA_FAR), faded(SEA_NEAR));
    for i in 0..46 {
        let far = hash(i * 3 + 401);
        let x = lerp(from, to, hash(i * 3 + 400)) + (time * 0.5 + i as f32).sin() * 10.0;
        let y = lerp(top + 6.0, ground_y - 6.0, far);
        let half = lerp(8.0, 30.0, far);
        let shine = 0.35 + 0.35 * (time * 1.2 + i as f32 * 1.7).sin();
        draw_line(x - half, y, x + half, y, lerp(2.0, 4.0, far), with_alpha(SEA_SHINE, shine * sea_amount(x)));
    }
    for i in 0..10 {
        let age = (time * 0.12 + hash(i * 5 + 700)).fract();
        let x = lerp(from + 160.0, to - 160.0, (i as f32 + 0.5) / 10.0) + (age * 5.0 + i as f32).sin() * 12.0;
        let size = 50.0 + age * 60.0;
        let alpha = 0.5 * ramp(age, 0.0, 0.25) * (1.0 - age) * sea_amount(x);
        canvas.image(Tex::Cloud(i as usize), Rect::new(x - size / 2.0, top + 60.0 - age * 90.0, size, size * 0.6), with_alpha(WHITE, alpha));
    }
}

// ---- 강: 언덕에서 흘러오는 파란 물, 갈대, 둥근 아치 돌다리 ----

const RIVER_FAR: Color = Color::new(0.66, 0.90, 1.0, 1.0);
const RIVER_NEAR: Color = Color::new(0.36, 0.72, 0.98, 1.0);
const RIVER_DEEP: Color = Color::new(0.20, 0.48, 0.86, 1.0);
const RIVER_HEIGHT: f32 = 108.0;
const REED: Color = Color::new(0.30, 0.62, 0.52, 1.0);
const REED_TIP: Color = Color::new(0.94, 0.80, 0.52, 1.0);
const BUSH: Color = Color::new(0.32, 0.58, 0.58, 1.0);
const BUSH_LIGHT: Color = Color::new(0.48, 0.74, 0.68, 1.0);

/// 강줄기의 `t`(0 언덕 ~ 1 땅 선)에서 (가운데가 다리 가운데에서 떨어진 거리, 반폭)
fn river_course(t: f32, bridge_width: f32) -> (f32, f32) {
    ((1.0 - t) * 150.0 + (t * 6.5).sin() * 44.0 * (1.0 - t), lerp(7.0, bridge_width / 2.0, t.powf(2.2)))
}

fn draw_river(view_x: f32, ground_y: f32, time: f32) {
    let left = left_edge(MonsterPlace::River, view_x);
    if !on_screen(left, left + MONSTER_PLACE_WIDTH, view_x) {
        return;
    }
    let Some(bridge) = MonsterPlace::River.bridge().map(|b| nearest_copy(b, view_x)) else { return };
    const ROWS: u16 = 24;
    let mut vertices = Vec::with_capacity(ROWS as usize * 2 + 2);
    let mut indices = Vec::with_capacity(ROWS as usize * 6);
    for i in 0..=ROWS {
        let t = i as f32 / ROWS as f32;
        let (y, (shift, half)) = (ground_y - RIVER_HEIGHT * (1.0 - t), river_course(t, bridge.w));
        let color = mix(RIVER_FAR, RIVER_NEAR, t);
        for x in [bridge.center().x + shift - half, bridge.center().x + shift + half] {
            vertices.push(Vertex::new(x, y, 0.0, 0.0, 0.0, color));
        }
        if i > 0 {
            let b = (i - 1) * 2;
            indices.extend_from_slice(&[b, b + 1, b + 2, b + 1, b + 3, b + 2]);
        }
    }
    draw_mesh(&Mesh { vertices, indices, texture: None });
    for i in 0..9 {
        let t = (time * 0.05 + i as f32 / 9.0).fract();
        let (shift, half) = river_course(t, bridge.w);
        let x = bridge.center().x + shift + (hash(i * 7 + 90) - 0.5) * half;
        let y = ground_y - RIVER_HEIGHT * (1.0 - t);
        draw_line(x - half * 0.22, y, x + half * 0.22, y, 1.5 + 2.0 * t, with_alpha(WHITE, 0.6 * (t * std::f32::consts::PI).sin()));
    }
    for i in 0..12 {
        let x = left + (i as f32 + 0.2 + 0.6 * hash(i * 9 + 31)) * MONSTER_PLACE_WIDTH / 12.0;
        if (x - bridge.center().x).abs() < bridge.w / 2.0 + 30.0 || !on_screen(x - 60.0, x + 60.0, view_x) {
            continue;
        }
        if i % 3 == 0 {
            draw_circle(x - 22.0, ground_y - 14.0, 24.0, BUSH);
            draw_circle(x + 20.0, ground_y - 12.0, 22.0, BUSH);
            draw_circle(x, ground_y - 26.0, 28.0, BUSH_LIGHT);
        } else {
            for n in 0..6 {
                let base = x + (n as f32 - 2.5) * 9.0;
                let height = 46.0 + 30.0 * hash(i * 9 + n + 200);
                let tip = vec2(base + (n as f32 - 2.5) * 3.0 + (time * 0.9 + n as f32 + i as f32).sin() * 3.0, ground_y - height);
                draw_line(base, ground_y, tip.x, tip.y, 4.0, REED);
                draw_ellipse(tip.x, tip.y, 4.5, 11.0, 0.0, REED_TIP);
            }
        }
    }
}

// ---- 다리와 그 아래 물 ----

/// (윗물, 깊은 물, 반짝이는 물결)
fn water_colors(place: MonsterPlace) -> (Color, Color, Color) {
    if place == MonsterPlace::Sea { (SEA_NEAR, SEA_DEEP, SEA_SHINE) } else { (RIVER_NEAR, RIVER_DEEP, WHITE) }
}

fn draw_water_under(place: MonsterPlace, bridge: Rect, time: f32) {
    let (near, deep, shine) = water_colors(place);
    let bottom = VIRTUAL_HEIGHT + 40.0;
    band(bridge.x, bridge.right(), 1, |_| bridge.y, |_| bottom, |_| (near, deep));
    for i in 0..(bridge.w / 26.0) as u32 {
        let x = bridge.x + 24.0 + (hash(i * 3 + 50) * (bridge.w - 48.0) + time * 12.0).rem_euclid(bridge.w - 48.0);
        let y = lerp(bridge.bottom() + 8.0, VIRTUAL_HEIGHT - 6.0, hash(i * 3 + 51));
        draw_line(x - 13.0, y, x + 13.0, y, 3.0, with_alpha(shine, 0.35 + 0.25 * (time * 1.4 + i as f32 * 2.0).sin()));
    }
}

const PLANK: Color = Color::new(0.80, 0.54, 0.32, 1.0);
const PLANK_DARK: Color = Color::new(0.50, 0.30, 0.20, 1.0);
const BRICK: Color = Color::new(0.76, 0.74, 0.88, 1.0);
const BRICK_DARK: Color = Color::new(0.48, 0.46, 0.66, 1.0);
/// 난간은 다리 뒤쪽에만 있다: 사람과 도깨비가 앞에 보인다
const RAIL_HEIGHT: f32 = 38.0;
const RAIL_EVERY: f32 = 60.0;
const ARCH_WIDTH: f32 = 120.0;
const ARCH_DEPTH: f32 = 58.0;

fn draw_bridge(place: MonsterPlace, b: Rect) {
    let (color, dark) = if place == MonsterPlace::Sea { (PLANK, PLANK_DARK) } else { (BRICK, BRICK_DARK) };
    let posts = (b.w / RAIL_EVERY) as u32;
    draw_line(b.x, b.y - RAIL_HEIGHT + 8.0, b.right(), b.y - RAIL_HEIGHT + 8.0, 7.0, dark);
    draw_line(b.x, b.y - RAIL_HEIGHT * 0.4, b.right(), b.y - RAIL_HEIGHT * 0.4, 5.0, dark);
    for i in 0..=posts {
        let x = b.x + i as f32 * RAIL_EVERY;
        draw_rectangle(x - 6.0, b.y - RAIL_HEIGHT, 12.0, RAIL_HEIGHT, color);
        draw_circle(x, b.y - RAIL_HEIGHT, 8.0, color);
    }
    if place == MonsterPlace::Sea {
        for i in 1..(b.w / ARCH_WIDTH) as u32 {
            draw_rectangle(b.x + i as f32 * ARCH_WIDTH - 9.0, b.bottom(), 18.0, VIRTUAL_HEIGHT + 40.0 - b.bottom(), dark);
        }
    } else {
        // 아이 그림의 둥근 아치들
        let under = |x: f32| {
            let u = ((x - b.x).rem_euclid(ARCH_WIDTH) / ARCH_WIDTH * 2.0 - 1.0) * 1.14;
            b.bottom() + ARCH_DEPTH * (1.0 - 0.86 * (1.0 - u * u).max(0.0).sqrt())
        };
        band(b.x, b.right(), 96, |_| b.bottom(), under, |_| (BRICK, BRICK_DARK));
        for i in 0..=(b.w / ARCH_WIDTH) as u32 {
            let x = (b.x + i as f32 * ARCH_WIDTH).clamp(b.x + 8.0, b.right() - 8.0);
            draw_rectangle(x - 8.0, b.bottom() + ARCH_DEPTH - 2.0, 16.0, VIRTUAL_HEIGHT + 42.0 - b.bottom() - ARCH_DEPTH, BRICK_DARK);
        }
    }
    draw_rectangle(b.x, b.y, b.w, b.h, color);
    for i in 1..(b.w / 40.0) as u32 {
        let x = b.x + i as f32 * 40.0;
        draw_line(x, b.y, x, b.bottom(), 3.0, dark);
    }
    draw_line(b.x, b.bottom(), b.right(), b.bottom(), 4.0, dark);
}

// ---- 화면 옆 남는 띠 ----

/// 화면 가장자리 `x`의 땅 색 [땅 선 위, 가운데, 깊은 곳]. 다리 위면 다리와 물 색이다.
pub fn edge_ground(x: f32, ground: impl Fn(f32) -> [Color; 3]) -> [Color; 3] {
    let over = |place: &MonsterPlace| place.bridge().is_some_and(|b| shortest_dx(b.center().x, x).abs() < b.w / 2.0);
    match MonsterPlace::ALL.into_iter().find(over) {
        Some(place) => {
            let (near, deep, _) = water_colors(place);
            [if place == MonsterPlace::Sea { PLANK } else { BRICK }, near, deep]
        }
        None => ground(x),
    }
}

/// 하늘 색 줄에 바다를 더한 (가상 y, 왼쪽 가장자리 색, 오른쪽 가장자리 색).
pub fn edge_sky(sky: &[(f32, Color)], ground_y: f32, left: f32, right: f32) -> Vec<(f32, Color, Color)> {
    let top = ground_y - SEA_HEIGHT;
    let at = |y: f32, c: Color, x: f32| {
        if y < top { c } else { mix(c, mix(SEA_FAR, SEA_NEAR, (y - top) / SEA_HEIGHT), sea_amount(x)) }
    };
    let mut stops: Vec<(f32, Color)> = sky.to_vec();
    if let Some(next) = sky.iter().position(|s| s.0 > top).filter(|i| *i > 0) {
        let ((y0, c0), (y1, c1)) = (sky[next - 1], sky[next]);
        let c = mix(c0, c1, (top - y0) / (y1 - y0));
        stops.splice(next..next, [(top - 0.5, c), (top, c)]);
    }
    stops.into_iter().map(|(y, c)| (y, at(y, c, left), at(y, c, right))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{CUBE_PLACE_LEFT_ROOM, CUBE_SIZE, GROUND_Y, MONSTER_WORLD_WIDTH};

    fn distance(a: Color, b: Color) -> f32 {
        (a.r - b.r).abs() + (a.g - b.g).abs() + (a.b - b.b).abs()
    }

    #[test]
    fn colors_change_softly_all_the_way_around() {
        for step in 0..=(MONSTER_WORLD_WIDTH / 8.0) as i32 {
            let x = MONSTER_WORLD_LEFT + step as f32 * 8.0;
            for (a, b) in [(view_colors(x), view_colors(x + 8.0)), (ground_colors_at(x), ground_colors_at(x + 8.0))] {
                for (a, b) in [(a.sky, b.sky), (a.far, b.far), (a.near, b.near), (a.mist, b.mist), (a.ground, b.ground)] {
                    assert!(distance(a, b) < 0.03, "{x}");
                }
            }
            assert!((sea_amount(x) - sea_amount(x + 8.0)).abs() < 0.05, "{x}");
        }
        let seam = |x: f32| (view_colors(x).near, ground_colors_at(x).ground);
        for x in [-300.0, 0.0, 300.0] {
            let (a, b) = (seam(MONSTER_WORLD_LEFT + x), seam(MONSTER_WORLD_LEFT + MONSTER_WORLD_WIDTH + x));
            assert!(distance(a.0, b.0) + distance(a.1, b.1) < 0.01, "이음매를 건너뛰어도 같은 색");
        }
    }

    #[test]
    fn every_place_has_its_own_colors_and_a_violet_sky() {
        let colors: Vec<PlaceColors> = MonsterPlace::ALL.iter().map(|p| view_colors(p.area().center().x)).collect();
        for (i, a) in colors.iter().enumerate() {
            assert!(a.sky.b > a.sky.g && a.sky.r > a.sky.g, "보랏빛");
            assert!(colors[..i].iter().all(|b| distance(a.near, b.near) + distance(a.ground, b.ground) > 0.1));
        }
        assert!(distance(colors[0].near, rgb(MONSTER_WORLD_NEAR_MOUNTAIN_RGB)) < 0.01, "산은 지금 모습 그대로");
    }

    #[test]
    fn the_shop_door_front_is_clear_of_the_sign_and_the_cubes() {
        let area = MonsterPlace::Shop.area();
        let door = shop_door(area.x, GROUND_Y);
        assert!(MonsterPlace::Shop.sign().right() < door.x - 100.0);
        assert!(door.right() < area.x + CUBE_PLACE_LEFT_ROOM - CUBE_SIZE / 2.0);
        assert_eq!(door.bottom(), GROUND_Y);
    }

    #[test]
    fn the_sea_is_only_in_the_sea_place_and_behind_its_bridge() {
        for place in MonsterPlace::ALL {
            let area = place.area();
            let most = (0..=48).map(|i| sea_amount(area.x + i as f32 * 40.0)).fold(0.0, f32::max);
            assert_eq!(most > 0.0, place == MonsterPlace::Sea, "{place:?}");
        }
        let bridge = MonsterPlace::Sea.bridge().unwrap();
        assert!(sea_amount(bridge.x) > 0.99 && sea_amount(bridge.right()) > 0.99);
        let sky = [(0.0, BLACK), (GROUND_Y, WHITE)];
        let edges = edge_sky(&sky, GROUND_Y, bridge.center().x, MONSTER_WORLD_LEFT + 480.0);
        assert!(edges.windows(2).all(|w| w[0].0 < w[1].0));
        let (_, sea, plain) = *edges.last().unwrap();
        assert!(distance(sea, SEA_NEAR) < 0.01 && distance(plain, WHITE) < 0.01);
    }

    #[test]
    fn volcanoes_stay_below_the_info_panel() {
        assert!(VOLCANOES.iter().all(|v| GROUND_Y - v.1 * VOLCANO_RIM > 185.0));
    }
}
