//! 지도 창 (US-149, 로건): 해변·화산·산·집을 한 줄로 그린 그림지도에 내 자리 점과 안테나 그림을 놓는다.
//! 자리와 글은 logic(`Game::map_view`)이 정한다. 그림의 동굴, 큰 산, 집도 진짜 맵의 자리에 맞춰 그린다.
//! 점은 땅 아래, 안테나는 땅 위에 놓아서 같은 자리에 있어도 둘 다 보인다.

use super::antenna::{draw_antenna_icon, AntennaArt};
use super::hud::draw_pill;
use super::mission::draw_round_rect;
use super::postbox::{draw_window_button, CLOSE_FILL};
use super::screen::{VIRTUAL_HEIGHT, VIRTUAL_WIDTH};
use super::text::TextPainter;
use super::touch::glow_pulse;
use crate::config::{CAVE_ENTRANCE_X, HOLE_LEFT, HOLE_WIDTH, HOUSE_DOOR_X, MAP_ANTENNA_TOMORROW_TEXT, MAP_WIDTH, PLACE_NAMES, POSTBOX_X, ROCK_STEPS, TREE_BRANCHES};
use crate::logic::postbox::MapView;
use macroquad::prelude::*;

const DIM: Color = Color::new(0.0, 0.0, 0.0, 0.45);
const PANEL: Rect = Rect::new(24.0, 12.0, 912.0, 516.0);
const PANEL_FILL: Color = Color::new(0.97, 0.90, 0.72, 1.0);
const PANEL_LINE: Color = Color::new(0.62, 0.40, 0.20, 1.0);
const CLOSE: Rect = Rect::new(750.0, 26.0, 170.0, 76.0);
const TITLE_SIZE: f32 = 46.0;
pub const TITLE_TEXT: &str = "지도";
/// 아이 그림처럼 네모 칸 안에 쓰는 "안테나는 ○○에 있어요!"
const WORDS: Rect = Rect::new(164.0, 30.0, 566.0, 68.0);
pub const WORDS_SIZE: f32 = 42.0;
/// "내일 아침에 새 안테나가 나와요!"는 길어서 칸에 맞게 조금 작다 (US-163)
pub const LONG_WORDS_SIZE: f32 = 36.0;
/// 그림지도 한 줄. 왼쪽 끝이 맵의 왼쪽 끝, 오른쪽 끝이 맵의 오른쪽 끝이다.
const STRIP: Rect = Rect::new(66.0, 118.0, 828.0, 316.0);
/// 그림의 땅 (이 아래는 흙이고 점이 놓인다)
const GROUND_Y: f32 = 346.0;
const NAME_SIZE: f32 = 34.0;
const NAME_BASELINE: f32 = 158.0;
/// 안테나 그림의 크기와 가운데 높이, 뒤에 두르는 노란 빛의 반지름
const ANTENNA_SIZE: f32 = 64.0;
const ANTENNA_Y: f32 = 304.0;
const LIGHT_RADIUS: f32 = 40.0;
const CHECK_RADIUS: f32 = 26.0;
/// 내 자리 점
const DOT_RADIUS: f32 = 19.0;
const DOT_Y: f32 = 376.0;
pub const ME_TEXT: &str = "나";
const ME_SIZE: f32 = 32.0;
const ME_BASELINE: f32 = 427.0;
/// 맵은 고리라서 왼쪽 끝과 오른쪽 끝이 바로 옆이다 (D61)
pub const RING_TEXT: &str = "지도 왼쪽 끝과 오른쪽 끝은 이어져 있어요";
pub const RING_SIZE: f32 = 28.0;
const RING_BASELINE: f32 = 484.0;

const LINE: Color = Color::new(0.30, 0.20, 0.16, 1.0);
const SKY: Color = Color::new(0.74, 0.90, 1.0, 1.0);
const YELLOW: Color = Color::new(1.0, 0.86, 0.25, 1.0);
const DOT: Color = Color::new(0.94, 0.25, 0.30, 1.0);
const CHECK: Color = Color::new(0.20, 0.70, 0.32, 1.0);
/// 장소마다 땅 색 (`PLACE_NAMES` 순서)
const GROUNDS: [Color; 4] =
    [Color::new(0.98, 0.86, 0.56, 1.0), Color::new(0.80, 0.58, 0.44, 1.0), Color::new(0.52, 0.76, 0.42, 1.0), Color::new(0.68, 0.86, 0.48, 1.0)];

