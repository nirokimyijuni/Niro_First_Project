//! 오늘 몇 번째 판인지, 얼마나 놀았는지, 1시간 안내 (US-137·139·140). 순수 규칙만 있다.
//! 브라우저·시계·macroquad를 모른다. 지금 시각은 UTC 밀리초 숫자로, 흐른 시간은 `dt`(초)로 받는다.
//! "오늘"은 늘 한국 시간(KST) 자정에 바뀐다.
//!
//! 화면(로건)이 부르는 순서:
//! 1. 시작할 때 한 번 `PlayTimer::new(!qa_mode)`. 판이 바뀌어도 같은 것을 계속 쓴다.
//! 2. 판을 시작하는 순간(캐릭터 고르기 → 플레이, 다시 하기) `start_run(&mut settings.today, kst_date_key(now_ms))` 한 번, 그리고 저장.
//! 3. 플레이 장면에서 끝나기 전까지 매 프레임 `tick(&mut settings.today, kst_date_key(now_ms), dt)`.
//!    `notice`가 있으면 안내를 띄우고, `save_due`면 저장.
//! 4. 판이 끝날 때, 나갈 때(Esc), 탭이 숨겨질 때 저장하고 `saved()`를 부른다.

use crate::config::*;

/// 저장하는 "오늘" 값 네 가지. 어제 값은 남기지 않고 덮어쓴다. 개인 정보는 없다.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TodayPlay {
    /// 한국 날짜 키 (예 20261122). 0이면 아직 모른다
    pub day: u32,
    /// 오늘 시작한 판 수
    pub plays: u32,
    /// 오늘 총 플레이 시간 (초)
    pub secs: u32,
    /// 오늘 마지막으로 안내한 "몇 시간" (0이면 아직 안 했다)
    pub notice: u32,
}

impl TodayPlay {
    /// 날짜가 바뀌었으면 새 날로 비운다 (과거로 돌아가도 같다). 바꿨으면 true.
    /// 날짜 키 0(시각을 모름)은 아무것도 바꾸지 않는다.
    fn roll_over(&mut self, day: u32) -> bool {
        if day == 0 || day == self.day {
            return false;
        }
        *self = TodayPlay { day, ..TodayPlay::default() };
        true
    }
}

/// UTC 밀리초(JS의 `Date.now()`)를 한국 날짜 키 YYYYMMDD로 바꾼다.
/// `NaN`·`inf`·음수·9999년을 넘는 값은 0 (모름).
pub fn kst_date_key(utc_ms: f64) -> u32 {
    if !(0.0..=UTC_MS_MAX).contains(&utc_ms) {
        return 0;
    }
    let mut days_left = (utc_ms as u64 + KST_OFFSET_MS) / MS_PER_DAY; // 1970-01-01부터 지난 날 수
    for year in DATE_KEY_YEAR_MIN..=DATE_KEY_YEAR_MAX {
        for month in 1..=12 {
            let length = days_in_month(year, month) as u64;
            if days_left < length {
                return year * 10_000 + month * 100 + days_left as u32 + 1;
            }
            days_left -= length;
        }
    }
    0
}

