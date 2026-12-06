//! 미스의 새 문제 5종류 (D116, US-141~145): 길이 말 단서, 키 칸 세기, 무게 시소, 들이, 넓이.
//! 문제 만들기만 한다. 창 열기, 기회, 결과 글은 수학·영어와 같은 창(`MathQuiz`)이 한다.
//! 문제에는 그림에 필요한 값(막대 길이, 탑 높이, 시소 결과, 컵 크기·물높이, 모양 칸)이 모두 들어 있어서
//! 화면(로건)은 값을 보고 코드로 그리기만 하면 된다. 글(묻는 말·단서)은 config.rs에 있다.
//! 정답은 언제나 하나뿐이다 ([임시-197]). 조건에 안 맞으면 다시 만들고, 횟수를 넘으면 None (그때는 수학 문제를 낸다).

use super::math::with_particle;
use super::monster::SeededRandom;
use crate::config::{
    ENGLISH_CHOICE_COUNT, PUZZLE_AREA_CHOOSE_ASK_TEXTS, PUZZLE_AREA_CHOOSE_PERCENT, PUZZLE_AREA_FULL_RANGE, PUZZLE_AREA_GRID,
    PUZZLE_AREA_HALF_MAX, PUZZLE_AREA_ON, PUZZLE_AREA_SHAPE_COUNT, PUZZLE_AREA_TRAP_PERCENT, PUZZLE_AREA_TYPE_ASK_TEXTS,
    PUZZLE_BAR_ASK_TEXTS, PUZZLE_BAR_COUNT, PUZZLE_BAR_ITEMS, PUZZLE_BAR_LENGTH_RANGE, PUZZLE_BAR_LONGER_CLUE,
    PUZZLE_BAR_MIDDLE_CLUE, PUZZLE_BAR_OWNERS, PUZZLE_BAR_SHORTER_CLUE, PUZZLE_CHOICE_LABELS, PUZZLE_CUP_ASK_TEXTS, PUZZLE_CUP_COUNT,
    PUZZLE_CUP_HEIGHT_RANGE, PUZZLE_CUP_ON, PUZZLE_CUP_WIDTH_RANGE, PUZZLE_LENGTH_ON, PUZZLE_MAKE_TRIES, PUZZLE_NAMES,
    PUZZLE_SEED_MIX, PUZZLE_SEESAW_ASK_TEXTS, PUZZLE_SEESAW_COUNT, PUZZLE_SEESAW_ITEMS, PUZZLE_SEESAW_ITEM_COUNT,
    PUZZLE_SEESAW_ON, PUZZLE_TOWER_ASK_TEXTS, PUZZLE_TOWER_DIFF_RANGE, PUZZLE_TOWER_HEIGHT_RANGE, PUZZLE_TOWER_ON,
};

// config 값을 잘못 바꾸면 빌드가 멈춘다.
const _: () = assert!(PUZZLE_BAR_COUNT >= 3 && PUZZLE_BAR_COUNT <= ENGLISH_CHOICE_COUNT, "막대는 3~4개예요");
const _: () = assert!(PUZZLE_BAR_ITEMS.len() >= PUZZLE_BAR_COUNT, "막대 물건 이름이 모자라요");
const _: () = assert!(
    PUZZLE_BAR_LENGTH_RANGE.1 + 1 >= PUZZLE_BAR_LENGTH_RANGE.0 + PUZZLE_BAR_COUNT as u32,
    "막대 길이가 모두 다르려면 범위가 막대 수 이상이어야 해요"
);
const _: () = assert!(PUZZLE_TOWER_HEIGHT_RANGE.0 + PUZZLE_TOWER_DIFF_RANGE.0 <= PUZZLE_TOWER_HEIGHT_RANGE.1, "탑 높이 범위가 좁아요");
const _: () = assert!(PUZZLE_TOWER_DIFF_RANGE.0 >= 1, "두 탑의 높이는 달라야 해요");
const _: () = assert!(PUZZLE_SEESAW_COUNT + 1 == PUZZLE_SEESAW_ITEM_COUNT, "시소 수는 물건 수보다 1 적어야 가장 무거운 것이 하나로 정해져요");
const _: () = assert!(PUZZLE_SEESAW_ITEM_COUNT >= 3 && PUZZLE_SEESAW_ITEM_COUNT <= ENGLISH_CHOICE_COUNT, "시소 물건은 3~4개예요");
const _: () = assert!(PUZZLE_SEESAW_ITEMS.len() >= PUZZLE_SEESAW_ITEM_COUNT, "시소 물건 목록이 모자라요");
const _: () = assert!(PUZZLE_CUP_COUNT >= 3 && PUZZLE_CUP_COUNT <= ENGLISH_CHOICE_COUNT, "컵은 3~4개예요");
const _: () = assert!(PUZZLE_CUP_HEIGHT_RANGE.0 >= 1 && PUZZLE_CUP_WIDTH_RANGE.0 >= 1, "컵은 1칸 이상이어야 해요");
const _: () = assert!(PUZZLE_AREA_SHAPE_COUNT >= 2 && PUZZLE_AREA_SHAPE_COUNT <= ENGLISH_CHOICE_COUNT, "모양은 2~4개예요");
const _: () = assert!(PUZZLE_AREA_HALF_MAX % 2 == 0, "반칸은 짝수 개여야 해요");
const _: () = assert!(
    PUZZLE_AREA_FULL_RANGE.1 + PUZZLE_AREA_HALF_MAX <= PUZZLE_AREA_GRID.0 * PUZZLE_AREA_GRID.1,
    "격자에 모양이 다 들어가지 않아요"
);

/// 새 문제 종류 5가지 (US-141~145).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PuzzleKind {
    /// 길이 말 단서로 어느 칸인지 고르기
    LengthClue,
    /// 두 탑의 높이 차를 세어 숫자로 넣기
    TowerGap,
    /// 시소를 보고 가장 무거운 것 고르기
    Seesaw,
    /// 물이 가장 많은 컵 고르기
    Cups,
    /// 격자 위 모양의 넓이: 가장 넓은 모양 고르기, 또는 몇 칸인지 숫자로 넣기
    Area,
}

impl PuzzleKind {
    pub const ALL: [PuzzleKind; 5] =
        [PuzzleKind::LengthClue, PuzzleKind::TowerGap, PuzzleKind::Seesaw, PuzzleKind::Cups, PuzzleKind::Area];

