//! 시험용 단축 (로건, 부모님 결정 2026-11-14 "시험 단축 만들기"): 엘리가 7일을 기다리지 않고 확인하게.
//! 주소에 `?qa`가 있을 때만 켜진다 (PC 실행은 `cargo run -- qa`). 보통 주소에서는 단축도 "QA" 표시도 없다.
//! PC는 Shift+숫자 키 1~9·0 (숫자 1·2·3만 누르면 포션·엔더열매라서, 부모님 결정 2026-11-15), 폰과 마우스는 오른쪽 위 "QA" 표를 눌러 큰 칸 창에서 고른다.
//! 규칙을 새로 만들지 않는다: logic의 pub 필드·함수(지갑, 가방, 상점, 무기, 시계, 상자 주사위)로 상태만 바꾼다.

use super::hud::draw_pill;
use super::screen::{VIRTUAL_HEIGHT, VIRTUAL_WIDTH};
use super::text::TextPainter;
use crate::config::{DAYS_TO_CLEAR, MONSTER_WORLD_QA_BLOCKED_TEXT, USE_ONLY_IN_MONSTER_WORLD_TEXT};
use crate::logic::antenna::AntennaPlace;
use crate::logic::english::EnglishQuestionMaker;
use crate::logic::math::{MathQuestionMaker, MathQuiz};
use crate::logic::puzzle::{PuzzleKind, PuzzleQuestionMaker};
use crate::logic::combat::CombatEvent;
use crate::logic::boxes::{BoxMonster, Surprise, SurpriseDice};
use crate::logic::game::Game;
use crate::logic::gathering::Material;
use crate::logic::monster_world::MonsterPlace;
use crate::logic::player::Facing;
use crate::logic::shop::{Armor, Potion};
use crate::logic::weapon::{DroppedWeapon, Weapon};
use macroquad::prelude::*;

/// 코인 채우기는 이만큼까지
pub const QA_COINS: u32 = 5000;
/// 재료 채우기는 종류마다 이만큼까지
pub const QA_MATERIALS: u32 = 20;
/// 포션·엔더열매는 이만큼까지
pub const QA_POTIONS: u32 = 3;
/// 7일째 저녁: 밤까지 남는 초. 클리어 직전: 마지막 밤이 끝날 때까지 남는 초.
pub const QA_EVENING_SECONDS_LEFT: f32 = 20.0;
pub const QA_CLEAR_SECONDS_LEFT: f32 = 10.0;
/// 상자 주사위를 바꿀 때 찾아볼 시드 수 (끝없이 돌지 않게)
const DICE_TRIES: u32 = 2000;

/// 오른쪽 "QA" 표: 정보판과 곡괭이 안내 상자보다 아래, 폰 버튼·조이스틱과 먼 곳 (BUG-031).
/// 상점·문제·제작대·멈춤 창이 열려 있으면 그리지도 받지도 않는다 (창의 칸·버튼을 가리지 않게).
pub const QA_BADGE: Rect = Rect::new(VIRTUAL_WIDTH - 104.0, 228.0, 92.0, 48.0);
const PANEL: Rect = Rect::new(30.0, 12.0, 900.0, 516.0);
const CELL_W: f32 = 205.0;
const CELL_H: f32 = 44.0;
const CELL_GAP: f32 = 5.0;
const COLUMN_GAP: f32 = 13.0;
/// 한 줄에 칸 수
const CELLS_IN_COLUMN: usize = 9;
/// 새 문제 보기 단축이 쓰는 시드 (누를 때마다 하나씩 올라서 다른 문제가 나온다)
static QUIZ_SEED: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QaAction {
    Coins,
    Materials,
    Items,
    DaySevenEvening,
    BeforeClear,
    NightNow,
    ToCave,
    ToBox,
    BoxMonsterNext,
    BoxItemNext,
    /// 새 문제 5종류를 하나씩 바로 본다 (숫자 키 없음, 표를 눌러서만). 누르면 그 종류만 나오는 문제 창이 바로 열린다.
    QuizBars,
    QuizTowers,
    QuizSeesaws,
    QuizCups,
    QuizShapes,
    /// 문제 종류를 원래대로 (수학 : 영어 : 새 문제 섞기)
    QuizNormal,
    /// 플레이어 앞에 도깨비 하나를 불러낸다 (US-147). 표를 눌러서만 (숫자 키 없음).
    Dokkaebi,
    /// 안테나가 뽑힌 자리에 나타난다 (US-151). 어느 곳인지 글로 알려 준다 (`message_after`).
    AntennaOn,
    /// 안테나를 플레이어 앞에 놓는다 (동굴 안에서도)
    AntennaHere,
    /// 안테나를 가지고 저승문을 열 수 있는 밤으로 간다 (US-152)
    GateNight,
    /// 바로 몬스터 세계로 간다 (US-153)
    ToMonsterWorld,
    /// 06:00 바로 앞으로 간다 (US-157). 몬스터 세계에 있으면 곧 돌아온다
    BeforeMorning,
    /// 도깨비 골 큐브 3개를 가방에 넣는다 (US-155)
    Cubes,
    /// 가장 가까운 도깨비 한 마리만 남긴다 (US-158)
    OneDokkaebi,
    /// 남은 도깨비를 다 없앤다: 광석 비와 돌아가는 문까지 온다 (US-159)
    NoDokkaebis,
    /// 몬스터 세계의 이 곳으로 간다 (US-154)
    ToPlace(MonsterPlace),
    /// 도깨비 상점 문 앞으로 간다 (US-160)
    ToShopDoor,
    /// 도깨비 방망이를 손에 든다 (US-160)
    Club,
    /// 도깨비 감투를 가방에 넣는다 (US-161)
    Hats,
    /// 우체통 앞으로 간다 (US-148)
    ToPostbox,
    /// 편지를 읽지 않고 지도를 가방에 넣는다 (US-149)
    MapInBag,
}

