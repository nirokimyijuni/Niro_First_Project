//! 잠깐 퀴즈의 새 문제 5종류 그림 (D116, US-141~146). 규칙은 `logic::puzzle`과 `logic::math::MathQuiz`에 있고,
//! 여기서는 문제 글과 그림(막대, 탑, 시소, 컵, 넓이 모양)을 코드로 그리고, 누른 자리를 칸 번호로 바꾼다.
//! 창 판·제목·미스·말풍선은 수학·영어와 같은 것을 `view::math`가 그린다.
//!
//! - 고르기 문제: 칸(가나다라)을 누르거나 PC 숫자 키 1~4. 틀린 칸은 흐려진다 (영어와 같다).
//! - 숫자 입력 문제(탑, 넓이 숫자): 수학 창의 숫자판과 답 칸을 그대로 쓴다. 판은 오른쪽, 글과 그림은 왼쪽.
//! - 색만으로 구별하지 않는다: 칸마다 가나다라 글자, 시소 캐릭터는 그림과 이름 글자가 함께 있다.

use super::math::wrap_lines;
use super::text::TextPainter;
use super::assets::Assets;
use crate::config::{PUZZLE_AREA_HINT_TEXT, PUZZLE_CHOICE_LABELS, PUZZLE_SEESAW_PICTURES};
use crate::logic::character::CharacterKind;
use crate::logic::math::{MathQuiz, MathResult};
use crate::logic::puzzle::{HalfCorner, PuzzlePicture, PuzzleQuestion, ShapePicture};
use macroquad::prelude::*;

/// 문제 글: 왼쪽 끝, 첫 줄 글자 바닥, 줄 사이. 두 줄 안에 들도록 크기를 줄인다.
pub const TEXT_LEFT: f32 = 196.0;
pub const TEXT_FIRST_BASELINE: f32 = 242.0;
pub const TEXT_LINE: f32 = 30.0;
pub const TEXT_MAX_LINES: usize = 2;
pub const TEXT_SIZES: [f32; 5] = [28.0, 26.0, 24.0, 22.0, 20.0];
/// 고르기 문제: 글 폭과 그림·칸 자리
pub const CHOOSE_RIGHT: f32 = 934.0;
const CHOOSE_TOP: f32 = 288.0;
const CHOOSE_BOTTOM: f32 = 526.0;
/// 숫자 입력 문제: 글 폭(숫자판 앞)과 그림 자리, 답 칸 (아래 끝은 숫자판 아래 끝 494 위)
pub const TYPED_RIGHT: f32 = 658.0;
pub const TYPED_PICTURE: Rect = Rect::new(196.0, 282.0, 462.0, 154.0);
pub const TYPED_BOX: Rect = Rect::new(196.0, 440.0, 240.0, 52.0);
/// 남은 기회 글과 작은 안내 글: 오른쪽 위 빈 곳 (오른쪽 끝에 붙인다)
pub const INFO_RIGHT: f32 = 936.0;
const TRIES_BASELINE: f32 = 106.0;
const TRIES_SIZE: f32 = 26.0;
const HINT_BASELINE: f32 = 130.0;
const HINT_SIZE: f32 = 20.0;

const GAP: f32 = 12.0;
const BADGE_RADIUS: f32 = 17.0;
const BADGE_SIZE: f32 = 26.0;
/// 칸 그림 크기: 막대 한 칸 폭, 컵 한 칸, 모양 한 칸(고르기·숫자 입력)
const BAR_UNIT: f32 = 23.0;
const CUP_UNIT: f32 = 20.0;
const BAR_H: f32 = 44.0;
const SHAPE_UNIT: f32 = 26.0;
/// 시소 칸 (고르기 칸 위): 높이, 판 반쪽 길이, 기울기(라디안), 물건 이름표 폭·높이
const SEESAW_TOP: f32 = 288.0;
const SEESAW_H: f32 = 136.0;
const SEESAW_CHOICE_TOP: f32 = 432.0;
const SEESAW_CHOICE_H: f32 = 90.0;
const PLANK_HALF: f32 = 70.0;
const TILT: f32 = 0.26;
/// 시소 위·선택 칸의 캐릭터 그림 크기 (그림 칸). 이름 글자가 함께 있다.
const SPRITE_W: f32 = 56.0;
const SPRITE_H: f32 = 52.0;
const NAME_SIZE: f32 = 18.0;

const CELL_FILL: Color = Color::new(1.0, 0.98, 0.90, 1.0);
const CELL_EDGE: Color = Color::new(0.35, 0.68, 1.0, 1.0);
const BADGE_FILL: Color = Color::new(0.20, 0.28, 0.55, 1.0);
const INK: Color = Color::new(0.14, 0.16, 0.34, 1.0);
const GRID: Color = Color::new(0.14, 0.16, 0.34, 0.75);
const STAR: Color = Color::new(1.0, 0.86, 0.22, 1.0);
const WATER: Color = Color::new(0.25, 0.60, 1.0, 1.0);
const WATER_TOP: Color = Color::new(0.10, 0.38, 0.85, 1.0);
const GLASS: Color = Color::new(0.45, 0.50, 0.58, 1.0);
const SHAPE_FILL: Color = Color::new(1.0, 0.62, 0.20, 1.0);
const DIM_OVER: Color = Color::new(0.20, 0.28, 0.55, 0.68);
const HINT_TEXT: Color = Color::new(0.85, 0.90, 1.0, 1.0);
/// 막대 색 (칸 순서). 칸 글자도 함께 있다.
const SLOT_COLORS: [Color; 4] = [
    Color::new(1.0, 0.60, 0.22, 1.0),
    Color::new(0.20, 0.72, 0.66, 1.0),
    Color::new(0.66, 0.48, 0.92, 1.0),
    Color::new(0.96, 0.46, 0.66, 1.0),
];
// ---- 칸 자리 ----

