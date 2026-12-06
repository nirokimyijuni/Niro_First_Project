//! 잠깐 퀴즈 새 문제 5종류와 섞기 시험 (US-141~146, D116) (수산나).
//! 기준: stories/backlog.md [임시-193]~[임시-205]. 문제 하나하나의 값(정답 하나, 범위)은 `logic/puzzle.rs`의 단위 시험이 본다.
//! 여기서는 퀴즈 창 규칙(기회, 체력, 글)과 수학·영어·새 문제 섞기를 본다. 반복은 모두 횟수가 정해져 있다.

#[path = "../src/config.rs"]
mod config;
#[allow(dead_code)]
#[path = "../src/logic/mod.rs"]
mod logic;

use config::*;
use logic::character::CharacterKind;
use logic::combat::CombatEvent;
use logic::english::EnglishQuestionMaker;
use logic::game::{Game, GameEvent};
use logic::math::{MathQuestionMaker, MathQuiz, MathResult, QuizSubject};
use logic::player::PlayerInput;
use logic::puzzle::{PuzzleKind, PuzzleQuestion, PuzzleQuestionMaker};
use logic::shop::Armor;
use logic::world::World;

const FRAME: f32 = 1.0 / 60.0;
const SEEDS: u32 = 1000;
const NONE: PlayerInput = PlayerInput { left: false, right: false, jump_pressed: false, attack_pressed: false };

fn quiz_with_mix(seed: u32, mix: [u32; 3]) -> MathQuiz {
    MathQuiz::with_mix(
        MathQuestionMaker::new(seed),
        EnglishQuestionMaker::new(seed),
        PuzzleQuestionMaker::new(seed),
        seed,
        mix,
    )
}

/// 문제를 한 번 열고 닫아서 어떤 종류였는지 돌려준다.
fn open_and_answer(quiz: &mut MathQuiz) -> QuizSubject {
    quiz.add_waiting();
    quiz.open_next_waiting();
    let subject = quiz.subject().expect("문제가 열려야 한다");
    assert!(quiz.answer_right().is_some());
    assert!(quiz.wait_after_answer(MATH_WRONG_SHOW_SECONDS).is_some());
    assert!(!quiz.is_open());
    subject
}

// ---- 섞는 비율 [임시-198] ----

#[test]
fn the_ratio_is_40_30_30_and_adds_up_to_100() {
    assert_eq!((QUIZ_MATH_PERCENT, QUIZ_ENGLISH_PERCENT, QUIZ_PUZZLE_PERCENT), (40, 30, 30));
    assert_eq!(QUIZ_MATH_PERCENT + QUIZ_ENGLISH_PERCENT + QUIZ_PUZZLE_PERCENT, 100);
}

#[test]
fn first_quiz_of_1000_seeds_is_about_40_30_30() {
    let (mut math, mut english, mut puzzle) = (0, 0, 0);
    for seed in 0..SEEDS {
        let mut g = Game::on_world(CharacterKind::Niro, seed, World::m1());
        g.math.add_waiting();
        g.math.open_next_waiting();
        match g.math.subject().expect("열린다") {
            QuizSubject::Math => math += 1,
            QuizSubject::English => english += 1,
            QuizSubject::Puzzle => puzzle += 1,
        }
    }
    assert!((350..=450).contains(&math), "수학 {math}");
    assert!((250..=350).contains(&english), "영어 {english}");
    assert!((250..=350).contains(&puzzle), "새 문제 {puzzle}");
}

/// 설정한 비율로 문제를 열어 종류별 횟수를 센다 (수학, 영어, 새 문제). 시드 5개 × 40번 = 200번.
fn counts_for(mix: [u32; 3]) -> [u32; 3] {
    let mut counts = [0; 3];
    for seed in 0..5 {
        let mut quiz = quiz_with_mix(seed, mix);
        for _ in 0..40 {
            match open_and_answer(&mut quiz) {
                QuizSubject::Math => counts[0] += 1,
                QuizSubject::English => counts[1] += 1,
                QuizSubject::Puzzle => counts[2] += 1,
            }
        }
    }
    counts
}

