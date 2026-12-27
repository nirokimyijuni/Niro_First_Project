//! 도깨비 감투를 쓴 주인공 (US-161). 캐릭터·감투·손에 든 무기를 그림 한 장으로 합쳐 두고 반투명하게 그린다.
//! 따로따로 반투명하게 그리면 감투 뒤로 머리가, 무기 뒤로 몸이 비친다. 몬스터가 못 보는 시간과 규칙은 logic이 정한다.
//! 그림은 부모님과 아이가 고른 `art/three/dokkaebi-shop`의 "나"이고, 자리는 헤일리가 잰 값이다.

use super::assets::{body_top_row, height_with_antenna};
use super::sprites::{flip_weapon, Pose, PLAY_SPRITE_HEIGHT};
use crate::logic::character::CharacterKind;
use crate::logic::player::Facing;
use crate::logic::weapon::Weapon;
use macroquad::prelude::*;
use std::cell::RefCell;

/// 투명할 때의 진하기 (임시, D135)
pub const HIDDEN_ALPHA: f32 = 0.5;
/// 감투 한 변과, 안테나 밑동이 닿는 감투 그림 줄 (48줄 가운데 18번째)
const HAT_SIZE: f32 = 40.0;
const HAT_ANTENNA_ROW: f32 = 18.0 / 48.0;
/// 감투 그림에서 맨 아래 끝 줄 다음 (48줄 가운데 47)
const HAT_BOTTOM_ROW: f32 = 47.0 / 48.0;
/// 손에 든 무기: 크기, 발에서 앞으로, 위로 (`screens`의 `draw_held_weapon`과 같은 값)
pub const HELD_WEAPON_SIZE: f32 = 40.0;
pub const HELD_WEAPON_FORWARD: f32 = 34.0;
pub const HELD_WEAPON_UP: f32 = 44.0;
/// 합친 그림이 담는 곳 (게임 픽셀): 발에서 양옆으로, 위로, 아래로. 게임 1픽셀을 그림 `DETAIL`픽셀로 만든다.
const HALF_W: f32 = 62.0;
const ABOVE: f32 = 128.0;
const BELOW: f32 = 4.0;
const DETAIL: f32 = 3.0;
/// 둘레의 빛 테두리: 어두운 밤이나 몬스터 앞에서도 주인공이 어디 있는지 보인다. 몸만 반투명하고 테두리는 또렷하다.
const RIM: f32 = 2.0;
const RIM_COLOR: Color = Color::new(0.80, 1.0, 0.95, 1.0);
const RIM_ALPHA: f32 = 0.85;

/// 발 가운데 기준 감투 그림의 가로 가운데와 아래 끝 (몸 높이 84, 오른쪽을 볼 때).
fn hat_spot(kind: CharacterKind) -> Vec2 {
    match kind {
        CharacterKind::Niro => vec2(-1.4, -62.6),
        CharacterKind::Ellie => vec2(-0.9, -65.9),
        CharacterKind::Logan => vec2(6.5, -56.0),
    }
}

/// 합칠 원본 그림들과, 만들어 둔 그림. 감투 그림을 못 받았으면 비어 있고 주인공은 감투 없이 반투명하다.
pub struct HatArt {
    /// `CharacterKind::ALL` 순서
    heroes: [Image; 3],
    weapons: Vec<(Weapon, Image)>,
    hat: Option<Image>,
    /// (캐릭터, 무기, [합친 그림, 둘레 빛])
    made: RefCell<Vec<(CharacterKind, Weapon, [Texture2D; 2])>>,
}

impl HatArt {
    pub fn new(heroes: [Image; 3], weapons: Vec<(Weapon, Image)>, hat: Option<Image>) -> HatArt {
        HatArt { heroes, weapons, hat, made: RefCell::default() }
    }