/// 고르기 칸 하나의 자리 (가상 화면 좌표). 숫자 입력 문제는 칸이 없어서 빈 네모.
pub fn choice_rect(question: &PuzzleQuestion, slot: usize) -> Rect {
    let count = question.choice_count().max(1);
    let column = |slot: usize, top: f32, height: f32| {
        let width = (CHOOSE_RIGHT - TEXT_LEFT - (count as f32 - 1.0) * GAP) / count as f32;
        Rect::new(TEXT_LEFT + slot as f32 * (width + GAP), top, width, height)
    };
    match &question.picture {
        // 막대 칸은 2×2 (영어 보기처럼): 칸 72×72 이상, 사이 12 이상 (임시-200)
        PuzzlePicture::Bars { .. } => {
            let width = (CHOOSE_RIGHT - TEXT_LEFT - GAP) / 2.0;
            let height = (CHOOSE_BOTTOM - CHOOSE_TOP - GAP) / 2.0;
            Rect::new(TEXT_LEFT + (slot % 2) as f32 * (width + GAP), CHOOSE_TOP + (slot / 2) as f32 * (height + GAP), width, height)
        }
        PuzzlePicture::Seesaws { .. } => column(slot, SEESAW_CHOICE_TOP, SEESAW_CHOICE_H),
        PuzzlePicture::Cups { .. } => column(slot, CHOOSE_TOP, CHOOSE_BOTTOM - CHOOSE_TOP),
        PuzzlePicture::Shapes { .. } => column(slot, CHOOSE_TOP, 200.0),
        PuzzlePicture::Towers { .. } => Rect::new(0.0, 0.0, 0.0, 0.0),
    }
}

/// 가상 화면의 이 자리를 누르면 어느 칸인지 (사이나 숫자 입력 문제면 None).
pub fn choice_slot_at(question: &PuzzleQuestion, point: Vec2) -> Option<usize> {
    (0..question.choice_count()).find(|&slot| choice_rect(question, slot).contains(point))
}

// ---- 문제 글 ----

/// 글이 `max_lines` 줄 안에 들도록 가장 큰 크기를 고른다. `width`는 (글, 크기)로 폭을 재는 함수.
pub fn question_lines(text: &str, max_width: f32, width: impl Fn(&str, f32) -> f32) -> (f32, Vec<String>) {
    let mut last = (TEXT_SIZES[TEXT_SIZES.len() - 1], Vec::new());
    for size in TEXT_SIZES {
        let lines = wrap_lines(text, max_width, |s| width(s, size));
        if lines.len() <= TEXT_MAX_LINES {
            return (size, lines);
        }
        last = (size, lines);
    }
    last
}

// ---- 그림 자리 계산 (그리기와 시험이 같이 쓴다) ----

/// 막대 하나가 칸 안에서 차지하는 자리.
pub fn bar_rect(cell: Rect, length: u32) -> Rect {
    let left = cell.x + 66.0;
    Rect::new(left, cell.center().y - BAR_H / 2.0, length as f32 * BAR_UNIT, BAR_H)
}

/// 컵: 칸 아래에 바닥을 맞춰 가운데에 둔다.
pub fn cup_rect(cell: Rect, width: u32, height: u32) -> Rect {
    let (w, h) = (width as f32 * CUP_UNIT, height as f32 * CUP_UNIT);
    Rect::new(cell.center().x - w / 2.0, cell.bottom() - 14.0 - h, w, h)
}

/// 모양 격자: `area` 가운데에 한 칸 크기 `unit`으로 놓는다.
pub fn shape_rect(area: Rect, shape: &ShapePicture, unit: f32) -> Rect {
    let (w, h) = (shape.columns as f32 * unit, shape.rows as f32 * unit);
    Rect::new(area.center().x - w / 2.0, area.center().y - h / 2.0, w, h)
}

/// 숫자 입력 문제의 모양은 그림 자리에 맞춰 크게, 고르기는 칸 안에 작게.
pub fn shape_unit(area: Rect, shape: &ShapePicture, big: bool) -> f32 {
    if big {
        (area.w / shape.columns as f32).min(area.h / shape.rows as f32).min(32.0)
    } else {
        SHAPE_UNIT
    }
}

/// 고르기 칸 안 모양 자리: 번호 동그라미 아래.
pub fn shape_area_in_cell(cell: Rect) -> Rect {
    Rect::new(cell.x, cell.y + 48.0, cell.w, cell.h - 48.0)
}

/// 탑 그림: (블록 높이, 땅 y, 왼쪽 탑 가운데 x, 오른쪽 탑 가운데 x, 블록 폭). 이름 글은 땅 아래.
pub fn tower_layout(left_height: u32, right_height: u32) -> (f32, f32, f32, f32, f32) {
    let region = TYPED_PICTURE;
    let ground = region.bottom() - 4.0;
    let tall = left_height.max(right_height).max(1) as f32;
    let block_h = ((ground - region.y - 2.0) / tall).min(22.0);
    (block_h, ground, region.center().x - 90.0, region.center().x + 90.0, 64.0)
}