fn days_in_month(year: u32, month: u32) -> u32 {
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// 저장 글자의 날짜: 숫자 8자리이고 달력에 있는 날만. 아니면 None.
pub fn parse_date_key(text: &str) -> Option<u32> {
    if text.len() != 8 || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let key: u32 = text.parse().ok()?;
    let (year, month, day) = (key / 10_000, key / 100 % 100, key % 100);
    let ok = (DATE_KEY_YEAR_MIN..=DATE_KEY_YEAR_MAX).contains(&year)
        && (1..=12).contains(&month)
        && (1..=days_in_month(year, month)).contains(&day);
    ok.then_some(key)
}

/// 1시간 안내 판단 (US-140). 오늘 총 초가 `before` → `after`로 늘 때, 안내해야 하면 "몇 시간"을 돌려준다.
/// `noticed`는 마지막으로 안내한 시간 수. 정시를 넘는 순간에만 한 번이고, 여러 정시를 건너뛰어도 한 번이다.
/// 하루에 `PLAY_NOTICE_MAX_PER_DAY`시간까지만.
pub fn play_notice_due(before: u32, after: u32, noticed: u32) -> Option<u32> {
    let hours_before = before / PLAY_NOTICE_SECONDS;
    let hours_after = after / PLAY_NOTICE_SECONDS;
    if hours_after <= hours_before {
        return None;
    }
    let hours = hours_after.min(PLAY_NOTICE_MAX_PER_DAY);
    (hours > noticed).then_some(hours)
}

/// `tick` 한 번의 결과.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PlayTick {
    /// Some(n)이면 이번 프레임에 "오늘 n시간" 안내를 띄운다
    pub notice: Option<u32>,
    /// true면 지금 설정을 저장한다 (30초마다, 안내가 나올 때, 날짜가 바뀔 때)
    pub save_due: bool,
}

/// 실제 플레이 시간을 세는 도구. 저장하지 않는 값(이번 판 시간, 1초가 안 되는 나머지)을 가진다.
#[derive(Debug, Clone, Default)]
pub struct PlayTimer {
    /// false면 (`?qa`) 판도 시간도 세지 않고 안내도 없다
    counting: bool,
    run_secs: u32,
    /// 아직 1초가 안 된 시간
    part: f32,
    /// 마지막 저장 뒤로 센 초
    unsaved_secs: u32,
}

impl PlayTimer {
    /// `counting`: 평소에는 true, `?qa`(`?qa=tutorial` 포함)면 false.
    pub fn new(counting: bool) -> PlayTimer {
        PlayTimer { counting, ..PlayTimer::default() }
    }

    /// 새 판 시작 (다시 하기도). 이번 판 시간은 0부터. 오늘 몇 번째 판인지 돌려준다. 세지 않으면 None.
    pub fn start_run(&mut self, today: &mut TodayPlay, day: u32) -> Option<u32> {
        self.run_secs = 0;
        if !self.counting {
            return None;
        }
        today.roll_over(day);
        if today.plays < TODAY_PLAYS_MAX {
            today.plays += 1;
        }
        Some(today.plays)
    }

    /// 플레이 장면의 한 프레임. `dt`는 실제로 흐른 시간(빨리감기를 곱하지 않은 값).
    /// 한 프레임은 `MAX_FRAME_SECONDS`까지만 센다 → 탭을 숨기거나 절전한 시간은 늘지 않는다.
    pub fn tick(&mut self, today: &mut TodayPlay, day: u32, dt: f32) -> PlayTick {
        let mut result = PlayTick::default();
        if !self.counting {
            return result;
        }
        result.save_due = today.roll_over(day);
        if dt.is_finite() {
            self.part += dt.clamp(0.0, MAX_FRAME_SECONDS);
        }
        // 한 프레임은 1초보다 짧아서 한 번에 많아야 1초가 찬다
        if self.part >= 1.0 {
            self.part -= 1.0;
            if self.run_secs < TODAY_SECS_MAX {
                self.run_secs += 1;
            }
            if today.secs < TODAY_SECS_MAX {
                let before = today.secs;
                today.secs += 1;
                self.unsaved_secs += 1;
                if let Some(hours) = play_notice_due(before, today.secs, today.notice) {
                    today.notice = hours;
                    result.notice = Some(hours);
                    result.save_due = true;
                }
            }
        }
        if self.unsaved_secs >= PLAY_TIME_SAVE_SECONDS {
            result.save_due = true;
        }
        if result.save_due {
            self.saved();
        }
        result
    }

    /// `tick`이 아닌 때(판 끝, Esc, 탭 숨김)에 저장했으면 부른다. 다음 30초를 새로 센다.
    pub fn saved(&mut self) {
        self.unsaved_secs = 0;
    }

    /// 이번 판 시간 (초). `?qa`면 늘 0.
    pub fn run_secs(&self) -> u32 {
        self.run_secs
    }