    fn images(&self, kind: CharacterKind, weapon: Weapon) -> [Image; 2] {
        let hero = CharacterKind::ALL.iter().position(|k| *k == kind).unwrap_or(0);
        let weapon = self.weapons.iter().find(|(w, _)| *w == weapon).map(|(w, image)| (*w, image));
        let body = worn_image(kind, &self.heroes[hero], self.hat.as_ref(), weapon);
        let rim = rim_image(&body);
        [body, rim]
    }

    /// 합친 그림. 처음 필요할 때 한 번만 만든다 (한 판에 캐릭터 하나, 무기 다섯 가지뿐이다).
    fn textures(&self, kind: CharacterKind, weapon: Weapon) -> [Texture2D; 2] {
        let mut made = self.made.borrow_mut();
        if let Some((.., textures)) = made.iter().find(|(k, w, _)| (*k, *w) == (kind, weapon)) {
            return textures.clone();
        }
        made.retain(|(k, ..)| *k == kind);
        let textures = self.images(kind, weapon).map(|image| {
            let texture = Texture2D::from_image(&image);
            texture.set_filter(FilterMode::Linear);
            texture
        });
        made.push((kind, weapon, textures.clone()));
        textures
    }

    /// 아직 안 만든 합친 그림을 한 장(무기 하나)만 만든다. 감투를 산 뒤 상점 창이 열려 있는 동안 프레임마다 부른다:
    /// 느린 폰에서는 한 장에 0.2초쯤 걸려서, 감투를 쓰는 순간에 만들면 놀이가 멈칫한다 (US-162).
    pub fn prepare_next(&self, kind: CharacterKind) {
        let next = {
            let made = self.made.borrow();
            next_to_make(kind, self.weapons.iter().map(|(w, _)| *w), |k, w| made.iter().any(|(a, b, _)| (*a, *b) == (k, w)))
        };
        if let Some(weapon) = next {
            self.textures(kind, weapon);
        }
    }

    /// 감투를 쓴 주인공. `weapon`은 손에 보일 무기 (휘두르는 중이면 맨손). `tint`의 투명도에 `HIDDEN_ALPHA`를 곱한다 (맞은 뒤 깜박임도 보이게).
    pub fn draw(&self, kind: CharacterKind, weapon: Weapon, feet: Vec2, facing: Facing, pose: Pose, tint: Color) {
        let [body, rim] = self.textures(kind, weapon);
        let foot = vec2(feet.x, feet.y - pose.lift * height_with_antenna(kind, PLAY_SPRITE_HEIGHT));
        let params = DrawTextureParams {
            dest_size: Some(vec2(HALF_W * 2.0 * pose.scale_x, (ABOVE + BELOW) * pose.scale_y)),
            rotation: pose.tilt,
            pivot: Some(foot),
            flip_x: facing == Facing::Left,
            ..Default::default()
        };
        let corner = foot - vec2(HALF_W * pose.scale_x, ABOVE * pose.scale_y);
        draw_texture_ex(&rim, corner.x, corner.y, Color { a: tint.a * RIM_ALPHA, ..RIM_COLOR }, params.clone());
        draw_texture_ex(&body, corner.x, corner.y, Color { a: tint.a * HIDDEN_ALPHA, ..tint }, params);
    }
}

/// 맨손과 `weapons` 가운데 아직 안 만든 첫 무기.
fn next_to_make(kind: CharacterKind, weapons: impl Iterator<Item = Weapon>, made: impl Fn(CharacterKind, Weapon) -> bool) -> Option<Weapon> {
    std::iter::once(Weapon::Hands).chain(weapons).find(|w| !made(kind, *w))
}

/// 그림(`source` 줄·칸)을 게임 좌표 네모 `to`에 겹쳐 그린다.
struct Layer<'a> {
    image: &'a Image,
    source: Rect,
    to: Rect,
    flip: bool,
    smooth: bool,
}