    /// config.rs에서 켜 둔 종류인지.
    pub fn is_on_in_config(self) -> bool {
        match self {
            PuzzleKind::LengthClue => PUZZLE_LENGTH_ON,
            PuzzleKind::TowerGap => PUZZLE_TOWER_ON,
            PuzzleKind::Seesaw => PUZZLE_SEESAW_ON,
            PuzzleKind::Cups => PUZZLE_CUP_ON,
            PuzzleKind::Area => PUZZLE_AREA_ON,
        }
    }
}

/// 정답: 고르기는 칸 자리(0~3, 가~라), 숫자 입력은 수.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PuzzleAnswer {
    Slot(usize),
    Number(u32),
}

/// 막대 단서 하나의 약속: `longer`가 `shorter`보다 길다. (글로 쓸 때는 "짧아요"로 뒤집어 쓰기도 한다.)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BarClue {
    pub longer: &'static str,
    pub shorter: &'static str,
}

/// 시소 하나: 왼쪽·오른쪽 물건 이름과 어느 쪽이 내려갔는지 (무거운 쪽이 내려간다. 수평은 없다).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeesawPicture {
    pub left: &'static str,
    pub right: &'static str,
    pub left_is_down: bool,
}

impl SeesawPicture {
    /// 내려간(무거운) 쪽 물건.
    pub fn down_item(&self) -> &'static str {
        if self.left_is_down {
            self.left
        } else {
            self.right
        }
    }

    /// 올라간(가벼운) 쪽 물건.
    pub fn up_item(&self) -> &'static str {
        if self.left_is_down {
            self.right
        } else {
            self.left
        }
    }
}

/// 컵 하나: 폭, 높이, 물높이 (모두 칸). 물의 양은 폭 × 물높이.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CupPicture {
    pub width: u32,
    pub height: u32,
    pub water: u32,
}

impl CupPicture {
    pub fn amount(&self) -> u32 {
        self.width * self.water
    }
}

/// 반칸은 네모 칸의 한쪽 대각선 삼각형이다. 어느 모서리 쪽을 칠했는지.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HalfCorner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

/// 반칸 하나: 칸 자리(왼쪽 위가 0, 0)와 칠한 모서리.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HalfCell {
    pub column: u32,
    pub row: u32,
    pub corner: HalfCorner,
}

/// 격자 위 모양: 격자 크기, 온칸 자리들, 반칸들. 칸은 서로 겹치지 않는다.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShapePicture {
    pub columns: u32,
    pub rows: u32,
    pub full: Vec<(u32, u32)>,
    pub halves: Vec<HalfCell>,
}

impl ShapePicture {
    /// 넓이(칸) = 온칸 + 반칸 ÷ 2. 반칸은 짝수 개라서 늘 정수다.
    pub fn area(&self) -> u32 {
        self.full.len() as u32 + self.halves.len() as u32 / 2
    }

    /// 칠한 칸의 개수 (온칸 + 반칸). 넓이와 다를 수 있다.
    pub fn painted_count(&self) -> u32 {
        (self.full.len() + self.halves.len()) as u32
    }
}

/// 그림에 필요한 값. 고르기 문제의 칸 순서(가나다라)는 0, 1, 2, 3이다.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PuzzlePicture {
    /// 길이 말 단서: `lengths`는 칸 순서의 막대 길이(칸 수). `items`는 칸마다 어떤 물건의 막대인지 (그림에는 안 보인다. 시험·풀이용).
    /// `clues`는 글로 쓴 단서의 약속이고, `target`이 문제에서 묻는 물건이다.
    Bars { lengths: Vec<u32>, items: Vec<&'static str>, clues: Vec<BarClue>, target: &'static str },
    /// 키 칸 세기: 왼쪽·오른쪽 탑 높이(블록 수)와 탑 아래에 쓸 이름
    Towers { left_name: &'static str, right_name: &'static str, left_height: u32, right_height: u32 },
    /// 무게 시소: `choices`는 칸 순서의 물건 이름, `seesaws`는 시소 그림들
    Seesaws { choices: Vec<&'static str>, seesaws: Vec<SeesawPicture> },
    /// 들이: 칸 순서의 컵들
    Cups { cups: Vec<CupPicture> },
    /// 넓이: 고르기면 칸 순서의 모양들, 숫자 입력이면 모양 하나
    Shapes { shapes: Vec<ShapePicture> },
}

/// 문제 하나.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PuzzleQuestion {
    pub kind: PuzzleKind,
    /// 몇 번째 문장 틀인지 (종류와 문제 모양마다 config의 목록 자리)
    pub template: usize,
    /// 문제 글 (단서 포함, 60자 이하)
    pub text: String,
    pub picture: PuzzlePicture,
    pub answer: PuzzleAnswer,
}

impl PuzzleQuestion {
    /// 고르기 문제인지 (아니면 숫자 입력).
    pub fn is_choice(&self) -> bool {
        matches!(self.answer, PuzzleAnswer::Slot(_))
    }

    /// 고르기 칸 수 (숫자 입력이면 0).
    pub fn choice_count(&self) -> usize {
        if !self.is_choice() {
            return 0;
        }
        match &self.picture {
            PuzzlePicture::Bars { lengths, .. } => lengths.len(),
            PuzzlePicture::Seesaws { choices, .. } => choices.len(),
            PuzzlePicture::Cups { cups } => cups.len(),
            PuzzlePicture::Shapes { shapes } => shapes.len(),
            PuzzlePicture::Towers { .. } => 0,
        }
    }

    /// 정답 칸 자리 (고르기일 때).
    pub fn answer_slot(&self) -> Option<usize> {
        match self.answer {
            PuzzleAnswer::Slot(slot) => Some(slot),
            PuzzleAnswer::Number(_) => None,
        }
    }

    /// 정답 수 (숫자 입력일 때).
    pub fn answer_number(&self) -> Option<u32> {
        match self.answer {
            PuzzleAnswer::Number(number) => Some(number),
            PuzzleAnswer::Slot(_) => None,
        }
    }

    /// 정답 이름: 고르기는 칸 이름("나"), 시소는 물건 이름("도끼"), 숫자 입력은 수("8").
    pub fn answer_label(&self) -> String {
        match (&self.answer, &self.picture) {
            (PuzzleAnswer::Slot(slot), PuzzlePicture::Seesaws { choices, .. }) => choices[*slot].to_string(),
            (PuzzleAnswer::Slot(slot), _) => PUZZLE_CHOICE_LABELS[*slot].to_string(),
            (PuzzleAnswer::Number(number), _) => number.to_string(),
        }
    }
}

