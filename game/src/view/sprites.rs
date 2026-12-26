//! 캐릭터 그리기 + 움직임(애니메이션).
//! 원화가 캐릭터마다 한 장뿐이라, 늘이기·통통 튀기·기울이기로 움직이는 느낌을 낸다.

use crate::logic::dokkaebi::{Dokkaebi, DokkaebiState};
use crate::logic::player::{Facing, Motion};
use crate::logic::skeleton::{Projectile, ProjectileKind, SkeletonStage};
use crate::logic::weapon::Weapon;
use crate::logic::world::nearest_copy;
use macroquad::prelude::*;
use std::f32::consts::TAU;

/// 게임 화면에서 안테나를 뺀 캐릭터 몸 높이 (가상 픽셀). 충돌 네모(64)보다 조금 크게.
pub const PLAY_SPRITE_HEIGHT: f32 = 84.0;
/// 좀비 그림 높이 (가상 픽셀). 몸 네모(48×64)보다 조금 크게. 가로는 원본 비율로 약 60.
pub const ZOMBIE_SPRITE_HEIGHT: f32 = 80.0;
/// 스켈레톤 그림 높이 (가상 픽셀). 몸 네모(48×64)에 좀비와 같은 키. 가로는 원본 비율로 약 52~54.
const SKELETON_SPRITE_HEIGHT: f32 = 80.0;
/// 완전체는 가늘어서 작아 보이므로 조금 크게 (가로 약 65).
const SKELETON_FULL_SPRITE_HEIGHT: f32 = 92.0;
/// 도깨비 그림 (96×128 PNG 한 장 전체를 그린다, US-147). 그림 안에서 그림이 있는 줄은 위에서 6번째부터 116번째까지
/// (아래 11줄은 투명 여백)이고, 몸 네모(54×72)보다 조금 크게 보이도록 그림이 있는 부분 높이를 이만큼 그린다 (가상 픽셀).
pub const DOKKAEBI_SPRITE_HEIGHT: f32 = 88.0;
/// 도깨비 그림 한 장의 줄 수, 그림이 있는 첫 줄·마지막 줄 (0부터). 그림 파일이 바뀌면 시험이 알려 준다.
pub const DOKKAEBI_ART_ROWS: u32 = 128;
pub const DOKKAEBI_INK_TOP: u32 = 6;
pub const DOKKAEBI_INK_BOTTOM: u32 = 116;
/// 걷는 두 장을 바꾸는 속도 (초당 번). 느리게 걷는 도깨비라 천천히 바꾼다.
const DOKKAEBI_STEPS_PER_SECOND: f32 = 1.6;
/// 걸을 때 살짝 통통 튀는 높이(그림 높이에 대한 비율), 방망이 들 때 뒤로 젖히는 각도와 떨림 (라디안)
const DOKKAEBI_WALK_BOUNCE: f32 = 0.025;
const DOKKAEBI_LEAN_BACK: f32 = 0.16;
const DOKKAEBI_TREMBLE: f32 = 0.025;
const DOKKAEBI_TREMBLES_PER_SECOND: f32 = 7.0;
/// 피할 때 뒤로 젖히는 각도 (라디안)
pub const DODGE_LEAN: f32 = 0.3;
/// 튕겨 온 화살·총알이 살짝 기울어 나는 각도 (라디안)
const BOUNCED_TILT: f32 = 0.2;
const ARROW_HEAD_LENGTH: f32 = 8.0;
const ARROW_SHAFT: Color = Color::new(0.98, 0.90, 0.68, 1.0);
const BULLET_BODY: Color = Color::new(1.0, 0.86, 0.30, 1.0);
const BOUNCED_SHOT: Color = Color::new(1.0, 0.50, 0.72, 1.0);
const SHOT_OUTLINE: Color = Color::new(0.13, 0.16, 0.36, 1.0);

