//! 안테나 그림 (US-151, 로건): 맵·동굴·가방에서 부드럽게 빛나는 안테나. 모양은 아이가 마음에 든다고 한 그림 그대로다 (D124).
//! 어디에 있고 주울 수 있는지는 logic(`Game::antenna_here`)이 정하고, 여기는 보여 주기만 한다.
//! 꺼진 그림 위에 빛나는 그림을 천천히 진해졌다 옅어졌다 겹쳐 그린다. 막대가 어두워서 밤에도 보이게 뒤에 둥근 빛을 깐다.

use super::assets::FileResult;
use super::touch::draw_star;
use crate::config::ANTENNA_BEEP_SECONDS;
use crate::logic::antenna::AntennaPlace;
use crate::logic::game::Game;
use macroquad::prelude::*;

/// 그림 파일 (꺼진 모습, 빛나는 모습). 원본은 `art/three/antenna/`.
const PATHS: [&str; 2] = ["assets/sprites/antenna/antenna-idle.png", "assets/sprites/antenna/antenna-glow.png"];
/// 그림 한 장의 가로·세로와 막대 끝(땅에 닿는 곳) 아래 빈 줄 수 (그림 픽셀)
const ART_SIZE: f32 = 96.0;
const ART_EMPTY_ROWS_BELOW: f32 = 4.0;
/// 노란 고리 가운데가 그림 위에서 얼마나 내려와 있는지 (그림 높이의 몇 배)
const RING_CENTER: f32 = 0.27;
/// 한 번 밝아졌다 옅어지는 데 걸리는 초. 1초에 한 번보다 훨씬 느려서 번쩍이지 않는다.
const SHINE_SECONDS: f32 = 2.6;
/// 가장 옅을 때도 이만큼은 빛난다
const SHINE_MIN: f32 = 0.35;
const LIGHT: Color = Color::new(1.0, 0.88, 0.42, 1.0);
/// 뒤에 까는 둥근 빛: 가장 작은·큰 반지름(그림 크기의 몇 배), 겹 수, 가장 밝을 때 한 겹의 진하기.
/// 여러 겹이라 가운데가 밝고 가장자리는 테 없이 옅어진다.
const HALO_RADIUS: (f32, f32) = (0.25, 0.85);
const HALO_RINGS: usize = 10;
const HALO_ALPHA: f32 = 0.06;

/// "삐삐" 글과 반짝임이 한 번 보이는 초
const BEEP_SHOW_SECONDS: f32 = 0.7;

/// 안테나 힌트 (US-162): 가까이 가면 "삐삐"와 반짝임이 가까울수록 자주 나온다. 얼마나 가까운지는 `Game::antenna_hint`가 정한다.
#[derive(Debug, Default)]
pub struct AntennaBeep {
    /// 이번 "삐삐"가 시작되고 지난 초. 힌트가 없으면 None.
    age: Option<f32>,
}

impl AntennaBeep {
    /// 프레임마다 한 번. 창이 열렸거나 판이 끝났으면 `hint`에 None을 넣는다.
    pub fn update(&mut self, dt: f32, hint: Option<f32>) {
        self.age = hint.map(|near| match self.age {
            Some(age) if age + dt < beep_every(near) => age + dt,
            _ => 0.0,
        });
    }

    /// 지금 보이는 진하기 (0~1). 부드럽게 나타났다 사라진다. 쉬는 동안은 None.
    pub fn strength(&self) -> Option<f32> {
        let age = self.age.filter(|age| *age < BEEP_SHOW_SECONDS)?;
        Some((age / BEEP_SHOW_SECONDS * std::f32::consts::PI).sin().max(0.0))
    }
}

/// `near`(0 = 끝자락, 1 = 바로 앞)일 때 "삐삐" 사이의 초.
fn beep_every(near: f32) -> f32 {
    let (far, close) = ANTENNA_BEEP_SECONDS;
    far + (close - far) * near.clamp(0.0, 1.0)
}