#[test]
fn a_zero_share_never_shows_up_and_one_hundred_shows_only_itself() {
    assert_eq!(counts_for([100, 0, 0]), [200, 0, 0]);
    assert_eq!(counts_for([0, 100, 0]), [0, 200, 0]);
    assert_eq!(counts_for([0, 0, 100]), [0, 0, 200]);
    assert_eq!(counts_for([0, 50, 50])[0], 0, "수학 0이면 수학이 없다");
    assert_eq!(counts_for([50, 0, 50])[1], 0, "영어 0이면 영어가 없다");
    assert_eq!(counts_for([50, 50, 0])[2], 0, "새 문제 0이면 새 문제가 없다");
    assert_eq!(counts_for([0, 0, 0]), [200, 0, 0], "셋 다 0이면 수학만");
}

#[test]
fn shares_that_do_not_add_up_to_100_are_split_by_ratio() {
    let [math, english, puzzle] = counts_for([2, 1, 1]); // 50 : 25 : 25
    assert!((80..=120).contains(&math), "수학 {math} / 200");
    assert!((30..=70).contains(&english), "영어 {english} / 200");
    assert!((30..=70).contains(&puzzle), "새 문제 {puzzle} / 200");
}

#[test]
fn when_no_puzzle_can_be_made_a_math_question_opens_and_closes() {
    let mut quiz = MathQuiz::with_mix(
        MathQuestionMaker::new(1),
        EnglishQuestionMaker::new(1),
        PuzzleQuestionMaker::with_kinds(1, &[]),
        1,
        [0, 0, 100],
    );
    quiz.add_waiting();
    quiz.open_next_waiting();
    assert_eq!(quiz.subject(), Some(QuizSubject::Math), "새 문제를 못 만들면 수학을 낸다");
    assert!(quiz.puzzle_question().is_none());
    assert_eq!(quiz.answer_right(), Some(MathResult::Right));
    assert_eq!(quiz.wait_after_answer(MATH_RIGHT_SHOW_SECONDS), Some(MathResult::Right));
    assert!(!quiz.is_open());
}

#[test]
fn old_two_subject_quiz_keeps_its_percent() {
    let mut quiz = MathQuiz::with_subjects(MathQuestionMaker::new(3), EnglishQuestionMaker::new(3), 3, 30);
    let mut english = 0;
    for _ in 0..200 {
        match open_and_answer(&mut quiz) {
            QuizSubject::English => english += 1,
            QuizSubject::Math => {}
            QuizSubject::Puzzle => panic!("새 문제가 없는 창이다"),
        }
    }
    assert!((30..=90).contains(&english), "영어 {english} / 200");
}

// ---- 같은 시드, 수학·영어는 그대로 [임시-194] ----

#[test]
fn same_seed_same_quizzes_and_math_and_english_are_the_same_as_without_new_questions() {
    for seed in [0, 7, 42] {
        let run = |seed: u32| {
            let mut quiz = MathQuiz::new(seed);
            let mut seen = Vec::new();
            for _ in 0..60 {
                quiz.add_waiting();
                quiz.open_next_waiting();
                seen.push((
                    quiz.subject(),
                    quiz.question().cloned(),
                    quiz.english_question().cloned(),
                    quiz.puzzle_question().cloned(),
                ));
                quiz.answer_right();
                quiz.wait_after_answer(MATH_WRONG_SHOW_SECONDS);
            }
            seen
        };
        let seen = run(seed);
        assert_eq!(seen, run(seed), "seed {seed}");
        for subject in [QuizSubject::Math, QuizSubject::English, QuizSubject::Puzzle] {
            assert!(seen.iter().any(|(s, ..)| *s == Some(subject)), "seed {seed}: {subject:?}가 안 나왔다");
        }
        // 새 문제가 끼어도 수학·영어 문제는 따로 만든 것과 같은 차례다.
        let mut math = MathQuestionMaker::new(seed);
        let mut english = EnglishQuestionMaker::new(seed);
        let mut puzzle = PuzzleQuestionMaker::new(seed);
        for (subject, q_math, q_english, q_puzzle) in &seen {
            match subject.unwrap() {
                QuizSubject::Math => assert_eq!(*q_math, math.next(), "seed {seed}"),
                QuizSubject::English => assert_eq!(*q_english, english.next(), "seed {seed}"),
                QuizSubject::Puzzle => assert_eq!(*q_puzzle, puzzle.next(), "seed {seed}"),
            }
        }
    }
}

