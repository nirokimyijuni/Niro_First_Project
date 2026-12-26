//! 저승문 그림 (US-152, 로건): 안테나를 쓰면 땅에 서는 문. 그림은 아이가 고른 b다 (`art/three/jeoseungmun/front-b.png`).
//! 언제 어디에 열리고 닫히는지는 logic(`Game::gate_here`)이 정하고, 여기는 보여 주기만 한다.
//! 문 그림은 열려 있는 동안 바뀌지 않는다 (아이 결정). 생길 때 서서히 나타나고, 닫힐 때 서서히 사라진다.

use super::assets::FileResult;
use crate::config::{GATE_HEIGHT, GATE_WIDTH};
use macroquad::prelude::*;

const PATH: &str = "assets/sprites/gate/gate.png";
/// 그림 크기, 빛나는 입구의 가운데 x, 땅에 닿는 아래 끝 y (그림 픽셀)
const ART_SIZE: Vec2 = Vec2::new(208.0, 192.0);
const ART_ENTRANCE_X: f32 = 103.5;
const ART_BOTTOM: f32 = 187.0;
/// 맵에 그리는 배율. 1배라서 입구에 몸이 넉넉히 들어가고, 지붕은 logic의 문 네모 밖으로 조금 나간다 (막는 것이 아니라 그림뿐이다).
const DRAW_SCALE: f32 = 1.0;
/// 나타나고 사라지는 데 걸리는 초
const APPEAR_SECONDS: f32 = 0.6;
const FADE_SECONDS: f32 = 1.4;
/// 밤에 문이 눈에 띄게 뒤에 까는 둥근 빛 (안테나와 같은 방법, 커서 겹을 더 촘촘히). 깜박이지 않는다.
const LIGHT: Color = Color::new(1.0, 0.98, 0.90, 1.0);
const HALO_RADIUS: (f32, f32) = (0.40, 0.85);
const HALO_RINGS: usize = 28;
const HALO_ALPHA: f32 = 0.0125;

/// 저승문 그림. 못 받았으면 비어 있고 빛만 보인다.
pub struct GateArt {
    picture: Option<Texture2D>,
}

impl GateArt {
    pub const COUNT: usize = 1;

    pub fn paths() -> impl Iterator<Item = String> {
        std::iter::once(PATH.to_string())
    }

    pub fn from_files(files: Vec<FileResult>) -> GateArt {
        let picture = files.into_iter().next().and_then(Result::ok).and_then(|bytes| {
            let image = Image::from_file_with_format(&bytes, Some(ImageFormat::Png)).ok()?;
            let texture = Texture2D::from_image(&image);
            texture.set_filter(FilterMode::Linear);
            Some(texture)
        });
        GateArt { picture }
    }
}

/// 문이 나타나고 사라지는 진하기. 열리고 닫힌 때는 logic 이벤트로 안다.
#[derive(Debug, Default)]
pub struct GateView {
    /// 열린 뒤 지난 초. 여는 소식을 받기 전에는 None이고 문을 안 그린다 (한 프레임 번쩍 보였다 다시 옅어지지 않게).
    open_age: Option<f32>,
    /// 닫힌 문의 가운데와 닫힌 뒤 지난 초
    closing: Option<(Vec2, f32)>,
}

impl GateView {
    pub fn on_opened(&mut self) {
        *self = GateView { open_age: Some(0.0), closing: None };
    }

    pub fn on_closed(&mut self, at: Vec2) {
        *self = GateView { open_age: None, closing: Some((at, 0.0)) };
    }

    pub fn update(&mut self, dt: f32) {
        self.open_age = self.open_age.map(|age| age + dt);
        self.closing = self.closing.map(|(at, age)| (at, age + dt)).filter(|(_, age)| *age < FADE_SECONDS);
    }

    /// 지금 그릴 문의 네모(맵 좌표)와 진하기 (0~1). `open`은 logic이 준 열린 문의 네모다.
    pub fn shown(&self, open: Option<Rect>) -> Option<(Rect, f32)> {
        if let Some(rect) = open {
            return self.open_age.map(|age| (rect, (age / APPEAR_SECONDS).min(1.0)));
        }
        self.closing.map(|(at, age)| {
            (Rect::new(at.x - GATE_WIDTH / 2.0, at.y - GATE_HEIGHT / 2.0, GATE_WIDTH, GATE_HEIGHT), 1.0 - age / FADE_SECONDS)
        })
    }
}

/// 그림 전체를 그릴 자리: 빛나는 입구가 `gate` 가운데에 오고 문 바닥이 땅에 닿는다.
fn picture_rect(gate: Rect) -> Rect {
    let size = ART_SIZE * DRAW_SCALE;
    Rect::new(gate.center().x - ART_ENTRANCE_X * DRAW_SCALE, gate.bottom() - ART_BOTTOM * DRAW_SCALE, size.x, size.y)
}