impl QaAction {
    /// 숫자 키 순서 (1~9, 0)
    pub const ALL: [QaAction; 35] = [
        QaAction::Coins,
        QaAction::Materials,
        QaAction::Items,
        QaAction::DaySevenEvening,
        QaAction::BeforeClear,
        QaAction::NightNow,
        QaAction::ToCave,
        QaAction::ToBox,
        QaAction::BoxMonsterNext,
        QaAction::BoxItemNext,
        QaAction::QuizBars,
        QaAction::QuizTowers,
        QaAction::QuizSeesaws,
        QaAction::QuizCups,
        QaAction::QuizShapes,
        QaAction::QuizNormal,
        QaAction::Dokkaebi,
        QaAction::AntennaOn,
        QaAction::AntennaHere,
        QaAction::GateNight,
        QaAction::ToMonsterWorld,
        QaAction::BeforeMorning,
        QaAction::Cubes,
        QaAction::OneDokkaebi,
        QaAction::NoDokkaebis,
        QaAction::ToPlace(MonsterPlace::Mountain),
        QaAction::ToPlace(MonsterPlace::Volcano),
        QaAction::ToPlace(MonsterPlace::Shop),
        QaAction::ToPlace(MonsterPlace::Sea),
        QaAction::ToPlace(MonsterPlace::River),
        QaAction::ToShopDoor,
        QaAction::Club,
        QaAction::Hats,
        QaAction::ToPostbox,
        QaAction::MapInBag,
    ];

    pub fn label(self) -> &'static str {
        match self {
            QaAction::Coins => "1 코인 5000",
            QaAction::Materials => "2 재료 채우기",
            QaAction::Items => "3 아이템 (또: 강화)",
            QaAction::DaySevenEvening => "4 7일째 저녁",
            QaAction::BeforeClear => "5 클리어 직전",
            QaAction::NightNow => "6 밤으로",
            QaAction::ToCave => "7 동굴 앞",
            QaAction::ToBox => "8 상자 앞 (도끼)",
            QaAction::BoxMonsterNext => "9 다음 상자=몬스터",
            QaAction::BoxItemNext => "0 다음 상자=아이템",
            QaAction::QuizBars => "퀴즈: 막대 길이",
            QaAction::QuizTowers => "퀴즈: 탑 칸 세기",
            QaAction::QuizSeesaws => "퀴즈: 시소",
            QaAction::QuizCups => "퀴즈: 컵 물",
            QaAction::QuizShapes => "퀴즈: 넓이 모양",
            QaAction::QuizNormal => "퀴즈 섞기 원래대로",
            QaAction::Dokkaebi => "도깨비 불러내기",
            QaAction::AntennaOn => "안테나 켜기",
            QaAction::AntennaHere => "안테나 앞에 놓기",
            QaAction::GateNight => "저승문 밤으로",
            QaAction::ToMonsterWorld => "몬스터 세계로",
            QaAction::BeforeMorning => "아침 바로 전으로",
            QaAction::Cubes => "큐브 3개",
            QaAction::OneDokkaebi => "도깨비 한 마리만",
            QaAction::NoDokkaebis => "도깨비 다 없애기",
            QaAction::ToPlace(place) => place.name(),
            QaAction::ToShopDoor => "도깨비 상점 문 앞",
            QaAction::Club => "도깨비 방망이",
            QaAction::Hats => "감투 3개",
            QaAction::ToPostbox => "우체통 앞",
            QaAction::MapInBag => "지도 받기",
        }
    }

    /// 원래 맵이나 동굴 자리로 옮기거나 거기에 무엇을 놓는 칸. 몬스터 세계에서는 막는다: x가 원래 맵과 달라서 주인공이 땅 밖에 서게 된다.
    fn needs_the_map(self) -> bool {
        matches!(self, QaAction::ToCave | QaAction::ToBox | QaAction::Dokkaebi | QaAction::AntennaOn | QaAction::AntennaHere | QaAction::GateNight | QaAction::ToMonsterWorld | QaAction::ToPostbox)
    }

    /// 몬스터 세계에서만 되는 칸
    fn needs_dokkaebis(self) -> bool {
        matches!(self, QaAction::OneDokkaebi | QaAction::NoDokkaebis)
    }

    /// 퀴즈 보기 단축이면 그 문제 종류.
    fn quiz_kind(self) -> Option<PuzzleKind> {
        match self {
            QaAction::QuizBars => Some(PuzzleKind::LengthClue),
            QaAction::QuizTowers => Some(PuzzleKind::TowerGap),
            QaAction::QuizSeesaws => Some(PuzzleKind::Seesaw),
            QaAction::QuizCups => Some(PuzzleKind::Cups),
            QaAction::QuizShapes => Some(PuzzleKind::Area),
            _ => None,
        }
    }

    /// 숫자 키 (Shift+). 앞 열 개만 있고, 퀴즈 보기는 표를 눌러서만 한다.
    fn key(self) -> Option<KeyCode> {
        const KEYS: [KeyCode; 10] = [
            KeyCode::Key1,
            KeyCode::Key2,
            KeyCode::Key3,
            KeyCode::Key4,
            KeyCode::Key5,
            KeyCode::Key6,
            KeyCode::Key7,
            KeyCode::Key8,
            KeyCode::Key9,
            KeyCode::Key0,
        ];
        let position = QaAction::ALL.iter().position(|a| *a == self)?;
        KEYS.get(position).copied()
    }
}

