//! 귀요미 우체통과 초대장 창 (US-148, 로건). 그림은 아이 그림대로 만든 3D 그림이다: 파란 상자, 눈 둘, 입 없음 (`art/three/postbox/`).
//! 어디 있고 새 편지가 왔는지, 언제 열고 닫히는지는 logic(`Game::postbox`, `has_new_letter`, `open_letter`)이 정하고, 여기는 보여 주기만 한다.

use super::assets::FileResult;
use super::hud::draw_pill;
use super::mission::{draw_round_rect, split_lines};
use super::screen::{VIRTUAL_HEIGHT, VIRTUAL_WIDTH};
use super::text::TextPainter;
use super::touch::{draw_star, glow_pulse, JOYSTICK_HINT_CENTER, JOYSTICK_RADIUS};
use crate::config::{LETTER_FROM_TEXT, LETTER_LINES, LETTER_TITLE};
use crate::logic::world::nearest_copy;
use macroquad::prelude::*;

/// 그림 파일 (그냥 서 있는 모습, 편지를 문 모습)
const PATHS: [&str; 2] = ["assets/sprites/postbox/postbox-idle.png", "assets/sprites/postbox/postbox-letter.png"];
/// 그림 한 장의 가로·세로와, 그 안에서 우체통이 차지하는 줄 (위 끝, 발 끝)
const ART_SIZE: Vec2 = Vec2::new(96.0, 128.0);
const ART_INK_ROWS: (f32, f32) = (23.0, 113.0);

// ---- 새 편지 표시 (맵) ----
/// 편지 봉투의 폭, 우체통 위로 뜬 틈, 통통 튀는 높이와 1초에 튀는 번
const SIGN_WIDTH: f32 = 46.0;
const SIGN_GAP: f32 = 10.0;
const SIGN_BOB: f32 = 12.0;
const SIGN_BOUNCES_PER_SECOND: f32 = 1.2;

// ---- 초대장 창 ----
const DIM: Color = Color::new(0.0, 0.0, 0.0, 0.45);
const PANEL: Rect = Rect::new(24.0, 12.0, 912.0, 516.0);
/// 보라색 밤하늘 (위, 아래)
const NIGHT: Color = Color::new(0.33, 0.24, 0.60, 1.0);
const NIGHT_LOW: Color = Color::new(0.48, 0.36, 0.76, 1.0);
const STAR: Color = Color::new(1.0, 0.92, 0.55, 1.0);
const PAPER: Color = Color::new(1.0, 0.97, 0.89, 1.0);
const PAPER_LINE: Color = Color::new(0.80, 0.66, 0.95, 1.0);
const INK: Color = Color::new(0.24, 0.14, 0.42, 1.0);
const TITLE_INK: Color = Color::new(0.56, 0.22, 0.72, 1.0);
const SEAL: Color = Color::new(0.93, 0.32, 0.36, 1.0);
const CARD: Rect = Rect::new(60.0, 36.0, 840.0, 384.0);
/// 글이 들어가는 자리 (왼쪽은 우체통 얼굴)
const WORDS: Rect = Rect::new(272.0, 128.0, 608.0, 224.0);
const TITLE_SIZE: f32 = 56.0;
const TITLE_BASELINE: f32 = 102.0;
pub const LINE_SIZE: f32 = 36.0;
const LINE_STEP: f32 = 48.0;
const FROM_SIZE: f32 = 32.0;
const FROM_BASELINE: f32 = 392.0;
/// 우체통 얼굴 그림의 가운데와 높이
const FACE_CENTER: Vec2 = Vec2::new(172.0, 236.0);
const FACE_HEIGHT: f32 = 250.0;
const TO_MAP: Rect = Rect::new(250.0, 436.0, 220.0, 78.0);
const CLOSE: Rect = Rect::new(490.0, 436.0, 220.0, 78.0);
const TO_MAP_FILL: Color = Color::new(1.0, 0.62, 0.15, 1.0);
pub const CLOSE_FILL: Color = Color::new(0.30, 0.62, 0.90, 1.0);
pub const BUTTON_SIZE: f32 = 42.0;
pub const TO_MAP_TEXT: &str = "지도 보기";
/// 처음 닫았을 때 "편지를 받았어요!" 다음에 이어지는 글
pub const MAP_GOT_TEXT: &str = "가방에 지도가 들어왔어요!";

/// 우체통 그림 두 장. 한 장을 못 받았으면 받은 그림을 대신 그리고, 둘 다 못 받았으면 안 그린다.
pub struct PostboxArt {
    pictures: Vec<Option<Texture2D>>,
}