/// 같은 시드면 같은 문제를 같은 순서로 낸다. 새 문제용 시드를 따로 쓴다 (수학·영어 문제가 바뀌지 않는다).
/// 바로 앞 새 문제와 같은 종류는 연달아 내지 않는다 (켠 종류가 하나뿐이면 허용, 그때도 같은 문제는 피한다).
pub struct PuzzleQuestionMaker {
    random: SeededRandom,
    kinds: Vec<PuzzleKind>,
    last_kind: Option<PuzzleKind>,
    last_question: Option<PuzzleQuestion>,
}

impl PuzzleQuestionMaker {
    /// config.rs에서 켠 종류만 낸다.
    pub fn new(game_seed: u32) -> PuzzleQuestionMaker {
        let on: Vec<PuzzleKind> = PuzzleKind::ALL.into_iter().filter(|k| k.is_on_in_config()).collect();
        PuzzleQuestionMaker::with_kinds(game_seed, &on)
    }

    /// 고른 종류만 내는 문제 만들기. 시험이 종류를 끄고 켤 때 쓴다.
    pub fn with_kinds(game_seed: u32, kinds: &[PuzzleKind]) -> PuzzleQuestionMaker {
        PuzzleQuestionMaker {
            random: SeededRandom::new(game_seed ^ PUZZLE_SEED_MIX),
            kinds: kinds.to_vec(),
            last_kind: None,
            last_question: None,
        }
    }

    /// 다음 문제. 켠 종류가 없거나 조건에 맞는 문제를 못 만들면 None.
    pub fn next(&mut self) -> Option<PuzzleQuestion> {
        let last = self.last_kind;
        let only_one = self.kinds.len() == 1;
        let candidates: Vec<PuzzleKind> = self.kinds.iter().copied().filter(|&k| only_one || Some(k) != last).collect();
        if candidates.is_empty() {
            return None;
        }
        let kind = candidates[self.pick(candidates.len())];
        let mut question = self.make(kind)?;
        // 종류가 하나뿐일 때 바로 앞과 같은 문제가 나오면 몇 번 더 만들어 본다.
        for _ in 0..PUZZLE_MAKE_TRIES {
            if self.last_question.as_ref() != Some(&question) {
                break;
            }
            question = self.make(kind)?;
        }
        self.last_kind = Some(kind);
        self.last_question = Some(question.clone());
        Some(question)
    }

    fn make(&mut self, kind: PuzzleKind) -> Option<PuzzleQuestion> {
        match kind {
            PuzzleKind::LengthClue => self.make_bars(PUZZLE_BAR_COUNT),
            PuzzleKind::TowerGap => self.make_towers(),
            PuzzleKind::Seesaw => self.make_seesaws(PUZZLE_SEESAW_ITEM_COUNT),
            PuzzleKind::Cups => self.make_cups(PUZZLE_CUP_COUNT),
            PuzzleKind::Area => self.make_area(),
        }
    }

    // ---- 길이 말 단서 (US-141) ----

    /// 막대 `count`개 (3 또는 4). 4개는 이웃한 길이끼리 단서 3개, 3개는 가운데 물건의 한 문장 단서.
    fn make_bars(&mut self, count: usize) -> Option<PuzzleQuestion> {
        let (low, high) = PUZZLE_BAR_LENGTH_RANGE;
        let mut lengths = self.sample(&(low..=high).collect::<Vec<u32>>(), count);
        lengths.sort_unstable();
        // items[k]는 k번째로 짧은 막대의 물건
        let items = self.sample(PUZZLE_BAR_ITEMS, count);

        // 단서 약속: 이웃한 길이마다 하나. 3개일 때는 가운데 물건이 양쪽과 비교된다.
        let mut clues: Vec<BarClue> = (0..count - 1).map(|k| BarClue { longer: items[k + 1], shorter: items[k] }).collect();
        let (target, template_text) = if count == 3 {
            let middle = items[1];
            let text = PUZZLE_BAR_MIDDLE_CLUE
                .replace("{a:은}", &with_particle(middle, "은", "는"))
                .replace("{b}", items[0])
                .replace("{c}", items[2]);
            (middle, text)
        } else {
            self.shuffle(&mut clues);
            let mut sentences = Vec::new();
            for clue in &clues {
                let sentence = if self.pick(2) == 0 {
                    fill_clue(PUZZLE_BAR_LONGER_CLUE, clue.longer, clue.shorter)
                } else {
                    fill_clue(PUZZLE_BAR_SHORTER_CLUE, clue.shorter, clue.longer)
                };
                sentences.push(sentence);
            }
            (items[self.pick(count)], sentences.join(" "))
        };

        // 칸 순서: 막대를 섞어 놓는다.
        let mut ranks: Vec<usize> = (0..count).collect();
        self.shuffle(&mut ranks);
        let slot_lengths: Vec<u32> = ranks.iter().map(|&r| lengths[r]).collect();
        let slot_items: Vec<&'static str> = ranks.iter().map(|&r| items[r]).collect();
        let answer = slot_items.iter().position(|&i| i == target)?;

        let owner = PUZZLE_BAR_OWNERS[self.pick(PUZZLE_BAR_OWNERS.len())];
        let template = self.pick(PUZZLE_BAR_ASK_TEXTS.len());
        let ask = PUZZLE_BAR_ASK_TEXTS[template]
            .replace("{주인}", owner)
            .replace("{물건:은}", &with_particle(target, "은", "는"))
            .replace("{물건:을}", &with_particle(target, "을", "를"));
        Some(PuzzleQuestion {
            kind: PuzzleKind::LengthClue,
            template,
            text: format!("{template_text} {ask}"),
            picture: PuzzlePicture::Bars { lengths: slot_lengths, items: slot_items, clues, target },
            answer: PuzzleAnswer::Slot(answer),
        })
    }

    // ---- 키 칸 세기 (US-142) ----

