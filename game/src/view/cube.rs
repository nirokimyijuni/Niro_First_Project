//! 도깨비 골 큐브와 60마리 상 화면 (US-155, US-158, 로건): 땅의 큐브, 쓰기 버튼, 도깨비가 큐브로 쏙 들어가는 모습,
//! 떨어지는 광석과 주운 개수 글. 무엇이 어디 있고 몇 마리가 잡히는지는 logic이 정하고, 여기는 보여 주기만 한다.
//! 그림 원본은 `art/three/gol-cube`, `dokkaebi-cube-caught`, `diarare-armor`이다. 번쩍임은 없다.
//! 도깨비 상점의 방망이·감투·주인 그림(US-160·161, `art/three/dokkaebi-shop`)도 같은 방법이라 여기서 함께 받는다.

use super::assets::FileResult;
use super::gather::draw_material_icon;
use super::hud::PANEL;
use super::places::near_view;
use super::screen::VIRTUAL_WIDTH;
use super::sky::lerp;
use super::sprites::{dokkaebi_picture_size, DOKKAEBI_SPRITE_HEIGHT};
use super::text::TextPainter;
use super::touch::{draw_star, glow_pulse, CUBE_BUTTON};
use crate::config::{DOKKAEBI_HEIGHT, ORES_PICKED_TEXT};
use crate::logic::game::Game;
use crate::logic::gathering::Material;
use crate::logic::monster_world::{MonsterWorldEvent, RainOre};
use crate::logic::sound::Sfx;
use crate::logic::world::nearest_copy;
use macroquad::prelude::*;

/// 캐는 큐브, 잡은 도깨비 수, 다이아레어라이트 갑옷, 도깨비 방망이, 도깨비 감투, 도깨비 상점 주인 (`CubePicture` 순서).
/// 주인(96×128)만 빼고 48×48 픽셀 그림이라 48로 그릴 때 가장 또렷하다.
const PATHS: [&str; 6] = [
    "assets/sprites/cube/cube.png",
    "assets/sprites/cube/caught.png",
    "assets/sprites/cube/armor.png",
    "assets/sprites/dokkaebi-shop/club.png",
    "assets/sprites/dokkaebi-shop/hat.png",
    "assets/sprites/dokkaebi-shop/keeper.png",
];
pub const PICTURE_SIZE: f32 = 48.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CubePicture {
    Cube,
    Caught,
    Armor,
    Club,
    Hat,
    Shopkeeper,
}

impl CubePicture {
    pub fn path(self) -> &'static str {
        PATHS[self as usize]
    }
}

/// 못 받은 그림은 비어 있고 그 그림만 안 그린다.
pub struct CubeArt {
    pictures: Vec<Option<Texture2D>>,
}

impl CubeArt {
    pub const COUNT: usize = PATHS.len();

    pub fn paths() -> impl Iterator<Item = String> {
        PATHS.into_iter().map(String::from)
    }

    pub fn from_files(files: Vec<FileResult>) -> CubeArt {
        let pictures = files
            .into_iter()
            .map(|file| {
                let image = Image::from_file_with_format(&file.ok()?, Some(ImageFormat::Png)).ok()?;
                let texture = Texture2D::from_image(&image);
                texture.set_filter(FilterMode::Nearest);
                Some(texture)
            })
            .collect();
        CubeArt { pictures }
    }

    pub fn picture(&self, picture: CubePicture) -> Option<&Texture2D> {
        self.pictures.get(picture as usize)?.as_ref()
    }
}

/// 그림 하나를 가운데 `c`에 48 크기로.
pub fn draw_picture(art: &CubeArt, picture: CubePicture, c: Vec2, alpha: f32) {
    draw_picture_sized(art, picture, c, PICTURE_SIZE, alpha);
}

/// 그림 하나를 가운데 `c`에, 높이 `height`로.
pub fn draw_picture_sized(art: &CubeArt, picture: CubePicture, c: Vec2, height: f32, alpha: f32) {
    if let Some(texture) = art.picture(picture) {
        let size = vec2(height * texture.width() / texture.height(), height);
        let params = DrawTextureParams { dest_size: Some(size), ..Default::default() };
        draw_texture_ex(texture, c.x - size.x / 2.0, c.y - size.y / 2.0, Color { a: alpha, ..WHITE }, params);
    }
}