/// 시소 칸 하나 (고르기 칸 위).
pub fn seesaw_cell(index: usize, count: usize) -> Rect {
    let width = (CHOOSE_RIGHT - TEXT_LEFT - (count as f32 - 1.0) * 10.0) / count.max(1) as f32;
    Rect::new(TEXT_LEFT + index as f32 * (width + 10.0), SEESAW_TOP, width, SEESAW_H)
}

/// 시소 판 양 끝 (왼쪽, 오른쪽). 무거운 쪽이 내려간다.
pub fn seesaw_ends(cell: Rect, left_is_down: bool) -> (Vec2, Vec2) {
    let y = cell.y + 90.0;
    let (dx, dy) = (PLANK_HALF * TILT.cos(), PLANK_HALF * TILT.sin());
    let (left_y, right_y) = if left_is_down { (y + dy, y - dy) } else { (y - dy, y + dy) };
    (vec2(cell.center().x - dx, left_y), vec2(cell.center().x + dx, right_y))
}

/// 캐릭터 그림 자리: 판 끝 위에 선다. 이름 글은 판 끝 아래.
pub fn chip_rect(end: Vec2, width: f32) -> Rect {
    Rect::new(end.x - width / 2.0, end.y - 2.0 - SPRITE_H, width, SPRITE_H)
}

/// 시소 물건 이름이 가리키는 그림 (config `PUZZLE_SEESAW_PICTURES`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PictureSource {
    Character(CharacterKind),
    Miss,
    Zombie,
}

pub fn picture_source(item: &str) -> Option<PictureSource> {
    let file = PUZZLE_SEESAW_PICTURES.iter().find(|(name, _)| *name == item)?.1;
    if let Some(kind) = file.strip_prefix("character:") {
        return CharacterKind::ALL.into_iter().find(|c| c.name() == kind).map(PictureSource::Character);
    }
    match file {
        "miss.png" => Some(PictureSource::Miss),
        "zombie-round.png" => Some(PictureSource::Zombie),
        _ => None,
    }
}

// ---- 그리기 ----

/// 칸 하나를 어떻게 보여 줄지 (영어와 같은 약속).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    Normal,
    Dim,
    Shine,
}

pub fn look(quiz: &MathQuiz, answer: usize, slot: usize) -> Look {
    match quiz.result() {
        Some(MathResult::Right | MathResult::Wrong) if slot == answer => Look::Shine,
        Some(MathResult::Right | MathResult::Wrong) => Look::Dim,
        _ if quiz.is_crossed_out(slot) => Look::Dim,
        _ => Look::Normal,
    }
}

/// 새 문제 창의 아래쪽 (문제 글, 남은 기회, 그림과 칸). 숫자판과 답 칸은 `view::math`가 그린다.
pub fn draw_puzzle(text: &TextPainter, quiz: &MathQuiz, question: &PuzzleQuestion, art: &Assets) {
    let choose = question.is_choice();
    let max_width = if choose { CHOOSE_RIGHT - TEXT_LEFT } else { TYPED_RIGHT - TEXT_LEFT };
    let (size, lines) = question_lines(&question.text, max_width, |s, size| text.width(s, size));
    for (i, line) in lines.iter().enumerate() {
        text.left(line, TEXT_LEFT, TEXT_FIRST_BASELINE + i as f32 * TEXT_LINE, size, WHITE);
    }
    if quiz.result() != Some(MathResult::Wrong) {
        // 기회를 다 쓰면 "0번 남았어" 대신 말풍선의 정답만 보인다 (수학·영어와 같다)
        let tries = quiz.tries_left_text();
        text.left(&tries, INFO_RIGHT - text.width(&tries, TRIES_SIZE), TRIES_BASELINE, TRIES_SIZE, WHITE);
    }
    let blink = (get_time() * 4.0).fract() < 0.5;
    let answer = question.answer_slot();
    match &question.picture {
        PuzzlePicture::Towers { left_name, right_name, left_height, right_height } => {
            draw_towers(text, left_name, right_name, *left_height, *right_height);
        }
        PuzzlePicture::Bars { lengths, .. } => {
            for (slot, length) in lengths.iter().enumerate() {
                let cell = choice_rect(question, slot);
                let look = answer.map_or(Look::Normal, |a| look(quiz, a, slot));
                draw_cell_frame(cell, look, blink);
                let bar = bar_rect(cell, *length);
                for unit in 0..*length {
                    let r = Rect::new(bar.x + unit as f32 * BAR_UNIT, bar.y, BAR_UNIT, bar.h);
                    draw_rectangle(r.x, r.y, r.w, r.h, SLOT_COLORS[slot % 4]);
                    draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, WHITE);
                }
                draw_badge(text, cell, slot, true, look);
            }
        }
        PuzzlePicture::Seesaws { choices, seesaws } => {
            for (i, seesaw) in seesaws.iter().enumerate() {
                draw_seesaw(text, art, seesaw_cell(i, seesaws.len()), seesaw.left, seesaw.right, seesaw.left_is_down);
            }
            for (slot, name) in choices.iter().enumerate() {
                let cell = choice_rect(question, slot);
                let look = answer.map_or(Look::Normal, |a| look(quiz, a, slot));
                draw_cell_frame(cell, look, blink);
                let sprite = Rect::new(cell.center().x + 14.0 - SPRITE_W / 2.0, cell.y + 6.0, SPRITE_W, SPRITE_H);
                draw_sprite(art, name, sprite);
                text.centered(name, cell.center().x + 14.0, cell.bottom() - 8.0, 22.0, INK);
                draw_badge(text, cell, slot, false, look);
            }
        }
        PuzzlePicture::Cups { cups } => {
            for (slot, cup) in cups.iter().enumerate() {
                let cell = choice_rect(question, slot);
                let look = answer.map_or(Look::Normal, |a| look(quiz, a, slot));
                draw_cell_frame(cell, look, blink);
                draw_cup(cell, cup.width, cup.height, cup.water);
                draw_badge(text, cell, slot, false, look);
            }
        }
        PuzzlePicture::Shapes { shapes } => {
            if choose {
                for (slot, shape) in shapes.iter().enumerate() {
                    let cell = choice_rect(question, slot);
                    let look = answer.map_or(Look::Normal, |a| look(quiz, a, slot));
                    draw_cell_frame(cell, look, blink);
                    draw_shape(shape, shape_rect(shape_area_in_cell(cell), shape, SHAPE_UNIT), SHAPE_UNIT);
                    draw_badge(text, cell, slot, false, look);
                }
            } else if let Some(shape) = shapes.first() {
                let unit = shape_unit(TYPED_PICTURE, shape, true);
                let area = shape_rect(TYPED_PICTURE, shape, unit);
                draw_rectangle(area.x - 6.0, area.y - 6.0, area.w + 12.0, area.h + 12.0, CELL_FILL);
                draw_shape(shape, area, unit);
            }
            let hint = PUZZLE_AREA_HINT_TEXT;
            text.left(hint, INFO_RIGHT - text.width(hint, HINT_SIZE), HINT_BASELINE, HINT_SIZE, HINT_TEXT);
        }
    }
}