/// QA 창의 칸 자리 (가상 좌표): 네 줄로 아홉 칸씩
pub fn cell_rect(i: usize) -> Rect {
    let (col, row) = ((i / CELLS_IN_COLUMN) as f32, (i % CELLS_IN_COLUMN) as f32);
    Rect::new(PANEL.x + 20.0 + col * (CELL_W + COLUMN_GAP), PANEL.y + 64.0 + row * (CELL_H + CELL_GAP), CELL_W, CELL_H)
}

pub fn qa_tap_at(point: Vec2) -> Option<QaAction> {
    QaAction::ALL.into_iter().enumerate().find(|(i, _)| cell_rect(*i).contains(point)).map(|(_, a)| a)
}

/// 시험용 단축 상태. `enabled`가 false이면(보통 주소) 아무것도 하지 않는다.
#[derive(Debug, Default)]
pub struct Qa {
    pub enabled: bool,
    pub open: bool,
}

impl Qa {
    pub fn new(enabled: bool) -> Qa {
        Qa { enabled, open: false }
    }

    /// 이번 프레임에 Shift와 함께 누른 숫자 키의 단축. 꺼져 있거나 Shift가 없으면 None.
    pub fn key_action(&self) -> Option<QaAction> {
        if !self.enabled {
            return None;
        }
        if !super::input::shift_down() {
            return None;
        }
        QaAction::ALL.into_iter().find(|a| a.key().is_some_and(is_key_pressed))
    }

    /// "QA" 표를 눌렀는지. 꺼져 있으면 늘 false.
    pub fn badge_tapped(&self, tap: Option<Vec2>) -> bool {
        self.enabled && tap.is_some_and(|p| QA_BADGE.contains(p))
    }
}