impl Layer<'_> {
    /// 게임 좌표 `p`의 색 (0~1, 투명도는 넷째). 네모 밖이면 투명.
    fn color_at(&self, p: Vec2) -> [f32; 4] {
        if !self.to.contains(p) {
            return [0.0; 4];
        }
        let u = (p.x - self.to.x) / self.to.w;
        let u = if self.flip { 1.0 - u } else { u };
        let at = vec2(self.source.x + u * self.source.w, self.source.y + (p.y - self.to.y) / self.to.h * self.source.h);
        let pixel = |x: f32, y: f32| {
            let x = x.clamp(self.source.x, self.source.right() - 1.0) as u32;
            let y = y.clamp(self.source.y, self.source.bottom() - 1.0) as u32;
            let c = self.image.get_pixel(x, y);
            [c.r, c.g, c.b, c.a]
        };
        if !self.smooth {
            return pixel(at.x.floor(), at.y.floor());
        }
        let corner = (at - 0.5).floor();
        let f = at - 0.5 - corner;
        let mut mixed = [0.0; 4];
        for (dx, dy, share) in [(0.0, 0.0, (1.0 - f.x) * (1.0 - f.y)), (1.0, 0.0, f.x * (1.0 - f.y)), (0.0, 1.0, (1.0 - f.x) * f.y), (1.0, 1.0, f.x * f.y)] {
            let c = pixel(corner.x + dx, corner.y + dy);
            // 색은 투명도만큼만 섞어서 투명한 곳의 검정이 번지지 않는다
            (0..3).for_each(|i| mixed[i] += c[i] * c[3] * share);
            mixed[3] += c[3] * share;
        }
        if mixed[3] > 0.0 {
            (0..3).for_each(|i| mixed[i] /= mixed[3]);
        }
        mixed
    }
}

/// 아래 색 위에 위 색을 겹친다.
fn over(top: [f32; 4], below: [f32; 4]) -> [f32; 4] {
    let a = top[3] + below[3] * (1.0 - top[3]);
    if a <= 0.0 {
        return [0.0; 4];
    }
    let mix = |i: usize| (top[i] * top[3] + below[i] * below[3] * (1.0 - top[3])) / a;
    [mix(0), mix(1), mix(2), a]
}

/// 오른쪽을 보는 주인공 한 장: 안테나(감투 위로 올려서) → 몸 → 감투 → 무기. 그림 안에서 발 가운데는 (`HALF_W`, `ABOVE`)이다.
fn worn_image(kind: CharacterKind, hero: &Image, hat: Option<&Image>, weapon: Option<(Weapon, &Image)>) -> Image {
    let height = height_with_antenna(kind, PLAY_SPRITE_HEIGHT);
    let (w, h) = (hero.width as f32, hero.height as f32);
    let s = height / h;
    let cut = if hat.is_some() { body_top_row(kind) as f32 } else { 0.0 };
    let spot = hat_spot(kind);
    let hat_top = spot.y - HAT_SIZE * HAT_BOTTOM_ROW;
    let mut layers = Vec::new();
    if let Some(hat) = hat {
        let base = hat_top + HAT_SIZE * HAT_ANTENNA_ROW;
        layers.push(Layer { image: hero, source: Rect::new(0.0, 0.0, w, cut), to: Rect::new(-w * s / 2.0, base - cut * s, w * s, cut * s), flip: false, smooth: true });
        layers.push(Layer { image: hero, source: Rect::new(0.0, cut, w, h - cut), to: Rect::new(-w * s / 2.0, (cut - h) * s, w * s, (h - cut) * s), flip: false, smooth: true });
        let to = Rect::new(spot.x - HAT_SIZE / 2.0, hat_top, HAT_SIZE, HAT_SIZE);
        layers.push(Layer { image: hat, source: Rect::new(0.0, 0.0, hat.width as f32, hat.height as f32), to, flip: false, smooth: false });
    } else {
        layers.push(Layer { image: hero, source: Rect::new(0.0, 0.0, w, h), to: Rect::new(-w * s / 2.0, -height, w * s, height), flip: false, smooth: true });
    }
    if let Some((kind, image)) = weapon {
        let (w, h) = (image.width as f32, image.height as f32);
        let size = vec2(w, h) * HELD_WEAPON_SIZE / w.max(h);
        let to = Rect::new(HELD_WEAPON_FORWARD - size.x / 2.0, -HELD_WEAPON_UP - size.y / 2.0, size.x, size.y);
        layers.push(Layer { image, source: Rect::new(0.0, 0.0, w, h), to, flip: flip_weapon(kind, Facing::Right), smooth: false });
    }

    let (out_w, out_h) = ((HALF_W * 2.0 * DETAIL) as usize, ((ABOVE + BELOW) * DETAIL) as usize);
    let mut pixels = vec![[0.0_f32; 4]; out_w * out_h];
    for (i, out) in pixels.iter_mut().enumerate() {
        let p = vec2((i % out_w) as f32 + 0.5, (i / out_w) as f32 + 0.5) / DETAIL - vec2(HALF_W, ABOVE);
        *out = layers.iter().fold([0.0; 4], |below, layer| over(layer.color_at(p), below));
    }
    let mut image = Image::gen_image_color(out_w as u16, out_h as u16, BLANK);
    for (out, color) in image.get_image_data_mut().iter_mut().zip(pixels) {
        *out = color.map(|c| (c.clamp(0.0, 1.0) * 255.0).round() as u8);
    }
    image
}

