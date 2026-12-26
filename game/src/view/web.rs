//! 웹페이지(web/index.html)와 주고받기.
//! 브라우저에서는 index.html이 `loading_done`, `loading_failed`, `game_version_byte`, `best_days_load`, `best_days_save`,
//! `best_score_load`, `best_score_save`, 그리고 설정 저장 함수들(맨 아래)을 넣어 준다.
//! PC(네이티브)에서는 할 일이 없다.

use crate::config::*;

use crate::logic::settings::{settings_cleared, Settings};
use crate::logic::today::kst_date_key;
// 글자 만들고 읽기는 브라우저(wasm)에서만 쓴다. PC(네이티브)는 저장이 없어서 가져오면 안 쓰는 경고가 난다.
#[cfg(target_arch = "wasm32")]
use crate::logic::settings::{settings_from_text, settings_to_text};
#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
extern "C" {
    fn loading_done();
    /// 치운 로딩 덮개를 다시 덮고 "불러오지 못했어요 / 다시 하기"를 보여 준다 (BUG-049).
    fn loading_failed();
    /// 버전 글자(UTF-8)의 i번째 바이트. 끝을 지나거나 버전이 없으면 -1.
    fn game_version_byte(i: u32) -> i32;
    /// localStorage의 최고 기록. 없거나 못 읽으면 0.
    fn best_days_load() -> i32;
    fn best_days_save(days: u32);
    /// localStorage의 최고 점수. 없거나 못 읽으면 0.
    fn best_score_load() -> i32;
    fn best_score_save(score: u32);
    /// 주소에 `?qa`가 있으면 1, 아니면 0 (시험용 단축).
    fn qa_mode_on() -> i32;
    /// 주소가 `?qa=tutorial`이면 1 (시험용인데 튜토리얼 말풍선은 보고 싶을 때, US-123).
    fn qa_tutorial_on() -> i32;
    /// 캔버스가 못 덮는 곳의 색 (0xRRGGBB, 위 상태줄용 / 아래 남는 곳용).
    fn page_color(top: u32, bottom: u32);
    /// 게임이 소리를 내는 AudioContext가 지금 돌고 있으면 1 (브라우저가 첫 누름 뒤에 풀어 준다).
    fn sound_running() -> i32;
}

/// 지금 소리를 낼 수 있는지 (US-118). 막혀 있을 때 재생을 부탁하면 풀리는 순간 몰려 나와서 로고 목소리는 먼저 물어본다.
/// PC(네이티브)는 막힘이 없다.
pub fn sound_unlocked() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        unsafe { sound_running() == 1 }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        true
    }
}

thread_local! {
    /// 이번 프레임에 정한 (위, 아래) 색과, 웹페이지에 마지막으로 보낸 색
    static PAGE_COLOR: std::cell::Cell<(u32, u32)> = const { std::cell::Cell::new((0, 0)) };
    static PAGE_COLOR_SENT: std::cell::Cell<Option<(u32, u32)>> = const { std::cell::Cell::new(None) };
}

fn pack_rgb(c: macroquad::color::Color) -> u32 {
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
    byte(c.r) << 16 | byte(c.g) << 8 | byte(c.b)
}

/// 이번 장면의 가장자리 색을 정한다. 한 프레임에 여러 번 부르면 마지막 것이 이긴다.
pub fn set_page_color(top: macroquad::color::Color, bottom: macroquad::color::Color) {
    PAGE_COLOR.with(|c| c.set((pack_rgb(top), pack_rgb(bottom))));
}

/// 보낼 색이 지난번과 다를 때만 돌려준다.
fn take_changed_page_color() -> Option<(u32, u32)> {
    let now = PAGE_COLOR.with(|c| c.get());
    (PAGE_COLOR_SENT.with(|s| s.replace(Some(now))) != Some(now)).then_some(now)
}

/// 프레임 끝(`next_frame` 전)에 한 번 부른다.
pub fn flush_page_color() {
    if let Some((top, bottom)) = take_changed_page_color() {
        #[cfg(target_arch = "wasm32")]
        unsafe {
            page_color(top, bottom);
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = (top, bottom);
    }
}

/// 웹페이지의 "Now Loading..." 화면(도는 점 + 글자)을 치운다. 게임이 첫 화면을 그린 뒤에 한 번 부른다.
pub fn hide_loading_screen() {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        loading_done();
    }
}

/// 꼭 필요한 파일을 끝내 못 받았을 때 웹페이지의 "불러오지 못했어요 / 다시 하기" 안내를 띄운다 (BUG-049).
/// PC(네이티브)는 그 안내가 없어서 글을 남기고 끝낸다.
pub fn show_load_failed() {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        loading_failed();
    }
    #[cfg(not(target_arch = "wasm32"))]
    panic!("꼭 필요한 그림이나 글꼴을 불러오지 못했어요 (game/ 폴더에서 실행했나요?)");
}

/// 저장된 최고 기록 (버틴 날, US-044). PC(네이티브)는 저장하지 않아서 늘 0.
pub fn load_best_days() -> u32 {
    #[cfg(target_arch = "wasm32")]
    {
        unsafe { best_days_load() }.max(0) as u32
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        0
    }
}