impl PostboxArt {
    pub const COUNT: usize = PATHS.len();

    pub fn paths() -> impl Iterator<Item = String> {
        PATHS.into_iter().map(String::from)
    }

    pub fn from_files(files: Vec<FileResult>) -> PostboxArt {
        let pictures = files
            .into_iter()
            .map(|file| {
                let image = Image::from_file_with_format(&file.ok()?, Some(ImageFormat::Png)).ok()?;
                let texture = Texture2D::from_image(&image);
                texture.set_filter(FilterMode::Linear);
                Some(texture)
            })
            .collect();
        PostboxArt { pictures }
    }

    fn draw(&self, has_letter: bool, r: Rect, tint: Color) {
        if let Some(picture) = wanted_or_other(&self.pictures, has_letter as usize) {
            draw_texture_ex(picture, r.x, r.y, tint, DrawTextureParams { dest_size: Some(r.size()), ..Default::default() });
        }
    }
}

/// `wanted`번째 그림. 못 받았으면 받은 다른 그림.
fn wanted_or_other<T>(pictures: &[Option<T>], wanted: usize) -> Option<&T> {
    pictures.get(wanted).and_then(Option::as_ref).or_else(|| pictures.iter().flatten().next())
}

/// 몸 네모 `r`에 꽉 차게 서는 그림의 자리: 둘레 빈 줄만큼 크게 그려서 발이 땅에 닿는다.
fn picture_rect(r: Rect) -> Rect {
    let scale = r.h / (ART_INK_ROWS.1 - ART_INK_ROWS.0);
    let size = ART_SIZE * scale;
    Rect::new(r.center().x - size.x / 2.0, r.y - ART_INK_ROWS.0 * scale, size.x, size.y)
}

/// 맵의 우체통. `postbox`는 `Game::postbox`, `tint`는 밤 색.
pub fn draw_postbox(art: &PostboxArt, postbox: Rect, view_x: f32, new_letter: bool, tint: Color) {
    art.draw(new_letter, picture_rect(nearest_copy(postbox, view_x)), tint);
}

/// 새 편지 표시가 튀면서 차지하는 칸 전체 (맵 좌표). 다른 말풍선과 겹치는지 볼 때 쓴다.
/// 폰에서는 첫 화면의 우체통이 조이스틱 자리라서, 표시를 조이스틱 동그라미 위로 올려 또렷이 보이게 한다.
pub fn sign_space(postbox: Rect, view_x: f32, touch_mode: bool) -> Rect {
    let r = nearest_copy(postbox, view_x);
    let h = SIGN_WIDTH * 0.68 + SIGN_BOB;
    let above_joystick = JOYSTICK_HINT_CENTER.y - JOYSTICK_RADIUS - 2.0;
    let bottom = if touch_mode { (r.y - SIGN_GAP).min(above_joystick) } else { r.y - SIGN_GAP };
    Rect::new(r.center().x - SIGN_WIDTH / 2.0, bottom - h, SIGN_WIDTH, h)
}

/// 우체통 위에서 통통 튀는 편지 봉투. 밤에도 어두워지지 않는다.
pub fn draw_new_letter_sign(space: Rect, t: f32) {
    let up = SIGN_BOB * (t * SIGN_BOUNCES_PER_SECOND * std::f32::consts::PI).sin().abs();
    let h = space.h - SIGN_BOB;
    let c = vec2(space.center().x, space.bottom() - h / 2.0 - up);
    draw_circle(c.x, c.y, SIGN_WIDTH * 0.75, Color { a: 0.22 + 0.15 * glow_pulse(t), ..STAR });
    draw_envelope(c, SIGN_WIDTH);
}

/// 빨간 도장이 찍힌 편지 봉투.
fn draw_envelope(c: Vec2, w: f32) {
    let h = w * 0.68;
    let (l, t, r, b) = (c.x - w / 2.0, c.y - h / 2.0, c.x + w / 2.0, c.y + h / 2.0);
    draw_rectangle(l, t, w, h, PAPER);
    draw_line(l, t, c.x, c.y + h * 0.08, 2.5, INK);
    draw_line(r, t, c.x, c.y + h * 0.08, 2.5, INK);
    draw_rectangle_lines(l, t, w, b - t, 5.0, INK);
    draw_circle(c.x, c.y + h * 0.08, w * 0.12, SEAL);
}

/// 초대장 창에서 누른 곳.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LetterTap {
    Close,
    /// 닫고 바로 지도를 편다
    ToMap,
}