#[test]
fn the_same_puzzle_kind_never_follows_itself_even_with_math_and_english_between() {
    for seed in 0..20 {
        let mut quiz = MathQuiz::new(seed);
        let mut last_kind = None;
        for _ in 0..100 {
            quiz.add_waiting();
            quiz.open_next_waiting();
            if let Some(q) = quiz.puzzle_question() {
                assert_ne!(Some(q.kind), last_kind, "seed {seed}: 새 문제 종류가 연달아 같다");
                last_kind = Some(q.kind);
            }
            quiz.answer_right();
            quiz.wait_after_answer(MATH_WRONG_SHOW_SECONDS);
        }
        assert!(last_kind.is_some());
    }
}

// ---- 창, 기회, 체력 [임시-195] ----

/// 새 문제 한 종류만 내는 퀴즈 창을 단 게임. 미션 실패와 해골은 섞지 않는다.
fn puzzle_game(seed: u32, kinds: &[PuzzleKind]) -> Game {
    let mut g = Game::on_world(CharacterKind::Niro, seed, World::m1());
    g.combat.skeleton_chance = 0.0;
    g.missions.turn_off_all();
    g.math = MathQuiz::with_mix(
        MathQuestionMaker::new(seed),
        EnglishQuestionMaker::new(seed),
        PuzzleQuestionMaker::with_kinds(seed, kinds),
        seed,
        [0, 0, 100],
    );
    g
}

fn open_night_puzzle(g: &mut Game) -> PuzzleQuestion {
    g.update(&NONE, DAY_SECONDS);
    assert!(g.clock.is_night());
    assert_eq!(g.math.subject(), Some(QuizSubject::Puzzle));
    g.math.puzzle_question().cloned().unwrap()
}

fn a_wrong_slot(q: &PuzzleQuestion, not: Option<usize>) -> usize {
    (0..q.choice_count()).find(|&s| Some(s) != q.answer_slot() && Some(s) != not).unwrap()
}

#[test]
fn choose_questions_have_2_tries_and_a_crossed_out_choice_cannot_be_picked_again() {
    for kind in [PuzzleKind::LengthClue, PuzzleKind::Seesaw, PuzzleKind::Cups] {
        let mut g = puzzle_game(7, &[kind]);
        let q = open_night_puzzle(&mut g);
        assert_eq!(PUZZLE_CHOICE_TRIES, 2);
        assert_eq!(g.math.tries_left(), 2);
        let wrong = a_wrong_slot(&q, None);
        assert_eq!(g.math.pick_choice(wrong), Some(MathResult::TryAgain));
        assert_eq!(g.math.result_text().unwrap(), "너무 아쉽다! 다시 해 볼까?");
        assert_eq!(g.math.tries_left_text(), "기회가 1번 남았어");
        assert!(g.math.is_crossed_out(wrong));
        assert_eq!(g.math.pick_choice(wrong), None, "흐려진 칸은 다시 골라도 아무 일이 없다");
        assert_eq!(g.math.pick_choice(q.choice_count()), None, "칸이 없는 자리");
        g.math.press_digit(1);
        assert_eq!(g.math.typed(), "", "고르기에는 숫자판이 없다");
        g.update(&NONE, 30.0);
        assert_eq!(g.math.puzzle_question(), Some(&q), "같은 문제, 시간 제한 없음");
        assert_eq!(g.combat.health.hp(), PLAYER_START_HP);
    }
}