/// 칸 바탕과 테두리. 맞힌 칸은 반짝이고, 흐린 칸은 창 색으로 덮는다 (그림도 같이 흐려지도록 `draw_badge` 뒤에서 덮는다).
fn draw_cell_frame(cell: Rect, look: Look, blink: bool) {
    let fill = if look == Look::Shine && blink { STAR } else { CELL_FILL };
    draw_rectangle(cell.x, cell.y, cell.w, cell.h, fill);
    draw_rectangle_lines(cell.x, cell.y, cell.w, cell.h, 4.0, CELL_EDGE);
}

/// 칸 이름(가나다라)과 PC 숫자 키(1~4). 칸 맨 위에 있다. 흐린 칸은 마지막에 덮는다.
fn draw_badge(text: &TextPainter, cell: Rect, slot: usize, centered_row: bool, look: Look) {
    let center = if centered_row { vec2(cell.x + 30.0, cell.center().y) } else { vec2(cell.x + 28.0, cell.y + 28.0) };
    draw_circle(center.x, center.y, BADGE_RADIUS + 3.0, BADGE_FILL);
    let label = PUZZLE_CHOICE_LABELS.get(slot).copied().unwrap_or("?");
    text.centered(label, center.x, center.y + BADGE_SIZE * 0.34, BADGE_SIZE, WHITE);
    let key = (slot + 1).to_string();
    text.left(&key, center.x + BADGE_RADIUS + 6.0, center.y + 7.0, 18.0, BADGE_FILL);
    match look {
        Look::Dim => draw_rectangle(cell.x, cell.y, cell.w, cell.h, DIM_OVER),
        Look::Shine => draw_rectangle_lines(cell.x - 3.0, cell.y - 3.0, cell.w + 6.0, cell.h + 6.0, 6.0, STAR),
        Look::Normal => {}
    }
}

/// 캐릭터 그림을 `r` 안에 비율을 지켜 바닥 가운데로 그린다.
fn draw_sprite(art: &Assets, name: &str, r: Rect) {
    let texture = match picture_source(name) {
        Some(PictureSource::Character(kind)) => art.character(kind),
        Some(PictureSource::Miss) => &art.m6.miss,
        Some(PictureSource::Zombie) => &art.zombie,
        None => return,
    };
    let scale = (r.w / texture.width()).min(r.h / texture.height());
    let size = vec2(texture.width(), texture.height()) * scale;
    let params = DrawTextureParams { dest_size: Some(size), ..Default::default() };
    draw_texture_ex(texture, r.center().x - size.x / 2.0, r.bottom() - size.y, WHITE, params);
}

fn draw_seesaw(text: &TextPainter, art: &Assets, cell: Rect, left: &str, right: &str, left_is_down: bool) {
    draw_rectangle(cell.x, cell.y, cell.w, cell.h, Color::new(1.0, 1.0, 1.0, 0.14));
    draw_rectangle_lines(cell.x, cell.y, cell.w, cell.h, 2.0, Color::new(1.0, 1.0, 1.0, 0.5));
    let (l, r) = seesaw_ends(cell, left_is_down);
    let pivot = vec2(cell.center().x, cell.y + 90.0);
    draw_triangle(pivot, vec2(pivot.x - 20.0, pivot.y + 38.0), vec2(pivot.x + 20.0, pivot.y + 38.0), GLASS);
    draw_line(l.x, l.y, r.x, r.y, 9.0, STAR);
    draw_circle(pivot.x, pivot.y, 6.0, INK);
    for (name, end) in [(left, l), (right, r)] {
        draw_sprite(art, name, chip_rect(end, SPRITE_W));
        text.centered(name, end.x, end.y + 22.0, NAME_SIZE, WHITE);
    }
}