/// 대기: 숨쉬기 빠르기(초당 번)와 세기
const IDLE_BREATHS_PER_SECOND: f32 = 0.8;
pub(super) const IDLE_STRETCH: f32 = 0.03;
/// 걷기: 초당 걸음 수, 통통 튀는 높이(그림 높이에 대한 비율), 기울기(라디안)
const WALK_STEPS_PER_SECOND: f32 = 4.4;
const WALK_BOUNCE: f32 = 0.07;
const WALK_TILT: f32 = 0.09;
/// 점프: 올라갈 때 / 내려올 때 위로 늘어나는 정도
const JUMP_STRETCH_UP: f32 = 0.14;
const JUMP_STRETCH_DOWN: f32 = 0.05;
/// 떠오른 좀비: 초당 살랑거리는 번, 기울기(라디안), 위아래 폭(그림 높이에 대한 비율)
const FLOAT_SWAYS_PER_SECOND: f32 = 0.7;
const FLOAT_TILT: f32 = 0.16;
const FLOAT_BOB: f32 = 0.05;

/// 한 순간의 모양.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    pub scale_x: f32,
    pub scale_y: f32,
    /// 발이 땅에서 뜨는 높이 (그림 높이에 대한 비율)
    pub lift: f32,
    /// 발을 중심으로 기울이는 각도 (라디안)
    pub tilt: f32,
}

/// `time`: 초 단위로 계속 흐르는 시간. `rising`: 점프 중 올라가는 중인지.
pub fn pose(motion: Motion, time: f32, rising: bool) -> Pose {
    match motion {
        Motion::Idle => {
            let s = (time * TAU * IDLE_BREATHS_PER_SECOND).sin();
            Pose { scale_x: 1.0 - IDLE_STRETCH * 0.5 * s, scale_y: 1.0 + IDLE_STRETCH * s, lift: 0.0, tilt: 0.0 }
        }
        Motion::Walk => {
            // 한 걸음(반 바퀴)마다 한 번 튀고, 왼발/오른발에 따라 좌우로 기운다.
            let phase = time * TAU * WALK_STEPS_PER_SECOND / 2.0;
            Pose {
                scale_x: 1.0,
                scale_y: 1.0,
                lift: phase.sin().abs() * WALK_BOUNCE,
                tilt: phase.sin() * WALK_TILT,
            }
        }
        Motion::Jump => {
            let stretch = if rising { JUMP_STRETCH_UP } else { JUMP_STRETCH_DOWN };
            Pose { scale_x: 1.0 - stretch * 0.6, scale_y: 1.0 + stretch, lift: 0.0, tilt: 0.0 }
        }
    }
}

/// 떠오른 좀비의 살랑살랑 (`time`이 0이면 가만히).
pub fn float_pose(time: f32) -> Pose {
    let s = (time * TAU * FLOAT_SWAYS_PER_SECOND).sin();
    Pose { scale_x: 1.0, scale_y: 1.0, lift: s * FLOAT_BOB, tilt: s * FLOAT_TILT }
}

pub fn skeleton_sprite_height(stage: SkeletonStage) -> f32 {
    match stage {
        SkeletonStage::Full => SKELETON_FULL_SPRITE_HEIGHT,
        _ => SKELETON_SPRITE_HEIGHT,
    }
}

/// 그림이 왼쪽을 보고 있는지. 일반·절반은 긴 팔이 왼쪽으로, 완전체는 총이 오른쪽에 있다.
pub fn skeleton_art_faces_left(stage: SkeletonStage) -> bool {
    stage != SkeletonStage::Full
}

