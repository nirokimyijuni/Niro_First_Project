//! 싸움 중 잠깐 보이는 효과: 공격 휘두름, 몬스터가 쓰러질 때·펑 터질 때, 화살·총알 번쩍, 스켈레톤 손, "레벨 업!", 아침에 하트 반짝, 코인 반짝.
//! 일어난 일은 logic의 `CombatEvent`가 알려 주고, 여기서는 보여 주기만 한다. 시간은 진짜 시간 `dt`로 흐른다.

use super::assets::M6Art;
use super::boxes::BoxView;
use super::coin::CoinPops;
use super::cube::CubeView;
use super::gate::GateView;
use super::mission::MissionView;
use super::monster_world::{Hello, WhiteOut};
use super::hud::draw_pill;
use super::items;
use super::places::near_view;
use super::postbox::MAP_GOT_TEXT;
use super::screen::VIRTUAL_WIDTH;
use super::sky::{hash, lerp};
use super::sprites::{fit_size, flip_weapon};
use super::text::{TextPainter, TEXT_ABOVE, TEXT_BELOW};
use super::touch::draw_star;
use super::upgrade::keep_words;
use crate::config::{
    ANTENNA_FOUND_TEXT, ANTENNA_NEW_TEXT, LETTER_RECEIVED_TEXT, CAR_OFF_TEXT, CITIZEN_POP_TEXT, CITIZEN_TALK_SHARE, CUBE_CAUGHT_TEXT, CUBE_MINED_TEXT, DIAMOND_PICKAXE_GONE_TEXT, DIA_RARELITE_ARMOR_GOT_TEXT, ENDER_FRUIT_ALREADY_EATEN_TEXT, GATE_OPENED_TEXT, HOT_SEA_TEXT, MISS_FOUND_TEXT, MONSTER_PLACE_ENTERED_TEXTS, MONSTER_WORLD_WORDS_SECONDS, ORES_LEFT_IN_BAG_TEXT, POISON_RANGE, RETURN_GATE_OPENED_TEXT,
    DOKKAEBI_DEFEATED_TEXT, DOKKAEBI_HELLO_TEXT, SKELETON_DODGE_TEXT, ZOMBIE_APPEAR_TEXT,
};
use crate::logic::game::{ItemEvent, SlamPower};
use crate::logic::combat::{attack_box, attack_box_with_range, CombatEvent};
use crate::logic::monster_world::MonsterWorldEvent;
use crate::logic::player::Facing;
use crate::logic::practice::PracticeEvent;
use crate::logic::weapon::{Weapon, WeaponEvent};
use crate::logic::world::shortest_dx;
use macroquad::prelude::*;
use std::collections::VecDeque;
use std::f32::consts::TAU;

/// 효과가 보이는 시간 (초)
const SWING_SECONDS: f32 = 0.22;
const BURST_SECONDS: f32 = 0.9;
const HEART_SPARKLE_SECONDS: f32 = 1.2;
const SPARK_SECONDS: f32 = 0.25;
const HAND_SECONDS: f32 = 0.4;
const LEVEL_UP_SECONDS: f32 = 1.8;
const MESSAGE_SECONDS: f32 = 2.2;
const CHEER_SECONDS: f32 = 1.0;
/// 몬스터 세계 도착 글이 끝나고 도깨비 첫인사까지
const HELLO_AFTER_WORDS: f32 = 0.2;
const SMOKE_SECONDS: f32 = 0.6;
const ZOMBIE_CALL_SECONDS: f32 = 2.0;
/// 도깨비 첫 인사 말풍선이 보이는 시간, 방망이 휘두르기 효과가 보이는 시간 (US-147)
const DOKKAEBI_CALL_SECONDS: f32 = 2.2;
const CLUB_SWING_SECONDS: f32 = 0.3;
const POISON_CLOUD_SECONDS: f32 = 1.4;
const HEARTS_SECONDS: f32 = 1.2;
/// 준 체력 칸이 줄어드는 시간
const HURT_SHRINK_SECONDS: f32 = 1.0;
const POISON_CLOUD: Color = Color::new(0.45, 0.90, 0.35, 0.55);
const POTION_HEART: Color = Color::new(0.96, 0.32, 0.45, 1.0);
/// 손이 플레이어에게 닿는 때 (전체를 0~1로 볼 때)
const HAND_REACH_SHARE: f32 = 0.4;
/// "레벨 업!" 바라는 바닥선, 크기, 별이 도는 타원 폭·높이 (글자 크기에 대한 비율)
const LEVEL_UP_Y: f32 = 215.0;
const LEVEL_UP_SIZE: f32 = 84.0;
const LEVEL_UP_RING: Vec2 = Vec2::new(2.7, 0.62);

/// "미스를 찾았어요!" 같은 큰 문구 바라는 바닥선과 크기. "레벨 업!" 아래.
const MESSAGE_Y: f32 = 300.0;
const MESSAGE_SIZE: f32 = 56.0;
/// 두 줄 문구의 줄 간격 (글자 크기에 대한 비율)
const MESSAGE_LINE_STEP: f32 = 1.12;
/// 큰 글이 들어갈 화면 폭. 넘치면 두 줄로 나누고, 그래도 넘치면 줄인다 (BUG-031).
const MESSAGE_MAX_WIDTH: f32 = 920.0;
/// 위쪽에 놓는 큰 글(`Message::high`)의 바라는 위 끝과, 그 글이 두 줄일 때의 폭
const WORLD_WORDS_WIDTH: f32 = 520.0;
const WORLD_WORDS_TOP: f32 = 170.0;
/// 머리 위 E 표시와의 틈
const MESSAGE_GAP: f32 = 8.0;
/// 큰 글 덩이 사이 틈, 정보판과의 틈
const STACK_GAP: f32 = 10.0;
const INFO_GAP: f32 = 8.0;
/// 큰 글 덩이들이 내려갈 수 있는 아래 끝 (땅 근처). E 표시 아래로 피할 때는 놀이 안내 줄 위까지.
const STACK_FLOOR: f32 = 430.0;
const STACK_FLOOR_BELOW_TAG: f32 = 500.0;
/// 자리가 모자라면 큰 글을 이만큼까지 줄인다
const STACK_MIN_SCALE: f32 = 0.6;
/// 말풍선: 글자 크기, 높이, 양옆 여백, 화면 끝과의 틈, 꼬리 크기
const BUBBLE_TEXT: f32 = 24.0;
const BUBBLE_HEIGHT: f32 = 38.0;
const BUBBLE_PAD: f32 = 16.0;
const BUBBLE_MARGIN: f32 = 8.0;
const BUBBLE_TAIL: f32 = 9.0;
/// "만세" 말풍선 아래 끝이 스켈레톤 자리에서 이만큼 위
const CHEER_ABOVE: f32 = 48.0;
/// "얍얍 공격하라" 말풍선 아래 끝 y. 폰의 바꾸기 버튼(y 240~)과 정보판(y ~182) 사이다.
const ZOMBIE_CALL_Y: f32 = 232.0;
/// 도깨비 말풍선 꼬리 끝 y. 머리 위이면서 폰의 쉬는 조이스틱(위 끝 315)보다 위 (BUG-045),
/// "얍얍 공격하라" 말풍선보다는 아래다.
pub const DOKKAEBI_CALL_Y: f32 = 312.0;
/// 도깨비가 말풍선 자리에서 가로로 이만큼 안에서 쓰러지면 말풍선을 치운다 (BUG-044).
/// 말풍선과 "도깨비가 쓰러졌어요" 글이 겹칠 수 있는 거리(두 폭의 절반씩)이고, 말하는 동안 걷는 거리(약 80)보다 넉넉하다.
const DOKKAEBI_CALL_CLEAR_DISTANCE: f32 = 260.0;
/// 바로 앞에 뜬 "도깨비가 쓰러졌어요"에서 가로로 이만큼 안이면 글 없이 별만 보인다. 여럿이 한꺼번에 쓰러져도 글이 포개지지 않는다 (US-153).
const DOKKAEBI_WORDS_GAP: f32 = 250.0;
/// 휘두를 때 손에 보이는 칼·도끼 크기
const SWING_WEAPON_SIZE: f32 = 46.0;
/// 칼·도끼 그림은 끝이 45도 위를 향해 있다
const WEAPON_ART_ANGLE: f32 = std::f32::consts::FRAC_PI_4;
/// 총 빛줄기 굵기
const GUN_LIGHT_WIDTH: f32 = 7.0;

/// 휘두름: 주먹이 위에서 앞으로 내려오는 각도 (라디안, 0 = 정면)
const SWING_START_ANGLE: f32 = -1.1;
const SWING_END_ANGLE: f32 = 0.7;
const SWING_TRAIL_STEPS: u32 = 8;

const FIST: Color = Color::new(1.0, 0.93, 0.78, 1.0);
const FIST_LINE: Color = Color::new(0.13, 0.16, 0.36, 1.0);
const TRAIL: Color = Color::new(1.0, 1.0, 1.0, 0.8);
const STAR: Color = Color::new(1.0, 0.86, 0.22, 1.0);
const PUFF: Color = Color::new(1.0, 1.0, 1.0, 0.85);
const POP_TEXT: Color = Color::new(1.0, 0.72, 0.20, 1.0);
const SPARK: Color = Color::new(1.0, 0.97, 0.75, 0.9);
const BONE: Color = Color::new(0.96, 0.92, 0.80, 1.0);
const LEVEL_UP_TEXT: Color = Color::new(1.0, 0.86, 0.22, 1.0);
const GUN_LIGHT: Color = Color::new(1.0, 0.95, 0.60, 0.9);
const BUBBLE: Color = Color::new(0.13, 0.16, 0.36, 0.85);
const SMOKE: Color = Color::new(0.92, 0.92, 0.95, 0.75);

#[derive(Clone, Copy, PartialEq)]
enum BurstKind {
    /// 공격으로 쓰러짐: 별이 퍼지고 "쓰러졌어요"
    Defeated,
    /// 팔을 내려 터짐: 구름과 별, "펑!"
    Popped,
    /// 미스를 찾은 자리: 별만 퍼진다
    Found,
    /// 스켈레톤이 피하며 "만세"
    Cheer,
    /// 폭발 시민이 공격에 쓰러짐: 작은 연기만
    Smoke,
    /// 화살·총알이 나가거나 튕길 때 작은 번쩍
    Spark,
    /// 스켈레톤 손이 플레이어에게 쑥
    Hand,
    /// 독약 포션을 뿌림: 초록 구름이 `POISON_RANGE`까지 퍼진다 (US-071)
    PoisonCloud,
    /// 체력 포션: 하트가 퐁퐁 올라간다 (US-071)
    Hearts,
    /// 주사기총: 침 총알이 양쪽으로 날아간다 (US-083)
    Needles,
    /// 엔더열매를 먹음: 금빛 고리 (US-081)
    GoldenPuff,
    /// 자동차를 타고 달리면 가끔 "부릉!" (아이)
    Vroom,
    /// 쿵: 땅에서 물결 고리가 퍼진다 (US-081/082)
    SlamWave,
    /// 도깨비가 쓰러짐: 별이 퍼지고 "도깨비가 쓰러졌어요" (US-147)
    DokkaebiDefeated,
    /// 도깨비 방망이를 내리친 순간: 동그란 바람 고리 (US-147)
    ClubSwing,
}

impl BurstKind {
    fn seconds(self) -> f32 {
        match self {
            BurstKind::Defeated | BurstKind::DokkaebiDefeated | BurstKind::Popped | BurstKind::Found => BURST_SECONDS,
            BurstKind::ClubSwing => CLUB_SWING_SECONDS,
            BurstKind::Spark => SPARK_SECONDS,
            BurstKind::Cheer => CHEER_SECONDS,
            BurstKind::Smoke => SMOKE_SECONDS,
            BurstKind::Hand => HAND_SECONDS,
            BurstKind::PoisonCloud => POISON_CLOUD_SECONDS,
            BurstKind::Hearts => HEARTS_SECONDS,
            BurstKind::Needles => items::NEEDLE_SECONDS,
            BurstKind::GoldenPuff => items::GOLDEN_PUFF_SECONDS,
            BurstKind::Vroom => items::VROOM_SECONDS,
            BurstKind::SlamWave => items::SHAKE_SECONDS * 1.5,
        }
    }
}

#[derive(Clone, Copy)]
struct Burst {
    kind: BurstKind,
    at: Vec2,
    age: f32,
    /// 글도 함께 보일지. 바로 옆에 같은 글이 떠 있으면 false다.
    words: bool,
}

/// 화면 가운데의 큰 문구
#[derive(Clone, Copy)]
struct Message {
    text: &'static str,
    /// 나온 지 지난 시간. 보통보다 오래 보일 문구는 그만큼 앞(음수)에서 시작한다.
    age: f32,
    /// 저승문과 몬스터 세계의 글: 위쪽에 놓고, 그동안 머리 위 표시는 쉰다
    high: bool,
}

impl Message {
    fn high(text: &'static str, seconds: f32) -> Message {
        Message { text, age: MESSAGE_SECONDS - seconds, high: true }
    }

    /// 이번 프레임에 막 떴다
    fn is_fresh(&self) -> bool {
        self.age == 0.0
    }
}