    /// 세고 있는지. false면 오늘 글(US-138)을 보이지 않는다.
    pub fn is_counting(&self) -> bool {
        self.counting
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: u32 = 20261122;
    const NEXT_DAY: u32 = 20261123;

    /// 초 단위 UTC 시각의 날짜 키
    fn key_at(utc_seconds: u64) -> u32 {
        kst_date_key(utc_seconds as f64 * 1000.0)
    }

    /// 0.25초 프레임 4번 = 1초. `seconds`는 정해진 횟수만큼만 돈다. 나온 안내를 모아 준다.
    fn play(timer: &mut PlayTimer, today: &mut TodayPlay, day: u32, seconds: u32) -> Vec<u32> {
        let mut notices = Vec::new();
        for _ in 0..seconds * 4 {
            notices.extend(timer.tick(today, day, 0.25).notice);
        }
        notices
    }

    #[test]
    fn 한국_자정에_날이_바뀐다() {
        // UTC 14:59:59 = 한국 23:59:59, UTC 15:00:00 = 한국 00:00:00
        assert_eq!(key_at(1_795_359_599), 20261122);
        assert_eq!(kst_date_key(1_795_359_599_999.0), 20261122);
        assert_eq!(key_at(1_795_359_600), 20261123);
        assert_eq!(key_at(0), 19700101);
    }

    #[test]
    fn 연말과_윤년_날짜가_맞다() {
        assert_eq!(key_at(1_798_729_199), 20261231);
        assert_eq!(key_at(1_798_729_200), 20270101);
        assert_eq!(key_at(1_835_362_800), 20280229);
        assert_eq!(key_at(1_835_449_200), 20280301);
        assert_eq!(key_at(4_107_510_000), 21000301, "2100년은 윤년이 아니다");
        assert_eq!(key_at(253_402_268_399), 99991231);
    }

    #[test]
    fn 이상한_시각은_0이다() {
        for ms in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0, -1.0e18, UTC_MS_MAX + 1000.0, 1.0e300, f64::MAX] {
            assert_eq!(kst_date_key(ms), 0, "{ms}");
        }
        assert_eq!(kst_date_key(UTC_MS_MAX), 99991231);
    }

    #[test]
    fn 달력에_있는_8자리_날짜만_읽는다() {
        assert_eq!(parse_date_key("20261122"), Some(20261122));
        assert_eq!(parse_date_key("20280229"), Some(20280229));
        for bad in ["", "abc", "2026112", "202611220", "20261322", "20261100", "20261131", "20270229", "+2026112", "-2026112", "19691231", "00000000"] {
            assert_eq!(parse_date_key(bad), None, "{bad}");
        }
    }

    #[test]
    fn 같은_날은_1_2_3번째이고_날이_바뀌면_1부터() {
        let mut today = TodayPlay::default();
        let mut timer = PlayTimer::new(true);
        for expected in 1..=3 {
            assert_eq!(timer.start_run(&mut today, DAY), Some(expected));
        }
        assert_eq!(timer.start_run(&mut today, NEXT_DAY), Some(1));
        assert_eq!(today.day, NEXT_DAY);
        // 기기 시계를 과거로 돌려도 그 날짜의 1번째
        assert_eq!(timer.start_run(&mut today, DAY), Some(1));
        assert_eq!(today.day, DAY);
    }

    #[test]
    fn 시각을_모르면_날을_바꾸지_않고_이어서_센다() {
        let mut today = TodayPlay { day: DAY, plays: 2, secs: 100, notice: 0 };
        let mut timer = PlayTimer::new(true);
        assert_eq!(timer.start_run(&mut today, 0), Some(3));
        play(&mut timer, &mut today, 0, 1);
        assert_eq!(today, TodayPlay { day: DAY, plays: 3, secs: 101, notice: 0 });
    }