// ---- 땅의 큐브와 떨어지는 광석 (몬스터 세계 좌표) ----

/// 땅의 큐브들. 그림 아래 끝이 땅에 닿는다. 멀리서도 눈에 띄게 별 하나가 천천히 반짝인다.
pub fn draw_cubes(art: &CubeArt, game: &Game, view_x: f32, t: f32) {
    for (i, cube) in game.cubes_here().iter().enumerate() {
        let r = nearest_copy(*cube, view_x);
        if !on_screen(r, view_x) {
            continue;
        }
        let c = vec2(r.center().x, r.bottom() - PICTURE_SIZE / 2.0);
        draw_picture(art, CubePicture::Cube, c, 1.0);
        let shine = glow_pulse(t * 0.6 + i as f32 * 0.4);
        draw_star(c + vec2(22.0, -24.0), 4.0 + 5.0 * shine, t * 0.5, Color { a: 0.3 + 0.7 * shine, ..STAR });
    }
}

const STAR: Color = Color::new(1.0, 0.95, 0.60, 1.0);
/// 떨어지는 동안 광석 위로 보이는 옅은 꼬리 길이
const RAIN_TAIL: f32 = 46.0;

/// 광석 비: 떨어지는 동안은 옅은 꼬리, 땅에 놓이면 별이 하나씩 천천히 반짝인다.
pub fn draw_rain(ores: &[RainOre], ground_y: f32, view_x: f32, t: f32) {
    for (i, ore) in ores.iter().enumerate() {
        let r = nearest_copy(ore.rect, view_x);
        if !on_screen(r, view_x) {
            continue;
        }
        let c = r.center();
        if r.bottom() < ground_y - 0.5 {
            draw_triangle(vec2(c.x - 7.0, c.y), vec2(c.x + 7.0, c.y), vec2(c.x, c.y - RAIN_TAIL), Color { a: 0.35, ..STAR });
        }
        draw_material_icon(ore.what, c, r.w);
        let shine = glow_pulse(t * 0.7 + i as f32 * 0.37);
        draw_star(c + vec2(r.w * 0.35, -r.h * 0.4), 3.0 + 5.0 * shine, t + i as f32, Color { a: shine, ..STAR });
    }
}

fn on_screen(r: Rect, view_x: f32) -> bool {
    (r.center().x - view_x).abs() < VIRTUAL_WIDTH / 2.0 + PICTURE_SIZE
}

// ---- 큐브 쓰기 버튼 ----

/// 큐브 버튼을 보일지: 몬스터 세계에 있고 큐브가 있을 때만. PC도 같은 자리에 키와 함께 보인다.
pub fn button_shown(game: &Game) -> bool {
    game.is_in_monster_world() && game.gathering.bag.cubes > 0
}

/// 쓸 수 있으면 큐브를 쓰고 None, 아니면 쓰지 않고 까닭 글. PC 키, 폰 버튼, 가방 칸이 모두 이 길이다.
pub fn use_cube_or_why(game: &mut Game) -> Option<&'static str> {
    if let Some(reason) = game.why_cant_use_cube() {
        return Some(reason.text());
    }
    game.use_cube();
    None
}

/// PC 키로 쓸 때: 큐브가 없는 보통 세상에서는 아무 글도 띄우지 않는다 (큐브를 모르는 사람이 눌러도 전과 같게).
pub fn use_cube_by_key(game: &mut Game) -> Option<&'static str> {
    if game.gathering.bag.cubes == 0 && !game.is_in_monster_world() {
        return None;
    }
    use_cube_or_why(game)
}