fn draw_cup(cell: Rect, width: u32, height: u32, water: u32) {
    let cup = cup_rect(cell, width, height);
    let water_h = water as f32 * CUP_UNIT;
    draw_rectangle(cup.x, cup.bottom() - water_h, cup.w, water_h, WATER);
    draw_line(cup.x, cup.bottom() - water_h, cup.right(), cup.bottom() - water_h, 4.0, WATER_TOP);
    // 칸 선: 물 위는 어두운 선, 물속은 흰 선 (파란 물 위에서도 칸이 보이게)
    let water_top = cup.bottom() - water_h;
    let in_water = Color::new(1.0, 1.0, 1.0, 1.0);
    for column in 1..width {
        let x = cup.x + column as f32 * CUP_UNIT;
        draw_line(x, cup.y, x, water_top, 1.5, GRID);
        draw_line(x, water_top, x, cup.bottom(), 2.0, in_water);
    }
    for row in 1..height {
        let y = cup.y + row as f32 * CUP_UNIT;
        draw_line(cup.x, y, cup.right(), y, if y < water_top { 1.5 } else { 2.0 }, if y < water_top { GRID } else { in_water });
    }
    // 컵 벽: 왼쪽, 오른쪽, 바닥 (위는 열려 있다)
    draw_line(cup.x, cup.y, cup.x, cup.bottom(), 5.0, GLASS);
    draw_line(cup.right(), cup.y, cup.right(), cup.bottom(), 5.0, GLASS);
    draw_line(cup.x - 2.0, cup.bottom(), cup.right() + 2.0, cup.bottom(), 6.0, GLASS);
}

fn draw_shape(shape: &ShapePicture, grid: Rect, unit: f32) {
    draw_rectangle(grid.x, grid.y, grid.w, grid.h, Color::new(1.0, 1.0, 1.0, 0.9));
    for &(column, row) in &shape.full {
        draw_rectangle(grid.x + column as f32 * unit, grid.y + row as f32 * unit, unit, unit, SHAPE_FILL);
    }
    for half in &shape.halves {
        let (x, y) = (grid.x + half.column as f32 * unit, grid.y + half.row as f32 * unit);
        let (a, b, c, d) = (vec2(x, y), vec2(x + unit, y), vec2(x, y + unit), vec2(x + unit, y + unit));
        let (p, q, r) = match half.corner {
            HalfCorner::TopLeft => (a, b, c),
            HalfCorner::TopRight => (b, a, d),
            HalfCorner::BottomLeft => (c, a, d),
            HalfCorner::BottomRight => (d, b, c),
        };
        draw_triangle(p, q, r, SHAPE_FILL);
    }
    for column in 0..=shape.columns {
        let x = grid.x + column as f32 * unit;
        draw_line(x, grid.y, x, grid.bottom(), 1.5, GRID);
    }
    for row in 0..=shape.rows {
        let y = grid.y + row as f32 * unit;
        draw_line(grid.x, y, grid.right(), y, 1.5, GRID);
    }
    // 칠한 칸 테두리: 온칸은 칸 선, 반칸은 비스듬한 선
    for half in &shape.halves {
        let (x, y) = (grid.x + half.column as f32 * unit, grid.y + half.row as f32 * unit);
        let (from, to) = match half.corner {
            HalfCorner::TopLeft | HalfCorner::BottomRight => (vec2(x + unit, y), vec2(x, y + unit)),
            HalfCorner::TopRight | HalfCorner::BottomLeft => (vec2(x, y), vec2(x + unit, y + unit)),
        };
        draw_line(from.x, from.y, to.x, to.y, 2.0, INK);
    }
    draw_rectangle_lines(grid.x, grid.y, grid.w, grid.h, 3.0, INK);
}