#[test]
fn right_on_first_or_second_try_changes_nothing() {
    for miss_first in [false, true] {
        let mut g = puzzle_game(9, &[PuzzleKind::Cups]);
        let q = open_night_puzzle(&mut g);
        let before = (g.combat.health.hp(), g.wallet.coins(), g.score());
        if miss_first {
            assert_eq!(g.math.pick_choice(a_wrong_slot(&q, None)), Some(MathResult::TryAgain));
        }
        assert_eq!(g.math.pick_choice(q.answer_slot().unwrap()), Some(MathResult::Right));
        assert_eq!(g.math.result_text().unwrap(), "넌 최고야!");
        g.update(&NONE, MATH_RIGHT_SHOW_SECONDS - 0.1);
        assert!(g.math.is_open(), "칭찬 글 2초");
        g.update(&NONE, 0.2);
        assert!(!g.math.is_open());
        assert_eq!((g.combat.health.hp(), g.wallet.coins(), g.score()), before, "보상도 벌도 없다");
    }
}

#[test]
fn two_wrong_picks_show_the_slot_name_then_cost_2_hp_even_with_armor() {
    let mut g = puzzle_game(7, &[PuzzleKind::LengthClue]);
    g.shop.put_on_armor(Armor::Diamond);
    g.combat.health.set_armored(true);
    let q = open_night_puzzle(&mut g);
    let first = a_wrong_slot(&q, None);
    assert_eq!(g.math.pick_choice(first), Some(MathResult::TryAgain));
    assert_eq!(g.math.pick_choice(a_wrong_slot(&q, Some(first))), Some(MathResult::Wrong));
    let label = PUZZLE_CHOICE_LABELS[q.answer_slot().unwrap()];
    assert_eq!(g.math.result_text().unwrap(), format!("너무 아쉽다! 정답은 {label} 칸이야"));
    assert_eq!(g.math.pick_choice(q.answer_slot().unwrap()), None, "정답 글이 나온 뒤에는 고를 수 없다");
    assert_eq!(g.combat.health.hp(), PLAYER_START_HP, "정답 글을 보여 주는 동안은 그대로");
    g.update(&NONE, MATH_WRONG_SHOW_SECONDS - 0.1);
    assert!(g.math.is_open(), "정답 글 3초");
    let events = g.update(&NONE, 0.2);
    assert!(!g.math.is_open());
    assert_eq!(PUZZLE_WRONG_HP_LOSS, 2);
    assert_eq!(g.combat.health.hp(), PLAYER_START_HP - 2, "갑옷이어도 준다");
    assert!(events.contains(&GameEvent::Combat(CombatEvent::PlayerHurt { amount: 2, hp_left: PLAYER_START_HP - 2 })));
}

#[test]
fn seesaw_answer_text_uses_the_item_name_with_the_right_ending() {
    let mut g = puzzle_game(7, &[PuzzleKind::Seesaw]);
    let q = open_night_puzzle(&mut g);
    let first = a_wrong_slot(&q, None);
    g.math.pick_choice(first);
    g.math.pick_choice(a_wrong_slot(&q, Some(first)));
    let name = q.answer_label();
    let ending = if matches!(name.as_str(), "로건") { "이야" } else { "야" };
    let text = g.math.result_text().unwrap();
    assert!(text.starts_with("너무 아쉽다! 정답은 ") && text.ends_with(ending), "{text}");
    assert!(text.contains(&name), "{text}");
}

#[test]
fn tower_question_takes_typed_numbers_with_3_tries_and_shows_the_number() {
    let mut g = puzzle_game(7, &[PuzzleKind::TowerGap]);
    let q = open_night_puzzle(&mut g);
    let answer = q.answer_number().unwrap();
    assert_eq!((PUZZLE_TYPE_TRIES, g.math.tries_left()), (3, 3));
    assert_eq!(g.math.pick_choice(0), None, "숫자 입력 문제에는 고르기가 없다");
    let wrong = answer + 1;
    assert_eq!(g.math.type_and_submit(wrong), Some(MathResult::TryAgain));
    assert_eq!(g.math.result_text().unwrap(), "너무 아쉽다! 다시 해 볼까?");
    assert_eq!(g.math.type_and_submit(wrong), Some(MathResult::TryAgain));
    assert_eq!(g.math.tries_left_text(), "기회가 1번 남았어");
    assert_eq!(g.math.type_and_submit(wrong), Some(MathResult::Wrong));
    let text = g.math.result_text().unwrap();
    assert!(text.starts_with(&format!("너무 아쉽다! 정답은 {answer}")), "{text}");
    assert_eq!(g.math.type_and_submit(answer), None, "정답 글이 나온 뒤에는 넣을 수 없다");
    g.update(&NONE, MATH_WRONG_SHOW_SECONDS);
    assert_eq!(g.combat.health.hp(), PLAYER_START_HP - PUZZLE_WRONG_HP_LOSS);
}