pub fn close_pressed(point: Vec2) -> bool {
    CLOSE.contains(point)
}

/// 위쪽 칸에 쓰는 글의 크기.
fn words_size(words: &str) -> f32 {
    if words == MAP_ANTENNA_TOMORROW_TEXT {
        LONG_WORDS_SIZE
    } else {
        WORDS_SIZE
    }
}

/// 맵 자리(0 왼쪽 끝 ~ 1 오른쪽 끝) → 화면 x.
fn strip_x(at: f32) -> f32 {
    STRIP.x + STRIP.w * at
}

/// 반지름 `r`인 표시의 가운데 x. 맵 끝에서도 표시가 그림 틀 밖으로 안 나간다.
fn mark_x(at: f32, r: f32) -> f32 {
    strip_x(at).clamp(STRIP.x + r, STRIP.right() - r)
}

/// 맵 좌표 x → 화면 x.
fn world_x(x: f32) -> f32 {
    strip_x(x / MAP_WIDTH)
}

/// 크레파스처럼 굵은 테두리를 두른 세모 산.
fn draw_peak(center: f32, half: f32, height: f32, fill: Color) {
    let (l, r, top) = (vec2(center - half, GROUND_Y), vec2(center + half, GROUND_Y), vec2(center, GROUND_Y - height));
    draw_triangle(l, r, top, fill);
    draw_line(l.x, l.y, top.x, top.y, 4.0, LINE);
    draw_line(top.x, top.y, r.x, r.y, 4.0, LINE);
}

fn draw_tree(x: f32, size: f32) {
    draw_rectangle(x - size * 0.09, GROUND_Y - size * 0.5, size * 0.18, size * 0.5, PANEL_LINE);
    draw_circle(x, GROUND_Y - size * 0.68, size * 0.32, Color::new(0.30, 0.66, 0.30, 1.0));
    draw_circle_lines(x, GROUND_Y - size * 0.68, size * 0.32, 3.0, LINE);
}