/// 최고 기록을 브라우저에 저장한다. PC(네이티브)에서는 아무 일도 안 한다.
pub fn save_best_days(days: u32) {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        best_days_save(days);
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = days;
}

/// 저장된 최고 점수 (US-069). PC(네이티브)는 저장하지 않아서 늘 0.
pub fn load_best_score() -> u32 {
    #[cfg(target_arch = "wasm32")]
    {
        unsafe { best_score_load() }.max(0) as u32
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        0
    }
}

/// 최고 점수를 브라우저에 저장한다. PC(네이티브)에서는 아무 일도 안 한다.
pub fn save_best_score(score: u32) {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        best_score_save(score);
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = score;
}

/// 배포 버전 (US-031). `deploy/build.sh`가 `dist/index.html`에 넣는 `window.GAME_VERSION`.
/// 로컬 `cargo run`이나 버전 없이 연 페이지에서는 None (타이틀에 아무것도 안 그린다).
pub fn game_version() -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    {
        const MAX_LEN: u32 = 64;
        let mut bytes = Vec::new();
        for i in 0..MAX_LEN {
            let b = unsafe { game_version_byte(i) };
            if !(0..=255).contains(&b) {
                break;
            }
            bytes.push(b as u8);
        }
        String::from_utf8(bytes).ok().filter(|v| !v.is_empty())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        None
    }
}

/// 시험용 단축을 켤지 (view::qa). 브라우저는 주소에 `?qa`가 있을 때만, PC 실행은 `cargo run -- qa`일 때만 true.
pub fn qa_mode() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        unsafe { qa_mode_on() == 1 }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::env::args().skip(1).any(|a| qa_arg_is_on(&a))
    }
}

/// `cargo run -- qa`나 `cargo run -- qa=tutorial`이면 시험용 단축이 켜진다 (브라우저의 `?qa`, `?qa=tutorial`과 같다).
#[cfg(any(test, not(target_arch = "wasm32")))]
fn qa_arg_is_on(arg: &str) -> bool {
    arg == "qa" || arg == "qa=tutorial"
}

/// 튜토리얼 말풍선을 켜서 볼지 (US-123, 임시-131). 브라우저는 주소가 `?qa=tutorial`일 때만, PC 실행은 `cargo run -- qa=tutorial`일 때만 true.
/// 그냥 `?qa`는 false라서 안내가 나오지 않는다. 저장은 `?qa=tutorial`에서도 읽지도 쓰지도 않는다.
pub fn qa_tutorial_mode() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        unsafe { qa_tutorial_on() == 1 }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::env::args().skip(1).any(|a| a == "qa=tutorial")
    }
}

/// 이번 판에 안내(말풍선)를 끌지: `?qa`일 때만 끄고, `?qa=tutorial`이면 켠다. 평소 주소에서는 켜 둔다.
pub fn no_guide() -> bool {
    qa_mode() && !qa_tutorial_mode()
}

// ---- 설정 저장 (US-125) ----
// 한계: 저장은 이 브라우저 안에만 있다. 다른 기기, 시크릿 창, 브라우저 데이터를 지우면 사라진다.
// 브라우저(index.html)는 `settings_load_byte`, `settings_save_begin`, `settings_save_byte`, `settings_save_end`,
// `settings_clear`를 넣어 준다. 글자는 바이트 하나씩 주고받는다 (game_version_byte와 같은 방식).

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
extern "C" {
    /// 저장 글자(UTF-8)의 i번째 바이트. 끝을 지나거나 없거나 못 읽으면 -1.
    fn settings_load_byte(i: u32) -> i32;
    fn settings_save_begin();
    fn settings_save_byte(b: u32);
    /// 모은 바이트를 새 키에 쓴다. 실패하면 조용히 넘어간다.
    fn settings_save_end();
    fn settings_clear();
    /// 모은 바이트를 쓰지 않고 들고만 있는다. 탭이 숨겨지거나 닫힐 때 웹페이지가 쓴다 (US-139).
    fn settings_hold_end();
    /// 웹페이지가 들고 있던 것을 썼으면 1을 한 번 돌려준다.
    fn settings_hidden_saved() -> i32;
    /// `Date.now()`: UTC 밀리초.
    fn now_ms() -> f64;
}

/// 바이트들을 저장 글자로 바꾼다. 너무 길거나 UTF-8이 깨졌으면 빈 글자(= 기본값).
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))] // 브라우저(wasm)에서만 쓴다. PC 실행은 저장이 없다.
fn settings_text_from_bytes(bytes: &[u8]) -> String {
    match String::from_utf8(bytes.to_vec()) {
        Ok(t) if t.chars().count() <= SETTINGS_MAX_CHARS => t,
        _ => String::new(),
    }
}