/// 버튼 안의 큐브 그림과 개수. 폰의 동그라미는 `draw_touch_controls`가 먼저 그린다. PC는 동그라미와 키 글자까지 그린다.
pub fn draw_button_face(text: &TextPainter, art: &CubeArt, count: u32, touch_mode: bool) {
    let c = CUBE_BUTTON.center;
    if !touch_mode {
        draw_circle(c.x, c.y, CUBE_BUTTON.radius - 6.0, PANEL);
    }
    draw_picture(art, CubePicture::Cube, c - vec2(0.0, 4.0), 1.0);
    text.centered(&count.to_string(), c.x + 24.0, c.y + 32.0, 28.0, WHITE);
    if !touch_mode {
        draw_key_mark(text, c - vec2(28.0, 26.0));
    }
}

/// 큐브 쓰는 PC 키 글자 동그라미 (버튼과 가방 칸)
pub fn draw_key_mark(text: &TextPainter, c: Vec2) {
    draw_circle(c.x, c.y, 12.0, Color::new(1.0, 0.62, 0.15, 1.0));
    text.centered(super::input::CUBE_KEY.1, c.x, c.y + 7.0, 20.0, WHITE);
}

// ---- 도깨비가 쏙 들어가는 모습, 주운 광석 글 ----

/// 큐브가 머리 위에 나타나는 초, 도깨비마다 늦게 출발하는 초, 하나가 날아가는 초, 다 보이고 사라지기까지
const OPEN_SECONDS: f32 = 0.15;
const STAGGER_SECONDS: f32 = 0.025;
const FLY_SECONDS: f32 = 0.55;
const CATCH_SECONDS: f32 = 1.6;
const CLOSE_SECONDS: f32 = 0.25;
/// 큐브 가운데가 몸 네모 위로 떠 있는 높이 (안테나와 모자 위)
const CUBE_ABOVE: f32 = 62.0;
/// 다 들어갔을 때 도깨비 크기 (처음의 몇 배)
const SMALLEST: f32 = 0.1;
/// 화면 밖 도깨비는 가장자리에서 이만큼 밖에서 날아온다
const EDGE: f32 = 40.0;

/// 주운 개수 글이 보이는 초. 그 안에 또 주우면 개수가 이어진다.
const PICKED_SECONDS: f32 = 1.8;
const PICKED_SIZE: f32 = 28.0;
/// 주운 글 바닥선이 몸 네모 위로 떠 있는 높이
const PICKED_ABOVE: f32 = 50.0;

#[derive(Debug, Default)]
struct Catch {
    age: f32,
    /// 잡힌 도깨비가 있던 몸 가운데 (가까운 순서)
    from: Vec<Vec2>,
}

#[derive(Debug, Default)]
pub struct CubeView {
    catches: Vec<Catch>,
    /// (마지막에 주운 것, 이어서 주운 개수, 지난 초)
    picked: Option<(Material, u32, f32)>,
    picked_waits: bool,
}

impl CubeView {
    pub fn on_event(&mut self, event: MonsterWorldEvent) {
        match event {
            MonsterWorldEvent::CubeUsed { .. } => self.catches.push(Catch::default()),
            MonsterWorldEvent::DokkaebiCaught { at } => {
                if let Some(catch) = self.catches.last_mut() {
                    catch.from.push(at);
                }
            }
            MonsterWorldEvent::OrePicked { what, .. } => {
                let before = self.picked.map_or(0, |(_, count, _)| count);
                self.picked = Some((what, before + 1, 0.0));
            }
            _ => {}
        }
    }

    /// `big_words`: 큰 글이 떠 있다. 주운 개수 글은 바로 아래라 겹치므로, 그동안 세기만 하고 큰 글이 끝나면 보인다.
    pub fn update(&mut self, dt: f32, big_words: bool) {
        for catch in &mut self.catches {
            catch.age += dt;
        }
        self.catches.retain(|c| c.age < CATCH_SECONDS);
        self.picked_waits = big_words;
        let dt = if big_words { 0.0 } else { dt };
        self.picked = self.picked.map(|(what, count, age)| (what, count, age + dt)).filter(|(.., age)| *age < PICKED_SECONDS);
    }