/// 해변·화산·산·집의 그림.
fn draw_places(text: &TextPainter) {
    let quarter = STRIP.w / PLACE_NAMES.len() as f32;
    draw_rectangle(STRIP.x, STRIP.y, STRIP.w, GROUND_Y - STRIP.y, SKY);
    // 해변: 바다, 해, 파라솔
    draw_rectangle(STRIP.x, GROUND_Y - 58.0, quarter, 58.0, Color::new(0.30, 0.66, 0.92, 1.0));
    for i in 0..6 {
        draw_circle_lines(STRIP.x + 18.0 + i as f32 * 34.0, GROUND_Y - 34.0, 9.0, 3.0, Color::new(1.0, 1.0, 1.0, 0.7));
    }
    draw_circle(STRIP.x + 34.0, 204.0, 20.0, Color::new(1.0, 0.72, 0.25, 1.0));
    let pole = STRIP.x + 150.0;
    draw_line(pole, GROUND_Y, pole, GROUND_Y - 76.0, 5.0, LINE);
    draw_triangle(vec2(pole - 40.0, GROUND_Y - 62.0), vec2(pole + 40.0, GROUND_Y - 62.0), vec2(pole, GROUND_Y - 100.0), Color::new(0.96, 0.45, 0.55, 1.0));
    draw_triangle(vec2(pole - 14.0, GROUND_Y - 62.0), vec2(pole + 14.0, GROUND_Y - 62.0), vec2(pole, GROUND_Y - 100.0), WHITE);
    // 화산: 빨간 꼭대기와 연기, 동굴 입구는 진짜 자리에
    let volcano = strip_x(0.25) + quarter * 0.5;
    draw_peak(volcano, 78.0, 150.0, Color::new(0.66, 0.42, 0.34, 1.0));
    draw_triangle(vec2(volcano - 24.0, GROUND_Y - 104.0), vec2(volcano + 24.0, GROUND_Y - 104.0), vec2(volcano, GROUND_Y - 150.0), Color::new(1.0, 0.45, 0.20, 1.0));
    for (dx, up, r) in [(4.0, 160.0, 9.0), (18.0, 172.0, 7.0)] {
        draw_circle(volcano + dx, GROUND_Y - up, r, Color::new(1.0, 1.0, 1.0, 0.9));
    }
    let cave = world_x(CAVE_ENTRANCE_X);
    for (r, color) in [(22.0, Color::new(0.55, 0.50, 0.50, 1.0)), (15.0, Color::new(0.25, 0.18, 0.24, 1.0))] {
        draw_circle(cave, GROUND_Y - 22.0, r, color);
        draw_rectangle(cave - r, GROUND_Y - 22.0, r * 2.0, 22.0, color);
    }
    // 산: 큰 나무와 바위 산도 진짜 자리에
    draw_tree(world_x(TREE_BRANCHES[1].0), 96.0);
    let rock = world_x(ROCK_STEPS[2].0 + ROCK_STEPS[2].2 / 2.0);
    draw_peak(rock - 44.0, 50.0, 92.0, Color::new(0.48, 0.70, 0.44, 1.0));
    draw_peak(rock, 66.0, 146.0, Color::new(0.40, 0.62, 0.40, 1.0));
    draw_triangle(vec2(rock - 18.0, GROUND_Y - 106.0), vec2(rock + 18.0, GROUND_Y - 106.0), vec2(rock, GROUND_Y - 146.0), WHITE);
    // 집과 우체통
    draw_tree(strip_x(0.75) + 34.0, 70.0);
    let home = world_x(HOUSE_DOOR_X);
    let house = Rect::new(home - 38.0, GROUND_Y - 62.0, 76.0, 62.0);
    draw_rectangle(house.x, house.y, house.w, house.h, Color::new(1.0, 0.93, 0.76, 1.0));
    draw_rectangle_lines(house.x, house.y, house.w, house.h, 6.0, LINE);
    draw_triangle(vec2(house.x - 12.0, house.y), vec2(house.right() + 12.0, house.y), vec2(home, house.y - 46.0), Color::new(0.90, 0.36, 0.34, 1.0));
    draw_rectangle(home - 10.0, GROUND_Y - 34.0, 20.0, 34.0, PANEL_LINE);
    draw_round_rect(Rect::new(world_x(POSTBOX_X), GROUND_Y - 22.0, 24.0, 22.0), 5.0, Color::new(0.16, 0.40, 0.86, 1.0));

    for (i, (name, ground)) in PLACE_NAMES.iter().zip(GROUNDS).enumerate() {
        let left = strip_x(i as f32 * 0.25);
        draw_rectangle(left, GROUND_Y, quarter, STRIP.bottom() - GROUND_Y, ground);
        if i > 0 {
            for dash in 0..10 {
                let y = STRIP.y + 6.0 + dash as f32 * 31.0;
                draw_line(left, y, left, y + 16.0, 3.0, Color { a: 0.45, ..LINE });
            }
        }
        text.centered(name, left + quarter / 2.0, NAME_BASELINE, NAME_SIZE, WHITE);
    }
    let hole = world_x(HOLE_LEFT);
    draw_rectangle(hole, GROUND_Y, world_x(HOLE_LEFT + HOLE_WIDTH) - hole, 12.0, LINE);
    draw_line(STRIP.x, GROUND_Y, hole, GROUND_Y, 4.0, LINE);
    draw_line(world_x(HOLE_LEFT + HOLE_WIDTH), GROUND_Y, STRIP.right(), GROUND_Y, 4.0, LINE);
    draw_rectangle_lines(STRIP.x - 4.0, STRIP.y - 4.0, STRIP.w + 8.0, STRIP.h + 8.0, 8.0, LINE);
}

/// 가방 칸의 작은 지도: 세 번 접은 종이에 길과 빨간 점.
pub fn draw_map_icon(c: Vec2, w: f32) {
    let (fold, h) = (w / 3.0, w * 0.78);
    for i in 0..3 {
        let (x, up) = (c.x - w / 2.0 + i as f32 * fold, if i % 2 == 0 { 0.0 } else { 6.0 });
        let color = if i % 2 == 0 { PANEL_FILL } else { Color::new(0.88, 0.78, 0.56, 1.0) };
        let (tl, tr) = (vec2(x, c.y - h / 2.0 + up), vec2(x + fold, c.y - h / 2.0 + 6.0 - up));
        let (bl, br) = (tl + vec2(0.0, h - 6.0), tr + vec2(0.0, h - 6.0));
        draw_triangle(tl, tr, bl, color);
        draw_triangle(tr, br, bl, color);
        for (a, b) in [(tl, tr), (tr, br), (br, bl), (bl, tl)] {
            draw_line(a.x, a.y, b.x, b.y, 2.0, LINE);
        }
    }
    for i in 0..4 {
        draw_circle(c.x - w * 0.36 + i as f32 * w * 0.16, c.y + 7.0 - i as f32 * 3.0, 2.2, PANEL_LINE);
    }
    draw_circle(c.x + w * 0.32, c.y - 4.0, 5.0, DOT);
}

