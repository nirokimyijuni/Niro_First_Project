//! 오늘 글 (US-138·140): 판을 시작할 때 "오늘 N번째 판!", 오늘 1시간마다 부드러운 안내, 끝 화면 한 줄.
//! 숫자는 `logic::today`가 준 것을 보여 주기만 한다. 글은 눌리지 않고, 게임을 멈추지 않고, 소리가 없다.
//!
//! 자리 (가상 화면 960×540): 위쪽 가운데, 튜토리얼 말풍선 아래이고 말하는 시민 글·조이스틱·버튼 위 (`TODAY_BANNER_TOP`).
//! 같은 자리를 쓰는 것(캔 것 팝업, 깜짝 미션 한 줄 안내)이나 창(퀴즈·상점·제작대·가방·멈춤·도움말·QA)이 있으면
//! 글을 숨기고 시간도 멈췄다가, 사라진 뒤에 보여 준다.

use super::hud::{draw_pill, PANEL};
use super::screen::VIRTUAL_WIDTH;
use super::text::TextPainter;
use crate::config::*;
use macroquad::prelude::*;

/// 판을 시작할 때 글. 오늘 시간이 1분이 안 되면, 첫 판은 "처음이에요", 그다음 판은 시간 말 없이.
pub fn start_text(nth: u32, today_secs: u32) -> String {
    let minutes = today_secs / 60;
    let words = match (minutes, nth) {
        (0, 1) => TODAY_START_FIRST_TEXT,
        (0, _) => TODAY_START_SHORT_TEXT,
        _ => TODAY_START_TEXT,
    };
    words.replace("{n}", &nth.to_string()).replace("{m}", &minutes.to_string())
}

/// 1시간 안내 글.
pub fn notice_text(hours: u32) -> String {
    PLAY_NOTICE_TEXT.replace("{n}", &hours.to_string())
}

/// "3분 20초", 1분이 안 되면 "20초".
fn run_time(secs: u32) -> String {
    let (m, s) = (secs / 60, secs % 60);
    let seconds = TODAY_SECONDS_TEXT.replace("{s}", &s.to_string());
    if m == 0 {
        seconds
    } else {
        format!("{} {}", TODAY_MINUTES_TEXT.replace("{m}", &m.to_string()), seconds)
    }
}

/// 끝 화면 한 줄: "이번 판 3분 20초 · 오늘 N판 12분".
/// 판 중에 한국 자정을 넘겨 `plays`가 0이면 판 수는 뺀다. 오늘 1분이 안 되면 분도 뺀다.
/// 둘 다 없으면 이번 판 시간만.
pub fn end_line(run_secs: u32, plays: u32, today_secs: u32) -> String {
    let mut line = TODAY_END_RUN_TEXT.replace("{t}", &run_time(run_secs));
    let mut today = Vec::new();
    if plays > 0 {
        today.push(TODAY_PLAYS_TEXT.replace("{n}", &plays.to_string()));
    }
    if today_secs >= 60 {
        today.push(TODAY_MINUTES_TEXT.replace("{m}", &(today_secs / 60).to_string()));
    }
    if !today.is_empty() {
        line.push_str(TODAY_END_SEPARATOR);
        line.push_str(&TODAY_END_TODAY_TEXT.replace("{v}", &today.join(" ")));
    }
    line
}

/// 위쪽 가운데에 잠깐 보이는 글 하나. 새 글이 오면 앞 글을 바꾼다.
#[derive(Debug, Default)]
pub struct TodayBanner {
    now: Option<Showing>,
}

#[derive(Debug)]
struct Showing {
    words: String,
    size: f32,
    seconds: f32,
    age: f32,
}

impl TodayBanner {
    /// 판 시작 글. `nth`가 None이면(`?qa`) 아무 글도 없다.
    pub fn start(nth: Option<u32>, today_secs: u32) -> TodayBanner {
        TodayBanner { now: nth.map(|n| Showing { words: start_text(n, today_secs), size: TODAY_START_SIZE, seconds: TODAY_START_SECONDS, age: 0.0 }) }
    }