/// 화살이나 총알 하나. 네모(`rect`) 크기대로, 날아가는 쪽이 앞이다. 튕긴 것은 분홍빛으로 살짝 기운다.
pub fn draw_projectile(shot: &Projectile, view_x: f32) {
    let tilt = if shot.bounced { BOUNCED_TILT } else { 0.0 };
    let r = nearest_copy(shot.rect(), view_x);
    let forward = vec2(tilt.cos() * shot.direction, tilt.sin());
    let side = vec2(-forward.y, forward.x);
    let (tip, tail) = (r.center() + forward * r.w / 2.0, r.center() - forward * r.w / 2.0);
    let line = |a: Vec2, b: Vec2, thickness: f32, color: Color| draw_line(a.x, a.y, b.x, b.y, thickness, color);
    match shot.kind {
        ProjectileKind::Arrow => {
            let color = if shot.bounced { BOUNCED_SHOT } else { ARROW_SHAFT };
            let neck = tip - forward * ARROW_HEAD_LENGTH;
            let (wing, fin) = (side * r.h / 2.0, tail + forward * 5.0);
            line(tail, neck, 4.0, SHOT_OUTLINE);
            line(tail, neck, 2.0, color);
            draw_triangle(tip + forward * 1.5, neck + wing * 1.5, neck - wing * 1.5, SHOT_OUTLINE);
            draw_triangle(tip, neck + wing, neck - wing, color);
            line(fin, tail + wing, 2.0, color);
            line(fin, tail - wing, 2.0, color);
        }
        ProjectileKind::Bullet => {
            let color = if shot.bounced { BOUNCED_SHOT } else { BULLET_BODY };
            let front = tip - forward * r.h / 2.0;
            line(tail, front, r.h + 2.0, SHOT_OUTLINE);
            draw_circle(front.x, front.y, r.h / 2.0 + 1.0, SHOT_OUTLINE);
            line(tail, front, r.h, color);
            draw_circle(front.x, front.y, r.h / 2.0, color);
        }
    }
}

/// 비율을 지키면서 긴 쪽이 `size`가 되는 크기 (무기 그림은 가로세로가 제각각이다).
pub fn fit_size(texture: &Texture2D, size: f32) -> Vec2 {
    let (w, h) = (texture.width(), texture.height());
    vec2(w, h) * size / w.max(h)
}

/// 무기를 든 쪽으로 머리·총구가 가게 뒤집을지. 도끼 그림만 왼쪽을 본다.
pub fn flip_weapon(kind: Weapon, facing: Facing) -> bool {
    (facing == Facing::Left) != (kind == Weapon::Axe)
}

/// `feet`: 발 가운데 위치. `height`: 기본 그림 높이 (원화 비율대로 가로가 정해진다).
/// `tint`: 그림에 곱할 색. 보통 WHITE(그대로), 밤에는 살짝 푸르스름하게.
pub fn draw_character(texture: &Texture2D, feet: Vec2, height: f32, facing: Facing, pose: Pose, tint: Color) {
    let width = height * texture.width() / texture.height();
    let size = vec2(width * pose.scale_x, height * pose.scale_y);
    let foot = vec2(feet.x, feet.y - pose.lift * height);
    draw_texture_ex(
        texture,
        foot.x - size.x / 2.0,
        foot.y - size.y,
        tint,
        DrawTextureParams {
            dest_size: Some(size),
            rotation: pose.tilt,
            pivot: Some(foot),
            flip_x: facing == Facing::Left,
            ..Default::default()
        },
    );
}

/// 도깨비가 지금 보여 줄 그림 한 장.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DokkaebiFrame {
    /// 서 있는 옆모습 (쉴 때)
    Stand,
    Walk1,
    Walk2,
    /// 방망이를 든 모습
    Club,
}

impl DokkaebiFrame {
    pub const ALL: [DokkaebiFrame; 4] = [DokkaebiFrame::Stand, DokkaebiFrame::Walk1, DokkaebiFrame::Walk2, DokkaebiFrame::Club];

    /// `assets/sprites/dokkaebi/` 안의 파일 이름 (`ALL` 순서).
    pub fn file(self) -> &'static str {
        match self {
            DokkaebiFrame::Stand => "dokkaebi-side.png",
            DokkaebiFrame::Walk1 => "dokkaebi-side-walk-1.png",
            DokkaebiFrame::Walk2 => "dokkaebi-side-walk-2.png",
            DokkaebiFrame::Club => "dokkaebi-attack.png",
        }
    }
}

/// `t`초에 `state`인 도깨비의 그림: 걸을 때는 두 장을 번갈아, 방망이를 들 때는 든 모습, 쉴 때는 서 있는 모습.
pub fn dokkaebi_frame(state: DokkaebiState, t: f32) -> DokkaebiFrame {
    match state {
        DokkaebiState::Walking => {
            if (t * DOKKAEBI_STEPS_PER_SECOND).max(0.0) as u32 % 2 == 0 {
                DokkaebiFrame::Walk1
            } else {
                DokkaebiFrame::Walk2
            }
        }
        DokkaebiState::RaisingClub => DokkaebiFrame::Club,
        DokkaebiState::Resting => DokkaebiFrame::Stand,
    }
}