#[derive(Default)]
pub struct Effects {
    /// 코인 주울 때 반짝
    pub pops: CoinPops,
    bursts: Vec<Burst>,
    swing_age: Option<f32>,
    /// 휘두를 때 든 것
    swing_weapon: Option<Weapon>,
    message: Option<Message>,
    /// 지금 큰 문구가 끝나면 차례로 보일 문구
    next_messages: VecDeque<Message>,
    /// 좀비가 나온 맵 x와 지난 시간. 칸이 하나라 새 좀비가 나오면 바뀌어서 말풍선이 겹치지 않는다.
    zombie_call: Option<(f32, f32)>,
    /// 도깨비가 나온 맵 x와 지난 시간 (첫 인사 말풍선). 좀비 말풍선과 같은 방식.
    dokkaebi_call: Option<(f32, f32)>,
    /// 일반 시민마다 (지난 프레임에 걷고 있었는지, 이번 멈춤에 말을 하는지)
    citizen_talk: Vec<(bool, bool)>,
    /// 지금까지 멈춘 횟수. 말할지 뽑는 번호로 쓴다.
    citizen_stops: u32,
    heart_sparkle_age: Option<f32>,
    level_up_age: Option<f32>,
    /// 쿵 글자 아래 줄들(얻은 다이아몬드, 사라진 곡괭이)과 지난 시간. 흔들기도 이 시간으로 정한다.
    slam: Option<(Vec<&'static str>, f32)>,
    /// 자동차를 타고 움직이는 중이면 그 자리 (이번 프레임). `update`가 "부릉!"을 띄운다.
    car_moving_at: Option<Vec2>,
    /// 다음 "부릉!"까지 남은 초
    vroom_wait: f32,
    /// 상자 부수기 효과: 나뭇조각, 도끼 안내, "와우!" (US-089, `view::boxes`)
    pub boxes: BoxView,
    /// 깜짝 미션 말풍선·성공·실패 글 (US-086, `view::mission`)
    pub mission: MissionView,
    /// 방금 준 체력과 지난 시간: 체력 막대 끝 옅은 칸이 줄어든다 (D103)
    hurt: Option<(u32, f32)>,
    /// 무기 강화: "+n" 글자·별·칸 반짝임 (US-130, `view::upgrade`)
    pub upgrade: super::upgrade::UpgradeView,
    /// 저승문이 나타나고 사라지는 진하기 (US-152, `view::gate`)
    pub gate: GateView,
    /// 몬스터 세계의 돌아가는 문 (US-159). 저승문은 그동안에도 원래 맵에 열려 있어서 따로 센다
    pub return_gate: GateView,
    /// 몬스터 세계를 오갈 때 하얀 화면 (US-153·157, `view::monster_world`)
    pub white: WhiteOut,
    /// 몬스터 세계에 도착한 뒤 도깨비 첫인사
    pub hello: Hello,
    /// 큐브로 빨려 드는 도깨비와 주운 광석 글 (US-155·158, `view::cube`)
    pub cube: CubeView,
    /// 안테나 힌트 "삐삐" (US-162, `view::antenna`). 창이 열리면 숨어야 해서 main이 따로 `update`한다
    pub antenna_beep: super::antenna::AntennaBeep,
}

impl Effects {
    pub fn new() -> Effects {
        Effects::default()
    }

    pub fn start_swing(&mut self, weapon: Weapon) {
        self.swing_age = Some(0.0);
        self.swing_weapon = Some(weapon);
    }

    /// 칼·도끼·도깨비 방망이를 휘두르는 중이면 손의 무기는 안 그린다 (휘두르는 그림과 둘로 보인다).
    pub fn swinging_blade(&self) -> bool {
        self.swing_age.is_some() && matches!(self.swing_weapon, Some(Weapon::Sword | Weapon::Axe | Weapon::DokkaebiClub))
    }

    #[cfg(test)]
    pub fn message(&self) -> Option<&'static str> {
        self.message.map(|m| m.text)
    }

    /// 화면 가운데에 큰 문구를 잠깐 보여 준다. 새 문구가 오면 바뀐다.
    pub fn show_message(&mut self, message: &'static str) {
        self.message = Some(Message { text: message, age: 0.0, high: false });
    }