fn draw_towers(text: &TextPainter, left_name: &str, right_name: &str, left_height: u32, right_height: u32) {
    let (block_h, ground, left_x, right_x, block_w) = tower_layout(left_height, right_height);
    let low = left_height.min(right_height);
    for (x, height, name, base, name_left) in [
        (left_x, left_height, left_name, Color::new(0.35, 0.68, 1.0, 1.0), true),
        (right_x, right_height, right_name, Color::new(1.0, 0.62, 0.20, 1.0), false),
    ] {
        for row in 0..height {
            let y = ground - (row as f32 + 1.0) * block_h;
            // 낮은 탑보다 높은 부분은 노란 칸으로 강조 (몇 칸인지는 글로 알려 주지 않는다)
            let color = if row >= low && left_height != right_height { STAR } else { base };
            let shade = if row % 2 == 0 { 1.0 } else { 0.72 };
            draw_rectangle(x - block_w / 2.0, y, block_w, block_h, Color::new(color.r * shade, color.g * shade, color.b * shade, 1.0));
            draw_rectangle_lines(x - block_w / 2.0, y, block_w, block_h, 2.5, INK);
        }
        // 5칸마다 굵은 선 (세기 쉽게)
        for mark in (5..=height).step_by(5) {
            let y = ground - mark as f32 * block_h;
            draw_line(x - block_w / 2.0, y, x + block_w / 2.0, y, 5.0, INK);
        }
        let (name_x, baseline) = if name_left { (x - block_w / 2.0 - 10.0 - text.width(name, 22.0), ground - 8.0) } else { (x + block_w / 2.0 + 10.0, ground - 8.0) };
        text.left(name, name_x, baseline, 22.0, WHITE);
    }
    draw_line(TYPED_PICTURE.x + 10.0, ground, TYPED_PICTURE.right() - 10.0, ground, 4.0, WHITE);
    // 두 탑의 높이 기준 점선: 높은 탑 꼭대기(노랑)와 낮은 탑 꼭대기(흰색)를 서로 건너 그어 견주기 쉽게 한다
    for (level, color) in [(left_height.max(right_height), STAR), (low, WHITE)] {
        let y = ground - level as f32 * block_h;
        let mut x = left_x - block_w / 2.0 - 8.0;
        while x < right_x + block_w / 2.0 + 8.0 {
            draw_line(x, y, x + 8.0, y, 2.5, color);
            x += 14.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::logic::puzzle::{PuzzleKind, PuzzleQuestionMaker};
    use crate::view::math::PANEL;

    const SEEDS: u32 = 300;

    fn answer_slot(question: &PuzzleQuestion) -> Option<usize> {
        question.answer_slot()
    }

    fn font() -> fontdue::Font {
        let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/fonts/Jua-Regular.ttf")).unwrap();
        fontdue::Font::from_bytes(bytes, fontdue::FontSettings::default()).unwrap()
    }

    /// Jua 글꼴로 잰 글 폭 (테두리 몫을 조금 더한다)
    fn width(font: &fontdue::Font, text: &str, size: f32) -> f32 {
        text.chars().map(|c| font.metrics(c, size).advance_width).sum::<f32>() + size * 0.2
    }

    fn questions(kind: PuzzleKind) -> Vec<PuzzleQuestion> {
        (0..SEEDS).map(|seed| PuzzleQuestionMaker::with_kinds(seed, &[kind]).next().expect("문제가 나온다")).collect()
    }

    fn all_questions() -> Vec<PuzzleQuestion> {
        PuzzleKind::ALL.into_iter().flat_map(questions).collect()
    }

    fn inside(inner: Rect, outer: Rect) -> bool {
        inner.x >= outer.x - 0.01 && inner.y >= outer.y - 0.01 && inner.right() <= outer.right() + 0.01 && inner.bottom() <= outer.bottom() + 0.01
    }

    fn apart(a: Rect, b: Rect) -> f32 {
        (a.x - b.right()).max(b.x - a.right()).max(a.y - b.bottom()).max(b.y - a.bottom())
    }

    #[test]
    fn choice_cells_are_big_apart_and_inside_the_panel() {
        let mut seen_kinds = 0;
        for q in all_questions().into_iter().filter(PuzzleQuestion::is_choice) {
            seen_kinds += 1;
            let rects: Vec<Rect> = (0..q.choice_count()).map(|s| choice_rect(&q, s)).collect();
            for (i, a) in rects.iter().enumerate() {
                assert!(inside(*a, PANEL), "{a:?}");
                assert!(a.h >= 72.0 && a.w >= 72.0, "누를 만한 크기: {a:?}");
                assert!(a.bottom() <= 526.5 && a.y >= 288.0, "글 아래, 판 안: {a:?}");
                for b in &rects[i + 1..] {
                    assert!(apart(*a, *b) >= 12.0, "{a:?} {b:?}");
                }
                assert_eq!(choice_slot_at(&q, a.center()), Some(i));
            }
        }
        assert!(seen_kinds > 600);
    }

    #[test]
    fn question_text_fits_in_two_lines_for_every_kind() {
        let font = font();
        for q in all_questions() {
            let max_width = if q.is_choice() { CHOOSE_RIGHT - TEXT_LEFT } else { TYPED_RIGHT - TEXT_LEFT };
            let (size, lines) = question_lines(&q.text, max_width, |s, size| width(&font, s, size));
            assert!(lines.len() <= TEXT_MAX_LINES, "{size} {}줄: {}", lines.len(), q.text);
            assert!(size >= 20.0);
            assert_eq!(lines.join(" "), q.text);
            // 글 아래 끝이 그림 자리 위
            let bottom = TEXT_FIRST_BASELINE + (lines.len() as f32 - 1.0) * TEXT_LINE + 8.0;
            assert!(bottom < if q.is_choice() { CHOOSE_TOP.min(SEESAW_TOP) } else { TYPED_PICTURE.y }, "{}", q.text);
        }
    }

    #[test]
    fn bars_stay_inside_their_rows_and_count_by_cells() {
        for q in questions(PuzzleKind::LengthClue) {
            let PuzzlePicture::Bars { lengths, .. } = &q.picture else { panic!() };
            for (slot, length) in lengths.iter().enumerate() {
                let cell = choice_rect(&q, slot);
                let bar = bar_rect(cell, *length);
                assert!(inside(bar, cell), "{length} {bar:?} {cell:?}");
                assert_eq!(bar.w / BAR_UNIT, *length as f32);
            }
        }
    }

    #[test]
    fn cups_and_shapes_stay_inside_their_cells_below_the_badge() {
        for q in questions(PuzzleKind::Cups) {
            let PuzzlePicture::Cups { cups } = &q.picture else { panic!() };
            for (slot, cup) in cups.iter().enumerate() {
                let cell = choice_rect(&q, slot);
                let rect = cup_rect(cell, cup.width, cup.height);
                assert!(inside(rect, cell) && rect.y >= cell.y + 48.0, "{cup:?} {rect:?} {cell:?}");
            }
        }
        for q in questions(PuzzleKind::Area) {
            let PuzzlePicture::Shapes { shapes } = &q.picture else { panic!() };
            for (slot, shape) in shapes.iter().enumerate() {
                if q.is_choice() {
                    let cell = choice_rect(&q, slot);
                    let grid = shape_rect(shape_area_in_cell(cell), shape, SHAPE_UNIT);
                    assert!(inside(grid, cell) && grid.y >= cell.y + 48.0, "{grid:?} {cell:?}");
                } else {
                    let unit = shape_unit(TYPED_PICTURE, shape, true);
                    assert!(inside(shape_rect(TYPED_PICTURE, shape, unit), TYPED_PICTURE));
                    assert!(unit >= 24.0, "칸이 작지 않다: {unit}");
                }
            }
        }
    }

    #[test]
    fn towers_fit_their_picture_and_the_answer_box_stays_above_the_pad() {
        for q in questions(PuzzleKind::TowerGap) {
            let PuzzlePicture::Towers { left_height, right_height, .. } = &q.picture else { panic!() };
            let (block_h, ground, left_x, right_x, block_w) = tower_layout(*left_height, *right_height);
            assert!(block_h >= 12.0, "블록이 너무 작다: {block_h}");
            let top = ground - (*left_height).max(*right_height) as f32 * block_h;
            assert!(top >= TYPED_PICTURE.y - 0.01 && ground <= TYPED_BOX.y, "{top} {ground}");
            assert!(left_x - block_w / 2.0 >= TYPED_PICTURE.x && right_x + block_w / 2.0 <= TYPED_PICTURE.right());
        }
        // 답 칸은 숫자판 앞, 숫자판 아래 끝 위 (아래 안내 카드 자리 495 위)
        assert!(TYPED_BOX.right() <= TYPED_RIGHT && TYPED_BOX.bottom() <= 494.0);
        for (pad, _) in crate::view::math::pad_buttons() {
            assert!(apart(pad, TYPED_BOX) >= 12.0 && apart(pad, TYPED_PICTURE) >= 12.0);
        }
    }

    #[test]
    fn seesaw_name_tags_stay_inside_their_cell_and_the_heavy_side_is_lower() {
        for q in questions(PuzzleKind::Seesaw) {
            let PuzzlePicture::Seesaws { seesaws, choices } = &q.picture else { panic!() };
            assert_eq!(choices.len(), 4);
            for (i, s) in seesaws.iter().enumerate() {
                let cell = seesaw_cell(i, seesaws.len());
                let (l, r) = seesaw_ends(cell, s.left_is_down);
                assert_eq!(l.y > r.y, s.left_is_down, "내려간 쪽이 아래");
                for end in [l, r] {
                    let chip = chip_rect(end, SPRITE_W);
                    assert!(inside(chip, cell), "{chip:?} {cell:?}");
                }
                assert!(chip_rect(l, SPRITE_W).right() < chip_rect(r, SPRITE_W).x, "두 이름표가 겹치지 않는다");
                assert!(cell.bottom() < SEESAW_CHOICE_TOP);
            }
        }
    }

    #[test]
    fn every_seesaw_item_has_a_picture() {
        use crate::config::PUZZLE_SEESAW_ITEMS;
        for item in PUZZLE_SEESAW_ITEMS {
            assert!(picture_source(item).is_some(), "{item}의 그림이 없다");
        }
        assert_eq!(picture_source("니로"), Some(PictureSource::Character(CharacterKind::Niro)));
        assert_eq!(picture_source("카스테라"), Some(PictureSource::Zombie));
    }

    #[test]
    fn answer_labels_and_result_words_use_letters_the_font_has() {
        // 없는 글자는 네모(□)로 나온다. 글리프 0번이 "없는 글자"다.
        let font = font();
        let has = |t: &str| t.chars().all(|c| font.lookup_glyph_index(c) != 0);
        for label in PUZZLE_CHOICE_LABELS {
            assert!(has(label), "{label}");
            let says = crate::config::PUZZLE_WRONG_SLOT_TEXT.replace('□', label);
            assert!(has(&says), "{says}");
            assert!(crate::view::math::bubble_line_count(&says, |s| width(&font, s, crate::view::math::BUBBLE_SIZE)) <= 2, "{says}");
        }
    }

    // ---- 입력 ----

    fn puzzle_quiz(kind: PuzzleKind, seed: u32) -> MathQuiz {
        use crate::logic::english::EnglishQuestionMaker;
        use crate::logic::math::{MathQuestionMaker, QuizSubject};
        let maker = PuzzleQuestionMaker::with_kinds(seed, &[kind]);
        let mut quiz = MathQuiz::with_mix(MathQuestionMaker::new(seed), EnglishQuestionMaker::new(seed), maker, seed, [0, 0, 100]);
        quiz.add_waiting();
        quiz.open_next_waiting();
        assert_eq!(quiz.subject(), Some(QuizSubject::Puzzle));
        quiz
    }

    #[test]
    fn number_keys_and_taps_pick_a_choice_and_one_pick_per_frame() {
        use crate::view::math::{apply_quiz_input, MathKey};
        for kind in [PuzzleKind::LengthClue, PuzzleKind::Seesaw, PuzzleKind::Cups] {
            // 숫자 키 = 칸 번호
            let mut quiz = puzzle_quiz(kind, 4);
            let answer = answer_slot(quiz.puzzle_question().unwrap()).unwrap();
            apply_quiz_input(&mut quiz, &[MathKey::Digit(answer as u32 + 1)], None);
            assert_eq!(quiz.result(), Some(MathResult::Right), "{kind:?}");

            // 탭도 같다. 숫자판·지우기·확인·칸 밖은 아무 일이 없다
            let mut quiz = puzzle_quiz(kind, 5);
            let q = quiz.puzzle_question().unwrap().clone();
            let answer = answer_slot(&q).unwrap();
            apply_quiz_input(&mut quiz, &[MathKey::Digit(0), MathKey::Digit(9), MathKey::Erase, MathKey::Submit], Some(vec2(700.0, 150.0)));
            assert_eq!((quiz.result(), quiz.tries_left()), (None, 2), "{kind:?}");
            apply_quiz_input(&mut quiz, &[], Some(choice_rect(&q, answer).center()));
            assert_eq!(quiz.result(), Some(MathResult::Right), "{kind:?}");

            // 틀린 키 두 개를 한 프레임에 눌러도 기회는 하나만, 흐린 칸은 다시 눌러도 그대로
            let mut quiz = puzzle_quiz(kind, 6);
            let answer = answer_slot(quiz.puzzle_question().unwrap()).unwrap();
            let wrong: Vec<u32> = (0..4).filter(|s| *s != answer).map(|s| s as u32 + 1).collect();
            apply_quiz_input(&mut quiz, &[MathKey::Digit(wrong[0]), MathKey::Digit(wrong[1])], None);
            assert_eq!((quiz.result(), quiz.tries_left()), (Some(MathResult::TryAgain), 1), "{kind:?}");
            assert_eq!(look(&quiz, answer, wrong[0] as usize - 1), Look::Dim);
            apply_quiz_input(&mut quiz, &[MathKey::Digit(wrong[0])], None);
            assert_eq!(quiz.tries_left(), 1);
            apply_quiz_input(&mut quiz, &[MathKey::Digit(wrong[1])], None);
            assert_eq!(quiz.result(), Some(MathResult::Wrong));
            assert_eq!(look(&quiz, answer, answer), Look::Shine, "끝까지 틀리면 정답 칸이 반짝인다");
            assert!(quiz.result_text().unwrap().contains("정답은"));
        }
    }

    #[test]
    fn typed_puzzles_use_the_number_pad() {
        use crate::view::math::{apply_quiz_input, pad_buttons, MathKey};
        for kind in [PuzzleKind::TowerGap, PuzzleKind::Area] {
            let (seed, answer) = (0..200)
                .find_map(|seed| {
                    let q = puzzle_quiz(kind, seed);
                    q.puzzle_question().unwrap().answer_number().map(|n| (seed, n))
                })
                .expect("숫자 입력 문제가 나온다");
            let mut quiz = puzzle_quiz(kind, seed);
            // 숫자 키 1~4가 칸 고르기가 아니라 숫자로 들어간다
            let keys: Vec<MathKey> = answer.to_string().chars().map(|c| MathKey::Digit(c.to_digit(10).unwrap())).collect();
            apply_quiz_input(&mut quiz, &keys, None);
            assert_eq!(quiz.typed(), answer.to_string());
            // 숫자판 "확인"을 눌러 낸다
            let submit = pad_buttons().find(|(_, k)| *k == MathKey::Submit).unwrap().0;
            apply_quiz_input(&mut quiz, &[], Some(submit.center()));
            assert_eq!(quiz.result(), Some(MathResult::Right), "{kind:?}");
            // 고르기 칸 자리를 눌러도 숫자 문제는 아무 일이 없다
            let mut quiz = puzzle_quiz(kind, seed);
            apply_quiz_input(&mut quiz, &[], Some(vec2(300.0, 300.0)));
            assert_eq!((quiz.result(), quiz.typed()), (None, ""));
        }
    }

    #[test]
    fn whole_picture_stays_on_small_and_big_screens() {
        use crate::view::screen::Letterbox;
        for (w, h) in [(740.0, 360.0), (812.0, 375.0), (960.0, 540.0)] {
            let lb = Letterbox::for_window(w, h);
            for q in all_questions().into_iter().filter(PuzzleQuestion::is_choice).take(400) {
                for slot in 0..q.choice_count() {
                    let r = choice_rect(&q, slot);
                    let bottom_right = lb.offset + vec2(r.right(), r.bottom()) * lb.scale;
                    assert!(bottom_right.x <= w + 0.01 && bottom_right.y <= h + 0.01, "{w}x{h} {r:?}");
                    assert!(r.h * lb.scale >= 50.0, "{w}x{h}: 손가락으로 누를 만한 높이 {}", r.h * lb.scale);
                }
            }
        }
    }
}