    fn make_towers(&mut self) -> Option<PuzzleQuestion> {
        let (height_min, height_max) = PUZZLE_TOWER_HEIGHT_RANGE;
        let (diff_min, diff_max) = PUZZLE_TOWER_DIFF_RANGE;
        // 차이를 먼저 고르면 (높이 범위가 좁아도) 차이가 고르게 나온다.
        let diff = self.between(diff_min, diff_max.min(height_max - height_min));
        let low = self.between(height_min, height_max - diff);
        let high = low + diff;
        let names = self.sample(PUZZLE_NAMES, 2);
        let (high_name, low_name) = (names[0], names[1]);
        let high_on_left = self.pick(2) == 0;
        let (left_height, right_height, left_name, right_name) =
            if high_on_left { (high, low, high_name, low_name) } else { (low, high, low_name, high_name) };
        let template = self.pick(PUZZLE_TOWER_ASK_TEXTS.len());
        let text = PUZZLE_TOWER_ASK_TEXTS[template].replace("{높은}", high_name).replace("{낮은}", low_name);
        Some(PuzzleQuestion {
            kind: PuzzleKind::TowerGap,
            template,
            text,
            picture: PuzzlePicture::Towers { left_name, right_name, left_height, right_height },
            answer: PuzzleAnswer::Number(diff),
        })
    }

    // ---- 무게 시소 (US-143) ----

    /// 물건 `item_count`개, 시소는 하나 적게. 무거운 물건에서 가벼운 물건으로 이어지는 "나무 모양" 약속이라
    /// 가장 무거운 물건 하나만 모든 물건보다 무겁다고 알 수 있다.
    fn make_seesaws(&mut self, item_count: usize) -> Option<PuzzleQuestion> {
        let choices = self.sample(PUZZLE_SEESAW_ITEMS, item_count);
        let heaviest = self.pick(item_count);
        // 차례: 가장 무거운 것이 처음. 다음 물건은 앞선 물건 중 하나보다 가볍다.
        let mut order: Vec<usize> = (0..item_count).filter(|&i| i != heaviest).collect();
        self.shuffle(&mut order);
        order.insert(0, heaviest);
        let mut seesaws = Vec::new();
        for i in 1..item_count {
            let heavy = choices[order[self.pick(i)]];
            let light = choices[order[i]];
            seesaws.push(if self.pick(2) == 0 {
                SeesawPicture { left: heavy, right: light, left_is_down: true }
            } else {
                SeesawPicture { left: light, right: heavy, left_is_down: false }
            });
        }
        self.shuffle(&mut seesaws);
        let template = self.pick(PUZZLE_SEESAW_ASK_TEXTS.len());
        Some(PuzzleQuestion {
            kind: PuzzleKind::Seesaw,
            template,
            text: PUZZLE_SEESAW_ASK_TEXTS[template].to_string(),
            picture: PuzzlePicture::Seesaws { choices, seesaws },
            answer: PuzzleAnswer::Slot(heaviest),
        })
    }

    // ---- 들이 (US-144) ----

    /// 컵 `count`개. 물이 가장 많은 컵이 하나이고, 한 가지(가장 높은 컵·가장 높은 물·가장 넓은 컵)만 보고는 못 푼다.
    fn make_cups(&mut self, count: usize) -> Option<PuzzleQuestion> {
        for _ in 0..PUZZLE_MAKE_TRIES {
            let cups: Vec<CupPicture> = (0..count)
                .map(|_| {
                    let width = self.between(PUZZLE_CUP_WIDTH_RANGE.0, PUZZLE_CUP_WIDTH_RANGE.1);
                    let height = self.between(PUZZLE_CUP_HEIGHT_RANGE.0, PUZZLE_CUP_HEIGHT_RANGE.1);
                    let water = self.between(1, height);
                    CupPicture { width, height, water }
                })
                .collect();
            let most = cups.iter().map(CupPicture::amount).max().unwrap_or(0);
            if cups.iter().filter(|c| c.amount() == most).count() != 1 {
                continue; // 가장 많은 양이 둘이면 버린다
            }
            let answer = cups.iter().position(|c| c.amount() == most)?;
            // 세 가지(높이, 물높이, 폭) 중 하나만 빼고, 정답이 그것으로 가장 큰 컵이 아니게 한다 (한 가지만 보고 못 풀게).
            let left_out = self.pick(3);
            let is_biggest_in = |feature: usize| {
                let value = |c: &CupPicture| match feature {
                    0 => c.height,
                    1 => c.water,
                    _ => c.width,
                };
                value(&cups[answer]) == cups.iter().map(value).max().unwrap_or(0)
            };
            if (0..3).any(|feature| feature != left_out && is_biggest_in(feature)) {
                continue;
            }
            let template = self.pick(PUZZLE_CUP_ASK_TEXTS.len());
            return Some(PuzzleQuestion {
                kind: PuzzleKind::Cups,
                template,
                text: PUZZLE_CUP_ASK_TEXTS[template].to_string(),
                picture: PuzzlePicture::Cups { cups },
                answer: PuzzleAnswer::Slot(answer),
            });
        }
        None
    }

    // ---- 넓이 (US-145) ----

    fn make_area(&mut self) -> Option<PuzzleQuestion> {
        if self.pick_percent() < PUZZLE_AREA_CHOOSE_PERCENT {
            self.make_area_choose()
        } else {
            self.make_area_type()
        }
    }

    /// (가) 가장 넓은 모양 고르기. 넓이는 모두 달라서 가장 넓은 모양이 하나다.
    fn make_area_choose(&mut self) -> Option<PuzzleQuestion> {
        let want_trap = self.pick_percent() < PUZZLE_AREA_TRAP_PERCENT;
        for _ in 0..PUZZLE_MAKE_TRIES {
            let counts: Vec<(u32, u32)> = (0..PUZZLE_AREA_SHAPE_COUNT).map(|_| self.pick_full_and_half()).collect();
            let areas: Vec<u32> = counts.iter().map(|&(full, half)| full + half / 2).collect();
            if areas.iter().any(|&a| a == 0) || (0..areas.len()).any(|i| areas[..i].contains(&areas[i])) {
                continue; // 넓이가 0이거나 같은 넓이가 있으면 버린다
            }
            let answer = (0..areas.len()).max_by_key(|&i| areas[i])?;
            let painted = |i: usize| counts[i].0 + counts[i].1;
            let someone_has_more_cells = (0..counts.len()).any(|i| painted(i) > painted(answer));
            if want_trap && !someone_has_more_cells {
                continue;
            }
            let shapes: Vec<ShapePicture> = counts.iter().map(|&(full, half)| self.make_shape(full, half)).collect();
            let template = self.pick(PUZZLE_AREA_CHOOSE_ASK_TEXTS.len());
            return Some(PuzzleQuestion {
                kind: PuzzleKind::Area,
                template,
                text: PUZZLE_AREA_CHOOSE_ASK_TEXTS[template].to_string(),
                picture: PuzzlePicture::Shapes { shapes },
                answer: PuzzleAnswer::Slot(answer),
            });
        }
        None
    }