/// 단축 하나를 게임에 적용한다. 상태만 바꾸고 규칙(쓰기·사기·싸움)은 그대로 logic이 한다.
/// 불러낸 도깨비의 `DokkaebiAppeared`처럼 효과로 보여 줄 일이 생기면 그 이벤트를 돌려준다 (없으면 None).
pub fn apply(game: &mut Game, action: QaAction) -> Option<CombatEvent> {
    if game.is_in_monster_world() && action.needs_the_map() {
        return None;
    }
    match action {
        QaAction::Coins => {
            let have = game.wallet.coins();
            game.wallet.add(QA_COINS.saturating_sub(have));
        }
        QaAction::Materials => {
            for m in Material::ALL {
                for _ in game.gathering.bag.count(m)..QA_MATERIALS {
                    game.gathering.bag.add(m);
                }
            }
        }
        QaAction::Items => {
            let bag = &mut game.gathering.bag;
            bag.has_pickaxe = true;
            bag.has_diamond_pickaxe = true;
            bag.syringe_guns = bag.syringe_guns.max(1);
            bag.ender_fruits = bag.ender_fruits.max(QA_POTIONS);
            bag.riding_car = true;
            for p in [Potion::Health, Potion::Poison] {
                for _ in game.shop.potions(p)..QA_POTIONS {
                    game.shop.add_potion(p);
                }
            }
            game.shop.put_on_skates();
            game.shop.put_on_armor(Armor::Diamond);
            let had_all = [Weapon::Sword, Weapon::Axe, Weapon::Gun].iter().all(|w| game.weapons.has(*w));
            for w in [Weapon::Sword, Weapon::Axe, Weapon::Gun] {
                if !game.weapons.has(w) {
                    game.weapons.add_bought(w);
                }
            }
            // 무기를 이미 다 가졌으면 또 누를 때마다 하늘 무기 셋이 주인공 위로 떨어진다: 줍기만 해도 강화 (US-127~130 확인용)
            if had_all && !game.is_in_monster_world() {
                let x = game.player.rect().center().x;
                for w in [Weapon::Sword, Weapon::Axe, Weapon::Gun] {
                    game.weapons.dropped.push(DroppedWeapon::above(w, x, &game.world));
                }
            }
        }
        QaAction::DaySevenEvening => skip_clock_to(game, DAYS_TO_CLEAR, false, QA_EVENING_SECONDS_LEFT),
        QaAction::BeforeClear => skip_clock_to(game, DAYS_TO_CLEAR, true, QA_CLEAR_SECONDS_LEFT),
        QaAction::NightNow => {
            if !game.clock.is_night() {
                game.clock.update(game.clock.seconds_left_in_phase() + 0.01);
            }
        }
        QaAction::ToCave => {
            if let Some(r) = game.world.cave_entrance() {
                stand_left_of(game, r);
            }
        }
        QaAction::ToBox => {
            let x = game.player.rect().center().x;
            let nearest = game
                .boxes
                .list
                .iter()
                .filter(|b| b.is_standing())
                .map(|b| b.rect)
                .min_by(|a, b| (a.center().x - x).abs().total_cmp(&(b.center().x - x).abs()));
            if let Some(r) = nearest {
                stand_left_of(game, r);
                if !game.weapons.has(Weapon::Axe) {
                    game.weapons.add_bought(Weapon::Axe);
                }
                game.weapons.hold(Weapon::Axe);
            }
        }
        QaAction::BoxMonsterNext => set_next_surprise(game, Surprise::Monster),
        QaAction::BoxItemNext => set_next_surprise(game, Surprise::Item),
        QaAction::QuizNormal => game.math = MathQuiz::new(next_quiz_seed()),
        QaAction::Dokkaebi => return game.spawn_dokkaebi_near_player(),
        QaAction::AntennaOn => game.turn_on_antenna(),
        QaAction::AntennaHere => {
            game.put_antenna_in_front_of_player();
        }
        QaAction::GateNight => {
            game.go_to_gate_night_with_antenna();
        }
        QaAction::ToMonsterWorld => {
            game.go_to_monster_world();
        }
        QaAction::BeforeMorning => {
            game.go_to_just_before_morning();
        }
        QaAction::Cubes => {
            game.put_cubes_in_bag();
        }
        QaAction::OneDokkaebi => {
            game.leave_only_one_dokkaebi();
        }
        QaAction::NoDokkaebis => {
            game.defeat_all_dokkaebis();
        }
        QaAction::ToPlace(place) => {
            game.go_to_monster_place(place);
        }
        QaAction::ToShopDoor => {
            game.go_to_dokkaebi_shop_door();
        }
        QaAction::Club => {
            game.give_dokkaebi_club();
        }
        QaAction::Hats => {
            game.put_hats_in_bag();
        }
        QaAction::ToPostbox => {
            game.go_to_postbox();
        }
        QaAction::MapInBag => {
            game.put_map_in_bag();
        }
        quiz => {
            if let Some(kind) = quiz.quiz_kind() {
                open_puzzle(game, kind);
            }
        }
    }
    None
}

/// 단축을 하기 전에 막히는 칸이면 그 까닭 (몬스터 세계에서 원래 맵 칸, 원래 맵에서 몬스터 세계 칸).
pub fn why_blocked(game: &Game, action: QaAction) -> Option<&'static str> {
    if action.needs_dokkaebis() && !game.is_in_monster_world() {
        return Some(USE_ONLY_IN_MONSTER_WORLD_TEXT);
    }
    (game.is_in_monster_world() && action.needs_the_map()).then_some(MONSTER_WORLD_QA_BLOCKED_TEXT)
}