/// 그림 둘레로 `RIM`만큼 퍼진 흰 테두리. 그림이 있는 곳은 비어 있다.
fn rim_image(body: &Image) -> Image {
    let (out_w, out_h) = (body.width as i32, body.height as i32);
    let rim: Vec<(i32, i32)> = (0..16).map(|i| Vec2::from_angle(i as f32 / 16.0 * std::f32::consts::TAU) * RIM * DETAIL).map(|d| (d.x.round() as i32, d.y.round() as i32)).collect();
    let pixels = body.get_image_data();
    let alpha_at = |x: i32, y: i32| if x < 0 || y < 0 || x >= out_w || y >= out_h { 0 } else { pixels[(y * out_w + x) as usize][3] };
    let mut image = Image::gen_image_color(body.width, body.height, BLANK);
    for (i, out) in image.get_image_data_mut().iter_mut().enumerate() {
        let (x, y) = (i as i32 % out_w, i as i32 / out_w);
        // 둘째로 진한 값을 쓴다: 사진에 남은 점 하나 둘레에는 테두리가 생기지 않는다
        let (_, near) = rim.iter().map(|(dx, dy)| alpha_at(x + dx, y + dy)).fold((0, 0), |(first, second), a| if a > first { (a, first) } else { (first, second.max(a)) });
        *out = [255, 255, 255, near.saturating_sub(pixels[i][3])];
    }
    image
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::assets::character_cut;

    // 0과 1로만 된 색: 그림에 넣었다 빼도 값이 그대로다
    const RED: Color = Color::new(1.0, 0.0, 0.0, 1.0);
    const GREEN: Color = Color::new(0.0, 1.0, 0.0, 1.0);
    const BLUE: Color = Color::new(0.0, 0.0, 1.0, 1.0);

    fn plain(w: u16, h: u16, color: Color) -> Image {
        Image::gen_image_color(w, h, color)
    }

    #[test]
    fn hat_pictures_are_prepared_one_by_one_and_then_it_stops() {
        let weapons = [Weapon::Sword, Weapon::DokkaebiClub];
        let mut made = Vec::new();
        for _ in 0..3 {
            let next = next_to_make(CharacterKind::Ellie, weapons.into_iter(), |k, w| made.contains(&(k, w))).expect("아직 남았다");
            made.push((CharacterKind::Ellie, next));
        }
        assert_eq!(made.iter().map(|(_, w)| *w).collect::<Vec<_>>(), [Weapon::Hands, Weapon::Sword, Weapon::DokkaebiClub]);
        assert_eq!(next_to_make(CharacterKind::Ellie, weapons.into_iter(), |k, w| made.contains(&(k, w))), None);
        // 다른 캐릭터로 새 판을 하면 다시 만든다
        assert_eq!(next_to_make(CharacterKind::Niro, weapons.into_iter(), |k, w| made.contains(&(k, w))), Some(Weapon::Hands));
    }

    fn at(image: &Image, game: Vec2) -> Color {
        let p = (game + vec2(HALF_W, ABOVE)) * DETAIL;
        image.get_pixel(p.x as u32, p.y as u32)
    }

    #[test]
    fn everyone_fits_in_the_picture_with_hat_weapon_and_antenna() {
        for kind in CharacterKind::ALL {
            let (_, _, w, h) = character_cut(kind);
            let (hero, mut hat, club) = (plain(w as u16, h as u16, RED), plain(48, 48, BLUE), plain(48, 48, GREEN));
            // 감투 그림의 위쪽은 뿔 사이라 비어 있다
            (0..48 * 18).for_each(|i| hat.set_pixel(i % 48, i / 48, BLANK));
            let image = worn_image(kind, &hero, Some(&hat), Some((Weapon::DokkaebiClub, &club)));
            let spot = hat_spot(kind);
            assert_eq!(at(&image, spot - vec2(0.0, 10.0)), BLUE, "{kind:?}: 감투가 몸 앞에");
            assert_eq!(at(&image, vec2(HELD_WEAPON_FORWARD, -HELD_WEAPON_UP)), GREEN, "무기가 맨 앞에");
            assert_eq!(at(&image, vec2(0.0, -10.0)), RED);
            let hat_top = spot.y - HAT_SIZE * HAT_BOTTOM_ROW;
            assert_eq!(at(&image, vec2(0.0, hat_top + HAT_SIZE * HAT_ANTENNA_ROW - 3.0)), RED, "{kind:?}: 안테나가 감투 위로 나온다");
            // 둘레 빛까지 해도 맨 가장자리는 비어 있다: 어디도 잘리지 않았다
            let image = rim_image(&image);
            let (w, h) = (image.width as u32, image.height as u32);
            assert!((0..w).all(|x| image.get_pixel(x, 0).a == 0.0), "{kind:?} 위");
            assert!((0..h).all(|y| image.get_pixel(0, y).a == 0.0 && image.get_pixel(w - 1, y).a == 0.0), "{kind:?} 옆");
        }
    }

    #[test]
    fn without_the_hat_picture_the_hero_is_still_whole() {
        let hero = plain(182, 265, RED);
        let image = worn_image(CharacterKind::Niro, &hero, None, None);
        assert_eq!(at(&image, vec2(0.0, -80.0)), RED);
        assert_eq!(at(&image, vec2(HALF_W - 1.0, -10.0)).a, 0.0);
    }

    #[test]
    fn a_light_rim_goes_around_the_hero_for_dark_nights() {
        let hero = plain(182, 265, BLACK);
        let rim = rim_image(&worn_image(CharacterKind::Niro, &hero, None, None));
        assert_eq!(at(&rim, vec2(0.0, RIM / 2.0)), WHITE);
        assert_eq!(at(&rim, vec2(0.0, -30.0)).a, 0.0, "몸 위에는 없다");
        assert_eq!(at(&rim, vec2(0.0, RIM * 1.5)).a, 0.0);
    }

    #[test]
    fn hidden_look_differs_from_the_blink_after_a_hit() {
        const { assert!(HIDDEN_ALPHA > 0.4 && HIDDEN_ALPHA < 0.7 && RIM_ALPHA > 0.7, "몸은 반투명한 채로, 테두리는 늘 또렷하게") };
    }
}