    /// 1시간 안내를 띄운다.
    pub fn notice(&mut self, hours: u32) {
        self.now = Some(Showing { words: notice_text(hours), size: PLAY_NOTICE_SIZE, seconds: PLAY_NOTICE_SHOW_SECONDS, age: 0.0 });
    }

    /// `held`: 창이나 같은 자리의 다른 글이 떠 있다. 그동안은 시간이 흐르지 않는다.
    pub fn update(&mut self, dt: f32, held: bool) {
        if held {
            return;
        }
        if let Some(showing) = &mut self.now {
            showing.age += dt;
            if showing.age >= showing.seconds {
                self.now = None;
            }
        }
    }

    /// 지금 들고 있는 글 (숨겨 둔 것도).
    #[cfg(test)]
    pub fn words(&self) -> Option<&str> {
        self.now.as_ref().map(|s| s.words.as_str())
    }

    /// 글이 있으면 그 판의 아래 끝. 큰 알림 글은 그 아래에 쌓인다.
    pub fn bottom(&self) -> Option<f32> {
        self.now.as_ref().map(|_| TODAY_BANNER_TOP + TODAY_BANNER_HEIGHT)
    }

    /// 화면 좌표로 그린다. 눌리는 곳이 아니다.
    pub fn draw(&self, text: &TextPainter) {
        let Some(showing) = &self.now else { return };
        let fade = (showing.age / TODAY_FADE_IN_SECONDS).min((showing.seconds - showing.age) / TODAY_FADE_OUT_SECONDS).clamp(0.0, 1.0);
        let room = TODAY_BANNER_MAX_WIDTH - TODAY_BANNER_PAD * 2.0;
        let size = showing.size * (room / text.width(&showing.words, showing.size).max(1.0)).min(1.0);
        let w = text.width(&showing.words, size) + TODAY_BANNER_PAD * 2.0;
        let x = (VIRTUAL_WIDTH - w) / 2.0;
        draw_pill(x, TODAY_BANNER_TOP, w, TODAY_BANNER_HEIGHT, Color { a: TODAY_BANNER_ALPHA * fade, ..PANEL });
        let baseline = TODAY_BANNER_TOP + TODAY_BANNER_HEIGHT / 2.0 + size * 0.34;
        let [r, g, b] = TODAY_TEXT_COLOR;
        text.centered(&showing.words, VIRTUAL_WIDTH / 2.0, baseline, size, Color::new(r, g, b, fade));
    }
}