    /// 주인공 다음에 그린다 (몬스터 세계 좌표). `dokkaebi`는 도깨비 옆모습, `tint`는 밤 빛.
    pub fn draw(&self, text: &TextPainter, art: &CubeArt, dokkaebi: Option<&Texture2D>, player: Rect, camera_left: f32, tint: Color) {
        let target = vec2(player.center().x, player.y - CUBE_ABOVE);
        for catch in &self.catches {
            if let Some(picture) = dokkaebi {
                draw_flights(catch, picture, target, camera_left, tint);
            }
            let alpha = (catch.age / OPEN_SECONDS).min((CATCH_SECONDS - catch.age) / CLOSE_SECONDS).clamp(0.0, 1.0);
            let picture = if catch.age < all_in_at(catch.from.len()) { CubePicture::Cube } else { CubePicture::Caught };
            draw_picture(art, picture, target, alpha);
        }
        if let Some((what, count, age)) = self.picked.filter(|_| !self.picked_waits) {
            let alpha = ((PICKED_SECONDS - age) / 0.4).clamp(0.0, 1.0);
            let words = ORES_PICKED_TEXT.replace("{}", &count.to_string());
            let width = text.width(&words, PICKED_SIZE);
            let baseline = player.y - PICKED_ABOVE;
            draw_material_icon(what, vec2(player.center().x - width / 2.0 - 22.0, baseline - 10.0), 26.0);
            text.centered(&words, player.center().x, baseline, PICKED_SIZE, Color { a: alpha, ..WHITE });
        }
    }

    /// 주운 개수 글이 떠 있다. 머리 위 같은 자리라 그동안 "쿵!" 표시는 쉰다.
    pub fn shows_picked(&self) -> bool {
        self.picked.is_some()
    }

    #[cfg(test)]
    pub fn catching(&self) -> usize {
        self.catches.iter().map(|c| c.from.len()).sum()
    }
}

/// 잡힌 `count`마리가 모두 들어간 때 (큐브를 쓴 뒤 초)
fn all_in_at(count: usize) -> f32 {
    OPEN_SECONDS + STAGGER_SECONDS * count.saturating_sub(1) as f32 + FLY_SECONDS
}

/// `index`번째 도깨비가 날아간 만큼 (0 제자리 ~ 1 큐브 안). 처음엔 천천히, 끝은 쏙.
fn flight(age: f32, index: usize) -> f32 {
    let t = ((age - OPEN_SECONDS - STAGGER_SECONDS * index as f32) / FLY_SECONDS).clamp(0.0, 1.0);
    t * t
}

/// 날기 시작하는 x: 화면 밖에서 잡힌 도깨비는 가까운 쪽 가장자리로 당긴다.
fn start_x(x: f32, camera_left: f32) -> f32 {
    near_view(camera_left + VIRTUAL_WIDTH / 2.0, x).clamp(camera_left - EDGE, camera_left + VIRTUAL_WIDTH + EDGE)
}

fn draw_flights(catch: &Catch, picture: &Texture2D, target: Vec2, camera_left: f32, tint: Color) {
    let (height, feet_drop) = dokkaebi_picture_size(DOKKAEBI_SPRITE_HEIGHT);
    let size = vec2(height * picture.width() / picture.height(), height);
    // 그림 가운데가 몸 가운데보다 이만큼 위에 있다
    let lift = height / 2.0 - DOKKAEBI_HEIGHT / 2.0 - feet_drop;
    // 먼 도깨비부터 그려서 가까운 도깨비가 위에 온다
    for (i, at) in catch.from.iter().enumerate().rev() {
        let p = flight(catch.age, i);
        if p >= 0.999 {
            continue;
        }
        let from = vec2(start_x(at.x, camera_left), at.y - lift);
        let c = from.lerp(target, p);
        let size = size * lerp(1.0, SMALLEST, p);
        let side = if from.x < target.x { 1.0 } else { -1.0 };
        let params = DrawTextureParams { dest_size: Some(size), rotation: side * p * 1.2, flip_x: side < 0.0, ..Default::default() };
        draw_texture_ex(picture, c.x - size.x / 2.0, c.y - size.y / 2.0, tint, params);
    }
}