    /// (나) 모양 하나의 넓이를 숫자로 넣기.
    fn make_area_type(&mut self) -> Option<PuzzleQuestion> {
        for _ in 0..PUZZLE_MAKE_TRIES {
            let (full, half) = self.pick_full_and_half();
            if full + half / 2 == 0 {
                continue;
            }
            let shape = self.make_shape(full, half);
            let template = self.pick(PUZZLE_AREA_TYPE_ASK_TEXTS.len());
            let answer = PuzzleAnswer::Number(shape.area());
            return Some(PuzzleQuestion {
                kind: PuzzleKind::Area,
                template,
                text: PUZZLE_AREA_TYPE_ASK_TEXTS[template].to_string(),
                picture: PuzzlePicture::Shapes { shapes: vec![shape] },
                answer,
            });
        }
        None
    }

    /// 온칸 수와 반칸 수 (반칸은 짝수 개).
    fn pick_full_and_half(&mut self) -> (u32, u32) {
        let full = self.between(PUZZLE_AREA_FULL_RANGE.0, PUZZLE_AREA_FULL_RANGE.1);
        let half = 2 * self.between(0, PUZZLE_AREA_HALF_MAX / 2);
        (full, half)
    }

    /// 한 덩어리로 이어진 모양을 만든다: 한 칸에서 시작해 옆 칸으로 하나씩 넓힌다. 앞쪽 칸은 온칸, 바깥쪽 칸은 반칸이다.
    fn make_shape(&mut self, full: u32, half: u32) -> ShapePicture {
        let (columns, rows) = PUZZLE_AREA_GRID;
        let need = (full + half) as usize;
        let mut cells: Vec<(u32, u32)> = Vec::new();
        for _ in 0..need {
            let mut next_to: Vec<(u32, u32)> = Vec::new();
            for row in 0..rows {
                for column in 0..columns {
                    let is_free = !cells.contains(&(column, row));
                    let touches = cells.is_empty()
                        || cells.iter().any(|&(c, r)| c.abs_diff(column) + r.abs_diff(row) == 1);
                    if is_free && touches {
                        next_to.push((column, row));
                    }
                }
            }
            if next_to.is_empty() {
                break; // 격자가 가득 찼다 (config 검사로 일어나지 않는다)
            }
            let chosen = next_to[self.pick(next_to.len())];
            cells.push(chosen);
        }
        let split = (full as usize).min(cells.len());
        let halves = cells[split..]
            .iter()
            .map(|&(column, row)| {
                let corner = match self.pick(4) {
                    0 => HalfCorner::TopLeft,
                    1 => HalfCorner::TopRight,
                    2 => HalfCorner::BottomLeft,
                    _ => HalfCorner::BottomRight,
                };
                HalfCell { column, row, corner }
            })
            .collect();
        ShapePicture { columns, rows, full: cells[..split].to_vec(), halves }
    }

    // ---- 작은 도구 ----

    /// 0 ~ `count - 1` 중 하나.
    fn pick(&mut self, count: usize) -> usize {
        ((self.random.next_unit() * count as f32) as usize).min(count.saturating_sub(1))
    }

    /// `low` ~ `high` (둘 다 포함) 중 하나.
    fn between(&mut self, low: u32, high: u32) -> u32 {
        low + self.pick((high - low + 1) as usize) as u32
    }

    /// 0 ~ 99 중 하나.
    fn pick_percent(&mut self) -> u32 {
        self.pick(100) as u32
    }

    /// 자리를 섞는다.
    fn shuffle<T>(&mut self, list: &mut [T]) {
        for i in (1..list.len()).rev() {
            let j = self.pick(i + 1);
            list.swap(i, j);
        }
    }

    /// 서로 다른 것을 `count`개 뽑는다 (뽑힌 차례대로).
    fn sample<T: Copy>(&mut self, from: &[T], count: usize) -> Vec<T> {
        let mut all = from.to_vec();
        self.shuffle(&mut all);
        all.truncate(count);
        all
    }
}