/// 저승문. `gate`는 화면에 가까운 자리로 옮긴 문 네모. 밤에도 어두워지지 않아서 입구가 눈에 띈다.
pub fn draw_gate(art: &GateArt, gate: Rect, alpha: f32) {
    let c = gate.center();
    for i in 0..HALO_RINGS {
        let radius = HALO_RADIUS.0 + (HALO_RADIUS.1 - HALO_RADIUS.0) * i as f32 / (HALO_RINGS - 1) as f32;
        draw_circle(c.x, c.y, radius * gate.w, Color { a: HALO_ALPHA * alpha, ..LIGHT });
    }
    if let Some(picture) = &art.picture {
        let r = picture_rect(gate);
        draw_texture_ex(picture, r.x, r.y, Color { a: alpha, ..WHITE }, DrawTextureParams { dest_size: Some(r.size()), ..Default::default() });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TICK: f32 = 1.0 / 60.0;

    #[test]
    fn picture_is_the_chosen_gate_and_stands_on_the_ground() {
        let root = env!("CARGO_MANIFEST_DIR");
        let bytes = std::fs::read(format!("{root}/{PATH}")).expect("문 그림 파일");
        assert_eq!(bytes, std::fs::read(format!("{root}/../art/three/jeoseungmun/front-b.png")).unwrap(), "아이가 고른 b 그대로");
        let image = Image::from_file_with_format(&bytes, Some(ImageFormat::Png)).expect("PNG");
        assert_eq!(vec2(image.width as f32, image.height as f32), ART_SIZE);
        let ink: Vec<Vec2> = (image.get_image_data().iter().enumerate())
            .filter(|(_, p)| p[3] > 0)
            .map(|(i, _)| vec2((i % image.width as usize) as f32, (i / image.width as usize) as f32))
            .collect();
        let edge = |pick: fn(f32, f32) -> f32, start: f32, axis: fn(&Vec2) -> f32| ink.iter().map(axis).fold(start, pick);
        let gate = Rect::new(1000.0, 274.0, GATE_WIDTH, GATE_HEIGHT);
        let p = picture_rect(gate);
        let bottom = p.y + (edge(f32::max, 0.0, |v| v.y) + 1.0) * DRAW_SCALE;
        assert!((bottom - gate.bottom()).abs() < 0.01, "바닥 {bottom}");
        let left = p.x + edge(f32::min, 999.0, |v| v.x) * DRAW_SCALE;
        let right = p.x + (edge(f32::max, 0.0, |v| v.x) + 1.0) * DRAW_SCALE;
        let top = p.y + edge(f32::min, 999.0, |v| v.y) * DRAW_SCALE;
        assert!((left..right).contains(&gate.x) && (left..right).contains(&gate.right()) && top <= gate.y, "문 네모를 덮는다");
        assert!(gate.x - left < 24.0 && right - gate.right() < 24.0 && gate.y - top < 30.0, "네모 밖으로는 조금만 나간다");
    }

    #[test]
    fn appears_and_fades_softly_and_stays_the_same_while_open() {
        let rect = Rect::new(1000.0, 274.0, GATE_WIDTH, GATE_HEIGHT);
        let mut view = GateView::default();
        assert_eq!(view.shown(None), None);
        assert_eq!(view.shown(Some(rect)), None, "여는 소식이 오기 전에는 안 그린다");
        view.on_opened();
        let mut alphas = Vec::new();
        for _ in 0..600 {
            alphas.push(view.shown(Some(rect)).expect("열려 있다").1);
            view.update(TICK);
        }
        assert_eq!(alphas[0], 0.0);
        assert!(alphas[60..].iter().all(|a| *a == 1.0), "다 나타나면 깜박이지 않는다");
        view.on_closed(rect.center());
        for _ in 0..600 {
            let Some((r, alpha)) = view.shown(None) else { break };
            assert_eq!(r, rect, "있던 자리에서 사라진다");
            alphas.push(alpha);
            view.update(TICK);
        }
        assert_eq!(view.shown(None), None, "다 사라졌다");
        assert!(*alphas.last().unwrap() < 0.05);
        assert!(alphas.windows(2).all(|w| (w[1] - w[0]).abs() < 0.05), "한 프레임에 확 바뀌지 않는다");
    }

    #[test]
    fn a_gate_opened_the_next_night_appears_again() {
        let rect = Rect::new(1000.0, 274.0, GATE_WIDTH, GATE_HEIGHT);
        let mut view = GateView::default();
        view.on_closed(vec2(300.0, 300.0));
        view.on_opened();
        assert_eq!(view.shown(Some(rect)), Some((rect, 0.0)));
        assert_eq!(view.shown(None), None, "옛 문은 남지 않는다");
    }
}