/// 반짝일 자리 (지금 있는 곳의 좌표): 안테나, 안테나가 동굴 안인데 밖에 있으면 동굴 입구.
pub fn beep_spot(game: &Game) -> Option<Rect> {
    match game.antenna_here() {
        Some(r) => Some(r),
        None if game.antenna_place() == Some(AntennaPlace::Cave) && !game.in_cave => game.world.cave_entrance(),
        None => None,
    }
}

/// 자리 `r` 위쪽 둘레에 별 다섯 개가 커졌다 작아진다.
pub fn draw_beep_sparkles(r: Rect, strength: f32) {
    let c = r.center();
    for i in 0..5 {
        let a = std::f32::consts::PI * (1.0 + (i as f32 + 0.5) / 5.0);
        let at = c + vec2(a.cos() * (r.w * 0.5 + 16.0), a.sin() * (r.h * 0.5 + 16.0));
        draw_star(at, 5.0 + 8.0 * strength, a, Color { a: strength, ..LIGHT });
    }
}

/// 안테나 그림 두 장. 못 받은 그림은 비어 있고 그 장만 안 그린다.
pub struct AntennaArt {
    pictures: Vec<Option<Texture2D>>,
}

impl AntennaArt {
    pub const COUNT: usize = PATHS.len();

    pub fn paths() -> impl Iterator<Item = String> {
        PATHS.into_iter().map(String::from)
    }

    pub fn from_files(files: Vec<FileResult>) -> AntennaArt {
        let pictures = files
            .into_iter()
            .map(|file| {
                let image = Image::from_file_with_format(&file.ok()?, Some(ImageFormat::Png)).ok()?;
                let texture = Texture2D::from_image(&image);
                texture.set_filter(FilterMode::Linear); // 96 그림을 48로 줄여 그려서 부드럽게
                Some(texture)
            })
            .collect();
        AntennaArt { pictures }
    }
}

/// 빛의 세기 (`SHINE_MIN`..=1). 천천히 오르내린다.
fn shine(t: f32) -> f32 {
    let wave = 0.5 - 0.5 * (t * std::f32::consts::TAU / SHINE_SECONDS).cos();
    SHINE_MIN + (1.0 - SHINE_MIN) * wave
}

/// 몸 네모 `r`에 놓인 안테나 그림의 자리: 막대 끝이 네모 아래(땅)에 닿게 그림 아래 빈 줄만큼 내린다.
fn picture_rect(r: Rect) -> Rect {
    let drop = r.h * ART_EMPTY_ROWS_BELOW / ART_SIZE;
    Rect { y: r.y + drop, ..r }
}

/// 땅에 놓인 안테나 (맵이나 동굴 좌표). `r`은 그릴 자리로 옮긴 `Game::antenna_here`. 밤에도 어두워지지 않는다.
pub fn draw_antenna(art: &AntennaArt, r: Rect, t: f32) {
    let p = picture_rect(r);
    let ring = vec2(p.center().x, p.y + p.h * RING_CENTER);
    let light = shine(t);
    for i in 0..HALO_RINGS {
        let radius = HALO_RADIUS.0 + (HALO_RADIUS.1 - HALO_RADIUS.0) * i as f32 / (HALO_RINGS - 1) as f32;
        draw_circle(ring.x, ring.y, radius * r.w, Color { a: HALO_ALPHA * light, ..LIGHT });
    }
    draw_pictures(art, p, light);
}

/// 가방 칸 안의 안테나: 가운데 `c`, 가로·세로 `size`. 칸 밖으로 나가는 둥근 빛은 없다.
pub fn draw_antenna_icon(art: &AntennaArt, c: Vec2, size: f32, t: f32) {
    draw_pictures(art, Rect::new(c.x - size / 2.0, c.y - size / 2.0, size, size), shine(t));
}