/// 단서 틀에 이름을 넣는다. {a:은}은 "칼은"/"도끼는", {b}는 이름 그대로.
fn fill_clue(template: &str, a: &str, b: &str) -> String {
    template.replace("{a:은}", &with_particle(a, "은", "는")).replace("{b}", b)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEEDS: u32 = 1000;

    /// 한 종류만 내는 문제 만들기에서 시드마다 처음 문제 1,000개.
    fn first_questions(kind: PuzzleKind) -> Vec<PuzzleQuestion> {
        (0..SEEDS).map(|seed| PuzzleQuestionMaker::with_kinds(seed, &[kind]).next().expect("문제가 나온다")).collect()
    }

    fn share_of_slots(questions: &[PuzzleQuestion], slots: usize) -> Vec<usize> {
        let mut counts = vec![0; slots];
        for q in questions {
            counts[q.answer_slot().expect("고르기")] += 1;
        }
        counts
    }

    /// 모든 차례(순열)를 만든다. 시험용: 물건이 4개 이하라서 작다.
    fn permutations(n: usize) -> Vec<Vec<usize>> {
        fn go(rest: &mut Vec<usize>, now: &mut Vec<usize>, out: &mut Vec<Vec<usize>>) {
            if rest.is_empty() {
                out.push(now.clone());
                return;
            }
            for i in 0..rest.len() {
                let v = rest.remove(i);
                now.push(v);
                go(rest, now, out);
                now.pop();
                rest.insert(i, v);
            }
        }
        let mut out = Vec::new();
        go(&mut (0..n).collect(), &mut Vec::new(), &mut out);
        out
    }

    #[test]
    fn same_seed_gives_the_same_questions_and_each_seed_differs() {
        for seed in [0, 1, 99] {
            let (mut a, mut b) = (PuzzleQuestionMaker::new(seed), PuzzleQuestionMaker::new(seed));
            for _ in 0..50 {
                assert_eq!(a.next(), b.next(), "seed {seed}");
            }
        }
        let firsts: Vec<_> = (0..50).map(|s| PuzzleQuestionMaker::new(s).next()).collect();
        assert!(firsts.iter().any(|q| *q != firsts[0]), "시드가 달라도 문제가 같다");
    }

    #[test]
    fn every_kind_makes_a_question_with_short_easy_text_for_1000_seeds() {
        for kind in PuzzleKind::ALL {
            for q in first_questions(kind) {
                assert_eq!(q.kind, kind);
                assert!(q.text.chars().count() <= 60, "{kind:?} {}자: {}", q.text.chars().count(), q.text);
                assert!(!q.text.contains('{') && !q.text.contains('}'), "채우지 못한 자리: {}", q.text);
                assert!(q.text.ends_with('?') || q.text.ends_with('.'), "{}", q.text);
                if q.is_choice() {
                    assert!(q.choice_count() >= 3 && q.answer_slot().unwrap() < q.choice_count());
                } else {
                    assert_eq!(q.choice_count(), 0);
                }
            }
        }
    }

    // ---- 길이 말 단서 ----

    /// 단서만으로 목표 물건의 길이 차례가 하나로 정해지는지 모든 차례를 따져 본다.
    fn clues_decide_target(items: &[&'static str], clues: &[BarClue], target: &str) -> bool {
        let rank_of = |order: &Vec<usize>, name: &str| order[items.iter().position(|&i| i == name).unwrap()];
        let mut target_ranks = Vec::new();
        for order in permutations(items.len()) {
            if clues.iter().all(|c| rank_of(&order, c.longer) > rank_of(&order, c.shorter)) {
                target_ranks.push(rank_of(&order, target));
            }
        }
        !target_ranks.is_empty() && target_ranks.iter().all(|&r| r == target_ranks[0])
    }

    fn check_bars(q: &PuzzleQuestion, count: usize) {
        let PuzzlePicture::Bars { lengths, items, clues, target } = &q.picture else { panic!("막대가 아니다") };
        assert_eq!(lengths.len(), count);
        assert!(lengths.iter().all(|l| (2..=12).contains(l)), "{lengths:?}");
        assert!((0..count).all(|i| !lengths[..i].contains(&lengths[i])), "같은 길이: {lengths:?}");
        assert!((0..count).all(|i| !items[..i].contains(&items[i])), "같은 물건: {items:?}");
        // 단서는 실제 길이와 맞는다.
        let length_of = |name: &str| lengths[items.iter().position(|&i| i == name).unwrap()];
        for c in clues {
            assert!(length_of(c.longer) > length_of(c.shorter), "{c:?} {lengths:?} {items:?}");
        }
        assert!(clues_decide_target(items, clues, target), "정답이 하나가 아니다: {}", q.text);
        assert_eq!(q.answer, PuzzleAnswer::Slot(items.iter().position(|i| i == target).unwrap()));
        // 글에 단서 문장이 있다 (4개면 3문장, 3개면 1문장).
        assert_eq!(q.text.matches("보다").count(), if count == 3 { 2 } else { count - 1 }, "{}", q.text);
    }

    #[test]
    fn bars_have_one_answer_and_true_clues_for_1000_seeds() {
        let questions = first_questions(PuzzleKind::LengthClue);
        for q in &questions {
            check_bars(q, PUZZLE_BAR_COUNT);
        }
        // 정답 칸은 가~라에 고르게 (균등 25%의 절반 이상)
        for (slot, n) in share_of_slots(&questions, PUZZLE_BAR_COUNT).into_iter().enumerate() {
            assert!(n >= 125, "칸 {slot}이 정답인 것 {n}개");
        }
        // 문장 틀 3개가 모두 나오고, 길어요와 짧아요가 모두 나온다.
        for t in 0..PUZZLE_BAR_ASK_TEXTS.len() {
            assert!(questions.iter().any(|q| q.template == t), "틀 {t}");
        }
        assert!(questions.iter().any(|q| q.text.contains("보다 길어요")));
        assert!(questions.iter().any(|q| q.text.contains("보다 짧아요")));
        // 조사가 맞는다: 받침 있는 말은 "은", 없는 말은 "는"
        assert!(questions.iter().any(|q| q.text.contains("칼은") || q.text.contains("총은")));
        assert!(questions.iter().any(|q| q.text.contains("도끼는") || q.text.contains("곡괭이는")));
        assert!(questions.iter().all(|q| !q.text.contains("칼는") && !q.text.contains("도끼은")));
    }

    #[test]
    fn three_bars_have_one_clue_sentence_and_one_answer() {
        for seed in 0..SEEDS {
            let mut maker = PuzzleQuestionMaker::with_kinds(seed, &[PuzzleKind::LengthClue]);
            let q = maker.make_bars(3).unwrap();
            check_bars(&q, 3);
            assert!(q.text.contains("보다 길고") && q.text.contains("보다 짧아요."), "{}", q.text);
        }
    }

    // ---- 키 칸 세기 ----

    #[test]
    fn towers_differ_by_the_answer_and_both_sides_show_up() {
        let questions = first_questions(PuzzleKind::TowerGap);
        let mut high_left = 0;
        let mut diffs = [0u32; 10];
        for q in &questions {
            let PuzzlePicture::Towers { left_name, right_name, left_height, right_height } = &q.picture else { panic!() };
            let (h_min, h_max) = PUZZLE_TOWER_HEIGHT_RANGE;
            assert!((h_min..=h_max).contains(left_height) && (h_min..=h_max).contains(right_height));
            assert!(*left_height.max(right_height) <= 7, "탑은 최대 7칸 (부모 결정 2026-12-06)");
            let diff = left_height.abs_diff(*right_height);
            assert!((PUZZLE_TOWER_DIFF_RANGE.0..=PUZZLE_TOWER_DIFF_RANGE.1).contains(&diff), "{left_height} {right_height}");
            diffs[diff as usize] += 1;
            assert_eq!(q.answer, PuzzleAnswer::Number(diff));
            assert_ne!(left_name, right_name);
            // 질문에 나오는 쪽이 더 높다: 글에서 "~의 탑" 첫 이름은 높은 쪽 (틀 2는 낮은 쪽 이름이 먼저)
            let (high_name, low_name) = if left_height > right_height { (left_name, right_name) } else { (right_name, left_name) };
            let first = if q.template == 2 { low_name } else { high_name };
            assert!(q.text.starts_with(&format!("{first}의 탑")), "{}", q.text);
            if left_height > right_height {
                high_left += 1;
            }
        }
        assert!((300..=700).contains(&high_left), "높은 탑이 왼쪽 {high_left}개 / 1000");
        // 답(차이)이 한두 가지로 몰리지 않는다: 가능한 차이마다 20% 넘게
        for diff in PUZZLE_TOWER_DIFF_RANGE.0..=PUZZLE_TOWER_DIFF_RANGE.1 {
            assert!(diffs[diff as usize] > 200, "차이 {diff}이(가) 정답인 것 {}개 / 1000", diffs[diff as usize]);
        }
        for t in 0..3 {
            assert!(questions.iter().any(|q| q.template == t), "틀 {t}");
        }
    }

    // ---- 무게 시소 ----

    /// 시소 결과만으로 다른 모든 물건보다 무겁다고 알 수 있는 물건들 (이어서 따져 본다).
    fn known_heaviest(choices: &[&'static str], seesaws: &[SeesawPicture]) -> Vec<&'static str> {
        let n = choices.len();
        let index = |name: &str| choices.iter().position(|&c| c == name).unwrap();
        let mut heavier = vec![vec![false; n]; n]; // heavier[a][b]: a가 b보다 무겁다고 알 수 있다
        for s in seesaws {
            heavier[index(s.down_item())][index(s.up_item())] = true;
        }
        for _ in 0..n {
            for a in 0..n {
                for b in 0..n {
                    for c in 0..n {
                        if heavier[a][b] && heavier[b][c] {
                            heavier[a][c] = true;
                        }
                    }
                }
            }
        }
        (0..n).filter(|&a| (0..n).all(|b| a == b || heavier[a][b])).map(|a| choices[a]).collect()
    }

    fn check_seesaws(q: &PuzzleQuestion, items: usize) {
        let PuzzlePicture::Seesaws { choices, seesaws } = &q.picture else { panic!() };
        assert_eq!(choices.len(), items);
        assert_eq!(seesaws.len(), items - 1);
        assert!((0..items).all(|i| !choices[..i].contains(&choices[i])), "{choices:?}");
        for s in seesaws {
            assert_ne!(s.left, s.right);
            assert!(choices.contains(&s.left) && choices.contains(&s.right));
        }
        let heaviest = known_heaviest(choices, seesaws);
        assert_eq!(heaviest.len(), 1, "가장 무거운 것이 하나가 아니다: {seesaws:?}");
        assert_eq!(q.answer, PuzzleAnswer::Slot(choices.iter().position(|c| *c == heaviest[0]).unwrap()));
    }

    #[test]
    fn seesaws_have_exactly_one_heaviest_for_1000_seeds() {
        let questions = first_questions(PuzzleKind::Seesaw);
        for q in &questions {
            check_seesaws(q, PUZZLE_SEESAW_ITEM_COUNT);
        }
        for (slot, n) in share_of_slots(&questions, 4).into_iter().enumerate() {
            assert!(n >= 125, "칸 {slot}이 정답인 것 {n}개");
        }
        // 정답 물건이 한 가지에 몰리지 않는다 (40% 넘지 않음)
        for item in PUZZLE_SEESAW_ITEMS {
            let n = questions.iter().filter(|q| q.answer_label() == *item).count();
            assert!(n <= 400, "{item}이 정답인 것 {n}개");
        }
        for t in 0..PUZZLE_SEESAW_ASK_TEXTS.len() {
            assert!(questions.iter().any(|q| q.template == t), "틀 {t}");
        }
    }

    #[test]
    fn seesaw_characters_each_have_a_picture_in_the_same_order() {
        assert!(PUZZLE_SEESAW_ITEMS.len() >= 4);
        assert_eq!(PUZZLE_SEESAW_ITEMS.len(), crate::config::PUZZLE_SEESAW_PICTURES.len());
        for (name, (picture_name, picture)) in PUZZLE_SEESAW_ITEMS.iter().zip(crate::config::PUZZLE_SEESAW_PICTURES) {
            assert_eq!(name, picture_name);
            assert!(!picture.is_empty());
        }
    }

    #[test]
    fn three_items_and_two_seesaws_still_have_one_heaviest() {
        for seed in 0..SEEDS {
            let mut maker = PuzzleQuestionMaker::with_kinds(seed, &[PuzzleKind::Seesaw]);
            check_seesaws(&maker.make_seesaws(3).unwrap(), 3);
        }
    }

    // ---- 들이 ----

    fn check_cups(q: &PuzzleQuestion, count: usize) -> Vec<CupPicture> {
        let PuzzlePicture::Cups { cups } = &q.picture else { panic!() };
        assert_eq!(cups.len(), count);
        for c in cups {
            assert!((2..=5).contains(&c.width) && (4..=8).contains(&c.height), "{c:?}");
            assert!(c.water >= 1 && c.water <= c.height, "{c:?}");
            assert_eq!(c.amount(), c.width * c.water);
        }
        let mut amounts: Vec<u32> = cups.iter().map(CupPicture::amount).collect();
        amounts.sort_unstable();
        assert!(amounts[count - 1] >= amounts[count - 2] + 1, "가장 많은 양이 하나가 아니다: {amounts:?}");
        let best = cups.iter().position(|c| c.amount() == amounts[count - 1]).unwrap();
        assert_eq!(q.answer, PuzzleAnswer::Slot(best));
        cups.clone()
    }

    #[test]
    fn cups_have_one_most_water_and_cannot_be_solved_by_one_look() {
        let questions = first_questions(PuzzleKind::Cups);
        let (mut tallest, mut highest_water, mut widest) = (0, 0, 0);
        for q in &questions {
            let cups = check_cups(q, PUZZLE_CUP_COUNT);
            let a = &cups[q.answer_slot().unwrap()];
            tallest += (a.height == cups.iter().map(|c| c.height).max().unwrap()) as u32;
            highest_water += (a.water == cups.iter().map(|c| c.water).max().unwrap()) as u32;
            widest += (a.width == cups.iter().map(|c| c.width).max().unwrap()) as u32;
        }
        assert!(tallest <= 500 && highest_water <= 500 && widest <= 500, "{tallest} {highest_water} {widest}");
        for (slot, n) in share_of_slots(&questions, PUZZLE_CUP_COUNT).into_iter().enumerate() {
            assert!(n >= 125, "칸 {slot}이 정답인 것 {n}개");
        }
        for t in 0..PUZZLE_CUP_ASK_TEXTS.len() {
            assert!(questions.iter().any(|q| q.template == t), "틀 {t}");
        }
        assert!(questions.iter().all(|q| !q.text.contains("적")), "가장 적은 컵 문제는 없다");
    }

    #[test]
    fn three_cups_also_have_one_most_water() {
        for seed in 0..SEEDS {
            let mut maker = PuzzleQuestionMaker::with_kinds(seed, &[PuzzleKind::Cups]);
            check_cups(&maker.make_cups(3).unwrap(), 3);
        }
    }

    // ---- 넓이 ----

    fn check_shape(shape: &ShapePicture) {
        assert_eq!((shape.columns, shape.rows), PUZZLE_AREA_GRID);
        assert!(shape.full.len() <= 12 && shape.halves.len() <= 8 && shape.halves.len() % 2 == 0);
        let mut cells: Vec<(u32, u32)> = shape.full.clone();
        cells.extend(shape.halves.iter().map(|h| (h.column, h.row)));
        assert!(cells.iter().all(|&(c, r)| c < shape.columns && r < shape.rows), "격자 밖: {cells:?}");
        assert!((0..cells.len()).all(|i| !cells[..i].contains(&cells[i])), "칸이 겹친다: {cells:?}");
        assert!(shape.area() >= 1);
        assert_eq!(shape.area() as f32, shape.full.len() as f32 + shape.halves.len() as f32 / 2.0);
    }

    #[test]
    fn area_questions_have_one_answer_and_both_modes_show_up() {
        let questions = first_questions(PuzzleKind::Area);
        let (mut choose, mut typed, mut trap) = (0, 0, 0);
        let mut choose_questions = Vec::new();
        for q in &questions {
            let PuzzlePicture::Shapes { shapes } = &q.picture else { panic!() };
            shapes.iter().for_each(check_shape);
            match q.answer {
                PuzzleAnswer::Number(n) => {
                    typed += 1;
                    assert_eq!(shapes.len(), 1);
                    assert_eq!(n, shapes[0].area(), "답과 그림이 다르다");
                    assert!((1..=20).contains(&n));
                    assert!(PUZZLE_AREA_TYPE_ASK_TEXTS.contains(&q.text.as_str()));
                }
                PuzzleAnswer::Slot(slot) => {
                    choose += 1;
                    choose_questions.push(q.clone());
                    assert_eq!(shapes.len(), PUZZLE_AREA_SHAPE_COUNT);
                    let areas: Vec<u32> = shapes.iter().map(ShapePicture::area).collect();
                    assert!((0..areas.len()).all(|i| !areas[..i].contains(&areas[i])), "같은 넓이: {areas:?}");
                    assert_eq!(areas[slot], *areas.iter().max().unwrap());
                    let most_cells = shapes.iter().map(ShapePicture::painted_count).max().unwrap();
                    if shapes[slot].painted_count() < most_cells {
                        trap += 1;
                    }
                }
            }
        }
        assert!(choose > 400 && typed > 400, "고르기 {choose}, 숫자 {typed}");
        assert!(trap * 5 > choose, "칸이 가장 많은 모양이 정답이 아닌 문제 {trap}/{choose} (20% 넘어야 한다)");
        for (slot, n) in share_of_slots(&choose_questions, PUZZLE_AREA_SHAPE_COUNT).into_iter().enumerate() {
            assert!(n * 2 >= choose / 4, "칸 {slot}이 정답인 것 {n}개 / {choose}");
        }
        for (list, wants_slot) in [(PUZZLE_AREA_CHOOSE_ASK_TEXTS, true), (PUZZLE_AREA_TYPE_ASK_TEXTS, false)] {
            for (t, text) in list.iter().enumerate() {
                assert!(questions.iter().any(|q| q.is_choice() == wants_slot && q.template == t && q.text == *text));
            }
        }
    }

    // ---- 섞기와 겹침 ----

    #[test]
    fn all_five_kinds_show_up_evenly_and_never_the_same_kind_twice_in_a_row() {
        let mut counts = [0u32; 5];
        for seed in 0..SEEDS {
            let q = PuzzleQuestionMaker::new(seed).next().unwrap();
            counts[PuzzleKind::ALL.iter().position(|k| *k == q.kind).unwrap()] += 1;
        }
        assert!(counts.iter().all(|&n| n >= 150), "종류 비율 {counts:?} (15% 밑이 없어야 한다)");
        for seed in 0..10 {
            let mut maker = PuzzleQuestionMaker::new(seed);
            let mut last = None;
            for _ in 0..100 {
                let kind = maker.next().unwrap().kind;
                assert_ne!(Some(kind), last, "seed {seed}: 같은 종류가 연달아 나왔다");
                last = Some(kind);
            }
        }
    }

    #[test]
    fn one_kind_may_repeat_but_never_the_same_question_in_a_row() {
        for kind in PuzzleKind::ALL {
            for seed in 0..10 {
                let mut maker = PuzzleQuestionMaker::with_kinds(seed, &[kind]);
                let mut last = None;
                for _ in 0..100 {
                    let q = maker.next().unwrap();
                    assert_ne!(last.as_ref(), Some(&q), "{kind:?} seed {seed}");
                    last = Some(q);
                }
            }
        }
    }

    #[test]
    fn a_kind_turned_off_never_shows_up_and_no_kind_means_no_question() {
        let mut maker = PuzzleQuestionMaker::with_kinds(5, &[PuzzleKind::Cups, PuzzleKind::TowerGap]);
        for _ in 0..100 {
            assert!(matches!(maker.next().unwrap().kind, PuzzleKind::Cups | PuzzleKind::TowerGap));
        }
        assert_eq!(PuzzleQuestionMaker::with_kinds(5, &[]).next(), None);
    }

    #[test]
    fn answer_labels_follow_the_question_shape() {
        let q = first_questions(PuzzleKind::TowerGap).remove(0);
        assert_eq!(q.answer_label(), q.answer_number().unwrap().to_string());
        let q = first_questions(PuzzleKind::Cups).remove(0);
        assert_eq!(q.answer_label(), PUZZLE_CHOICE_LABELS[q.answer_slot().unwrap()]);
        let q = first_questions(PuzzleKind::Seesaw).remove(0);
        let PuzzlePicture::Seesaws { choices, .. } = &q.picture else { panic!() };
        assert_eq!(q.answer_label(), choices[q.answer_slot().unwrap()]);
    }
}