/// 몬스터 세계 일의 효과음. 새 소리 파일 없이 있는 것을 다시 쓴다.
pub fn sfx_for_monster_world_event(event: &MonsterWorldEvent) -> Option<Sfx> {
    match event {
        MonsterWorldEvent::CubeMined { .. } => Some(Sfx::MineDone),
        MonsterWorldEvent::CubeUsed { .. } | MonsterWorldEvent::LeftOresPutInBag { .. } => Some(Sfx::ItemPickup),
        MonsterWorldEvent::AllDefeated { .. } => Some(Sfx::RareItemWow),
        MonsterWorldEvent::OrePicked { what, .. } => Some(if what.is_precious() { Sfx::GemSparkle } else { Sfx::ItemPickup }),
        MonsterWorldEvent::DokkaebiCaught { .. }
        | MonsterWorldEvent::Arrived { .. }
        | MonsterWorldEvent::PlaceEntered { .. }
        | MonsterWorldEvent::HotBridge { .. }
        | MonsterWorldEvent::ReturnGateOpened { .. }
        | MonsterWorldEvent::Returned { .. }
        | MonsterWorldEvent::LeftByGate { .. } => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{CUBE_CATCH_MOST, USE_ONLY_IN_MONSTER_WORLD_TEXT};
    use crate::logic::character::CharacterKind;
    use crate::view::hud::{HELD_SLOT, POCKET_CELL, ROW_MID_Y};
    use crate::view::qa::QA_BADGE;
    use crate::view::touch::{button_at, button_touches_rect, play_buttons_with_mine, ButtonKind, BACK_BUTTON};

    const TICK: f32 = 1.0 / 60.0;

    #[test]
    fn pictures_are_the_chosen_ones_and_48() {
        let originals = ["gol-cube/game-48.png", "dokkaebi-cube-caught/icon.png", "diarare-armor/icon.png", "dokkaebi-shop/club-b.png", "dokkaebi-shop/hat-b.png", "dokkaebi/dokkaebi-front-96x128.png"];
        assert_eq!(originals.len(), PATHS.len());
        for (path, original) in CubeArt::paths().zip(originals) {
            let bytes = std::fs::read(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap_or_else(|_| panic!("{path}"));
            let source = std::fs::read(format!("{}/../art/three/{original}", env!("CARGO_MANIFEST_DIR"))).unwrap_or_else(|_| panic!("{original}"));
            assert_eq!(bytes, source, "{path}");
            let image = Image::from_file_with_format(&bytes, Some(ImageFormat::Png)).expect("PNG");
            let size = if path.ends_with("keeper.png") { (96.0, 128.0) } else { (PICTURE_SIZE, PICTURE_SIZE) };
            assert_eq!((image.width as f32, image.height as f32), size, "{path}");
        }
    }

    #[test]
    fn twenty_dokkaebis_go_in_one_by_one_in_about_a_second() {
        let last = CUBE_CATCH_MOST - 1;
        assert!((0..CUBE_CATCH_MOST).all(|i| flight(0.0, i) == 0.0), "처음에는 있던 자리 그대로");
        assert!(flight(0.4, 0) > flight(0.4, last), "가까운 도깨비가 먼저");
        assert!(flight(all_in_at(CUBE_CATCH_MOST), last) > 0.999);
        assert!((0.6..=1.3).contains(&all_in_at(CUBE_CATCH_MOST)) && all_in_at(CUBE_CATCH_MOST) + CLOSE_SECONDS < CATCH_SECONDS);
        for i in [0, last] {
            let steps: Vec<f32> = (0..120).map(|f| flight(f as f32 * TICK, i)).collect();
            assert!(steps.windows(2).all(|w| w[1] >= w[0] && w[1] - w[0] < 0.08), "뒤로 가거나 뛰어넘지 않는다");
        }
    }

    #[test]
    fn dokkaebis_off_the_screen_fly_in_from_the_near_edge() {
        let left = 21_000.0;
        assert_eq!(start_x(left + 300.0, left), left + 300.0);
        assert_eq!(start_x(left - 230.0, left), left - EDGE);
        assert_eq!(start_x(left + VIRTUAL_WIDTH + 230.0, left), left + VIRTUAL_WIDTH + EDGE);
    }

    #[test]
    fn catches_end_and_picked_ores_are_counted_together() {
        let mut v = CubeView::default();
        let at = vec2(21_000.0, 400.0);
        v.on_event(MonsterWorldEvent::CubeUsed { at, caught: 2 });
        v.on_event(MonsterWorldEvent::DokkaebiCaught { at });
        v.on_event(MonsterWorldEvent::DokkaebiCaught { at });
        assert_eq!(v.catching(), 2);
        for what in [Material::Iron, Material::Gold, Material::Ruby] {
            v.on_event(MonsterWorldEvent::OrePicked { what, at });
            v.update(0.5, false);
        }
        assert_eq!(v.picked.map(|(what, count, _)| (what, count)), Some((Material::Ruby, 3)), "이어서 주우면 글 하나에 모인다");
        v.update(CATCH_SECONDS, true);
        assert_eq!(v.catching(), 0);
        assert!(v.shows_picked() && v.picked_waits, "큰 글이 끝날 때까지 기다린다");
        v.update(PICKED_SECONDS, false);
        assert!(!v.shows_picked());
        v.on_event(MonsterWorldEvent::OrePicked { what: Material::Iron, at });
        assert_eq!(v.picked.map(|(_, count, _)| count), Some(1), "한참 뒤에는 새로 센다");
    }

    #[test]
    fn button_only_with_a_cube_in_the_monster_world() {
        let mut g = Game::new(CharacterKind::Niro, 7);
        assert_eq!(use_cube_by_key(&mut g), None, "큐브를 모르는 사람이 4를 눌러도 글이 없다");
        g.put_cubes_in_bag();
        assert!(!button_shown(&g));
        assert_eq!(use_cube_by_key(&mut g), Some(USE_ONLY_IN_MONSTER_WORLD_TEXT));
        assert!(g.go_to_monster_world());
        assert!(button_shown(&g));
        let before = g.gathering.bag.cubes;
        assert_eq!(use_cube_by_key(&mut g), None);
        assert_eq!(g.gathering.bag.cubes, before - 1);
        g.gathering.bag.cubes = 0;
        assert!(!button_shown(&g));
        assert!(use_cube_by_key(&mut g).is_some(), "몬스터 세계에서는 없다고 알려 준다");
    }

    #[test]
    fn button_is_big_and_apart_from_the_others() {
        let b = CUBE_BUTTON;
        assert!(b.radius * 2.0 * (360.0 / 540.0) >= 48.0, "740×360에서 48 화면 픽셀");
        assert!(b.center.x + b.radius <= VIRTUAL_WIDTH);
        for other in play_buttons_with_mine(true, true) {
            assert!(other.center.distance(b.center) > other.radius + b.radius, "{:?}", other.kind);
            // 겹치는 여유 자리에서도 그림이 보이는 곳은 그 버튼이 눌린다
            let buttons = [play_buttons_with_mine(true, true), vec![b]].concat();
            let toward = (other.center - b.center).normalize();
            assert_eq!(button_at(&buttons, b.center + toward * (b.radius - 1.0)), Some(ButtonKind::Cube));
            assert_eq!(button_at(&buttons, other.center - toward * (other.radius - 1.0)), Some(other.kind));
        }
        assert!(b.center.y - QA_BADGE.bottom() > b.radius + 8.0, "QA 표 아래");
        for r in [HELD_SLOT, BACK_BUTTON, crate::view::bag::bag_button_rect(true)] {
            assert!(!button_touches_rect(&b, r), "{r:?}");
        }
        assert!(b.center.y - b.radius > ROW_MID_Y + POCKET_CELL);
    }

    #[test]
    fn sounds_reuse_files_we_have() {
        let at = Vec2::ZERO;
        for event in [
            MonsterWorldEvent::CubeMined { at },
            MonsterWorldEvent::CubeUsed { at, caught: 1 },
            MonsterWorldEvent::AllDefeated { at },
            MonsterWorldEvent::OrePicked { what: Material::Ruby, at },
            MonsterWorldEvent::LeftOresPutInBag { count: 1 },
        ] {
            assert!(sfx_for_monster_world_event(&event).and_then(Sfx::file_name).is_some(), "{event:?}");
        }
    }
}