/// 끝 화면 아래 왼쪽의 한 줄 ("다시 하기" 아래, "최근 5판" 표 왼쪽).
/// Jua 글꼴에는 가운뎃점(·)이 없어서, 글을 점 자리에서 나누고 점은 작은 동그라미로 그린다.
pub fn draw_end_line(text: &TextPainter, line: &str) {
    let (center_x, top, max_w, h) = TODAY_END_SPOT;
    let parts: Vec<&str> = line.split(TODAY_END_SEPARATOR).collect();
    let dots = TODAY_END_DOT_GAP * (parts.len() - 1) as f32;
    let words_at = |size: f32| parts.iter().map(|p| text.width(p, size)).sum::<f32>();
    let room = max_w - TODAY_BANNER_PAD * 2.0 - dots;
    let size = TODAY_END_SIZE * (room / words_at(TODAY_END_SIZE).max(1.0)).min(1.0);
    let w = words_at(size) + dots + TODAY_BANNER_PAD * 2.0;
    draw_pill(center_x - w / 2.0, top, w, h, PANEL);
    let baseline = top + h / 2.0 + size * 0.34;
    let mut x = center_x - w / 2.0 + TODAY_BANNER_PAD;
    for (i, part) in parts.iter().enumerate() {
        if i > 0 {
            draw_circle(x + TODAY_END_DOT_GAP / 2.0, baseline - size * 0.32, TODAY_END_DOT_RADIUS, WHITE);
            x += TODAY_END_DOT_GAP;
        }
        text.left(part, x, baseline, size, WHITE);
        x += text.width(part, size);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::gameover::RETRY_BUTTON;
    use crate::view::tutorial;

    #[test]
    fn start_text_is_soft_under_one_minute() {
        assert_eq!(start_text(1, 0), "오늘 1번째 판! 오늘 처음이에요");
        assert_eq!(start_text(2, 59), "오늘 2번째 판!");
        assert_eq!(start_text(3, 12 * 60 + 5), "오늘 3번째 판! 오늘 12분 했어요");
    }

    #[test]
    fn end_line_leaves_out_what_is_zero_after_midnight() {
        assert_eq!(end_line(200, 3, 720), "이번 판 3분 20초 · 오늘 3판 12분");
        assert_eq!(end_line(200, 0, 120), "이번 판 3분 20초 · 오늘 2분", "자정을 넘기면 판 수를 뺀다");
        assert_eq!(end_line(40, 1, 40), "이번 판 40초 · 오늘 1판");
        assert_eq!(end_line(40, 0, 10), "이번 판 40초");
    }

    #[test]
    fn notice_has_the_hour_number() {
        assert_eq!(notice_text(1), "오늘 1시간 놀았어요! 눈도 쉬어 줄까요?");
        assert_eq!(notice_text(3), "오늘 3시간 놀았어요! 눈도 쉬어 줄까요?");
    }

    #[test]
    fn banner_goes_away_on_time_and_waits_while_held() {
        let mut banner = TodayBanner::start(Some(2), 0);
        banner.update(60.0, true);
        assert!(banner.words().is_some(), "창이 열린 동안은 시간이 안 흐른다");
        banner.update(TODAY_START_SECONDS - 0.1, false);
        assert!(banner.words().is_some());
        banner.update(0.2, false);
        assert!(banner.words().is_none() && banner.bottom().is_none());
        banner.notice(1);
        banner.update(PLAY_NOTICE_SHOW_SECONDS - 0.1, false);
        assert!(banner.words().is_some_and(|w| w.contains("1시간")));
        banner.update(0.2, false);
        assert!(banner.words().is_none());
    }

    #[test]
    fn qa_has_no_start_text() {
        assert!(TodayBanner::start(None, 100).words().is_none());
    }

    #[test]
    fn show_times_are_in_the_story_range() {
        assert!((2.0..=3.0).contains(&TODAY_START_SECONDS));
        assert!((6.0..=8.0).contains(&PLAY_NOTICE_SHOW_SECONDS));
    }

    #[test]
    fn banner_sits_between_the_tutorial_bubble_and_the_citizen_words() {
        for touch_mode in [false, true] {
            assert!(TODAY_BANNER_TOP >= tutorial::card_rect(touch_mode).bottom());
            let help = crate::view::help::button_rect(touch_mode);
            assert!(help.right() <= (VIRTUAL_WIDTH - TODAY_BANNER_MAX_WIDTH) / 2.0);
        }
        // 땅에 선 시민 말풍선의 위 끝(약 300)과 폰 조이스틱 그림 위 끝(315)보다 위
        assert!(TODAY_BANNER_TOP + TODAY_BANNER_HEIGHT <= 290.0);
    }

    #[test]
    fn end_line_stays_under_retry_and_left_of_the_recent_table() {
        let (center_x, top, max_w, h) = TODAY_END_SPOT;
        let spot = Rect::new(center_x - max_w / 2.0, top, max_w, h);
        let (x, y, w, th) = RECENT_TABLE_RECT;
        assert!(!spot.overlaps(&Rect::new(x, y, w, th)));
        assert!(!spot.overlaps(&RETRY_BUTTON));
        assert!(spot.x >= 0.0 && spot.bottom() <= 540.0);
    }

    #[test]
    fn jua_font_can_draw_every_today_word() {
        let bytes = include_bytes!("../../assets/fonts/Jua-Regular.ttf");
        let font = fontdue::Font::from_bytes(bytes as &[u8], fontdue::FontSettings::default()).unwrap();
        // 끝 줄의 가운뎃점은 글꼴이 아니라 동그라미로 그린다 (`draw_end_line`)
        let all = [start_text(1, 0), start_text(12, 3600), end_line(3599, 999, 86_400), notice_text(24)].concat().replace(TODAY_END_SEPARATOR, " ");
        for c in all.chars().filter(|c| *c != ' ') {
            assert_ne!(font.lookup_glyph_index(c), 0, "Jua에 {c}가 없어요");
        }
    }
}