    /// 위쪽 큰 문구를 하나씩 차례로 `seconds`초 동안 보여 준다. 떠 있던 문구는 바뀐다.
    fn show_messages_in_turn(&mut self, messages: &[&'static str], seconds: f32) {
        self.next_messages = messages.iter().map(|m| Message::high(m, seconds)).collect();
        self.message = self.next_messages.pop_front();
    }

    /// 위쪽 큰 문구를 보여 준다. 막 뜬 문구나 아직 기다리는 문구가 있으면 지우지 않고 그 뒤에 이어 보인다.
    fn add_messages_in_turn(&mut self, messages: &[&'static str]) {
        if self.message.is_some_and(|m| m.is_fresh()) || !self.next_messages.is_empty() {
            self.next_messages.extend(messages.iter().map(|m| Message::high(m, MESSAGE_SECONDS)));
        } else {
            self.show_messages_in_turn(messages, MESSAGE_SECONDS);
        }
    }

    /// 위쪽 큰 문구를 기다리지 않고 지금 바로 차례로 보여 준다. 기다리던 문구와, 아직 절반도 못 보인 문구는 그 뒤에 보인다 (BUG-053·054).
    pub fn show_high_now(&mut self, messages: &[&'static str]) {
        let cut_short = self.message.take().filter(|m| m.high && m.age < MESSAGE_SECONDS / 2.0 || m.is_fresh());
        let later: Vec<&'static str> = cut_short.into_iter().chain(self.next_messages.drain(..)).map(|m| m.text).filter(|m| !messages.contains(m)).collect();
        self.show_messages_in_turn(messages, MESSAGE_SECONDS);
        self.next_messages.extend(later.into_iter().map(|m| Message::high(m, MESSAGE_SECONDS)));
    }

    /// 저승문이나 몬스터 세계의 글이 떠 있다. 그동안 머리 위 표시("캐기", "쿵!")는 쉰다: 글이 표시를 피해 내려가면 주인공과 폰 버튼에 겹친다.
    pub fn world_words_up(&self) -> bool {
        self.message_now().is_some_and(|m| m.high)
    }

    /// 몬스터 세계에서 "쿵!" 글이 떠 있는 동안도 머리 위 표시는 쉰다: 힘이 남아 "쿵!" 표시가 뜨면 큰 글이 그 아래로 내려와 주인공을 가린다 (BUG-055).
    /// 원래 맵은 전과 같다.
    pub fn head_tag_rests(&self, in_monster_world: bool) -> bool {
        self.world_words_up() || in_monster_world && self.slam.is_some()
    }

    /// 위쪽 큰 문구는 "쿵!" 글이 끝날 때까지 기다린다. 함께 쌓으면 주인공을 가린다 (BUG-055).
    fn message_waits(&self) -> bool {
        self.slam.is_some() && self.message.is_some_and(|m| m.high)
    }

    /// 지금 화면에 보이는 큰 문구
    fn message_now(&self) -> Option<Message> {
        self.message.filter(|_| !self.message_waits())
    }

    /// 7일째 아침이 되어 클리어했다: 떠 있거나 기다리던 글이 클리어 화면의 글과 겹치지 않게 지운다 (BUG-056).
    pub fn on_cleared(&mut self) {
        self.message = None;
        self.next_messages.clear();
        self.slam = None;
    }

    /// 몬스터 세계에서 생긴 일 (US-153·155·157·158). 7일째 아침에 클리어했으면(`cleared`) 클리어 글을 가리지 않게 글은 띄우지 않는다.
    pub fn on_monster_world(&mut self, event: MonsterWorldEvent, cleared: bool) {
        let texts = event.texts();
        self.cube.on_event(event);
        match event {
            // 광석이 떨어지기 시작하는 바로 그때 보인다. 잡은 마릿수 글은 상과 문 글 뒤로 간다 (BUG-054)
            MonsterWorldEvent::AllDefeated { at } => {
                self.burst(BurstKind::Found, at);
                self.show_high_now(texts);
                return;
            }
            MonsterWorldEvent::CubeMined { at } => {
                self.burst(BurstKind::Found, at);
                self.add_messages_in_turn(texts);
                return;
            }
            // `AllDefeated` 바로 뒤에 온다. 광석 → 갑옷 → 문 차례가 되게 갑옷 글 다음에 끼운다 (US-159)
            MonsterWorldEvent::ReturnGateOpened { at } => {
                self.return_gate.on_opened();
                self.burst(BurstKind::Found, at);
                let place = self.next_messages.iter().position(|m| m.text == DIA_RARELITE_ARMOR_GOT_TEXT).map_or(0, |armor| armor + 1);
                for (i, text) in texts.iter().enumerate() {
                    self.next_messages.insert(place + i, Message::high(text, MESSAGE_SECONDS));
                }
                return;
            }
            // 다리를 지나간 뒤에 나오면 늦다
            MonsterWorldEvent::HotBridge { .. } => {
                self.show_high_now(texts);
                return;
            }
            MonsterWorldEvent::CubeUsed { caught, .. } => {
                self.hello.stop();
                self.add_messages_in_turn(&[keep_words(CUBE_CAUGHT_TEXT.replace("{}", &caught.to_string()))]);
                return;
            }
            MonsterWorldEvent::DokkaebiCaught { .. } => return,
            MonsterWorldEvent::OrePicked { at, .. } => {
                self.burst(BurstKind::Spark, at);
                return;
            }
            // 아직 못 보인 앞 곳의 이름은 버린다: 벌써 지나온 곳이다
            MonsterWorldEvent::PlaceEntered { .. } => {
                self.next_messages.retain(|m| !MONSTER_PLACE_ENTERED_TEXTS.contains(&m.text));
                self.add_messages_in_turn(texts);
                self.hello.wait_longer(MESSAGE_SECONDS);
                return;
            }
            // 바로 뒤에 `Returned`가 온다. 막 뜬 글이라 돌아온 글 뒤로 간다
            MonsterWorldEvent::LeftOresPutInBag { count } => {
                self.add_messages_in_turn(&[keep_words(ORES_LEFT_IN_BAG_TEXT.replace("{}", &count.to_string()))]);
                return;
            }
            MonsterWorldEvent::Arrived { .. } => {
                self.show_messages_in_turn(texts, MESSAGE_SECONDS);
                self.hello.start_after(MESSAGE_SECONDS + HELLO_AFTER_WORDS);
            }
            MonsterWorldEvent::Returned { .. } | MonsterWorldEvent::LeftByGate { .. } => {
                self.hello.stop();
                // 같은 프레임에 막 뜬 글("자동차에서 내렸어요" 등)과 아직 못 보인 글은 버리지 않고 맨 뒤에 보여 준다. 전부터 떠 있던 글과 떠난 곳 이야기는 그만 보인다
                let just_shown = self.message.filter(Message::is_fresh);
                let not_seen: Vec<&'static str> = just_shown.into_iter().chain(self.next_messages.drain(..)).map(|m| m.text).filter(|m| !is_about_the_left_world(m)).collect();
                self.show_messages_in_turn(if cleared { &[] } else { texts }, MONSTER_WORLD_WORDS_SECONDS);
                if !cleared {
                    // 뒤따르는 글도 위쪽에 놓는다. 늘 자리면 "쿵!" 표시를 피해 내려가 주인공과 폰 버튼을 가린다 (BUG-052)
                    self.next_messages.extend(not_seen.into_iter().map(|m| Message::high(m, MESSAGE_SECONDS)));
                }
            }
        }
        self.white.on_moved();
        // 떠난 곳의 효과는 두고 온다. 말풍선은 화면 밖이면 가장자리로 당겨져서 새 곳에 보이게 된다
        self.bursts.clear();
        self.pops = CoinPops::default();
        self.boxes = BoxView::default();
        self.cube = CubeView::default();
        // 같은 밤에 다시 들어왔으면 돌아가는 문이 벌써 열려 있다. 그때는 여는 소식이 오지 않는다 (US-159)
        self.return_gate = GateView::ready();
        self.zombie_call = None;
        self.dokkaebi_call = None;
    }

    /// 일반 시민마다 걷는지를 프레임마다 받아서, 멈추는 순간에 이번에 말을 할지 정한다.
    /// logic에는 "말한다"가 없다. 그림일 뿐이라 여기서 정한다.
    pub fn watch_citizens(&mut self, walking: impl Iterator<Item = bool>) {
        for (i, is_walking) in walking.enumerate() {
            if i == self.citizen_talk.len() {
                self.citizen_talk.push((is_walking, false));
            }
            let (was_walking, talks) = &mut self.citizen_talk[i];
            if *was_walking && !is_walking {
                self.citizen_stops += 1;
                *talks = hash(self.citizen_stops) < CITIZEN_TALK_SHARE;
            }
            *was_walking = is_walking;
        }
    }

    /// `index`번 일반 시민이 이번 멈춤에 말을 하는지.
    pub fn citizen_talks(&self, index: usize) -> bool {
        self.citizen_talk.get(index).is_some_and(|(_, talks)| *talks)
    }

    pub fn on_miss_found(&mut self, at: Vec2) {
        self.burst(BurstKind::Found, at);
        self.show_message(MISS_FOUND_TEXT);
    }

    /// 안테나를 주웠다 (US-151): 별이 퍼지고 "안테나를 찾았어요!", 이어서 어떻게 쓰는지 (`how`: `Game::antenna_how_text`, US-162)
    pub fn on_antenna_found(&mut self, at: Vec2, how: &'static str) {
        self.burst(BurstKind::Found, at);
        self.show_message(ANTENNA_FOUND_TEXT);
        self.next_messages.push_back(Message::high(how, MONSTER_WORLD_WORDS_SECONDS));
    }

    /// 새 안테나가 생겼다 (US-163). 아침에 저절로 오는 글이라 떠 있는 글 뒤에 이어 보인다.
    /// 몬스터 세계에서 돌아온 아침이면 `Returned`가 돌아온 글 뒤로 보낸다.
    pub fn on_new_antenna(&mut self) {
        self.next_messages.push_back(Message::high(ANTENNA_NEW_TEXT, MESSAGE_SECONDS));
    }

    /// 초대장을 처음 읽고 닫았다 (US-148): 별이 퍼지고 "편지를 받았어요!", 이어서 지도가 생긴 것을 알려 준다
    pub fn on_letter_received(&mut self, at: Vec2) {
        self.burst(BurstKind::Found, at);
        self.show_messages_in_turn(&[LETTER_RECEIVED_TEXT, MAP_GOT_TEXT], MESSAGE_SECONDS);
    }

    /// 저승문이 열렸다 (US-152): 문이 서서히 나타나고 별이 퍼지고 "저승문이 열렸어요!"
    pub fn on_gate_opened(&mut self, at: Vec2) {
        self.gate.on_opened();
        self.burst(BurstKind::Found, at);
        // 문의 "들어가기" 표시와 미션 말풍선 사이에 자리가 없어서 위쪽에 놓고 표시를 쉬게 한다 (BUG-051)
        self.show_messages_in_turn(&[GATE_OPENED_TEXT], MESSAGE_SECONDS);
    }

    pub fn on_citizen_popped(&mut self, at: Vec2) {
        self.burst(BurstKind::Popped, at);
    }

    /// 상자 몬스터가 없는 프레임과 같다. 게임 루프는 `on_combat_near_boxes`를 쓴다.
    #[cfg(test)]
    pub fn on_combat(&mut self, event: CombatEvent) {
        self.on_combat_near_boxes(event, &[]);
    }

    /// `box_spots`(이번 프레임에 상자에서 몬스터가 나온 자리)에서 나타난 몬스터는 연기만 낸다.
    /// 그 몬스터는 머리 위 "공격!"만 보이고 "얍얍 공격하라" 말풍선은 띄우지 않는다 (부모님 결정 2026-11-14).
    pub fn on_combat_near_boxes(&mut self, event: CombatEvent, box_spots: &[Vec2]) {
        match event {
            CombatEvent::ZombieAppeared { at } if box_spots.contains(&at) => self.burst(BurstKind::Smoke, at),
            CombatEvent::ZombieDefeated { at } | CombatEvent::SkeletonDefeated { at } => {
                let words = !self.just_turned_into_coins(at);
                self.bursts.push(Burst { kind: BurstKind::Defeated, at, age: 0.0, words });
            }
            CombatEvent::ZombiePopped { at } => self.burst(BurstKind::Popped, at),
            CombatEvent::ProjectileFired { at, .. } | CombatEvent::ProjectileBounced { at } => self.burst(BurstKind::Spark, at),
            CombatEvent::SkeletonHandHit { at } => self.burst(BurstKind::Hand, at),
            CombatEvent::SkeletonDodged { at } => self.burst(BurstKind::Cheer, at),
            CombatEvent::CitizenDefeated { at } => self.burst(BurstKind::Smoke, at),
            CombatEvent::DokkaebiDefeated { at } => {
                self.dokkaebi_call = self.dokkaebi_call.filter(|(x, _)| shortest_dx(*x, at.x).abs() > DOKKAEBI_CALL_CLEAR_DISTANCE);
                self.hello.stop();
                let is_near = |b: &Burst| b.kind == BurstKind::DokkaebiDefeated && b.words && shortest_dx(b.at.x, at.x).abs() < DOKKAEBI_WORDS_GAP;
                let words = !self.bursts.iter().any(is_near) && !self.just_turned_into_coins(at);
                self.bursts.push(Burst { kind: BurstKind::DokkaebiDefeated, at, age: 0.0, words });
            }
            CombatEvent::DokkaebiCoinsDropped { at, count } => self.pops.spawn_drop(at, count),
            // 연기가 뿅 나고 동전이 된다 (US-160). 그림 수는 `CoinPops`가 줄인다. 튀어 오르는 동전이 "쓰러졌어요" 글을 가려서 글은 뺀다
            CombatEvent::MonsterTurnedIntoCoins { at, count } => {
                self.bursts.iter_mut().filter(|b| b.at == at && b.age == 0.0).for_each(|b| b.words = false);
                self.burst(BurstKind::Smoke, at);
                self.pops.spawn_turned(at, count);
            }
            CombatEvent::DokkaebiAppeared { at } => {
                self.dokkaebi_call = Some((at.x, 0.0));
                self.burst(BurstKind::Smoke, at);
            }
            CombatEvent::DokkaebiClubStruck { at, hit_player } => {
                self.burst(BurstKind::ClubSwing, at);
                if hit_player {
                    self.burst(BurstKind::Spark, at);
                }
            }
            // 벽 안쪽에서는 화면 안에 나올 수 있어서 연기와 함께 나타난다
            CombatEvent::ZombieAppeared { at } => {
                self.zombie_call = Some((at.x, 0.0));
                self.burst(BurstKind::Smoke, at);
            }
            CombatEvent::SkeletonAppeared { at, .. } => self.burst(BurstKind::Smoke, at),
            CombatEvent::LevelUp { .. } => self.level_up_age = Some(0.0),
            CombatEvent::HealthRefilled => self.heart_sparkle_age = Some(0.0),
            CombatEvent::PlayerHurt { amount, .. } => self.hurt = Some((amount, 0.0)),
            _ => {}
        }
    }

    /// 연습용 몬스터 일 (US-124): 나타나면 연기, 맞으면 작은 번쩍, 쓰러지면 별과 "쓰러졌어요", 사라지면 연기. 피는 없다.
    pub fn on_practice_event(&mut self, event: PracticeEvent) {
        match event {
            PracticeEvent::Appeared { at } | PracticeEvent::Vanished { at } => self.burst(BurstKind::Smoke, at),
            PracticeEvent::Hit { at, .. } => self.burst(BurstKind::Spark, at),
            PracticeEvent::Defeated { at } => self.burst(BurstKind::Defeated, at),
        }
    }

    /// 체력 포션을 썼다: 정보판 하트가 반짝이고 주인공 위로 하트가 퐁퐁.
    pub fn on_health_potion(&mut self, at: Vec2) {
        self.heart_sparkle_age = Some(0.0);
        self.burst(BurstKind::Hearts, at);
    }

    /// 도깨비 감투를 썼다 (US-161): 주인공 자리에서 연기가 스르륵.
    pub fn on_hat_put_on(&mut self, at: Vec2) {
        self.burst(BurstKind::Smoke, at);
    }

    /// 독약 포션을 뿌렸다: 주인공 둘레로 초록 구름.
    pub fn on_poison_sprayed(&mut self, at: Vec2) {
        self.burst(BurstKind::PoisonCloud, at);
    }

    /// 지금 퍼지는 독 구름 수 (시험용).
    #[cfg(test)]
    pub fn poison_clouds(&self) -> usize {
        self.bursts.iter().filter(|b| b.kind == BurstKind::PoisonCloud).count()
    }

    /// 이번 프레임에 `at`에서 몬스터가 동전으로 변했다 (연기가 막 났다). logic은 "쓰러졌다"를 그 앞이나 뒤에 알려 준다.
    fn just_turned_into_coins(&self, at: Vec2) -> bool {
        self.bursts.iter().any(|b| b.kind == BurstKind::Smoke && b.at == at && b.age == 0.0)
    }

    fn burst(&mut self, kind: BurstKind, at: Vec2) {
        self.bursts.push(Burst { kind, at, age: 0.0, words: true });
    }

    /// 진짜 흐른 시간 `dt`만큼 진행하고, 끝난 효과는 지운다.
    pub fn update(&mut self, dt: f32) {
        self.pops.update(dt);
        self.boxes.update(dt);
        self.mission.update(dt);
        self.upgrade.update(dt);
        self.gate.update(dt);
        self.return_gate.update(dt);
        self.hello.update(dt);
        self.cube.update(dt, self.world_words_up());
        self.hurt = self.hurt.map(|(amount, age)| (amount, age + dt)).filter(|(_, age)| *age < HURT_SHRINK_SECONDS);
        for burst in &mut self.bursts {
            burst.age += dt;
        }
        self.bursts.retain(|b| b.age < b.kind.seconds());
        self.swing_age = self.swing_age.map(|age| age + dt).filter(|age| *age < SWING_SECONDS);
        self.heart_sparkle_age = self.heart_sparkle_age.map(|age| age + dt).filter(|age| *age < HEART_SPARKLE_SECONDS);
        self.level_up_age = self.level_up_age.map(|age| age + dt).filter(|age| *age < LEVEL_UP_SECONDS);
        let message_dt = if self.message_waits() { 0.0 } else { dt };
        self.message = self.message.map(|m| Message { age: m.age + message_dt, ..m }).filter(|m| m.age < MESSAGE_SECONDS);
        if self.message.is_none() {
            self.message = self.next_messages.pop_front();
        }
        self.zombie_call = self.zombie_call.map(|(x, age)| (x, age + dt)).filter(|(_, age)| *age < ZOMBIE_CALL_SECONDS);
        self.dokkaebi_call = self.dokkaebi_call.map(|(x, age)| (x, age + dt)).filter(|(_, age)| *age < DOKKAEBI_CALL_SECONDS);
        if let Some((_, age)) = self.slam.as_mut() {
            *age += dt;
        }
        self.slam = self.slam.take().filter(|(_, age)| *age < items::SLAM_SECONDS);
        match self.car_moving_at {
            Some(at) => {
                self.vroom_wait -= dt;
                if self.vroom_wait <= 0.0 {
                    self.vroom_wait = items::VROOM_EVERY_SECONDS;
                    self.burst(BurstKind::Vroom, at);
                }
            }
            // 서 있다가 다시 달리면 바로 "부릉!"
            None => self.vroom_wait = 0.0,
        }
    }

    /// 자동차를 타고 움직이는지 매 프레임 알려 준다 (`at`은 주인공 몸 가운데). "부릉!"은 `update`가 띄운다.
    pub fn watch_car(&mut self, moving_in_car: bool, at: Vec2) {
        self.car_moving_at = moving_in_car.then_some(at);
    }

    /// 새 조합 물건에 생긴 일을 효과로 보여 준다 (US-080~083).
    pub fn on_item_event(&mut self, event: ItemEvent) {
        match event {
            ItemEvent::CarOff => self.show_message(CAR_OFF_TEXT),
            ItemEvent::SyringeGunFired { at, .. } => self.burst(BurstKind::Needles, at),
            ItemEvent::EnderFruitEaten { at } => {
                self.burst(BurstKind::GoldenPuff, at);
                self.show_message(ItemEvent::ender_fruit_eaten_text(at));
            }
            ItemEvent::EnderFruitAlreadyEaten => self.show_message(ENDER_FRUIT_ALREADY_EATEN_TEXT),
            ItemEvent::Slammed { power, at, .. } => {
                let mut lines = vec![power.diamonds_text()];
                if power == SlamPower::DiamondPickaxe {
                    lines.push(DIAMOND_PICKAXE_GONE_TEXT);
                }
                self.slam = Some((lines, 0.0));
                self.burst(BurstKind::SlamWave, at);
            }
        }
    }

    /// 무기 강화 소식 (US-130): "+n"·별·칸 반짝임과 큰 알림 글. 소식 하나에 한 번이다.
    pub fn on_weapon_event(&mut self, event: WeaponEvent) {
        match event {
            WeaponEvent::Upgraded { weapon, level } => {
                self.upgrade.on_upgraded(weapon, level);
                self.show_message(super::upgrade::upgrade_message(weapon, level));
            }
        }
    }

    /// 지금 화면 흔들림 (쿵 뒤 잠깐). 맵 그림에만 쓴다.
    pub fn shake(&self) -> Vec2 {
        self.slam.as_ref().map_or(Vec2::ZERO, |(_, age)| items::shake_offset(*age))
    }

    /// 쿵 글 아래 줄들 (시험용)
    #[cfg(test)]
    pub fn slam_lines(&self) -> Option<&[&'static str]> {
        self.slam.as_ref().map(|(lines, _)| lines.as_slice())
    }

    /// 떠 있는 "부릉!" 수 (시험용)
    #[cfg(test)]
    pub fn vrooms(&self) -> usize {
        self.bursts.iter().filter(|b| b.kind == BurstKind::Vroom).count()
    }

    /// 날아가는 침 총알 묶음 수 (시험용)
    #[cfg(test)]
    pub fn needle_volleys(&self) -> usize {
        self.bursts.iter().filter(|b| b.kind == BurstKind::Needles).count()
    }

    /// 체력 막대 끝에 옅게 남길 준 체력 (막 줄었을 때 그만큼, 점점 0으로).
    pub fn lost_hp(&self) -> f32 {
        self.hurt.map_or(0.0, |(amount, age)| amount as f32 * (1.0 - age / HURT_SHRINK_SECONDS).max(0.0))
    }

    /// 하트 반짝임 세기: 1 막 시작 ~ 0 끝.
    pub fn heart_sparkle(&self) -> f32 {
        self.heart_sparkle_age.map_or(0.0, |age| 1.0 - age / HEART_SPARKLE_SECONDS)
    }

    /// 맵 좌표로 그린다. `weapon_alpha`는 휘두르는 무기의 진하기 (감투를 쓰면 주인공처럼 반투명). `camera_left`는 화면 왼쪽 끝의 맵 x (말풍선을 화면 안에 두는 데 쓴다).
    /// 효과의 자리는 맵 좌표로 저장되어 있어서, 이음매 너머면 화면에 가까운 쪽으로 옮겨 그린다 (D61).
    /// `attack_reach`는 logic이 준 공격 거리다. 총 빛줄기는 첫 벽에서 멈춘다 (US-073).
    /// `keep_words_off`: 머리 위 "쓰러졌어요"가 가리면 안 되는 칸들 (화면 좌표: 정보판, 큰 알림 글). 겹치면 그 글만 빼고 별은 그린다 (BUG-032).
    #[allow(clippy::too_many_arguments)]
    pub fn draw(&self, text: &TextPainter, player: Rect, facing: Facing, art: &M6Art, camera_left: f32, attack_reach: f32, keep_words_off: &[Rect], weapon_alpha: f32) {
        let view_x = camera_left + VIRTUAL_WIDTH / 2.0;
        if let Some(age) = self.swing_age {
            let t = age / SWING_SECONDS;
            match self.swing_weapon.unwrap_or(Weapon::Hands) {
                Weapon::Gun => draw_gun_light(player, facing, t, attack_reach, camera_left),
                weapon => draw_swing(player, facing, t, weapon, art, weapon_alpha),
            }
        }
        for burst in &self.bursts {
            let burst = &Burst { at: vec2(near_view(view_x, burst.at.x), burst.at.y), ..*burst };
            match burst.kind {
                BurstKind::Spark => draw_spark(burst),
                BurstKind::Hand => draw_hand(burst, player.center()),
                BurstKind::Defeated => {
                    let words = defeated_words_rect(text, burst.at.x - camera_left, burst.at.y);
                    draw_burst(text, burst, burst.words && !keep_words_off.iter().any(|r| r.overlaps(&words)));
                }
                BurstKind::DokkaebiDefeated => {
                    let words = dokkaebi_words_rect(text, burst.at.x - camera_left, burst.at.y);
                    draw_burst(text, burst, burst.words && !keep_words_off.iter().any(|r| r.overlaps(&words)));
                }
                BurstKind::ClubSwing => draw_club_swing(burst),
                BurstKind::Popped | BurstKind::Found => draw_burst(text, burst, true),
                BurstKind::Cheer => draw_bubble(text, SKELETON_DODGE_TEXT, burst.at.x, burst.at.y - CHEER_ABOVE, camera_left, 1.0 - burst.age / CHEER_SECONDS),
                BurstKind::Smoke => draw_smoke(burst),
                BurstKind::PoisonCloud => draw_poison_cloud(burst),
                BurstKind::Hearts => draw_potion_hearts(burst),
                BurstKind::Needles => items::draw_needles(burst.at, burst.age / items::NEEDLE_SECONDS),
                BurstKind::GoldenPuff => items::draw_golden_puff(burst.at, burst.age / items::GOLDEN_PUFF_SECONDS),
                BurstKind::Vroom => items::draw_vroom(text, burst.at + vec2(0.0, -player.h * 0.6), burst.age / items::VROOM_SECONDS),
                BurstKind::SlamWave => items::draw_slam_wave(burst.at, burst.age / (items::SHAKE_SECONDS * 1.5)),
            }
        }
        self.pops.draw(text, view_x, player.center());
        self.boxes.draw(text, player, view_x, camera_left);
        if let Some((x, age)) = self.zombie_call {
            // 화면 밖 x라도 `draw_bubble`이 그쪽 가장자리로 당긴다
            let fade = ((1.0 - age / ZOMBIE_CALL_SECONDS) * 3.0).min(1.0);
            draw_bubble(text, ZOMBIE_APPEAR_TEXT, near_view(view_x, x), ZOMBIE_CALL_Y, camera_left, fade);
        }
        if let Some((x, age)) = self.dokkaebi_call {
            let fade = ((1.0 - age / DOKKAEBI_CALL_SECONDS) * 3.0).min(1.0);
            draw_bubble(text, DOKKAEBI_HELLO_TEXT, near_view(view_x, x), DOKKAEBI_CALL_Y, camera_left, fade);
        }
    }

    /// 지금 보이는 큰 글 덩이들 ("레벨 업!", 쿵 글, 큰 문구 순서)과 큰 문구의 줄·크기.
    fn big_blocks(&self, text: &TextPainter) -> (Vec<BigBlock>, Vec<&'static str>, f32) {
        let message_lines = self.message_now().map(|m| message_lines(m.text)).unwrap_or_default();
        let message_fit = message_lines.iter().map(|l| text.width(l, MESSAGE_SIZE)).fold(0.0, f32::max);
        // 저승문과 몬스터 세계의 글은 위쪽에 놓고, 두 줄이면 조금 작게 한다: 늘 자리면 폰에서 끝 글자가 "바꾸기" 버튼에 가린다
        let want_top = if self.world_words_up() { WORLD_WORDS_TOP } else { MESSAGE_Y - MESSAGE_SIZE * TEXT_ABOVE };
        let max_width = if self.world_words_up() && message_lines.len() > 1 { WORLD_WORDS_WIDTH } else { MESSAGE_MAX_WIDTH };
        let message_size = MESSAGE_SIZE * (max_width / message_fit.max(1.0)).min(1.0);
        let mut blocks = Vec::new();
        if self.level_up_age.is_some() {
            blocks.push(BigBlock { want_top: LEVEL_UP_Y - LEVEL_UP_SIZE * TEXT_ABOVE, height: line_height(LEVEL_UP_SIZE), width: text.width("레벨 업!", LEVEL_UP_SIZE) });
        }
        if let Some((lines, _)) = &self.slam {
            blocks.push(BigBlock { want_top: SLAM_WANT_TOP, height: items::slam_block_height(lines.len()), width: items::slam_block_width(text, lines) });
        }
        if self.message_now().is_some() {
            blocks.push(BigBlock {
                want_top,
                height: message_height(message_size, message_lines.len()),
                width: message_fit * message_size / MESSAGE_SIZE,
            });
        }
        (blocks, message_lines, message_size)
    }

    /// 큰 글들이 놓일 칸 (화면 좌표). `draw_on_screen`과 같은 자리. 머리 위 "쓰러졌어요"가 이 칸을 피한다 (BUG-032).
    pub fn big_text_rects(&self, text: &TextPainter, info_bottom: f32, keep_clear: Option<Rect>) -> Vec<Rect> {
        let (blocks, ..) = self.big_blocks(text);
        let (tops, scale) = stack_big_texts(&blocks, info_bottom + INFO_GAP, keep_clear);
        blocks.iter().zip(tops).map(|(b, t)| block_rect(b, t, scale)).collect()
    }

    /// 화면에 고정된 효과. 카메라를 푼 뒤에 부른다.
    /// 큰 글("레벨 업!", 쿵 글, 큰 문구)은 위에서부터 차례로 쌓아서 서로 덮지 않게 한다 (BUG-031).
    /// `info_bottom`: 정보판(재료 줄·물건 줄까지)의 아래 끝. 큰 글은 그 아래에만 놓인다.
    /// `keep_clear`: 큰 글이 가리면 안 되는 칸 (집 문 위 E 같은 머리 위 표시, 화면 좌표, BUG-030).
    pub fn draw_on_screen(&self, text: &TextPainter, info_bottom: f32, keep_clear: Option<Rect>) {
        let (blocks, message_lines, message_size) = self.big_blocks(text);
        let (tops, scale) = stack_big_texts(&blocks, info_bottom + INFO_GAP, keep_clear);
        let mut tops = tops.into_iter();
        if let Some(age) = self.level_up_age {
            draw_level_up(text, age / LEVEL_UP_SECONDS, tops.next().unwrap_or(0.0), scale);
        }
        if let Some((lines, age)) = &self.slam {
            items::draw_slam_shout(text, *age, lines, tops.next().unwrap_or(0.0), scale);
        }
        if let Some(Message { age, .. }) = self.message_now() {
            let fade = ((1.0 - age / MESSAGE_SECONDS) * 3.0).min(1.0);
            let size = message_size * scale;
            let mut baseline = tops.next().unwrap_or(0.0) + size * TEXT_ABOVE;
            for line in &message_lines {
                text.centered(line, VIRTUAL_WIDTH / 2.0, baseline, size, Color { a: fade, ..LEVEL_UP_TEXT });
                baseline += size * MESSAGE_LINE_STEP;
            }
        }
    }
}

/// 몬스터 세계에 있을 때만 맞는 글: 곳 이름, 뜨거운 다리, 돌아가는 문, 캔 큐브, 큐브로 잡은 마릿수. 원래 맵으로 돌아온 뒤에는 보이지 않는다.
fn is_about_the_left_world(text: &str) -> bool {
    let is_caught = CUBE_CAUGHT_TEXT.split_once("{}").is_some_and(|(before, after)| text.starts_with(before) && text.ends_with(after));
    is_caught || [HOT_SEA_TEXT, RETURN_GATE_OPENED_TEXT, CUBE_MINED_TEXT].contains(&text) || MONSTER_PLACE_ENTERED_TEXTS.contains(&text)
}

/// 쿵 글 덩이의 바라는 위 끝 (예전 큰 글 바닥선 250 − 글자 크기 52)
const SLAM_WANT_TOP: f32 = 198.0;

/// 글 한 줄 높이 (테두리 포함)
fn line_height(size: f32) -> f32 {
    size * (TEXT_ABOVE + TEXT_BELOW)
}

fn message_height(size: f32, lines: usize) -> f32 {
    line_height(size) + lines.saturating_sub(1) as f32 * size * MESSAGE_LINE_STEP
}

/// 큰 문구를 줄로 나눈다. 글자가 `MESSAGE_SPLIT_CHARS`보다 많으면 두 줄로:
/// "!"·"?"·"." 뒤 띄어쓰기가 있으면 거기서, 없으면 가운데에 가장 가까운 띄어쓰기에서 (BUG-031).
fn message_lines(message: &'static str) -> Vec<&'static str> {
    if message.chars().count() <= MESSAGE_SPLIT_CHARS {
        return vec![message];
    }
    let half = message.chars().count() as f32 / 2.0;
    let spaces = message.char_indices().filter(|(_, c)| *c == ' ').map(|(i, _)| i);
    let after_mark = spaces.clone().find(|i| message[..*i].ends_with(['!', '?', '.']));
    let middle = spaces.min_by(|a, b| {
        let d = |i: &usize| (message[..*i].chars().count() as f32 - half).abs();
        d(a).total_cmp(&d(b))
    });
    match after_mark.or(middle) {
        Some(i) => vec![message[..i].trim_end(), message[i..].trim_start()],
        None => vec![message],
    }
}

/// 이 글자 수(띄어쓰기 포함)까지는 한 줄 (56 크기로 약 850 폭). 그래도 넘치면 `MESSAGE_MAX_WIDTH`에 맞게 줄인다.
const MESSAGE_SPLIT_CHARS: usize = 18;

/// 큰 글 한 덩이: 바라는 위 끝, 높이, 폭 (화면 가운데, 배율 1)
#[derive(Clone, Copy, Debug)]
struct BigBlock {
    want_top: f32,
    height: f32,
    width: f32,
}

/// 큰 글 덩이들의 위 끝과 함께 쓸 배율. 위에서부터 순서대로, `top_min`(정보판 아래) 아래에, 서로 겹치지 않게.
/// `keep_clear`(E 표시)와 겹치면 그 위 칸에 줄여 넣고, 그래도 안 들어가면 그 아래로 보낸다.
fn stack_big_texts(blocks: &[BigBlock], top_min: f32, keep_clear: Option<Rect>) -> (Vec<f32>, f32) {
    let usual = place_in_band(blocks, top_min, STACK_FLOOR);
    let Some(clear) = keep_clear else { return usual };
    if !hits(blocks, &usual, clear) {
        return usual;
    }
    let above = clear.y - MESSAGE_GAP;
    let (tops, scale) = place_in_band(blocks, top_min, above);
    let fits = blocks.last().zip(tops.last()).is_none_or(|(b, t)| t + b.height * scale <= above + 0.01);
    if fits && !hits(blocks, &(tops.clone(), scale), clear) {
        return (tops, scale);
    }
    place_in_band(blocks, top_min.max(clear.bottom() + MESSAGE_GAP), STACK_FLOOR_BELOW_TAG)
}

/// `top`~`bottom` 칸에 덩이들을 쌓는다. 모자라면 `STACK_MIN_SCALE`까지 줄이고, 그래도 넘치면 아래로 넘친다.
fn place_in_band(blocks: &[BigBlock], top: f32, bottom: f32) -> (Vec<f32>, f32) {
    let gaps = STACK_GAP * blocks.len().saturating_sub(1) as f32;
    let total: f32 = blocks.iter().map(|b| b.height).sum();
    let scale = ((bottom - top - gaps) / total.max(1.0)).clamp(STACK_MIN_SCALE, 1.0);
    let mut tops = Vec::with_capacity(blocks.len());
    // 1) 바라는 자리, 정보판 아래, 앞 덩이 아래
    let mut y = top;
    for b in blocks {
        let t = b.want_top.max(y);
        tops.push(t);
        y = t + b.height * scale + STACK_GAP;
    }
    // 2) 아래 끝을 넘으면 위로 당긴다
    let mut limit = bottom;
    for (t, b) in tops.iter_mut().zip(blocks).rev() {
        *t = t.min(limit - b.height * scale);
        limit = *t - STACK_GAP;
    }
    // 3) 그래도 정보판 위·앞 덩이와 겹치면 아래로 (자리가 정말 모자랄 때만 아래 끝을 넘는다)
    let mut y = top;
    for (t, b) in tops.iter_mut().zip(blocks) {
        *t = t.max(y);
        y = *t + b.height * scale + STACK_GAP;
    }
    (tops, scale)
}

fn block_rect(b: &BigBlock, top: f32, scale: f32) -> Rect {
    let w = b.width * scale;
    Rect::new(VIRTUAL_WIDTH / 2.0 - w / 2.0, top, w, b.height * scale)
}

fn hits(blocks: &[BigBlock], placed: &(Vec<f32>, f32), clear: Rect) -> bool {
    blocks.iter().zip(&placed.0).any(|(b, t)| block_rect(b, *t, placed.1).overlaps(&clear))
}

/// `draw_bubble`이 차지하는 네모 (`x`는 화면 좌표, 가장자리에서 당겨지기 전).
pub fn bubble_rect(text: &TextPainter, message: &str, x: f32, bottom_y: f32) -> Rect {
    let w = text.width(message, BUBBLE_TEXT) + BUBBLE_PAD * 2.0;
    Rect::new(x - w / 2.0, bottom_y - BUBBLE_TAIL - BUBBLE_HEIGHT, w, BUBBLE_TAIL + BUBBLE_HEIGHT)
}

/// 말풍선 하나. 꼬리 끝이 (`x`, `bottom_y`)를 가리키고, 몸은 화면 안으로 당겨진다. 맵 좌표로 그린다.
pub fn draw_bubble(text: &TextPainter, message: &str, x: f32, bottom_y: f32, camera_left: f32, alpha: f32) {
    let w = text.width(message, BUBBLE_TEXT) + BUBBLE_PAD * 2.0;
    let center = x.clamp(camera_left + BUBBLE_MARGIN + w / 2.0, camera_left + VIRTUAL_WIDTH - BUBBLE_MARGIN - w / 2.0);
    let (top, color) = (bottom_y - BUBBLE_TAIL - BUBBLE_HEIGHT, Color { a: BUBBLE.a * alpha, ..BUBBLE });
    draw_pill(center - w / 2.0, top, w, BUBBLE_HEIGHT, color);
    let tail_x = x.clamp(center - w / 2.0 + BUBBLE_PAD, center + w / 2.0 - BUBBLE_PAD);
    let base_y = top + BUBBLE_HEIGHT;
    draw_triangle(vec2(tail_x - BUBBLE_TAIL, base_y), vec2(tail_x + BUBBLE_TAIL, base_y), vec2(tail_x, bottom_y), color);
    text.centered(message, center, top + BUBBLE_HEIGHT - 11.0, BUBBLE_TEXT, Color { a: alpha, ..WHITE });
}

/// 독약 포션 구름: 동글동글 초록 구름이 주인공에서 `POISON_RANGE`까지 퍼졌다가 옅어진다.
fn draw_poison_cloud(burst: &Burst) {
    let t = (burst.age / POISON_CLOUD_SECONDS).clamp(0.0, 1.0);
    let spread = POISON_RANGE * (1.0 - (1.0 - t).powi(3));
    let fade = 1.0 - t * t;
    draw_circle(burst.at.x, burst.at.y, spread, Color { a: 0.12 * fade, ..POISON_CLOUD });
    for i in 0..14 {
        let a = i as f32 / 14.0 * TAU + t;
        let ring = if i % 2 == 0 { 1.0 } else { 0.6 };
        let p = burst.at + vec2(a.cos(), a.sin() * 0.6) * spread * ring;
        draw_circle(p.x, p.y, 16.0 + 14.0 * t, Color { a: POISON_CLOUD.a * fade, ..POISON_CLOUD });
    }
}

/// 체력 포션 하트: 주인공에서 하트 다섯 개가 퐁퐁 올라간다.
fn draw_potion_hearts(burst: &Burst) {
    let t = (burst.age / HEARTS_SECONDS).clamp(0.0, 1.0);
    for i in 0..5 {
        let dx = (i as f32 - 2.0) * 18.0 + (t * 8.0 + i as f32).sin() * 6.0;
        let p = burst.at + vec2(dx, -20.0 - 70.0 * t - (i % 2) as f32 * 14.0);
        super::hud::draw_heart(p, 20.0, Color { a: 1.0 - t, ..POTION_HEART });
        draw_star(p + vec2(10.0, -8.0), 5.0 * (1.0 - t), t * 4.0, Color { a: 1.0 - t, ..STAR });
    }
}

/// 폭발 시민이 공격에 쓰러질 때: 작은 연기가 위로 흩어진다.
fn draw_smoke(burst: &Burst) {
    let t = (burst.age / SMOKE_SECONDS).clamp(0.0, 1.0);
    for i in 0..5 {
        let a = i as f32 / 5.0 * TAU;
        let p = burst.at + vec2(a.cos() * 22.0 * t, a.sin() * 12.0 * t - 26.0 * t);
        draw_circle(p.x, p.y, 13.0 * (1.0 - t * 0.4), Color { a: SMOKE.a * (1.0 - t), ..SMOKE });
    }
}

/// 총: 앞쪽으로 빛줄기가 쭉 나갔다가 사라진다. 닿는 거리는 logic의 공격 네모를 그대로 쓴다.
/// 빛줄기가 시작하는 x와 끝나는 x. 벽에 바로 붙으면 둘이 같아서 줄은 없고 벽에 별만 남는다.
fn gun_light_ends(player: Rect, facing: Facing, attack_reach: f32) -> (f32, f32) {
    let reach = attack_box_with_range(player, facing, attack_reach);
    if facing == Facing::Right {
        (reach.x, reach.x + reach.w)
    } else {
        (reach.x + reach.w, reach.x)
    }
}

/// 강화한 총 빛줄기가 화면 끝(카메라 왼쪽 끝 ~ +화면 폭)을 넘지 않게 자른다 (US-129·130).
fn clip_to_screen(from: f32, to: f32, camera_left: f32) -> (f32, f32) {
    (from.clamp(camera_left, camera_left + VIRTUAL_WIDTH), to.clamp(camera_left, camera_left + VIRTUAL_WIDTH))
}

fn draw_gun_light(player: Rect, facing: Facing, t: f32, attack_reach: f32, camera_left: f32) {
    let (from, to) = gun_light_ends(player, facing, attack_reach);
    let (from, to) = clip_to_screen(from, to, camera_left);
    let y = player.center().y;
    let tip = lerp(from, to, (t * 2.0).min(1.0));
    let fade = 1.0 - t;
    draw_line(from, y, tip, y, GUN_LIGHT_WIDTH * fade + 2.0, Color { a: GUN_LIGHT.a * fade, ..GUN_LIGHT });
    draw_star(vec2(tip, y), 12.0, t * 6.0, Color { a: fade, ..STAR });
}

/// 플레이어 앞에서 주먹이나 칼·도끼가 휙. `t`: 0 시작 ~ 1 끝. 닿는 거리는 logic의 공격 네모를 그대로 쓴다.
fn draw_swing(player: Rect, facing: Facing, t: f32, weapon: Weapon, art: &M6Art, weapon_alpha: f32) {
    let side = if facing == Facing::Right { 1.0 } else { -1.0 };
    let shoulder = player.center();
    let length = player.w / 2.0 + attack_box(player, facing).w * 0.8;
    let point = |u: f32| {
        let a = lerp(SWING_START_ANGLE, SWING_END_ANGLE, u);
        shoulder + vec2(side * a.cos(), a.sin()) * length
    };
    let fade = 1.0 - t * t;
    for i in 0..SWING_TRAIL_STEPS {
        let (u0, u1) = (t * i as f32 / SWING_TRAIL_STEPS as f32, t * (i + 1) as f32 / SWING_TRAIL_STEPS as f32);
        let (a, b) = (point(u0), point(u1));
        let strength = (i + 1) as f32 / SWING_TRAIL_STEPS as f32;
        draw_line(a.x, a.y, b.x, b.y, 4.0 + 8.0 * strength, Color { a: TRAIL.a * strength * fade, ..TRAIL });
    }
    let fist = point(t);
    if let Some(texture) = art.weapon(weapon) {
        let size = fit_size(texture, SWING_WEAPON_SIZE);
        let angle = lerp(SWING_START_ANGLE, SWING_END_ANGLE, t) + WEAPON_ART_ANGLE;
        draw_texture_ex(
            texture,
            fist.x - size.x / 2.0,
            fist.y - size.y / 2.0,
            Color { a: fade * weapon_alpha, ..WHITE },
            DrawTextureParams { dest_size: Some(size), rotation: angle * side, flip_x: flip_weapon(weapon, facing), ..Default::default() },
        );
        return;
    }
    draw_circle(fist.x, fist.y, 13.0, Color { a: fade, ..FIST_LINE });
    draw_circle(fist.x, fist.y, 10.5, Color { a: fade, ..FIST });
}

/// 화살·총알이 나갈 때·튕길 때: 빛이 퍼지며 사라진다.
fn draw_spark(burst: &Burst) {
    let t = burst.age / SPARK_SECONDS;
    draw_circle(burst.at.x, burst.at.y, 5.0 + 10.0 * t, Color { a: SPARK.a * (1.0 - t), ..SPARK });
    draw_star(burst.at, 9.0 * (1.0 - t) + 2.0, t * 3.0, Color { a: 1.0 - t, ..STAR });
}

/// 도깨비 방망이 휘두르기: 내리친 자리에서 동그란 바람 고리 둘이 커지며 옅어진다. 피도 번쩍임도 없다.
fn draw_club_swing(burst: &Burst) {
    let t = (burst.age / CLUB_SWING_SECONDS).clamp(0.0, 1.0);
    let fade = 1.0 - t;
    for (i, ring) in [0.0_f32, 0.35].into_iter().enumerate() {
        let grow = (t - ring).max(0.0);
        draw_circle_lines(burst.at.x, burst.at.y, 10.0 + 44.0 * grow, 4.0 - i as f32, Color { a: SPARK.a * fade, ..SPARK });
    }
}

/// 스켈레톤 손: 몸에서 플레이어 쪽으로 쑥 나가고, 닿으면 별이 튄다. 손가락 세 개 달린 뼈 손.
fn draw_hand(burst: &Burst, target: Vec2) {
    let t = burst.age / HAND_SECONDS;
    let fade = 1.0 - t * t;
    let p = burst.at.lerp(target, (t / HAND_REACH_SHARE).min(1.0));
    let forward = (target - burst.at).normalize_or_zero();
    for finger in [-0.6_f32, 0.0, 0.6] {
        let tip = p + Vec2::from_angle(finger).rotate(forward) * 15.0;
        draw_line(p.x, p.y, tip.x, tip.y, 5.0, Color { a: fade, ..FIST_LINE });
        draw_line(p.x, p.y, tip.x, tip.y, 3.0, Color { a: fade, ..BONE });
    }
    draw_circle(p.x, p.y, 9.0, Color { a: fade, ..FIST_LINE });
    draw_circle(p.x, p.y, 7.0, Color { a: fade, ..BONE });
    if t >= HAND_REACH_SHARE {
        for i in 0..5 {
            let a = i as f32 / 5.0 * TAU + 0.4;
            draw_star(p + vec2(a.cos(), a.sin()) * 34.0 * t, 8.0, t * 4.0 + i as f32, Color { a: fade, ..STAR });
        }
    }
}

/// "레벨 업!": 큰 글자 둘레로 별이 돌고, 끝날 때쯤 흐려진다. `t`: 0 시작 ~ 1 끝. `top`·`scale`은 쌓은 자리 (BUG-031).
fn draw_level_up(text: &TextPainter, t: f32, top: f32, scale: f32) {
    let fade = ((1.0 - t) * 3.0).min(1.0);
    let size = LEVEL_UP_SIZE * scale;
    let baseline = top + size * TEXT_ABOVE;
    let center = vec2(VIRTUAL_WIDTH / 2.0, baseline - size / 3.0);
    let open = (t * 4.0).min(1.0);
    for i in 0..12 {
        let a = i as f32 / 12.0 * TAU + t * 2.0;
        let p = center + vec2(a.cos(), a.sin()) * LEVEL_UP_RING * size * open;
        draw_star(p, 13.0 * scale, t * 6.0 + i as f32, Color { a: fade, ..STAR });
    }
    text.centered("레벨 업!", VIRTUAL_WIDTH / 2.0, baseline, size, Color { a: fade, ..LEVEL_UP_TEXT });
}

/// 쓰러진 몬스터 위 "쓰러졌어요" 글 크기와 처음 자리 (몬스터 가운데에서 위로), 떠오르는 높이
const DEFEATED_SIZE: f32 = 30.0;
const DEFEATED_ABOVE: f32 = 40.0;
const DEFEATED_RISE: f32 = 36.0;

/// "쓰러졌어요" 바닥선: 처음 자리에서 시간이 갈수록 위로 떠오른다.
fn defeated_baseline(y: f32, age: f32) -> f32 {
    y - DEFEATED_ABOVE - DEFEATED_RISE * (age / BURST_SECONDS).clamp(0.0, 1.0)
}

/// "쓰러졌어요"가 떠오르며 지나가는 칸 전체 (화면 좌표, 처음 자리부터 끝 자리까지). 이 칸이 정보판·큰 글과 겹치면 글을 뺀다 (BUG-032).
/// 처음부터 끝까지 한 칸으로 보아서, 떠오르다 중간에 사라지지 않고 아예 안 나온다.
fn defeated_words_rect(text: &TextPainter, screen_x: f32, y: f32) -> Rect {
    words_span(screen_x, y, text.width("쓰러졌어요", DEFEATED_SIZE))
}

/// "도깨비가 쓰러졌어요"가 떠오르며 지나가는 칸 전체 (`defeated_words_rect`와 같은 방식).
fn dokkaebi_words_rect(text: &TextPainter, screen_x: f32, y: f32) -> Rect {
    words_span(screen_x, y, text.width(DOKKAEBI_DEFEATED_TEXT, DEFEATED_SIZE))
}

fn words_span(screen_x: f32, y: f32, width: f32) -> Rect {
    let top = defeated_baseline(y, BURST_SECONDS) - DEFEATED_SIZE * TEXT_ABOVE;
    let bottom = defeated_baseline(y, 0.0) + DEFEATED_SIZE * TEXT_BELOW;
    Rect::new(screen_x - width / 2.0, top, width, bottom - top)
}

/// 별이 퍼지는 효과. `words`가 false면 "쓰러졌어요"·"펑!" 글은 빼고 별만.
fn draw_burst(text: &TextPainter, burst: &Burst, words: bool) {
    let t = (burst.age / BURST_SECONDS).clamp(0.0, 1.0);
    let fade = 1.0 - t;
    let spread = 10.0 + 46.0 * (1.0 - fade * fade);
    if burst.kind == BurstKind::Popped {
        for i in 0..6 {
            let a = i as f32 / 6.0 * TAU;
            let p = burst.at + vec2(a.cos(), a.sin()) * spread * 0.7;
            draw_circle(p.x, p.y, 20.0 * (1.0 - t * 0.5), Color { a: PUFF.a * fade, ..PUFF });
        }
    }
    for i in 0..8 {
        let a = i as f32 / 8.0 * TAU + 0.3;
        let p = burst.at + vec2(a.cos(), a.sin()) * spread;
        draw_star(p, 9.0 * fade + 3.0, t * 5.0 + i as f32, Color { a: fade, ..STAR });
    }
    if !words {
        return;
    }
    let rise = DEFEATED_RISE * t;
    match burst.kind {
        BurstKind::Defeated => text.centered("쓰러졌어요", burst.at.x, defeated_baseline(burst.at.y, burst.age), DEFEATED_SIZE, Color { a: fade, ..WHITE }),
        BurstKind::DokkaebiDefeated => text.centered(DOKKAEBI_DEFEATED_TEXT, burst.at.x, defeated_baseline(burst.at.y, burst.age), DEFEATED_SIZE, Color { a: fade, ..WHITE }),
        BurstKind::Popped => text.centered(CITIZEN_POP_TEXT, burst.at.x, burst.at.y - 30.0 - rise, 48.0, Color { a: fade, ..POP_TEXT }),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{ENDER_FRUIT_EATEN_IN_MONSTER_WORLD_TEXT, ENDER_FRUIT_EATEN_TEXT, MONSTER_WORLD_ALL_DEFEATED_TEXT, MONSTER_WORLD_ARRIVED_TEXT};
    use crate::logic::monster_world::MonsterPlace;
    use crate::logic::gathering::Material;

    #[test]
    fn coming_back_shows_two_messages_one_after_the_other() {
        let at = vec2(300.0, 400.0);
        let event = MonsterWorldEvent::Returned { at };
        let mut e = Effects::new();
        e.on_combat(CombatEvent::DokkaebiAppeared { at: vec2(20_400.0, 400.0) });
        e.on_monster_world(event, false);
        assert!(e.bursts.is_empty() && e.dokkaebi_call.is_none(), "몬스터 세계의 효과는 따라오지 않는다");
        assert_eq!(e.white.alpha(), 1.0);
        assert!(e.world_words_up());
        let mut seen: Vec<(&str, u32)> = Vec::new();
        for _ in 0..600 {
            if let Some(m) = e.message() {
                match seen.last_mut().filter(|(last, _)| *last == m) {
                    Some((_, frames)) => *frames += 1,
                    None => seen.push((m, 1)),
                }
            }
            e.update(1.0 / 60.0);
        }
        assert_eq!(seen.iter().map(|s| s.0).collect::<Vec<_>>(), event.texts(), "꼬끼오가 먼저, 하나씩");
        assert!(!e.world_words_up(), "글이 끝나면 머리 위 표시가 돌아온다");
        assert!(seen.iter().all(|s| s.1 >= 180), "하나에 3초 넘게: {seen:?}");

        let mut cleared = Effects::new();
        cleared.on_monster_world(event, true);
        assert_eq!(cleared.message(), None, "7일째 아침은 클리어 화면이 말한다");
        assert_eq!(cleared.white.alpha(), 1.0);
    }

    #[test]
    fn losing_the_car_is_told_after_the_coming_back_words() {
        let event = MonsterWorldEvent::Returned { at: vec2(300.0, 400.0) };
        let mut e = Effects::new();
        e.show_message(MONSTER_WORLD_ARRIVED_TEXT);
        e.update(1.0 / 60.0);
        e.on_item_event(ItemEvent::CarOff);
        e.on_monster_world(event, false);
        let mut seen: Vec<&str> = Vec::new();
        for _ in 0..600 {
            seen.extend(e.message());
            e.update(1.0 / 60.0);
        }
        seen.dedup();
        assert_eq!(seen, [event.texts(), &[CAR_OFF_TEXT]].concat());
    }

    #[test]
    fn new_antenna_words_come_once_after_the_other_morning_words() {
        // 몬스터 세계에서 돌아온 아침: 꼬끼오, 돌아왔어요, 새 안테나 차례로 (main은 안테나 글을 먼저 받는다)
        let event = MonsterWorldEvent::Returned { at: vec2(300.0, 400.0) };
        let mut e = Effects::new();
        e.show_message(MONSTER_WORLD_ARRIVED_TEXT);
        e.update(1.0 / 60.0);
        e.on_new_antenna();
        e.on_monster_world(event, false);
        let seen: Vec<&str> = messages_until_quiet(&mut e).into_iter().map(|m| m.0).collect();
        assert_eq!(seen, [event.texts(), &[ANTENNA_NEW_TEXT]].concat());
        // 원래 맵에서 맞은 아침: 바로 나오고, 떠 있던 글이 있으면 끝난 뒤에 나온다
        let mut e = Effects::new();
        e.on_new_antenna();
        e.update(1.0 / 60.0);
        assert_eq!(e.message(), Some(ANTENNA_NEW_TEXT));
        let mut e = Effects::new();
        e.show_message(CAR_OFF_TEXT);
        e.on_new_antenna();
        assert_eq!(messages_until_quiet(&mut e), vec![(CAR_OFF_TEXT, false), (ANTENNA_NEW_TEXT, true)]);
    }

    /// 글이 모두 끝날 때까지 본 글들. 큰 글마다 위쪽 글인지도.
    fn messages_until_quiet(e: &mut Effects) -> Vec<(&'static str, bool)> {
        let mut seen = Vec::new();
        for _ in 0..1800 {
            seen.extend(e.message().map(|m| (m, e.world_words_up())));
            e.update(1.0 / 60.0);
        }
        seen.dedup();
        seen
    }

    #[test]
    fn the_last_cube_tells_the_prize_at_once_and_the_count_last_bug_054() {
        let at = vec2(21_000.0, 400.0);
        let mut e = Effects::new();
        for event in [MonsterWorldEvent::CubeUsed { at, caught: 12 }, MonsterWorldEvent::DokkaebiCaught { at }, MonsterWorldEvent::AllDefeated { at }, MonsterWorldEvent::ReturnGateOpened { at }] {
            e.on_monster_world(event, false);
        }
        assert_eq!(e.cube.catching(), 1);
        assert_eq!(e.message(), Some(MONSTER_WORLD_ALL_DEFEATED_TEXT), "광석이 떨어지기 시작할 때");
        let want = [MONSTER_WORLD_ALL_DEFEATED_TEXT, DIA_RARELITE_ARMOR_GOT_TEXT, RETURN_GATE_OPENED_TEXT, "도깨비 12마리를 잡았어요!"];
        assert_eq!(messages_until_quiet(&mut e), want.map(|m| (m, true)), "하나도 안 빠지고 차례로, 모두 위쪽");
    }

    #[test]
    fn hitting_the_last_one_tells_the_prize_at_once_whatever_was_waiting_bug_054() {
        let at = vec2(21_000.0, 400.0);
        let mut e = Effects::new();
        e.on_monster_world(MonsterWorldEvent::CubeMined { at }, false);
        e.on_monster_world(MonsterWorldEvent::PlaceEntered { place: MonsterPlace::Volcano, at }, false);
        e.update(0.5);
        e.on_monster_world(MonsterWorldEvent::AllDefeated { at }, false);
        e.on_monster_world(MonsterWorldEvent::ReturnGateOpened { at }, false);
        let seen: Vec<&str> = messages_until_quiet(&mut e).into_iter().map(|(m, _)| m).collect();
        let prize = [MONSTER_WORLD_ALL_DEFEATED_TEXT, DIA_RARELITE_ARMOR_GOT_TEXT, RETURN_GATE_OPENED_TEXT];
        assert_eq!(seen, [&prize[..], &["도깨비 골 큐브를 캤어요!", "도깨비 화산에 왔어요!"]].concat());
    }

    #[test]
    fn why_words_go_high_at_once_and_pressing_again_does_not_pile_up_bug_053() {
        let at = vec2(21_000.0, 400.0);
        let mut e = Effects::new();
        e.on_monster_world(MonsterWorldEvent::AllDefeated { at }, false);
        for _ in 0..5 {
            e.show_high_now(&["가까이에 도깨비가 없어요"]);
            assert!(e.message() == Some("가까이에 도깨비가 없어요") && e.world_words_up());
            e.update(0.2);
        }
        let seen: Vec<&str> = messages_until_quiet(&mut e).into_iter().map(|(m, _)| m).collect();
        assert_eq!(seen, ["가까이에 도깨비가 없어요", MONSTER_WORLD_ALL_DEFEATED_TEXT, DIA_RARELITE_ARMOR_GOT_TEXT], "상 글은 안 사라진다");
    }

    #[test]
    fn the_prize_words_wait_until_the_slam_words_are_gone_bug_055() {
        let at = vec2(21_000.0, 400.0);
        let mut e = Effects::new();
        e.on_item_event(ItemEvent::Slammed { power: SlamPower::EnderFruit, at, monsters: 1, diamonds: 1 });
        e.on_monster_world(MonsterWorldEvent::AllDefeated { at }, false);
        for _ in 0..600 {
            assert!(e.slam_lines().is_none() || !e.world_words_up(), "둘이 함께 뜨지 않는다");
            assert!(e.slam_lines().is_none() || e.head_tag_rests(true) && !e.head_tag_rests(false), "몬스터 세계에서만 쿵 글 동안 표시가 쉰다");
            if e.slam_lines().is_none() {
                break;
            }
            e.update(1.0 / 60.0);
        }
        let want = [MONSTER_WORLD_ALL_DEFEATED_TEXT, DIA_RARELITE_ARMOR_GOT_TEXT];
        assert_eq!(messages_until_quiet(&mut e), want.map(|m| (m, true)), "그 뒤에 다 보인다");
    }

    #[test]
    fn clearing_takes_away_the_coming_home_words_bug_056() {
        let at = vec2(300.0, 400.0);
        let mut e = Effects::new();
        e.on_monster_world(MonsterWorldEvent::LeftOresPutInBag { count: 21 }, false);
        e.on_monster_world(MonsterWorldEvent::LeftByGate { at }, false);
        e.update(1.0);
        assert!(e.message().is_some());
        e.on_cleared();
        assert_eq!(messages_until_quiet(&mut e), []);
    }

    #[test]
    fn dokkaebi_club_turns_monsters_into_flying_coins() {
        let at = vec2(300.0, 400.0);
        let turned = CombatEvent::MonsterTurnedIntoCoins { at, count: 10 };
        for defeated in [CombatEvent::ZombieDefeated { at }, CombatEvent::SkeletonDefeated { at }, CombatEvent::DokkaebiDefeated { at }] {
            for events in [[defeated, turned], [turned, defeated]] {
                let mut e = Effects::new();
                e.start_swing(Weapon::DokkaebiClub);
                assert!(e.swinging_blade(), "휘두르는 동안 손의 방망이는 안 그린다");
                events.into_iter().for_each(|event| e.on_combat(event));
                let (flying, words) = e.pops.turned();
                assert!(flying > 1 && words == [10]);
                assert!(e.bursts.iter().all(|b| b.kind == BurstKind::Smoke || !b.words), "쓰러졌어요 글 대신 동전");
                assert!(e.pops.drops().is_empty(), "땅에 떨어진 코인 그림은 따로 없다");
            }
        }
        let mut e = Effects::new();
        e.on_combat(CombatEvent::ZombieDefeated { at });
        assert!(e.bursts[0].words, "다른 무기는 전처럼 글이 나온다");
    }

    #[test]
    fn stepping_on_the_hot_bridge_is_told_right_away() {
        let at = vec2(26_600.0, 400.0);
        let mut e = Effects::new();
        e.on_monster_world(MonsterWorldEvent::PlaceEntered { place: MonsterPlace::Sea, at }, false);
        e.update(1.5);
        e.on_monster_world(MonsterWorldEvent::HotBridge { at }, false);
        assert_eq!(messages_until_quiet(&mut e), [(HOT_SEA_TEXT, true)]);
    }

    #[test]
    fn only_the_newest_waiting_place_name_is_told() {
        let at = vec2(21_900.0, 400.0);
        let mut e = Effects::new();
        e.on_monster_world(MonsterWorldEvent::Arrived { at }, false);
        for place in [MonsterPlace::Mountain, MonsterPlace::Volcano] {
            e.on_monster_world(MonsterWorldEvent::PlaceEntered { place, at }, false);
        }
        assert_eq!(messages_until_quiet(&mut e), [(MONSTER_WORLD_ARRIVED_TEXT, true), ("도깨비 화산에 왔어요!", true)]);
    }

    #[test]
    fn the_return_gate_is_seen_at_once_when_coming_back_the_same_night() {
        let rect = Rect::new(20_600.0, 294.0, crate::config::GATE_WIDTH, crate::config::GATE_HEIGHT);
        let at = rect.center();
        let mut e = Effects::new();
        e.on_gate_opened(vec2(1000.0, 360.0));
        e.update(1.0);
        e.on_monster_world(MonsterWorldEvent::Arrived { at }, false);
        e.on_monster_world(MonsterWorldEvent::ReturnGateOpened { at }, false);
        assert_eq!(e.return_gate.shown(Some(rect)), Some((rect, 0.0)), "처음에는 서서히 나타난다");
        e.on_monster_world(MonsterWorldEvent::LeftByGate { at: vec2(1000.0, 400.0) }, false);
        assert_eq!(e.gate.shown(Some(rect)).map(|g| g.1), Some(1.0), "저승문은 그대로 보인다");
        e.on_monster_world(MonsterWorldEvent::Arrived { at }, false);
        assert_eq!(e.return_gate.shown(Some(rect)), Some((rect, 1.0)));
    }

    #[test]
    fn mining_a_cube_does_not_swallow_the_prize_words() {
        let at = vec2(21_000.0, 400.0);
        let mut e = Effects::new();
        e.on_monster_world(MonsterWorldEvent::AllDefeated { at }, false);
        e.update(0.5);
        e.on_monster_world(MonsterWorldEvent::CubeMined { at }, false);
        e.on_monster_world(MonsterWorldEvent::OrePicked { what: Material::Gold, at }, false);
        let seen: Vec<&str> = messages_until_quiet(&mut e).into_iter().map(|(m, _)| m).collect();
        assert_eq!(seen, [MONSTER_WORLD_ALL_DEFEATED_TEXT, DIA_RARELITE_ARMOR_GOT_TEXT, "도깨비 골 큐브를 캤어요!"]);
    }

    /// 떠난 곳의 이름, 문, 다리 글은 원래 맵에서 나오지 않는다. 받은 것(갑옷, 광석) 글은 남는다.
    #[test]
    fn words_about_the_left_world_do_not_follow_home() {
        let at = vec2(300.0, 400.0);
        for home in [MonsterWorldEvent::LeftByGate { at }, MonsterWorldEvent::Returned { at }] {
            let mut e = Effects::new();
            // 다리 글이 막 뜬 채로, 상과 문과 곳 글이 기다리는 중에 돌아온다
            for event in [
                MonsterWorldEvent::AllDefeated { at },
                MonsterWorldEvent::ReturnGateOpened { at },
                MonsterWorldEvent::PlaceEntered { place: MonsterPlace::Volcano, at },
                MonsterWorldEvent::CubeMined { at },
                MonsterWorldEvent::CubeUsed { at, caught: 12 },
                MonsterWorldEvent::HotBridge { at },
                MonsterWorldEvent::LeftOresPutInBag { count: 7 },
                home,
            ] {
                e.on_monster_world(event, false);
            }
            let seen: Vec<&str> = messages_until_quiet(&mut e).into_iter().map(|(m, _)| m).collect();
            let kept = [MONSTER_WORLD_ALL_DEFEATED_TEXT, DIA_RARELITE_ARMOR_GOT_TEXT, "남은 광석 7개도 가방에 넣었어요"];
            assert_eq!(seen, [home.texts(), &kept[..]].concat(), "{home:?}");
        }
    }

    #[test]
    fn everything_after_coming_back_stays_high_bug_052() {
        let at = vec2(300.0, 400.0);
        let mut e = Effects::new();
        e.on_item_event(ItemEvent::CarOff);
        e.on_monster_world(MonsterWorldEvent::LeftOresPutInBag { count: 7 }, false);
        e.on_monster_world(MonsterWorldEvent::Returned { at }, false);
        let want: Vec<(&str, bool)> = MonsterWorldEvent::Returned { at }.texts().iter().copied().chain([CAR_OFF_TEXT, "남은 광석 7개도 가방에 넣었어요"]).map(|m| (m, true)).collect();
        assert_eq!(messages_until_quiet(&mut e), want);

        let mut cleared = Effects::new();
        cleared.on_monster_world(MonsterWorldEvent::LeftOresPutInBag { count: 7 }, true);
        cleared.on_monster_world(MonsterWorldEvent::Returned { at }, true);
        assert!(messages_until_quiet(&mut cleared).is_empty(), "클리어 화면을 가리지 않는다");

        let mut usual_morning = Effects::new();
        usual_morning.on_item_event(ItemEvent::CarOff);
        assert_eq!(messages_until_quiet(&mut usual_morning), [(CAR_OFF_TEXT, false)], "보통 아침은 전과 같다");
    }

    #[test]
    fn gate_words_go_high_and_the_tag_rests_bug_051() {
        let mut e = Effects::new();
        e.on_gate_opened(vec2(1000.0, 360.0));
        assert!(e.world_words_up() && e.message() == Some(GATE_OPENED_TEXT));
        // 두 줄 미션 말풍선 아래에 놓아도 문(위 끝 294)을 가리지 않는다
        let block = BigBlock { want_top: WORLD_WORDS_TOP, height: line_height(MESSAGE_SIZE), width: 500.0 };
        let info = crate::view::mission::says_rect(600.0, 2).bottom() + INFO_GAP;
        let (tops, scale) = stack_big_texts(&[block], info, None);
        assert!(tops[0] >= info && tops[0] + block.height * scale < crate::config::GROUND_Y - crate::config::GATE_HEIGHT, "{tops:?}");
    }

    #[test]
    fn ender_fruit_words_fit_the_place_bug_050() {
        let mut e = Effects::new();
        e.on_item_event(ItemEvent::EnderFruitEaten { at: vec2(300.0, 400.0) });
        assert_eq!(e.message(), Some(ENDER_FRUIT_EATEN_TEXT));
        e.on_item_event(ItemEvent::EnderFruitEaten { at: vec2(crate::config::MONSTER_WORLD_ARRIVAL_X, 400.0) });
        assert_eq!(e.message(), Some(ENDER_FRUIT_EATEN_IN_MONSTER_WORLD_TEXT));
    }

    #[test]
    fn arriving_says_so_and_then_a_dokkaebi_says_hello() {
        let mut e = Effects::new();
        let event = MonsterWorldEvent::Arrived { at: vec2(20_480.0, 400.0) };
        e.on_monster_world(event, false);
        e.on_monster_world(MonsterWorldEvent::PlaceEntered { place: MonsterPlace::Mountain, at: vec2(20_480.0, 400.0) }, false);
        let mut hello_seen = false;
        for _ in 0..600 {
            assert!(e.message().is_none() || e.hello.alpha().is_none(), "큰 글과 말풍선은 같이 안 뜬다");
            hello_seen |= e.hello.alpha().is_some();
            e.update(1.0 / 60.0);
        }
        assert!(hello_seen && e.hello.alpha().is_none());
    }

    #[test]
    fn dokkaebis_falling_together_do_not_pile_up_their_words() {
        let mut e = Effects::new();
        for i in 0..8 {
            e.on_combat(CombatEvent::DokkaebiDefeated { at: vec2(20_100.0 + 61.0 * i as f32, 400.0) });
        }
        let xs: Vec<f32> = e.bursts.iter().filter(|b| b.words).map(|b| b.at.x).collect();
        assert_eq!(e.bursts.len(), 8, "별은 모두 보인다");
        assert!(!xs.is_empty() && xs.windows(2).all(|w| w[1] - w[0] >= DOKKAEBI_WORDS_GAP), "{xs:?}");
    }

    #[test]
    fn practice_monster_events_show_gentle_effects_and_end() {
        let at = vec2(300.0, 400.0);
        let mut effects = Effects::new();
        effects.on_practice_event(PracticeEvent::Appeared { at });
        effects.on_practice_event(PracticeEvent::Hit { at, hp_left: 1 });
        effects.on_practice_event(PracticeEvent::Defeated { at });
        effects.on_practice_event(PracticeEvent::Vanished { at });
        let kinds: Vec<BurstKind> = effects.bursts.iter().map(|b| b.kind).collect();
        assert!(kinds == vec![BurstKind::Smoke, BurstKind::Spark, BurstKind::Defeated, BurstKind::Smoke]);
        for _ in 0..300 {
            effects.update(1.0 / 60.0);
        }
        assert!(effects.bursts.is_empty(), "5초 안에 모두 사라진다");
    }

    #[test]
    fn potions_show_a_cloud_and_hearts_for_a_moment() {
        let mut effects = Effects::new();
        effects.on_poison_sprayed(vec2(100.0, 300.0));
        effects.on_health_potion(vec2(100.0, 300.0));
        assert_eq!(effects.poison_clouds(), 1);
        assert!(effects.heart_sparkle() > 0.99, "정보판 하트가 반짝인다");
        for _ in 0..120 {
            effects.update(1.0 / 60.0);
        }
        assert_eq!(effects.poison_clouds(), 0, "2초 뒤에는 사라진다");
        assert_eq!(effects.heart_sparkle(), 0.0);
    }

    #[test]
    fn gun_light_stops_at_the_reach_logic_gives() {
        let body = Rect::new(100.0, 300.0, 48.0, 64.0);
        assert_eq!(gun_light_ends(body, Facing::Right, 30.0), (148.0, 178.0));
        assert_eq!(gun_light_ends(body, Facing::Left, 30.0), (100.0, 70.0));
        assert_eq!(gun_light_ends(body, Facing::Right, 0.0), (148.0, 148.0), "벽에 붙으면 길이 0");
        assert_eq!(gun_light_ends(body, Facing::Left, 0.0), (100.0, 100.0));
    }

    #[test]
    fn bursts_and_sparkle_come_from_events_and_go_away() {
        let mut e = Effects::new();
        e.on_combat(CombatEvent::ZombieDefeated { at: Vec2::ZERO });
        e.on_combat(CombatEvent::ZombiePopped { at: Vec2::ZERO });
        e.on_combat(CombatEvent::ZombieHit { at: Vec2::ZERO, hp_left: 1 });
        e.on_combat(CombatEvent::HealthRefilled);
        assert_eq!(e.bursts.len(), 2, "맞기만 한 좀비는 번쩍이기만 한다");
        assert_eq!(e.heart_sparkle(), 1.0);
        e.update(BURST_SECONDS + 0.01);
        assert!(e.bursts.is_empty());
        e.update(HEART_SPARKLE_SECONDS);
        assert_eq!(e.heart_sparkle(), 0.0);
    }

    #[test]
    fn antenna_found_sparkles_then_tells_how_to_use_it_once() {
        let mut e = Effects::new();
        e.on_antenna_found(vec2(300.0, 396.0), crate::config::ANTENNA_HOW_TEXT);
        assert_eq!(e.message(), Some(ANTENNA_FOUND_TEXT));
        assert!(e.bursts.iter().any(|b| b.kind == BurstKind::Found && b.at == vec2(300.0, 396.0)));
        e.update(MESSAGE_SECONDS.max(BURST_SECONDS) + 0.1);
        assert!(e.bursts.is_empty());
        assert_eq!(e.message(), Some(crate::config::ANTENNA_HOW_TEXT), "찾았다는 글이 끝난 뒤 이어서 (US-162)");
        e.update(MONSTER_WORLD_WORDS_SECONDS + 0.1);
        assert!(e.message().is_none(), "한 번만");
    }

    #[test]
    fn gate_opens_with_stars_and_words_and_closes_quietly() {
        let mut e = Effects::new();
        let rect = Rect::new(400.0, 274.0, crate::config::GATE_WIDTH, crate::config::GATE_HEIGHT);
        e.on_gate_opened(rect.center());
        assert_eq!(e.message(), Some(GATE_OPENED_TEXT));
        assert!(e.bursts.iter().any(|b| b.kind == BurstKind::Found && b.at == rect.center()));
        e.update(MESSAGE_SECONDS.max(BURST_SECONDS) + 0.1);
        assert!(e.bursts.is_empty() && e.message().is_none());
        assert_eq!(e.gate.shown(Some(rect)), Some((rect, 1.0)), "문은 다 나타나서 그대로 있다");
        e.gate.on_closed(rect.center());
        e.update(0.1);
        assert!(e.gate.shown(None).is_some_and(|(_, alpha)| alpha > 0.5 && alpha < 1.0), "서서히 사라진다");
        assert!(e.message().is_none() && e.bursts.is_empty());
    }

    #[test]
    fn dokkaebi_events_show_hello_club_swing_and_defeated_words_then_go_away() {
        let mut e = Effects::new();
        e.on_combat(CombatEvent::DokkaebiAppeared { at: vec2(400.0, 300.0) });
        assert_eq!(e.dokkaebi_call, Some((400.0, 0.0)), "첫 인사 말풍선");
        assert_eq!(e.zombie_call, None, "좀비 말풍선과 따로");
        e.on_combat(CombatEvent::DokkaebiClubStruck { at: vec2(450.0, 300.0), hit_player: false });
        assert!(e.bursts.iter().any(|b| b.kind == BurstKind::ClubSwing));
        assert!(!e.bursts.iter().any(|b| b.kind == BurstKind::Spark), "안 맞았으면 번쩍임 없이 휘두르기만");
        e.on_combat(CombatEvent::DokkaebiClubStruck { at: vec2(450.0, 300.0), hit_player: true });
        assert!(e.bursts.iter().any(|b| b.kind == BurstKind::Spark), "맞았으면 작은 번쩍");
        e.on_combat(CombatEvent::DokkaebiHit { at: vec2(400.0, 300.0), hp_left: 1 });
        e.on_combat(CombatEvent::DokkaebiDefeated { at: vec2(400.0, 300.0) });
        assert!(e.bursts.iter().any(|b| b.kind == BurstKind::DokkaebiDefeated), "쓰러짐 효과");
        e.update(DOKKAEBI_CALL_SECONDS.max(BURST_SECONDS) + 0.1);
        assert!(e.bursts.is_empty() && e.dokkaebi_call.is_none(), "시간이 지나면 모두 사라진다");
    }

    #[test]
    fn dokkaebi_coin_pops_where_it_fell_then_goes_away() {
        let mut e = Effects::new();
        let at = vec2(700.0, 404.0);
        e.on_combat(CombatEvent::DokkaebiCoinsDropped { at, count: 1 });
        assert_eq!(e.pops.drops(), vec![(at, 1)], "쓰러진 자리에 코인 하나");
        e.update(BURST_SECONDS + 0.1);
        assert!(e.pops.drops().is_empty(), "잠깐 뒤 사라진다");
    }

    #[test]
    fn defeated_dokkaebi_takes_its_hello_bubble_away() {
        let mut e = Effects::new();
        e.on_combat(CombatEvent::DokkaebiAppeared { at: vec2(400.0, 404.0) });
        e.on_combat(CombatEvent::DokkaebiHit { at: vec2(380.0, 404.0), hp_left: 1 });
        assert!(e.dokkaebi_call.is_some(), "맞기만 하면 말풍선은 그대로");
        // 말하는 동안 조금 걸어온 뒤 쓰러진다 (BUG-044)
        e.on_combat(CombatEvent::DokkaebiDefeated { at: vec2(330.0, 404.0) });
        assert_eq!(e.dokkaebi_call, None, "\"도깨비가 쓰러졌어요\"를 가리지 않는다");
    }

    #[test]
    fn hello_bubble_stays_when_a_far_dokkaebi_falls() {
        let mut e = Effects::new();
        e.on_combat(CombatEvent::DokkaebiAppeared { at: vec2(400.0, 404.0) });
        e.on_combat(CombatEvent::DokkaebiDefeated { at: vec2(900.0, 404.0) });
        assert!(e.dokkaebi_call.is_some(), "멀리 있는 다른 도깨비의 말풍선은 남는다");
    }

    #[test]
    fn hello_bubble_is_above_the_resting_joystick() {
        // BUG-045: 엄지를 대기 전 조이스틱 자리와 겹치지 않는다. 위로는 "얍얍 공격하라" 말풍선과도 안 겹친다.
        let (top, bottom) = (DOKKAEBI_CALL_Y - BUBBLE_TAIL - BUBBLE_HEIGHT, DOKKAEBI_CALL_Y);
        let joystick_top = crate::view::touch::JOYSTICK_HINT_CENTER.y - crate::view::touch::JOYSTICK_RADIUS;
        assert!(bottom <= joystick_top, "{bottom} <= {joystick_top}");
        assert!(top >= ZOMBIE_CALL_Y, "{top}");
    }

    #[test]
    fn skeleton_events_show_effects_and_go_away() {
        let mut e = Effects::new();
        e.on_combat(CombatEvent::SkeletonDefeated { at: Vec2::ZERO });
        e.on_combat(CombatEvent::SkeletonHandHit { at: Vec2::ZERO });
        e.on_combat(CombatEvent::ProjectileBounced { at: Vec2::ZERO });
        e.on_combat(CombatEvent::SkeletonHit { at: Vec2::ZERO, hp_left: 2 });
        e.on_combat(CombatEvent::LevelUp { level: 2 });
        assert_eq!(e.bursts.len(), 3);
        e.update(SPARK_SECONDS);
        assert_eq!(e.bursts.len(), 2, "번쩍은 먼저 사라진다");
        e.update(BURST_SECONDS);
        assert!(e.bursts.is_empty());
        assert!(e.level_up_age.is_some());
        e.update(LEVEL_UP_SECONDS);
        assert!(e.level_up_age.is_none());
    }

    #[test]
    fn upgraded_gun_light_stays_on_screen() {
        // 주인공이 화면 가운데(480)에 있고 몸 폭 48, 앞쪽 480까지 닿는 가장 긴 빛줄기
        let body = Rect::new(456.0, 400.0, 48.0, 64.0);
        let (from, to) = gun_light_ends(body, Facing::Right, crate::config::GUN_REACH_MAX_FROM_FRONT);
        assert!(to <= VIRTUAL_WIDTH, "몸 앞 끝 기준 456이면 화면 끝에서 멈춘다");
        assert_eq!(clip_to_screen(from, to, 0.0), (504.0, VIRTUAL_WIDTH));
        let (from, to) = gun_light_ends(body, Facing::Left, crate::config::GUN_REACH_MAX_FROM_FRONT);
        assert_eq!(clip_to_screen(from, to, 0.0), (456.0, 0.0));
        // 카메라가 맵에서 움직여 왼쪽 끝이 1000일 때도 같다
        assert_eq!(clip_to_screen(1504.0, 1984.0, 1000.0), (1504.0, 1960.0));
    }

    #[test]
    fn weapon_upgrade_shows_big_text_once() {
        let mut e = Effects::new();
        e.on_weapon_event(WeaponEvent::Upgraded { weapon: Weapon::Gun, level: 1 });
        assert_eq!(e.message(), Some("총이 더 멀리 더 세게! Lv2"));
        assert_eq!(e.upgrade.floating(), 1, "+n은 한 번만");
        e.update(crate::config::WEAPON_UPGRADE_SECONDS + 0.1);
        assert_eq!(e.upgrade.floating(), 0);
    }

    #[test]
    fn miss_and_weapon_messages_show_then_go_away() {
        let mut e = Effects::new();
        e.on_miss_found(Vec2::ZERO);
        assert_eq!(e.message.map(|m| m.text), Some(MISS_FOUND_TEXT));
        e.show_message(Weapon::Gun.picked_text());
        assert_eq!(e.message.map(|m| m.text), Some(Weapon::Gun.picked_text()), "새 문구로 바뀐다");
        e.on_citizen_popped(Vec2::ZERO);
        assert_eq!(e.bursts.len(), 2);
        e.update(MESSAGE_SECONDS);
        assert!(e.message.is_none() && e.bursts.is_empty());
    }

    #[test]
    fn only_one_zombie_call_at_a_time() {
        let mut e = Effects::new();
        e.on_combat(CombatEvent::ZombieAppeared { at: vec2(100.0, 0.0) });
        e.update(1.0);
        e.on_combat(CombatEvent::ZombieAppeared { at: vec2(900.0, 0.0) });
        assert_eq!(e.zombie_call, Some((900.0, 0.0)), "새 좀비로 바뀐다");
        e.update(ZOMBIE_CALL_SECONDS);
        assert_eq!(e.zombie_call, None);
    }

    fn message_block(width: f32) -> BigBlock {
        BigBlock { want_top: MESSAGE_Y - MESSAGE_SIZE * TEXT_ABOVE, height: message_height(MESSAGE_SIZE, 1), width }
    }

    fn rects(blocks: &[BigBlock], placed: &(Vec<f32>, f32)) -> Vec<Rect> {
        blocks.iter().zip(&placed.0).map(|(b, t)| block_rect(b, *t, placed.1)).collect()
    }

    /// 정보판이 짧을 때 (재료·물건 줄 없음): 체력·레벨 줄 아래 끝
    const SHORT_INFO: f32 = 122.0 + INFO_GAP;
    /// 정보판이 3줄일 때: 무기가 있고 물건 줄 아래 끝 238 (BUG-031)
    const TALL_INFO: f32 = 238.0 + INFO_GAP;

    #[test]
    fn big_message_moves_above_the_door_e_bug_030() {
        let blocks = [message_block(380.0)];
        let usual = stack_big_texts(&blocks, SHORT_INFO, None);
        assert_eq!(usual, (vec![MESSAGE_Y - MESSAGE_SIZE], 1.0), "아무것도 없으면 늘 자리");
        // 화면 가운데 집 문(위 328) 위의 E 칸: 표시 칸 아래 끝 319, 위 끝 253
        let door_tag = Rect::new(VIRTUAL_WIDTH / 2.0 - 75.0, 253.0, 150.0, 66.0);
        let placed = stack_big_texts(&blocks, SHORT_INFO, Some(door_tag));
        let r = rects(&blocks, &placed)[0];
        assert!(!r.overlaps(&door_tag), "글과 E가 안 겹친다 {r:?}");
        assert!(r.y >= SHORT_INFO && placed.1 == 1.0, "정보판 아래, 줄이지 않는다 {r:?}");
        // 화면 구석의 표시는 피할 필요가 없다
        let far = Rect { x: 10.0, ..door_tag };
        assert_eq!(stack_big_texts(&blocks, SHORT_INFO, Some(far)), usual);
    }

    #[test]
    fn big_texts_stay_below_a_tall_info_panel_and_apart_bug_031() {
        let level_up = BigBlock { want_top: LEVEL_UP_Y - LEVEL_UP_SIZE, height: line_height(LEVEL_UP_SIZE), width: 300.0 };
        let slam = BigBlock { want_top: SLAM_WANT_TOP, height: items::slam_block_height(2), width: 920.0 };
        let message = message_block(700.0);
        let door_tag = Rect::new(VIRTUAL_WIDTH / 2.0 - 75.0, 253.0, 150.0, 66.0);
        let sets: [&[BigBlock]; 5] = [&[level_up], &[slam], &[message], &[slam, message], &[level_up, slam, message]];
        for blocks in sets {
            for clear in [None, Some(door_tag)] {
                let placed = stack_big_texts(blocks, TALL_INFO, clear);
                let rs = rects(blocks, &placed);
                assert!(placed.1 >= STACK_MIN_SCALE && placed.1 <= 1.0);
                for (i, r) in rs.iter().enumerate() {
                    assert!(r.y >= TALL_INFO - 0.01, "정보판 아래 {r:?}");
                    assert!(r.x >= 0.0 && r.right() <= VIRTUAL_WIDTH, "화면 안 {r:?}");
                    assert!(rs[..i].iter().all(|o| !o.overlaps(r)), "알림끼리 안 덮는다 {rs:?}");
                    if blocks.len() < 3 {
                        assert!(r.bottom() <= STACK_FLOOR_BELOW_TAG + 0.01, "{r:?}");
                        if let Some(tag) = clear {
                            assert!(!r.overlaps(&tag), "E 표시를 안 가린다 {r:?}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn long_message_goes_on_two_lines_bug_031() {
        assert_eq!(message_lines(ENDER_FRUIT_EATEN_TEXT), vec!["애서열매를 먹었어요!", "해변 바닷가에서 쿵 해 봐요"]);
        assert_eq!(message_lines(ENDER_FRUIT_ALREADY_EATEN_TEXT), vec![ENDER_FRUIT_ALREADY_EATEN_TEXT]);
        // 아이 결정 2026-11-20: "아쉽다!"가 붙어 22자 → 느낌표 뒤에서 두 줄
        assert_eq!(message_lines(CAR_OFF_TEXT), vec!["아쉽다!", "아침이 와서 자동차에서 내렸어요"]);
        assert_eq!(message_lines("아침이 와서 자동차에서 내렸어요"), vec!["아침이 와서 자동차에서 내렸어요"], "18자 이하는 한 줄");
        assert_eq!(message_lines("가나다라 마바사아 자차카타 파하가나"), vec!["가나다라 마바사아", "자차카타 파하가나"], "가운데 띄어쓰기");
        for text in [ENDER_FRUIT_EATEN_TEXT, CAR_OFF_TEXT, MISS_FOUND_TEXT] {
            assert!(message_lines(text).iter().all(|l| l.chars().count() <= MESSAGE_SPLIT_CHARS), "{text}");
        }
    }

    #[test]
    fn defeated_words_skip_big_texts_and_the_info_panel_bug_032() {
        // 쓰러진 몬스터 위 "쓰러졌어요"가 떠오르는 칸 전체: 처음 자리와 끝 자리를 다 덮는다
        let y = 400.0;
        let span = words_span(480.0, y, 150.0);
        assert!(span.y <= defeated_baseline(y, BURST_SECONDS) - DEFEATED_SIZE && span.bottom() >= defeated_baseline(y, 0.0));
        // 쿵 글 덩이(작은 줄 포함)가 그 자리에 쌓이면 겹친다 → 글을 뺀다
        let blocks = [BigBlock { want_top: SLAM_WANT_TOP, height: items::slam_block_height(3), width: 900.0 }];
        let (tops, scale) = stack_big_texts(&blocks, SHORT_INFO, None);
        let slam = block_rect(&blocks[0], tops[0], scale);
        let low = words_span(480.0, slam.bottom() + 40.0, 150.0);
        assert!(low.overlaps(&slam), "쿵 작은 줄 바로 아래 몬스터의 글은 쿵 글과 겹친다 (그래서 뺀다)");
        let far = words_span(480.0, 440.0 + 200.0, 150.0);
        assert!(!far.overlaps(&slam), "멀리 있으면 그대로 보인다");
        // 정보판 칸과 겹치면 뺀다 (상자 위 높은 몬스터)
        let info = Rect::new(0.0, 0.0, VIRTUAL_WIDTH, SHORT_INFO);
        assert!(words_span(480.0, SHORT_INFO + 50.0, 150.0).overlaps(&info));
    }

    #[test]
    fn slam_and_car_off_at_the_same_time_both_show() {
        let mut e = Effects::new();
        e.on_item_event(ItemEvent::Slammed { power: SlamPower::EnderFruit, at: Vec2::ZERO, monsters: 0, diamonds: 10 });
        e.on_item_event(ItemEvent::CarOff);
        assert!(e.slam_lines().is_some() && e.message() == Some(CAR_OFF_TEXT), "둘 다 떠 있고 따로 쌓인다");
    }

    #[test]
    fn box_zombie_shows_only_smoke_not_the_call() {
        let mut e = Effects::new();
        let at = vec2(300.0, 400.0);
        e.on_combat_near_boxes(CombatEvent::ZombieAppeared { at }, &[at]);
        assert_eq!(e.zombie_call, None, "상자 좀비는 \"얍얍 공격하라\"가 없다");
        assert_eq!(e.bursts.len(), 1, "연기는 난다");
        e.on_combat_near_boxes(CombatEvent::ZombieAppeared { at: vec2(900.0, 400.0) }, &[at]);
        assert_eq!(e.zombie_call, Some((900.0, 0.0)), "밤 좀비는 그대로 말풍선");
    }

    #[test]
    fn cheer_and_smoke_go_away() {
        let mut e = Effects::new();
        e.on_combat(CombatEvent::SkeletonDodged { at: Vec2::ZERO });
        e.on_combat(CombatEvent::CitizenDefeated { at: Vec2::ZERO });
        assert_eq!(e.bursts.len(), 2);
        e.update(CHEER_SECONDS);
        assert!(e.bursts.is_empty());
    }

    #[test]
    fn about_half_of_the_stops_talk_and_it_stays_during_a_stop() {
        let mut e = Effects::new();
        let mut talked = 0;
        for _ in 0..200 {
            e.watch_citizens([true].into_iter());
            e.watch_citizens([false].into_iter());
            let talks = e.citizen_talks(0);
            e.watch_citizens([false].into_iter());
            assert_eq!(e.citizen_talks(0), talks, "멈춘 동안은 그대로다");
            talked += talks as u32;
        }
        assert!((60..=140).contains(&talked), "{talked}");
    }

    #[test]
    fn swing_ends_by_itself() {
        let mut e = Effects::new();
        e.start_swing(Weapon::Sword);
        e.update(SWING_SECONDS / 2.0);
        assert!(e.swing_age.is_some());
        e.update(SWING_SECONDS);
        assert!(e.swing_age.is_none());
    }

    #[test]
    fn slam_shows_shout_lines_and_shakes_for_a_moment() {
        let mut e = Effects::new();
        assert_eq!(e.shake(), Vec2::ZERO);
        e.on_item_event(ItemEvent::Slammed { power: SlamPower::DiamondPickaxe, at: vec2(300.0, 400.0), monsters: 2, diamonds: 1 });
        assert_eq!(e.slam_lines(), Some(&[crate::config::DIAMOND_PICKAXE_SLAM_DIAMONDS_TEXT, DIAMOND_PICKAXE_GONE_TEXT][..]), "곡괭이는 사라졌다고 알려 준다");
        e.update(0.05);
        assert!(e.shake().length() > 0.0, "쿵 하면 화면이 흔들린다");
        e.update(items::SHAKE_SECONDS);
        assert_eq!(e.shake(), Vec2::ZERO, "흔들기는 잠깐");
        assert!(e.slam_lines().is_some(), "글은 조금 더 남는다");
        e.update(items::SLAM_SECONDS);
        assert!(e.slam_lines().is_none());
        e.on_item_event(ItemEvent::Slammed { power: SlamPower::EnderFruit, at: Vec2::ZERO, monsters: 0, diamonds: 10 });
        assert_eq!(e.slam_lines(), Some(&[crate::config::ENDER_FRUIT_SLAM_DIAMONDS_TEXT][..]), "엔더열매 쿵은 다이아몬드 글만");
    }

    #[test]
    fn item_events_show_needles_and_messages() {
        let mut e = Effects::new();
        e.on_item_event(ItemEvent::SyringeGunFired { at: vec2(200.0, 400.0), monsters: 3 });
        assert_eq!(e.needle_volleys(), 1, "침 총알이 날아간다");
        e.update(items::NEEDLE_SECONDS + 0.01);
        assert_eq!(e.needle_volleys(), 0);
        e.on_item_event(ItemEvent::EnderFruitEaten { at: Vec2::ZERO });
        assert_eq!(e.message(), Some(ENDER_FRUIT_EATEN_TEXT));
        e.on_item_event(ItemEvent::EnderFruitAlreadyEaten);
        assert_eq!(e.message(), Some(ENDER_FRUIT_ALREADY_EATEN_TEXT));
        e.on_item_event(ItemEvent::CarOff);
        assert_eq!(e.message(), Some(CAR_OFF_TEXT));
    }

    #[test]
    fn vroom_pops_up_now_and_then_only_while_driving() {
        let mut e = Effects::new();
        let frame = 1.0 / 60.0;
        e.watch_car(true, vec2(100.0, 400.0));
        e.update(frame);
        assert_eq!(e.vrooms(), 1, "달리기 시작하면 바로 부릉!");
        let mut made = 1;
        let mut last = 1;
        for _ in 0..(items::VROOM_EVERY_SECONDS * 3.0 / frame) as usize {
            e.update(frame);
            let now = e.vrooms();
            if now > last {
                made += 1;
            }
            last = now;
            assert!(now <= 1, "한 번에 하나만 떠 있다");
        }
        assert!((3..=4).contains(&made), "가끔만: {made}");
        e.watch_car(false, Vec2::ZERO);
        for _ in 0..120 {
            e.update(frame);
        }
        assert_eq!(e.vrooms(), 0, "서 있거나 내리면 안 나온다");
    }
}