    #[test]
    fn 판_수는_시작할_때만_늘고_상한에서_멈춘다() {
        let mut today = TodayPlay::default();
        let mut timer = PlayTimer::new(true);
        timer.start_run(&mut today, DAY);
        play(&mut timer, &mut today, DAY, 10);
        timer.saved(); // Esc로 나가기
        assert_eq!(today.plays, 1);
        today.plays = TODAY_PLAYS_MAX;
        assert_eq!(timer.start_run(&mut today, DAY), Some(TODAY_PLAYS_MAX));
    }

    #[test]
    fn 이번_판_시간은_0부터이고_오늘_시간은_이어진다() {
        let mut today = TodayPlay::default();
        let mut timer = PlayTimer::new(true);
        timer.start_run(&mut today, DAY);
        play(&mut timer, &mut today, DAY, 200);
        assert_eq!((timer.run_secs(), today.secs), (200, 200));
        timer.start_run(&mut today, DAY);
        assert_eq!((timer.run_secs(), today.secs), (0, 200));
        play(&mut timer, &mut today, DAY, 5);
        assert_eq!((timer.run_secs(), today.secs), (5, 205));
    }

    #[test]
    fn 보통_프레임도_실제_시간만큼_센다() {
        let mut today = TodayPlay::default();
        let mut timer = PlayTimer::new(true);
        timer.start_run(&mut today, DAY);
        for _ in 0..60 * 60 {
            timer.tick(&mut today, DAY, 1.0 / 60.0);
        }
        assert!((59..=60).contains(&today.secs), "{}", today.secs);
    }

    #[test]
    fn 긴_dt는_상한만큼만_센다() {
        let mut today = TodayPlay::default();
        let mut timer = PlayTimer::new(true);
        timer.start_run(&mut today, DAY);
        // 10초짜리 프레임 3번 = 0.75초라 아직 1초가 안 된다
        for _ in 0..3 {
            timer.tick(&mut today, DAY, 10.0);
        }
        assert_eq!(today.secs, 0);
        timer.tick(&mut today, DAY, 10.0);
        assert_eq!(today.secs, 1);
    }