/// 단축을 한 뒤 큰 글로 알려 줄 것: 안테나가 어디 있는지 (없으면 None).
pub fn message_after(game: &Game, action: QaAction) -> Option<&'static str> {
    if !matches!(action, QaAction::AntennaOn | QaAction::AntennaHere) {
        return None;
    }
    if game.gathering.bag.has_antenna {
        return Some("안테나는 벌써 가방에 있어요");
    }
    Some(match game.antenna_place()? {
        AntennaPlace::Beach => "안테나: 해변",
        AntennaPlace::Volcano => "안테나: 화산",
        AntennaPlace::Mountain => "안테나: 산",
        AntennaPlace::NearHome => "안테나: 집 바깥",
        AntennaPlace::Cave => "안테나: 동굴 안",
    })
}

fn next_quiz_seed() -> u32 {
    QUIZ_SEED.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

/// 그 종류의 새 문제만 나오는 문제 창을 바로 연다 (규칙은 logic이 한다: 창 열기, 기회, 결과 글).
/// 열려 있던 문제 창은 버린다. 다시 누르면 다른 문제가 나온다. "퀴즈 섞기 원래대로"로 되돌린다.
fn open_puzzle(game: &mut Game, kind: PuzzleKind) {
    let seed = next_quiz_seed();
    game.math = MathQuiz::with_mix(
        MathQuestionMaker::new(seed),
        EnglishQuestionMaker::new(seed),
        PuzzleQuestionMaker::with_kinds(seed, &[kind]),
        seed,
        [0, 0, 100],
    );
    game.math.add_waiting();
    game.math.open_next_waiting();
}

/// 시계를 앞으로만 돌려 `day`일째 `night`(낮/밤) 구간의 끝 `seconds_left`초 전에 둔다. 이미 지났으면 그대로.
fn skip_clock_to(game: &mut Game, day: u32, night: bool, seconds_left: f32) {
    let past = |g: &Game| g.clock.day_number() > day || (g.clock.day_number() == day && g.clock.is_night() && !night);
    if past(game) {
        return;
    }
    // 한 번에 한 구간씩. 7일이면 14번이면 된다.
    for _ in 0..64 {
        if game.clock.day_number() == day && game.clock.is_night() == night {
            break;
        }
        game.clock.update(game.clock.seconds_left_in_phase() + 0.01);
    }
    let left = game.clock.seconds_left_in_phase();
    if left > seconds_left {
        game.clock.update(left - seconds_left);
    }
}

/// 맵 밖(동굴)에 있으면 맵으로 나와서 `target` 왼쪽 땅에 오른쪽을 보고 선다.
fn stand_left_of(game: &mut Game, target: Rect) {
    game.in_cave = false;
    game.player.pos = vec2(target.x - game.player.size.x - 8.0, game.world.ground_y - game.player.size.y);
    game.player.vel = Vec2::ZERO;
    game.player.facing = Facing::Right;
}

/// 다음에 부서지는 상자가 `wanted`(몬스터면 좀비/스켈레톤 어느 쪽이든)가 되도록 상자 주사위를 새 시드로 바꾼다.
/// 주사위의 다른 수는 그대로 logic이 굴린다.
fn set_next_surprise(game: &mut Game, wanted: Surprise) {
    if let Some(seed) = seed_for(wanted) {
        game.boxes.dice = SurpriseDice::new(seed);
    }
}

fn seed_for(wanted: Surprise) -> Option<u32> {
    (1..DICE_TRIES).find(|s| {
        let mut dice = SurpriseDice::new(*s);
        let got = dice.roll_surprise();
        // 몬스터는 좀비가 나오게 (상자 좀비 "공격!"을 보기 쉽게)
        got == wanted && (wanted != Surprise::Monster || dice.roll_monster() == BoxMonster::Zombie)
    })
}

/// 오른쪽 위 작은 "QA" 표. 꺼져 있으면 아무것도 안 그린다.
pub fn draw_badge(text: &TextPainter, qa: &Qa) {
    if !qa.enabled {
        return;
    }
    let b = QA_BADGE;
    draw_pill(b.x, b.y, b.w, b.h, Color::new(0.75, 0.10, 0.55, 0.9));
    text.centered("QA", b.center().x, b.center().y + 12.0, 34.0, WHITE);
}

/// QA 창 (열려 있을 때만)
pub fn draw_menu(text: &TextPainter, qa: &Qa) {
    if !(qa.enabled && qa.open) {
        return;
    }
    draw_rectangle(0.0, 0.0, VIRTUAL_WIDTH, VIRTUAL_HEIGHT, Color::new(0.0, 0.0, 0.0, 0.4));
    draw_rectangle(PANEL.x, PANEL.y, PANEL.w, PANEL.h, Color::new(0.20, 0.05, 0.22, 0.95));
    text.centered("QA 단축 (시험용, PC는 Shift+숫자): 밖을 누르면 닫기", PANEL.center().x, PANEL.y + 44.0, 28.0, WHITE);
    for (i, a) in QaAction::ALL.into_iter().enumerate() {
        let r = cell_rect(i);
        draw_pill(r.x, r.y, r.w, r.h, Color::new(0.75, 0.10, 0.55, 1.0));
        // 칸에 안 들어가는 긴 글은 글자를 줄인다
        let size = (30.0_f32).min(30.0 * (r.w - 16.0) / text.width(a.label(), 30.0).max(1.0));
        text.centered(a.label(), r.center().x, r.center().y + size * 0.36, size, WHITE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::logic::character::CharacterKind;
    use crate::logic::game::Usable;
    use crate::logic::shop::ShopKind;

    fn game() -> Game {
        Game::new(CharacterKind::Niro, 7)
    }

    #[test]
    fn off_without_qa_in_the_address() {
        let qa = Qa::new(false);
        assert_eq!(qa.key_action(), None);
        assert!(!qa.badge_tapped(Some(QA_BADGE.center())), "보통 주소에서는 QA 표를 눌러도 아무 일 없다");
        assert!(Qa::new(true).badge_tapped(Some(QA_BADGE.center())));
        assert!(!Qa::new(true).badge_tapped(Some(vec2(5.0, 5.0))));
    }

    #[test]
    fn badge_is_below_the_info_panel_and_away_from_buttons_bug_031() {
        use crate::view::touch::{play_buttons_with_mine, BACK_BUTTON};
        // 정보판(폰 멈춤 버튼까지)보다 아래
        let info_bottom = crate::view::hud::hud_bottom(true, true);
        assert!(QA_BADGE.y > info_bottom, "정보판 아래");
        assert!(QA_BADGE.right() <= VIRTUAL_WIDTH && QA_BADGE.bottom() <= VIRTUAL_HEIGHT);
        assert!(!QA_BADGE.overlaps(&BACK_BUTTON));
        for b in play_buttons_with_mine(true, true) {
            let nearest = vec2(b.center.x.clamp(QA_BADGE.x, QA_BADGE.right()), b.center.y.clamp(QA_BADGE.y, QA_BADGE.bottom()));
            assert!(nearest.distance(b.center) > b.radius + 8.0, "{:?} 버튼과 떨어져 있다", b.kind);
        }
    }

    #[test]
    fn cube_shortcuts_fill_the_bag_and_leave_one_dokkaebi() {
        let mut g = game();
        apply(&mut g, QaAction::Cubes);
        assert_eq!(g.gathering.bag.cubes, 3);
        assert_eq!(why_blocked(&g, QaAction::OneDokkaebi), Some(USE_ONLY_IN_MONSTER_WORLD_TEXT));
        apply(&mut g, QaAction::ToMonsterWorld);
        assert_eq!(why_blocked(&g, QaAction::OneDokkaebi), None);
        apply(&mut g, QaAction::OneDokkaebi);
        assert_eq!(g.combat.dokkaebis.list.len(), 1);
    }

    #[test]
    fn cells_are_big_inside_the_panel_and_apart() {
        for i in 0..QaAction::ALL.len() {
            let r = cell_rect(i);
            assert!(PANEL.contains(r.point()) && PANEL.contains(vec2(r.right(), r.bottom())), "{i}");
            assert_eq!(qa_tap_at(r.center()), Some(QaAction::ALL[i]));
            for j in 0..i {
                assert!(r.intersect(cell_rect(j)).is_none());
            }
        }
        assert_eq!(qa_tap_at(vec2(5.0, 5.0)), None);
    }

    #[test]
    fn fills_coins_materials_and_items() {
        let mut g = game();
        apply(&mut g, QaAction::Coins);
        assert_eq!(g.wallet.coins(), QA_COINS);
        apply(&mut g, QaAction::Materials);
        assert!(Material::ALL.iter().all(|m| g.gathering.bag.count(*m) == QA_MATERIALS));
        apply(&mut g, QaAction::Materials);
        assert!(Material::ALL.iter().all(|m| g.gathering.bag.count(*m) == QA_MATERIALS), "두 번 눌러도 그만큼");
        apply(&mut g, QaAction::Items);
        let bag = &g.gathering.bag;
        assert!(bag.syringe_guns >= 1 && bag.has_diamond_pickaxe && bag.riding_car && bag.ender_fruits == QA_POTIONS);
        assert_eq!(g.shop.potions(Potion::Health), QA_POTIONS);
        assert!(g.shop.has_skates() && g.shop.armor() == Some(Armor::Diamond));
        assert!(g.can_switch() && g.weapons.has(Weapon::Gun));
    }

    #[test]
    fn pressing_items_again_drops_sky_weapons_that_upgrade() {
        use crate::logic::player::PlayerInput;
        let mut g = game();
        apply(&mut g, QaAction::Items);
        assert!(g.weapons.dropped.is_empty(), "처음에는 그냥 얻는다");
        assert_eq!(g.weapons.levels().level(Weapon::Gun), 0);
        apply(&mut g, QaAction::Items);
        assert_eq!(g.weapons.dropped.len(), 3);
        for _ in 0..300 {
            g.update(&PlayerInput::default(), 1.0 / 60.0);
            if g.weapons.dropped.is_empty() {
                break;
            }
        }
        for w in [Weapon::Sword, Weapon::Axe, Weapon::Gun] {
            assert_eq!(g.weapons.levels().level(w), 1, "{w:?}");
        }
        assert_eq!(g.take_weapon_events().len(), 3);
    }

    #[test]
    fn skips_to_day_seven_evening_and_before_clear() {
        let mut g = game();
        apply(&mut g, QaAction::DaySevenEvening);
        assert_eq!((g.clock.day_number(), g.clock.is_night()), (DAYS_TO_CLEAR, false));
        assert!((g.clock.seconds_left_in_phase() - QA_EVENING_SECONDS_LEFT).abs() < 0.1);
        apply(&mut g, QaAction::BeforeClear);
        assert_eq!((g.clock.day_number(), g.clock.is_night()), (DAYS_TO_CLEAR, true));
        assert!((g.clock.seconds_left_in_phase() - QA_CLEAR_SECONDS_LEFT).abs() < 0.1);
        assert!(!g.is_cleared());
        apply(&mut g, QaAction::DaySevenEvening);
        assert!(g.clock.is_night(), "시계는 뒤로 가지 않는다");
        let mut g = game();
        apply(&mut g, QaAction::NightNow);
        assert!(g.clock.is_night() && g.clock.day_number() == 1);
    }

    #[test]
    fn moves_to_the_cave_and_a_box_with_an_axe() {
        let mut g = game();
        apply(&mut g, QaAction::ToCave);
        let cave = g.world.cave_entrance().expect("긴 맵에는 동굴이 있다");
        assert!(g.player.rect().right() <= cave.x && cave.x - g.player.rect().right() < 20.0);
        apply(&mut g, QaAction::ToBox);
        assert_eq!(g.weapons.held(), Weapon::Axe);
        let body = g.player.rect();
        assert!(g.boxes.list.iter().any(|b| b.is_standing() && b.rect.x >= body.right() && b.rect.x - body.right() < 20.0));
    }

    #[test]
    fn dokkaebi_cell_calls_one_dokkaebi_in_front_and_reports_it() {
        let mut g = game();
        assert!(g.combat.dokkaebis.list.is_empty(), "처음에는 도깨비가 없다");
        let event = apply(&mut g, QaAction::Dokkaebi);
        assert!(matches!(event, Some(CombatEvent::DokkaebiAppeared { .. })));
        assert_eq!(g.combat.dokkaebis.list.len(), 1);
        assert!(QaAction::Dokkaebi.key().is_none(), "숫자 키 없이 표만");
        assert!(QaAction::ALL.contains(&QaAction::Dokkaebi) && QaAction::Dokkaebi.label().contains("도깨비"));
        assert!(apply(&mut g, QaAction::Coins).is_none(), "다른 칸은 이벤트가 없다");
    }

    #[test]
    fn antenna_cells_turn_it_on_and_say_where_it_is() {
        let mut said = Vec::new();
        for seed in 1..=60 {
            let mut g = Game::new(CharacterKind::Niro, seed);
            assert!(g.antenna_place().is_some(), "일반 플레이처럼 처음부터 있다 (D136)");
            assert!(apply(&mut g, QaAction::AntennaOn).is_none());
            let words = message_after(&g, QaAction::AntennaOn).expect("어느 곳인지 글");
            assert_eq!(words == "안테나: 동굴 안", g.antenna_here().is_none(), "동굴에 있으면 맵에는 안 보인다");
            if !said.contains(&words) {
                said.push(words);
            }
        }
        assert_eq!(said.len(), 5, "다섯 곳의 글이 모두 다르다: {said:?}");

        let mut g = game();
        apply(&mut g, QaAction::AntennaHere);
        assert!((g.antenna_here().unwrap().center().x - g.player.rect().center().x).abs() < 200.0);
        assert_eq!(message_after(&g, QaAction::AntennaHere), Some("안테나: 해변"));
        g.gathering.bag.has_antenna = true;
        assert_eq!(message_after(&g, QaAction::AntennaHere), Some("안테나는 벌써 가방에 있어요"));
        assert_eq!(message_after(&g, QaAction::Coins), None);
        assert!(QaAction::AntennaOn.key().is_none() && QaAction::AntennaHere.key().is_none(), "숫자 키 없이 표만");
    }

    #[test]
    fn gate_night_cell_makes_the_gate_ready_to_open() {
        let mut g = game();
        assert!(g.why_cant_open_gate().is_some());
        assert!(apply(&mut g, QaAction::GateNight).is_none());
        assert!(g.clock.is_night() && g.gathering.bag.has_antenna);
        assert_eq!(g.why_cant_open_gate(), None);
        assert!(g.gate_here().is_none(), "문은 가방에서 안테나를 써야 열린다");
        assert!(QaAction::GateNight.key().is_none(), "숫자 키 없이 표만");
    }

    #[test]
    fn monster_world_cells_go_there_and_to_the_morning() {
        use crate::logic::player::PlayerInput;
        let mut g = game();
        apply(&mut g, QaAction::ToMonsterWorld);
        assert!(g.is_in_monster_world());
        apply(&mut g, QaAction::BeforeMorning);
        assert!(g.is_in_monster_world() && g.clock.is_night() && g.clock.seconds_left_in_phase() < 3.0);
        for _ in 0..240 {
            g.update(&PlayerInput::default(), 1.0 / 60.0);
        }
        assert!(!g.is_in_monster_world() && !g.clock.is_night(), "진짜 06:00에 돌아온다");
    }

    #[test]
    fn place_cells_go_there_from_the_map_and_clearing_opens_the_return_gate() {
        for place in MonsterPlace::ALL {
            let mut g = game();
            apply(&mut g, QaAction::ToPlace(place));
            assert!(g.is_in_monster_world() && MonsterPlace::at(g.player.rect().center().x) == place, "{place:?}");
            apply(&mut g, QaAction::NoDokkaebis);
            assert!(g.combat.dokkaebis.list.is_empty() && g.return_gate_here().is_some());
        }
    }

    /// 몬스터 세계에서 어느 칸을 눌러도 주인공과 하늘 무기가 땅 밖에 놓이지 않는다.
    #[test]
    fn no_cell_moves_things_to_the_wrong_world() {
        for action in QaAction::ALL {
            let mut g = game();
            apply(&mut g, QaAction::Items);
            apply(&mut g, QaAction::ToMonsterWorld);
            let (x, dokkaebis) = (g.player.pos.x, g.combat.dokkaebis.list.len());
            let words = why_blocked(&g, action);
            apply(&mut g, action);
            assert!(g.is_in_monster_world(), "{action:?}");
            // "도깨비 한 마리만"과 "다 없애기"는 마릿수를 줄이는 것이, 곳 고르기는 그 곳으로 옮기는 것이 일이다
            let dokkaebis = match action {
                QaAction::OneDokkaebi => 1,
                QaAction::NoDokkaebis => 0,
                _ => dokkaebis,
            };
            assert_eq!(g.combat.dokkaebis.list.len(), dokkaebis, "{action:?}");
            match action {
                QaAction::ToPlace(place) => assert_eq!(MonsterPlace::at(g.player.rect().center().x), place),
                QaAction::ToShopDoor => assert_eq!(g.usable_in_reach(), Some(Usable::DokkaebiShopDoor)),
                _ => assert_eq!(g.player.pos.x, x, "{action:?}"),
            }
            assert!(g.weapons.dropped.is_empty(), "{action:?}: 하늘 무기는 원래 맵에만 떨어진다");
            assert_eq!(words.is_some(), action.needs_the_map(), "{action:?}: 막힌 칸은 까닭을 알려 준다");
        }
        assert!(QaAction::ALL.iter().all(|a| why_blocked(&game(), *a).is_some() == a.needs_dokkaebis()), "원래 맵에서는 막지 않는다");
    }

    #[test]
    fn shop_cells_give_the_club_and_hats_and_enough_coins() {
        let mut g = game();
        apply(&mut g, QaAction::Club);
        assert_eq!(g.weapons.held(), Weapon::DokkaebiClub);
        apply(&mut g, QaAction::Hats);
        assert_eq!(g.shop.hats(), 3);
        let price: u32 = ShopKind::Dokkaebi.items().iter().map(|i| i.price()).sum();
        assert!(QA_COINS >= price, "둘 다 살 수 있다");
    }

    #[test]
    fn postbox_cells_go_there_and_give_the_map() {
        let mut g = game();
        apply(&mut g, QaAction::ToPostbox);
        assert_eq!(g.usable_in_reach(), Some(Usable::Postbox));
        assert!(!g.has_map());
        apply(&mut g, QaAction::MapInBag);
        assert!(g.has_map() && !g.has_new_letter());
    }

    #[test]
    fn next_box_gives_a_monster_or_an_item() {
        for wanted in [Surprise::Monster, Surprise::Item] {
            let mut g = game();
            apply(&mut g, if wanted == Surprise::Monster { QaAction::BoxMonsterNext } else { QaAction::BoxItemNext });
            assert_eq!(g.boxes.dice.roll_surprise(), wanted);
        }
    }
}