/// 시작할 때 한 번 읽는다. `?qa`이거나 PC(네이티브)이거나 저장이 없거나 이상하면 기본값.
pub fn load_settings() -> Settings {
    #[cfg(target_arch = "wasm32")]
    {
        if qa_mode() {
            return Settings::default();
        }
        // 글자 수 제한(SETTINGS_MAX_CHARS)은 한 글자가 최대 4바이트라서 바이트는 4배까지만 받는다.
        let mut bytes = Vec::new();
        for i in 0..(SETTINGS_MAX_CHARS as u32 * 4) {
            let b = unsafe { settings_load_byte(i) };
            if !(0..=255).contains(&b) {
                break;
            }
            bytes.push(b as u8);
        }
        settings_from_text(&settings_text_from_bytes(&bytes))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        Settings::default()
    }
}

/// 값이 바뀔 때만 부른다 (매 프레임 X). `?qa`와 PC에서는 아무 일도 안 한다.
pub fn save_settings(settings: &Settings) {
    #[cfg(target_arch = "wasm32")]
    {
        if qa_mode() {
            return;
        }
        send_settings(settings);
        unsafe { settings_save_end() };
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = settings;
}

/// 아직 저장할 때는 아니지만 값이 바뀌었을 때(플레이 시간 1초마다): 웹페이지에 맡겨 두면 탭이 숨겨지거나 닫힐 때 쓴다.
/// 숨겨진 탭에서는 게임 루프가 돌지 않아서 게임이 그때 직접 저장할 수 없다. `?qa`와 PC에서는 아무 일도 안 한다.
pub fn hold_settings(settings: &Settings) {
    #[cfg(target_arch = "wasm32")]
    {
        if qa_mode() {
            return;
        }
        send_settings(settings);
        unsafe { settings_hold_end() };
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = settings;
}

#[cfg(target_arch = "wasm32")]
fn send_settings(settings: &Settings) {
    let text = settings_to_text(settings);
    unsafe {
        settings_save_begin();
        for b in text.bytes() {
            settings_save_byte(b as u32);
        }
    }
}

/// 지난번에 물은 뒤로 탭이 숨겨지며 맡긴 설정이 저장됐으면 true (한 번만).
pub fn took_hidden_save() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        unsafe { settings_hidden_saved() == 1 }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        false
    }
}

/// 지금의 한국 날짜 키 (YYYYMMDD, 0이면 모름). 브라우저는 `Date.now()`, PC 실행은 컴퓨터 시계의 UTC 시각을 쓴다.
/// 기기의 시간대는 쓰지 않는다: 한국 시간 계산은 `logic::today`가 한다.
pub fn today_key() -> u32 {
    kst_date_key(utc_now_ms())
}

fn utc_now_ms() -> f64 {
    #[cfg(target_arch = "wasm32")]
    {
        unsafe { now_ms() }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(-1.0, |d| d.as_millis() as f64)
    }
}

/// 저장을 지우고 기본값을 돌려준다. 화면 버튼은 아직 없다 ([임시-139] 부모님 결정 대기).
#[allow(dead_code)]
pub fn clear_settings() -> Settings {
    #[cfg(target_arch = "wasm32")]
    if !qa_mode() {
        unsafe { settings_clear() };
    }
    settings_cleared()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_color_is_sent_only_when_it_changes_and_last_call_wins() {
        use crate::view::logo::LOGO_RED;
        use macroquad::color::{BLACK, WHITE};
        set_page_color(WHITE, BLACK);
        set_page_color(LOGO_RED, LOGO_RED);
        assert_eq!(take_changed_page_color(), Some((0xff0000, 0xff0000)));
        assert_eq!(take_changed_page_color(), None);
        set_page_color(WHITE, BLACK);
        assert_eq!(take_changed_page_color(), Some((0xffffff, 0x000000)));
    }

    #[test]
    fn bytes_become_text_and_bad_ones_become_empty() {
        assert_eq!(settings_text_from_bytes(b"1;tutorial=1"), "1;tutorial=1");
        assert_eq!(settings_text_from_bytes(&[0xff, 0xfe]), "");
        assert_eq!(settings_text_from_bytes(&vec![b'a'; SETTINGS_MAX_CHARS + 1]), "");
    }

    #[test]
    fn qa_arguments_turn_the_shortcuts_on_and_only_qa_tutorial_shows_the_guide() {
        assert!(qa_arg_is_on("qa"));
        assert!(qa_arg_is_on("qa=tutorial"));
        assert!(!qa_arg_is_on("tutorial"));
        assert!(!qa_arg_is_on("qa=other"));
        // 시험 실행에는 qa 인자가 없으니 평소처럼 안내를 끄지 않는다
        assert!(!no_guide());
    }

    #[test]
    fn native_clock_gives_a_real_korean_date() {
        assert!(today_key() >= 20_260_101, "{}", today_key());
        assert!(!took_hidden_save());
    }

    #[test]
    fn native_has_no_storage() {
        let mut s = load_settings();
        assert_eq!(s, Settings::default());
        s.tutorial_done = true;
        save_settings(&s); // 아무 일도 없어야 한다
        assert_eq!(load_settings(), Settings::default());
        assert_eq!(clear_settings(), Settings::default());
    }
}