    #[test]
    fn 이상한_dt는_패닉_없이_시간을_줄이지_않는다() {
        let mut today = TodayPlay { day: DAY, secs: 500, ..TodayPlay::default() };
        let mut timer = PlayTimer::new(true);
        for dt in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -1.0, -1.0e30, f32::MIN, 0.0] {
            for _ in 0..10 {
                timer.tick(&mut today, DAY, dt);
            }
            assert_eq!((today.secs, timer.run_secs()), (500, 0), "{dt}");
        }
        for _ in 0..4 {
            timer.tick(&mut today, DAY, f32::MAX);
        }
        assert_eq!(today.secs, 501, "이상한 값 뒤에도 정상으로 센다");
    }

    #[test]
    fn 자정을_넘기면_오늘_값은_0부터() {
        let mut today = TodayPlay { day: DAY, plays: 4, secs: 4000, notice: 1 };
        let mut timer = PlayTimer::new(true);
        let first = timer.tick(&mut today, NEXT_DAY, 0.25);
        assert!(first.save_due);
        assert_eq!(today, TodayPlay { day: NEXT_DAY, ..TodayPlay::default() });
        assert_eq!(play(&mut timer, &mut today, NEXT_DAY, 3600), vec![1], "다음 날은 새로 센다");
    }

    #[test]
    fn 총_초는_상한에서_멈추고_u32_최댓값도_안전하다() {
        let mut timer = PlayTimer::new(true);
        let mut today = TodayPlay { day: DAY, secs: TODAY_SECS_MAX - 1, notice: PLAY_NOTICE_MAX_PER_DAY, ..TodayPlay::default() };
        assert!(play(&mut timer, &mut today, DAY, 5).is_empty());
        assert_eq!(today.secs, TODAY_SECS_MAX);
        let mut huge = TodayPlay { day: DAY, plays: u32::MAX, secs: u32::MAX, notice: u32::MAX };
        timer.start_run(&mut huge, DAY);
        assert!(play(&mut timer, &mut huge, DAY, 3).is_empty());
        assert_eq!((huge.plays, huge.secs), (u32::MAX, u32::MAX), "넘치지도 줄지도 않는다");
    }

    #[test]
    fn 저장할_때는_30초마다() {
        let mut today = TodayPlay { day: DAY, ..TodayPlay::default() };
        let mut timer = PlayTimer::new(true);
        let frames = PLAY_TIME_SAVE_SECONDS * 4;
        let due: Vec<u32> = (1..=frames * 2).filter(|_| timer.tick(&mut today, DAY, 0.25).save_due).collect();
        assert_eq!(due, vec![frames, frames * 2]);
        // 다른 때에 저장했으면 30초를 새로 센다
        play(&mut timer, &mut today, DAY, PLAY_TIME_SAVE_SECONDS - 1);
        timer.saved();
        assert!(!(0..4).any(|_| timer.tick(&mut today, DAY, 0.25).save_due));
    }

    #[test]
    fn 정시를_넘는_순간에_한_번_안내한다() {
        assert_eq!(play_notice_due(3598, 3599, 0), None);
        assert_eq!(play_notice_due(3599, 3600, 0), Some(1));
        assert_eq!(play_notice_due(3600, 3601, 1), None);
        assert_eq!(play_notice_due(3600, 3601, 0), None, "이미 넘긴 정시는 뒤늦게 띄우지 않는다");
        assert_eq!(play_notice_due(7198, 7199, 1), None);
        assert_eq!(play_notice_due(7199, 7200, 1), Some(2));
        assert_eq!(play_notice_due(3599, 3600, 1), None, "같은 시간은 한 번만");
    }

    #[test]
    fn 이미_130분이면_3시간부터이고_여러_정시를_건너뛰어도_한_번() {
        assert_eq!(play_notice_due(7800, 7801, 0), None);
        assert_eq!(play_notice_due(10799, 10800, 0), Some(3));
        assert_eq!(play_notice_due(0, 18000, 0), Some(5));
        assert_eq!(play_notice_due(18000, 18001, 5), None);
    }

    #[test]
    fn 안내는_하루_상한까지만_이고_이상한_값에도_안전하다() {
        let max = PLAY_NOTICE_MAX_PER_DAY;
        assert_eq!(play_notice_due(0, u32::MAX, 0), Some(max));
        assert_eq!(play_notice_due(max * PLAY_NOTICE_SECONDS, u32::MAX, max), None);
        assert_eq!(play_notice_due(u32::MAX, u32::MAX, 0), None);
        assert_eq!(play_notice_due(u32::MAX, 0, 0), None);
        assert_eq!(play_notice_due(3599, 3600, u32::MAX), None);
    }

    #[test]
    fn 플레이_중_1시간_안내는_저장과_함께_한_번만() {
        let mut today = TodayPlay { day: DAY, secs: 3599, ..TodayPlay::default() };
        let mut timer = PlayTimer::new(true);
        let ticks: Vec<PlayTick> = (0..4).map(|_| timer.tick(&mut today, DAY, 0.25)).collect();
        assert_eq!(ticks[3], PlayTick { notice: Some(1), save_due: true });
        assert_eq!(today.notice, 1);
        assert!(play(&mut timer, &mut today, DAY, 10).is_empty());
        // 새로고침: 저장한 값으로 다시 열어도 같은 안내는 안 나온다
        let mut again = TodayPlay { secs: 3599, ..today };
        assert!(play(&mut PlayTimer::new(true), &mut again, DAY, 5).is_empty());
    }

    #[test]
    fn qa에서는_세지도_안내하지도_않는다() {
        let before = TodayPlay { day: DAY, plays: 0, secs: 3599, notice: 0 };
        let mut today = before;
        let mut timer = PlayTimer::new(false);
        assert!(!timer.is_counting());
        assert_eq!(timer.start_run(&mut today, NEXT_DAY), None);
        assert!(play(&mut timer, &mut today, NEXT_DAY, 40).is_empty());
        assert_eq!(timer.tick(&mut today, NEXT_DAY, 0.25), PlayTick::default());
        assert_eq!((today, timer.run_secs()), (before, 0));
    }
}