/// 도깨비 몸짓. 걸을 때 살짝 통통, 방망이를 들 때 `raise`(0~1)만큼 뒤로 젖히며 떨고(그림 앞쪽이 `facing`), 쉴 때는 숨쉬기.
pub fn dokkaebi_pose(state: DokkaebiState, t: f32, raise: f32, facing: Facing) -> Pose {
    match state {
        DokkaebiState::Walking => {
            let phase = t * TAU * DOKKAEBI_STEPS_PER_SECOND / 2.0;
            Pose { scale_x: 1.0, scale_y: 1.0, lift: phase.sin().abs() * DOKKAEBI_WALK_BOUNCE, tilt: 0.0 }
        }
        DokkaebiState::RaisingClub => {
            // 뒤로 젖힌다 = 바라보는 쪽의 반대로 기운다 (오른쪽을 보면 시계 반대 방향)
            let back = if facing == Facing::Left { 1.0 } else { -1.0 };
            let shake = (t * TAU * DOKKAEBI_TREMBLES_PER_SECOND).sin() * DOKKAEBI_TREMBLE * raise;
            Pose { scale_x: 1.0, scale_y: 1.0, lift: 0.0, tilt: back * DOKKAEBI_LEAN_BACK * raise + shake }
        }
        DokkaebiState::Resting => pose(Motion::Idle, t, false),
    }
}

/// 도깨비가 `t`초에 보여 줄 그림과 몸짓. 걷고 싶어도 제자리에서 기다리는 중이면 선 모습이다.
pub fn dokkaebi_look(dokkaebi: &Dokkaebi, t: f32) -> (DokkaebiFrame, Pose) {
    if dokkaebi.is_waiting {
        return (DokkaebiFrame::Stand, pose(Motion::Idle, t, false));
    }
    (dokkaebi_frame(dokkaebi.state, t), dokkaebi_pose(dokkaebi.state, t, dokkaebi.club_raise_progress(), dokkaebi.facing))
}