pub fn letter_tap_at(point: Vec2) -> Option<LetterTap> {
    [(CLOSE, LetterTap::Close), (TO_MAP, LetterTap::ToMap)].into_iter().find(|(r, _)| r.contains(point)).map(|(_, tap)| tap)
}

/// 편지 글을 `max_w`에 맞춰 나눈 줄들. 긴 줄은 먼저 문장이 끝나는 곳에서 나눈다. `width`는 글 폭을 재는 함수.
fn letter_lines(max_w: f32, width: impl Fn(&str) -> f32) -> Vec<String> {
    let sentences = |line: &'static str| match line.find(". ").filter(|_| width(line) > max_w) {
        Some(end) => vec![&line[..end + 1], &line[end + 2..]],
        None => vec![line],
    };
    LETTER_LINES.into_iter().flat_map(sentences).flat_map(|line| split_lines(line, max_w, &width)).collect()
}

/// 큰 버튼 하나. PC면 아래에 작은 키 글자.
pub fn draw_window_button(text: &TextPainter, r: Rect, label: &str, fill: Color, key: Option<&str>) {
    draw_pill(r.x, r.y, r.w, r.h, fill);
    text.centered(label, r.center().x, r.center().y + if key.is_some() { 6.0 } else { 15.0 }, BUTTON_SIZE, WHITE);
    if let Some(key) = key {
        text.centered(key, r.center().x, r.bottom() - 9.0, 22.0, WHITE);
    }
}