fn draw_pictures(art: &AntennaArt, r: Rect, light: f32) {
    for (picture, alpha) in art.pictures.iter().zip([1.0, light]) {
        if let Some(picture) = picture {
            draw_texture_ex(picture, r.x, r.y, Color { a: alpha, ..WHITE }, DrawTextureParams { dest_size: Some(r.size()), ..Default::default() });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{ANTENNA_HINT_RANGE, ANTENNA_SIZE};
    use crate::logic::character::CharacterKind;

    /// `near`로 `seconds`초 동안 "삐삐"가 몇 번 시작하는지
    fn beeps_in(near: f32, seconds: u32) -> usize {
        let mut beep = AntennaBeep::default();
        let shown: Vec<bool> = (0..seconds * 60)
            .map(|_| {
                beep.update(1.0 / 60.0, Some(near));
                beep.strength().is_some()
            })
            .collect();
        shown.iter().enumerate().filter(|(i, on)| **on && (*i == 0 || !shown[i - 1])).count()
    }

    #[test]
    fn beeps_more_often_when_nearer_but_never_flashes() {
        let (far, middle, close) = (beeps_in(0.0, 20), beeps_in(0.5, 20), beeps_in(1.0, 20));
        assert!(far >= 5 && far < middle && middle < close, "{far} {middle} {close}");
        assert!(close <= 21, "1초에 한 번보다 자주 번쩍이지 않는다: {close}");
    }

    #[test]
    fn beep_stops_at_once_without_a_hint() {
        let mut beep = AntennaBeep::default();
        assert_eq!(beep.strength(), None);
        beep.update(0.1, Some(0.5));
        beep.update(0.1, Some(0.5));
        assert!(beep.strength().is_some());
        beep.update(0.1, None);
        assert_eq!(beep.strength(), None, "줍거나 창이 열리면 바로 멈춘다");
    }

    #[test]
    fn sparkles_are_on_the_antenna_or_on_the_cave_door() {
        let games: Vec<Game> = (0..40).map(|seed| Game::new(CharacterKind::Niro, seed)).collect();
        let in_cave = games.iter().find(|g| g.antenna_place() == Some(AntennaPlace::Cave)).expect("동굴 안");
        assert_eq!(beep_spot(in_cave), in_cave.world.cave_entrance());
        let outside = games.iter().find(|g| g.antenna_here().is_some()).expect("밖");
        assert_eq!(beep_spot(outside), outside.antenna_here());
        // 힌트가 있으면 반짝일 자리도 늘 있다
        for mut game in games {
            let x = beep_spot(&game).expect("자리").center().x;
            game.player.pos.x = x - ANTENNA_HINT_RANGE / 2.0;
            assert!(game.antenna_hint().is_some());
        }
    }

    #[test]
    fn shine_is_slow_and_never_goes_out() {
        let frames: Vec<f32> = (0..=600).map(|i| shine(i as f32 / 60.0)).collect();
        assert!(frames.iter().all(|a| (SHINE_MIN - 0.001..=1.001).contains(a)), "늘 조금은 빛난다");
        assert!(frames.iter().any(|a| *a > 0.99) && frames.iter().any(|a| *a < SHINE_MIN + 0.01), "밝아졌다 옅어진다");
        assert!(frames.windows(2).all(|w| (w[1] - w[0]).abs() < 0.02), "한 프레임에 확 바뀌지 않는다");
        let peaks: Vec<usize> = (1..600).filter(|i| frames[*i] > frames[i - 1] && frames[*i] >= frames[i + 1]).collect();
        assert!(peaks.len() >= 3 && peaks.windows(2).all(|w| w[1] - w[0] > 120), "가장 밝은 때가 2초보다 드물다: {peaks:?}");
    }

    #[test]
    fn art_files_are_96_and_the_rod_touches_the_ground() {
        for path in AntennaArt::paths() {
            let bytes = std::fs::read(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap_or_else(|_| panic!("{path}"));
            let image = Image::from_file_with_format(&bytes, Some(ImageFormat::Png)).expect("PNG");
            assert_eq!((image.width as f32, image.height as f32), (ART_SIZE, ART_SIZE), "{path}");
            let last = image.get_image_data().iter().enumerate().filter(|(_, p)| p[3] > 0).map(|(i, _)| i / image.width as usize).max().unwrap();
            let r = Rect::new(100.0, 372.0, ANTENNA_SIZE, ANTENNA_SIZE);
            let foot = picture_rect(r).y + (last + 1) as f32 / ART_SIZE * r.h;
            assert!((foot - r.bottom()).abs() < 0.01, "{path} 막대 끝 {foot}, 땅 {}", r.bottom());
        }
    }
}