/// 그림 한 장 전체의 높이와, 발을 땅에 맞추려고 아래로 내릴 거리 (그림 아래 여백만큼). `ink_height`는 그림이 있는 부분 높이.
pub fn dokkaebi_picture_size(ink_height: f32) -> (f32, f32) {
    let ink_rows = (DOKKAEBI_INK_BOTTOM - DOKKAEBI_INK_TOP + 1) as f32;
    let whole = ink_height * DOKKAEBI_ART_ROWS as f32 / ink_rows;
    let empty_below = (DOKKAEBI_ART_ROWS - 1 - DOKKAEBI_INK_BOTTOM) as f32 / DOKKAEBI_ART_ROWS as f32;
    (whole, whole * empty_below)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waiting_dokkaebi_stands_instead_of_walking_in_place() {
        let mut dokkaebi = Dokkaebi::new_on_day(2, 300.0, 440.0);
        assert_ne!(dokkaebi_look(&dokkaebi, 0.0).0, DokkaebiFrame::Stand);
        dokkaebi.is_waiting = true;
        for t in [0.0, 0.7, 1.4] {
            assert_eq!(dokkaebi_look(&dokkaebi, t), (DokkaebiFrame::Stand, pose(Motion::Idle, t, false)));
        }
    }

    #[test]
    fn dokkaebi_walks_with_two_frames_holds_the_club_and_stands_when_resting() {
        let walk: Vec<DokkaebiFrame> = (0..8).map(|i| dokkaebi_frame(DokkaebiState::Walking, i as f32 / DOKKAEBI_STEPS_PER_SECOND)).collect();
        assert!(walk.iter().all(|f| matches!(f, DokkaebiFrame::Walk1 | DokkaebiFrame::Walk2)));
        assert!(walk.windows(2).all(|w| w[0] != w[1]), "두 장을 번갈아 보여 준다");
        assert_eq!(dokkaebi_frame(DokkaebiState::RaisingClub, 0.3), DokkaebiFrame::Club);
        assert_eq!(dokkaebi_frame(DokkaebiState::Resting, 0.3), DokkaebiFrame::Stand);
    }

    #[test]
    fn dokkaebi_leans_back_more_as_the_club_goes_up() {
        // 오른쪽을 보면 시계 반대(음수), 왼쪽을 보면 시계 방향(양수)으로 젖힌다
        let t = 0.0; // 떨림이 0인 순간
        let full_right = dokkaebi_pose(DokkaebiState::RaisingClub, t, 1.0, Facing::Right).tilt;
        let half_right = dokkaebi_pose(DokkaebiState::RaisingClub, t, 0.5, Facing::Right).tilt;
        assert!(full_right < half_right && half_right < 0.0);
        assert!(dokkaebi_pose(DokkaebiState::RaisingClub, t, 1.0, Facing::Left).tilt > 0.0);
        assert_eq!(dokkaebi_pose(DokkaebiState::RaisingClub, t, 0.0, Facing::Right).tilt, 0.0, "막 들기 시작하면 기울지 않는다");
        assert_eq!(dokkaebi_pose(DokkaebiState::Walking, 0.7, 0.0, Facing::Right).tilt, 0.0);
    }

    #[test]
    fn dokkaebi_picture_is_taller_than_the_body_and_feet_touch_the_ground() {
        use crate::config::{DOKKAEBI_HEIGHT, DOKKAEBI_WIDTH};
        let (whole, drop) = dokkaebi_picture_size(DOKKAEBI_SPRITE_HEIGHT);
        assert!(DOKKAEBI_SPRITE_HEIGHT > DOKKAEBI_HEIGHT && DOKKAEBI_SPRITE_HEIGHT < DOKKAEBI_HEIGHT * 1.5, "몸 네모보다 조금만 크게");
        let width = whole * 96.0 / DOKKAEBI_ART_ROWS as f32;
        assert!(width > DOKKAEBI_WIDTH && width < DOKKAEBI_WIDTH * 2.0, "가로 {width}");
        assert!(drop > 0.0 && drop < whole * 0.15, "아래 여백만큼만 내린다: {drop}");
    }

    #[test]
    fn dokkaebi_art_files_are_96_by_128_and_feet_are_on_the_same_row() {
        use macroquad::prelude::{Image, ImageFormat};
        for frame in DokkaebiFrame::ALL {
            let path = format!("{}/assets/sprites/dokkaebi/{}", env!("CARGO_MANIFEST_DIR"), frame.file());
            let bytes = std::fs::read(&path).unwrap_or_else(|_| panic!("{path}"));
            let image = Image::from_file_with_format(&bytes, Some(ImageFormat::Png)).expect("PNG");
            assert_eq!((image.width as u32, image.height as u32), (96, DOKKAEBI_ART_ROWS), "{path}");
            let rows: Vec<usize> = image.get_image_data().iter().enumerate().filter(|(_, p)| p[3] > 0).map(|(i, _)| i / image.width as usize).collect();
            assert_eq!(rows.iter().max().copied(), Some(DOKKAEBI_INK_BOTTOM as usize), "{path} 발 줄");
            assert!(rows.iter().min().copied().unwrap() >= DOKKAEBI_INK_TOP as usize - 1, "{path} 윗줄");
        }
    }

    #[test]
    fn idle_breathes_but_stays_on_ground() {
        let a = pose(Motion::Idle, 0.3, false);
        let b = pose(Motion::Idle, 0.9, false);
        assert_ne!(a.scale_y, b.scale_y);
        assert_eq!(a.lift, 0.0);
        assert!((a.scale_y - 1.0).abs() <= IDLE_STRETCH);
    }

    #[test]
    fn walk_bounces_and_tilts_both_ways() {
        let left = pose(Motion::Walk, 0.25 / WALK_STEPS_PER_SECOND * 2.0, false);
        let right = pose(Motion::Walk, 0.75 / WALK_STEPS_PER_SECOND * 2.0, false);
        assert!(left.lift > 0.0 && right.lift > 0.0);
        assert!(left.tilt > 0.0 && right.tilt < 0.0);
    }

    #[test]
    fn jump_is_taller() {
        assert!(pose(Motion::Jump, 0.0, true).scale_y > 1.1);
        assert!(pose(Motion::Jump, 0.0, false).scale_y > 1.0);
    }
}