/// 초대장 창 (화면 좌표): 보라색 밤하늘 위의 편지지.
pub fn draw_letter(text: &TextPainter, art: &PostboxArt, touch_mode: bool) {
    let t = get_time() as f32;
    draw_rectangle(0.0, 0.0, VIRTUAL_WIDTH, VIRTUAL_HEIGHT, DIM);
    draw_round_rect(PANEL, 22.0, NIGHT);
    draw_round_rect(Rect::new(PANEL.x, 300.0, PANEL.w, PANEL.bottom() - 300.0), 22.0, NIGHT_LOW);
    // 버튼 옆의 달과 별
    draw_circle(830.0, 474.0, 30.0, STAR);
    draw_circle(844.0, 464.0, 25.0, NIGHT_LOW);
    for (x, y, r) in [(76.0, 482.0, 11.0), (128.0, 450.0, 7.0), (182.0, 496.0, 9.0), (756.0, 448.0, 8.0), (890.0, 442.0, 7.0), (780.0, 502.0, 6.0)] {
        draw_star(vec2(x, y), r + (t * 2.0 + x).sin(), 0.0, STAR);
    }

    draw_round_rect(CARD, 16.0, PAPER);
    let edge = 10.0;
    draw_rectangle_lines(CARD.x + edge, CARD.y + edge, CARD.w - edge * 2.0, CARD.h - edge * 2.0, 5.0, PAPER_LINE);

    // 우체통 얼굴: 살짝 둥실둥실
    let size = ART_SIZE * (FACE_HEIGHT / ART_SIZE.y);
    let top = FACE_CENTER.y - FACE_HEIGHT / 2.0 + (t * 2.2).sin() * 4.0;
    art.draw(true, Rect::new(FACE_CENTER.x - size.x / 2.0, top, size.x, size.y), WHITE);

    let plain = |words: &str, x: f32, y: f32, size: f32, color: Color| text.plain_zoomed(words, x, y, size, 1.0, color, BLANK);
    let title_w = text.width(LETTER_TITLE, TITLE_SIZE);
    plain(LETTER_TITLE, WORDS.center().x, TITLE_BASELINE, TITLE_SIZE, TITLE_INK);
    for side in [-1.0, 1.0] {
        draw_star(vec2(WORDS.center().x + side * (title_w / 2.0 + 34.0), TITLE_BASELINE - 20.0), 14.0, 0.0, TO_MAP_FILL);
    }
    let lines = letter_lines(WORDS.w, |s| text.width(s, LINE_SIZE));
    let first = WORDS.center().y - (lines.len() as f32 - 1.0) * LINE_STEP / 2.0 + LINE_SIZE * 0.36;
    for (i, line) in lines.iter().enumerate() {
        plain(line, WORDS.center().x, first + i as f32 * LINE_STEP, LINE_SIZE, INK);
    }
    plain(LETTER_FROM_TEXT, WORDS.right() - 20.0 - text.width(LETTER_FROM_TEXT, FROM_SIZE) / 2.0, FROM_BASELINE, FROM_SIZE, TITLE_INK);

    draw_window_button(text, TO_MAP, TO_MAP_TEXT, TO_MAP_FILL, None);
    draw_window_button(text, CLOSE, "닫기", CLOSE_FILL, (!touch_mode).then_some("Esc"));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::logic::character::CharacterKind;
    use crate::logic::game::Game;
    use crate::view::screen::Letterbox;

    /// 폰 화면 셋과 PC
    const SCREENS: [(f32, f32); 4] = [(960.0, 540.0), (812.0, 375.0), (740.0, 360.0), (915.0, 412.0)];

    #[test]
    fn a_missing_picture_is_replaced_by_the_other_one() {
        assert_eq!(wanted_or_other(&[Some("그냥"), Some("편지")], 1), Some(&"편지"));
        assert_eq!(wanted_or_other(&[Some("그냥"), None], 1), Some(&"그냥"));
        assert_eq!(wanted_or_other(&[None, Some("편지")], 0), Some(&"편지"));
        assert_eq!(wanted_or_other::<&str>(&[None, None], 0), None);
    }

    #[test]
    fn art_fills_the_body_and_stands_on_the_ground() {
        let r = Game::new(CharacterKind::Niro, 1).postbox().expect("집 앞 우체통");
        for path in PostboxArt::paths() {
            let bytes = std::fs::read(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap_or_else(|_| panic!("{path}"));
            let image = Image::from_file_with_format(&bytes, Some(ImageFormat::Png)).expect("PNG");
            assert_eq!(vec2(image.width as f32, image.height as f32), ART_SIZE);
            let rows: Vec<usize> = image.get_image_data().iter().enumerate().filter(|(_, p)| p[3] > 0).map(|(i, _)| i / image.width as usize).collect();
            let p = picture_rect(r);
            let y = |row: usize| p.y + row as f32 / ART_SIZE.y * p.h;
            assert!((y(rows[0]) - r.y).abs() < 1.0 && (y(rows[rows.len() - 1] + 1) - r.bottom()).abs() < 1.0, "{path}");
        }
    }

    #[test]
    fn letter_is_big_and_fits_and_buttons_are_easy_to_press() {
        // 한글은 폭이 글자 크기보다 조금 작다. 넉넉하게 1.0으로 잰다 (빈칸은 0.4)
        let width = |s: &str| s.chars().map(|c| if c == ' ' { 0.4 } else { 1.0 }).sum::<f32>() * LINE_SIZE;
        let lines = letter_lines(WORDS.w, width);
        assert!(lines.iter().all(|line| width(line) <= WORDS.w), "{lines:?}");
        assert!((lines.len() as f32 - 1.0) * LINE_STEP + LINE_SIZE <= WORDS.h, "{lines:?}");
        assert_eq!(lines.join(" "), LETTER_LINES.join(" "), "빠진 글이 없다");
        for (w, h) in SCREENS {
            let scale = Letterbox::for_window(w, h).scale;
            assert!(CLOSE.h * scale >= 44.0 && TO_MAP.h * scale >= 44.0 && LINE_SIZE * scale >= 20.0, "{w}x{h}");
        }
        assert!(!CLOSE.overlaps(&TO_MAP) && !CLOSE.overlaps(&CARD) && CLOSE.bottom() <= PANEL.bottom());
        assert_eq!(letter_tap_at(CLOSE.center()), Some(LetterTap::Close));
        assert_eq!(letter_tap_at(TO_MAP.center()), Some(LetterTap::ToMap));
        assert_eq!(letter_tap_at(CARD.center()), None);
    }

    #[test]
    fn new_letter_sign_is_on_the_first_screen_below_the_tutorial_bubble() {
        let game = Game::new(CharacterKind::Niro, 1);
        assert!(game.has_new_letter());
        let left = game.camera_left();
        for touch in [false, true] {
            let sign = sign_space(game.postbox().unwrap(), left + VIRTUAL_WIDTH / 2.0, touch);
            assert!(sign.x - left >= 0.0 && sign.right() - left <= VIRTUAL_WIDTH, "시작하자마자 보인다: {}", sign.x - left);
            assert!(!touch || sign.bottom() < JOYSTICK_HINT_CENTER.y - JOYSTICK_RADIUS, "조이스틱에 안 가린다");
            let on_screen = Rect { x: sign.x - left, ..sign };
            for other in [crate::view::tutorial::card_rect(touch), crate::view::help::button_rect(touch), crate::view::tutorial::skip_rect(touch)] {
                assert!(!on_screen.overlaps(&other), "{touch} {other:?}");
            }
        }
    }
}