#[test]
fn typed_answers_keep_3_digits_and_right_after_a_miss_is_right() {
    let mut g = puzzle_game(9, &[PuzzleKind::TowerGap]);
    let q = open_night_puzzle(&mut g);
    let answer = q.answer_number().unwrap();
    for d in [0, 1, 2, 3, 4] {
        g.math.press_digit(d);
    }
    assert_eq!(g.math.typed(), "123");
    g.math.erase();
    g.math.erase();
    g.math.erase();
    assert_eq!(g.math.type_and_submit(answer + 1), Some(MathResult::TryAgain));
    assert_eq!(g.math.type_and_submit(answer), Some(MathResult::Right));
    assert_eq!(g.math.result_text().unwrap(), MATH_RIGHT_TEXT);
}

#[test]
fn area_typed_question_uses_the_number_pad_and_area_choose_question_uses_choices() {
    let (mut saw_typed, mut saw_choose) = (false, false);
    for seed in 0..40 {
        let mut quiz = MathQuiz::with_mix(
            MathQuestionMaker::new(seed),
            EnglishQuestionMaker::new(seed),
            PuzzleQuestionMaker::with_kinds(seed, &[PuzzleKind::Area]),
            seed,
            [0, 0, 100],
        );
        quiz.add_waiting();
        quiz.open_next_waiting();
        let q = quiz.puzzle_question().cloned().unwrap();
        if q.is_choice() {
            saw_choose = true;
            assert_eq!(quiz.tries_left(), PUZZLE_CHOICE_TRIES);
            assert_eq!(quiz.pick_choice(a_wrong_slot(&q, None)), Some(MathResult::TryAgain));
        } else {
            saw_typed = true;
            assert_eq!(quiz.tries_left(), PUZZLE_TYPE_TRIES);
            assert_eq!(quiz.type_and_submit(q.answer_number().unwrap() + 1), Some(MathResult::TryAgain));
        }
    }
    assert!(saw_typed && saw_choose);
}

#[test]
fn two_wrong_picks_with_2_hp_go_down() {
    let mut g = puzzle_game(7, &[PuzzleKind::Cups]);
    let q = open_night_puzzle(&mut g);
    g.combat.health.lose_from_quiz(PLAYER_START_HP - 2);
    let first = a_wrong_slot(&q, None);
    g.math.pick_choice(first);
    g.math.pick_choice(a_wrong_slot(&q, Some(first)));
    let events = g.update(&NONE, MATH_WRONG_SHOW_SECONDS);
    assert_eq!(g.combat.health.hp(), 0);
    assert!(g.is_over());
    assert!(events.contains(&GameEvent::Combat(CombatEvent::PlayerDown)));
}

#[test]
fn everything_waits_while_a_puzzle_is_open() {
    let mut g = puzzle_game(7, &[PuzzleKind::Seesaw]);
    open_night_puzzle(&mut g);
    let clock = (g.clock.time_of_day_minutes(), g.clock.seconds_left_in_phase());
    let pos = g.player.pos;
    for _ in 0..(70.0 / FRAME) as usize {
        g.update(&PlayerInput { right: true, jump_pressed: true, attack_pressed: true, ..NONE }, FRAME);
    }
    assert!(g.math.is_open() && g.math.result().is_none(), "저절로 틀리거나 닫히지 않는다");
    assert_eq!((g.clock.time_of_day_minutes(), g.clock.seconds_left_in_phase()), clock);
    assert_eq!(g.player.pos, pos);
    assert!(g.combat.zombies.list.is_empty(), "몬스터가 나오지 않는다");
}
