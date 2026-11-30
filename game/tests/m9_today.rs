//! M9 오늘 판 수·플레이 시간·1시간 안내 (US-137·139·140) 완료 조건 시험 (엘리).
//! 저장 글자를 거쳐 "새로고침"까지 이어 본다. 반복은 모두 횟수가 정해져 있다.

#[path = "../src/config.rs"]
mod config;
#[allow(dead_code)]
#[path = "../src/logic/mod.rs"]
mod logic;

use config::*;
use logic::settings::{settings_from_text, settings_to_text, Settings};
use logic::today::{kst_date_key, PlayTimer};

const DAY: u32 = 20261130;

/// 새로고침: 저장 글자로 만들었다가 다시 읽고, 타이머는 새로 만든다.
fn reload(s: &Settings) -> (Settings, PlayTimer) {
    (settings_from_text(&settings_to_text(s)), PlayTimer::new(true))
}

/// `frames`번(정해진 횟수)의 0.25초 프레임. 나온 안내를 모은다.
fn frames(t: &mut PlayTimer, s: &mut Settings, day: u32, frames: u32) -> Vec<u32> {
    (0..frames).filter_map(|_| t.tick(&mut s.today, day, 0.25).notice).collect()
}

#[test]
fn 새로고침해도_판_수와_시간이_이어진다() {
    let (mut s, mut t) = (Settings::default(), PlayTimer::new(true));
    assert_eq!(t.start_run(&mut s.today, DAY), Some(1));
    assert_eq!(t.start_run(&mut s.today, DAY), Some(2));
    frames(&mut t, &mut s, DAY, 12 * 60 * 4);
    let (mut s, mut t) = reload(&s);
    assert_eq!((s.today.plays, s.today.secs), (2, 720));
    assert_eq!(t.start_run(&mut s.today, DAY), Some(3));
    assert_eq!(t.run_secs(), 0);
    frames(&mut t, &mut s, DAY, 40);
    assert_eq!((t.run_secs(), s.today.secs), (10, 730));
}

#[test]
fn 일시간_안내는_새로고침해도_한_번이고_다음은_두_시간() {
    let (mut s, mut t) = (Settings::default(), PlayTimer::new(true));
    t.start_run(&mut s.today, DAY);
    assert_eq!(frames(&mut t, &mut s, DAY, 3600 * 4), vec![1]);
    let (mut s, mut t) = reload(&s);
    t.start_run(&mut s.today, DAY);
    assert!(frames(&mut t, &mut s, DAY, 3599 * 4).is_empty());
    assert_eq!(frames(&mut t, &mut s, DAY, 4), vec![2]);
}

#[test]
fn 백삼십분_저장으로_열면_세_시간에서_처음_안내한다() {
    let s = settings_from_text("1;today=20261130;plays=4;secs=7800;notice=0");
    let (mut s, mut t) = reload(&s);
    t.start_run(&mut s.today, DAY);
    assert!(frames(&mut t, &mut s, DAY, 2999 * 4).is_empty());
    assert_eq!(frames(&mut t, &mut s, DAY, 4), vec![3]);
}

#[test]
fn 한국_자정이_지나면_첫_번째_판() {
    // 2026-11-30 14:59:59 UTC와 15:00:00 UTC
    let before = 1_796_050_799_000.0;
    assert_eq!(kst_date_key(before), 20261130);
    assert_eq!(kst_date_key(before + 1000.0), 20261201);
    let s = settings_from_text("1;today=20261130;plays=7;secs=3700;notice=1");
    let (mut s, mut t) = reload(&s);
    assert_eq!(t.start_run(&mut s.today, kst_date_key(before + 1000.0)), Some(1));
    assert_eq!((s.today.secs, s.today.notice), (0, 0));
    assert!(!settings_to_text(&s).contains("20261130"));
}

#[test]
fn 오늘_칸이_가장_커도_저장_글자는_상한_안이고_개인_정보가_없다() {
    let s = settings_from_text("1;tutorial=1;tips=63;sound=1;music=100;effects=100;runs=9999.9999999.1,9999.9999999.1,9999.9999999.1,9999.9999999.1,9999.9999999.1;today=99991231;plays=999;secs=86400;notice=24");
    let text = settings_to_text(&s);
    assert!(text.len() <= SETTINGS_MAX_CHARS, "{}", text.len());
    assert!(text.is_ascii());
    assert_eq!(settings_from_text(&text), s);
}

#[test]
fn qa_타이머는_저장_글자를_바꾸지_않는다() {
    let start = settings_from_text("1;today=20261130;plays=2;secs=3598;notice=0");
    let mut s = start;
    let mut t = PlayTimer::new(false);
    assert_eq!(t.start_run(&mut s.today, DAY), None);
    assert!(frames(&mut t, &mut s, DAY, 100).is_empty());
    assert_eq!(settings_to_text(&s), settings_to_text(&start));
}