/// 초록 동그라미 안의 흰 체크.
fn draw_check(c: Vec2) {
    let r = CHECK_RADIUS;
    draw_circle(c.x, c.y, r + 5.0, WHITE);
    draw_circle(c.x, c.y, r, CHECK);
    let (a, b, d) = (c + vec2(-0.48, 0.02) * r, c + vec2(-0.12, 0.40) * r, c + vec2(0.52, -0.36) * r);
    draw_line(a.x, a.y, b.x, b.y, 7.0, WHITE);
    draw_line(b.x, b.y, d.x, d.y, 7.0, WHITE);
    draw_circle(b.x, b.y, 3.5, WHITE);
}

/// 지도 창 전체 (화면 좌표).
pub fn draw_map(text: &TextPainter, view: &MapView, antenna: &AntennaArt, touch_mode: bool) {
    let t = get_time() as f32;
    draw_rectangle(0.0, 0.0, VIRTUAL_WIDTH, VIRTUAL_HEIGHT, DIM);
    draw_round_rect(PANEL, 18.0, PANEL_LINE);
    draw_round_rect(Rect::new(PANEL.x + 7.0, PANEL.y + 7.0, PANEL.w - 14.0, PANEL.h - 14.0), 13.0, PANEL_FILL);
    text.centered(TITLE_TEXT, 104.0, 82.0, TITLE_SIZE, WHITE);
    draw_rectangle(WORDS.x, WORDS.y, WORDS.w, WORDS.h, WHITE);
    draw_rectangle_lines(WORDS.x, WORDS.y, WORDS.w, WORDS.h, 8.0, LINE);
    let size = words_size(view.text());
    text.plain_zoomed(view.text(), WORDS.center().x, WORDS.center().y + size * 0.36, size, 1.0, LINE, BLANK);
    draw_window_button(text, CLOSE, "닫기", CLOSE_FILL, (!touch_mode).then_some("Esc"));

    draw_places(text);
    if let Some(at) = view.antenna {
        let c = vec2(mark_x(at, if view.antenna_found { CHECK_RADIUS + 5.0 } else { LIGHT_RADIUS }), ANTENNA_Y);
        if view.antenna_found {
            draw_check(c);
        } else {
            draw_circle(c.x, c.y, LIGHT_RADIUS + 9.0 * glow_pulse(t), Color { a: 0.45, ..YELLOW });
            draw_circle(c.x, c.y, LIGHT_RADIUS, Color::new(1.0, 0.98, 0.82, 0.95));
            draw_circle_lines(c.x, c.y, LIGHT_RADIUS, 5.0, YELLOW);
            draw_antenna_icon(antenna, c, ANTENNA_SIZE, t);
        }
    }
    let me = mark_x(view.player, DOT_RADIUS + 4.0);
    draw_circle(me, DOT_Y, DOT_RADIUS + 4.0, WHITE);
    draw_circle(me, DOT_Y, DOT_RADIUS, DOT);
    draw_circle(me - 6.0, DOT_Y - 6.0, 4.0, Color::new(1.0, 1.0, 1.0, 0.8));
    text.centered(ME_TEXT, me, ME_BASELINE, ME_SIZE, WHITE);

    let w = text.width(RING_TEXT, RING_SIZE) + 48.0;
    draw_pill(PANEL.center().x - w / 2.0, RING_BASELINE - 32.0, w, 46.0, Color { a: 0.85, ..LINE });
    text.centered(RING_TEXT, PANEL.center().x, RING_BASELINE, RING_SIZE, WHITE);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{ANTENNA_FOUND_TEXT, MAP_ANTENNA_ALL_USED_TEXT, MAP_ANTENNA_TEXTS};
    use crate::logic::antenna::AntennaPlace;
    use crate::logic::character::CharacterKind;
    use crate::logic::game::Game;
    use crate::view::screen::Letterbox;

    const SCREENS: [(f32, f32); 4] = [(960.0, 540.0), (812.0, 375.0), (740.0, 360.0), (915.0, 412.0)];

    /// 지도를 편 게임
    fn with_map(seed: u32) -> Game {
        let mut g = Game::new(CharacterKind::Niro, seed);
        assert!(g.put_map_in_bag() && g.open_map());
        g
    }

    #[test]
    fn antenna_and_dot_sit_in_the_picture_of_the_right_place() {
        let quarter = STRIP.w / 4.0;
        let mut seen = std::collections::HashSet::new();
        for seed in 0..200 {
            let g = with_map(seed);
            let view = g.map_view().expect("펴져 있다");
            let place = g.antenna_place().expect("안테나가 있다");
            let x = strip_x(view.antenna.expect("자리"));
            if place == AntennaPlace::Cave {
                assert!((x - world_x(CAVE_ENTRANCE_X)).abs() < 0.1, "동굴 그림 위");
            } else {
                assert_eq!(((x - STRIP.x) / quarter) as usize, place as usize, "시드 {seed}");
            }
            assert_eq!(view.text(), MAP_ANTENNA_TEXTS[place as usize]);
            assert!((strip_x(view.player) - world_x(g.player.rect().center().x)).abs() < 0.1);
            seen.insert(place as usize);
        }
        assert_eq!(seen.len(), 5, "다섯 곳을 모두 봤다");
    }

    #[test]
    fn after_using_the_antenna_the_map_has_no_mark_until_the_new_one_comes() {
        let mut g = Game::new(CharacterKind::Niro, 7);
        assert!(g.put_map_in_bag() && g.go_to_gate_night_with_antenna() && g.use_antenna() && g.open_map());
        let view = g.map_view().expect("펴져 있다");
        assert_eq!((view.antenna, view.antenna_found, view.text()), (None, false, MAP_ANTENNA_TOMORROW_TEXT));
        g.close_map();
        g.clock.update(g.clock.seconds_left_in_phase() + 0.01);
        g.update(&crate::logic::player::PlayerInput::default(), 1.0 / 60.0);
        assert!(g.open_map());
        let view = g.map_view().expect("펴져 있다");
        assert!(view.antenna.is_some() && !view.antenna_found, "새 안테나 그림이 다시 나온다");
        assert_eq!(view.text(), MAP_ANTENNA_TEXTS[view.antenna_place.expect("구역") as usize]);
    }

    #[test]
    fn dot_wraps_around_the_ring_and_stays_on_the_map() {
        let mut g = with_map(3);
        for (x, expected) in [(-30.0, MAP_WIDTH - 30.0), (MAP_WIDTH + 50.0, 50.0), (0.0, 0.0), (MAP_WIDTH - 1.0, MAP_WIDTH - 1.0)] {
            g.player.pos.x = x - g.player.size.x / 2.0;
            let dot = strip_x(g.map_view().unwrap().player);
            assert!((dot - world_x(expected)).abs() < 0.1, "{x} {dot}");
        }
        for r in [DOT_RADIUS + 4.0, CHECK_RADIUS + 5.0, LIGHT_RADIUS] {
            assert!(mark_x(0.0, r) - r >= STRIP.x && mark_x(1.0, r) + r <= STRIP.right(), "끝에서도 그림 틀 안");
            assert_eq!(mark_x(0.5, r), strip_x(0.5), "가운데에서는 진짜 자리 그대로");
        }
    }

    #[test]
    fn marks_are_big_apart_and_inside_the_window() {
        for (w, h) in SCREENS {
            let scale = Letterbox::for_window(w, h).scale;
            for size in [DOT_RADIUS * 2.0, ANTENNA_SIZE, CHECK_RADIUS * 2.0] {
                assert!(size * scale >= 24.0, "{w}x{h} {size}");
            }
            assert!(CLOSE.h * scale >= 44.0 && RING_SIZE * scale >= 16.0, "{w}x{h}");
        }
        const { assert!(ANTENNA_Y + LIGHT_RADIUS < DOT_Y - DOT_RADIUS, "같은 자리여도 안 겹친다") };
        const { assert!(ANTENNA_Y - LIGHT_RADIUS - 9.0 > NAME_BASELINE, "이름을 안 가린다") };
        const { assert!(ME_BASELINE < STRIP.y + STRIP.h) };
        assert!(!CLOSE.overlaps(&WORDS) && !CLOSE.overlaps(&STRIP) && WORDS.bottom() < STRIP.y);
        for words in MAP_ANTENNA_TEXTS.iter().chain(&[ANTENNA_FOUND_TEXT, MAP_ANTENNA_TOMORROW_TEXT, MAP_ANTENNA_ALL_USED_TEXT]) {
            let w: f32 = words.chars().map(|c| if c.is_ascii() { 0.4 } else { 1.0 }).sum::<f32>() * words_size(words);
            assert!(w <= WORDS.w - 16.0, "{words} {w}");
        }
        assert!(close_pressed(CLOSE.center()) && !close_pressed(STRIP.center()));
    }
}
