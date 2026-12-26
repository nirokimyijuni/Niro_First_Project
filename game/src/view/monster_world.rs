//! 몬스터 세계 화면 (US-153·157, 로건): 보랏빛 하늘·산·땅, 오가는 하얀 화면, 도착한 뒤 도깨비 첫인사.
//! 언제 오가는지와 도깨비가 하는 일은 logic(`Game`)이 정하고, 여기는 보여 주기만 한다.
//!
//! - 해변 배경처럼 하늘·별·달은 화면에 고정이고, 땅은 카메라를 따라 움직인다. 산 두 겹은 땅보다 천천히 움직인다.
//! - 땅은 `MONSTER_WORLD_WIDTH`마다 이어진다. 산 무늬가 되풀이되는 폭은 그 너비에 느린 비율을 곱한 값이라,
//!   한 바퀴 돌아 카메라가 처음으로 건너뛰어도 같은 그림이다.
//! - 색은 곳마다 조금씩 다르고 `monster_places`가 정한다. 다섯 곳만의 모습(화산, 상점, 바다, 강, 이름표)도 거기서 그린다.
//! - 산의 색은 config.rs의 `MONSTER_WORLD_*_RGB`다. 무서운 것과 할로윈 장식은 넣지 않는다.

use super::monster_places::{self, band, ground_colors_at, view_colors};
use super::places::{draw_strip, hump, GROUND_LIP};
use super::screen::{Letterbox, VIRTUAL_HEIGHT, VIRTUAL_WIDTH};
use super::sky::{self, hash, lerp, mix, ramp, Canvas, GpuCanvas, SkyArt, SkyLook, Tex};
use super::text::TextPainter;
use crate::config::{
    MONSTER_WORLD_HELLO_GAP, MONSTER_WORLD_HELLO_SECONDS, MONSTER_WORLD_SKY_TOP_RGB, MONSTER_WORLD_WIDTH, WHITE_FADE_SECONDS, WHITE_RISE_SECONDS,
};
use macroquad::prelude::*;

/// 산 한 겹. 카메라보다 `follow`배로 움직이고, 폭 `MONSTER_WORLD_WIDTH × follow`마다 되풀이된다.
struct Mountains {
    follow: f32,
    /// (꼭대기 x, 높이, 반폭). x는 0 이상 되풀이되는 폭 미만이고, 띠 한 칸(8)의 배수라야 꼭대기가 깎이지 않는다.
    peaks: &'static [(f32, f32, f32)],
    /// 산 사이를 메우는 낮은 언덕 높이와 물결 수 (되풀이되는 폭 안에서, 정수라야 이음매가 맞는다)
    floor: f32,
    waves: f32,
}

/// 뒤쪽 산. 화면 가운데가 도깨비산이면 800쯤, 화산 1280, 상점 1760, 바다 2240, 강 320이 가운데에 온다 (곳마다 480).
/// 크고 뾰족한 산은 도깨비산에만 있고, 화산과 상점 뒤는 낮고, 바다 뒤는 수평선이 보이게 비운다.
const FAR: Mountains = Mountains {
    follow: 0.25,
    peaks: &[(176.0, 148.0, 230.0), (424.0, 196.0, 230.0), (648.0, 270.0, 280.0), (928.0, 306.0, 300.0), (1184.0, 190.0, 240.0), (1488.0, 140.0, 230.0), (1760.0, 128.0, 240.0)],
    floor: 92.0,
    waves: 8.0,
};
/// 앞쪽 낮은 산과 언덕. 도깨비산이 1120쯤, 강이 160, 상점이 3040에 온다 (곳마다 960). 화산(2080)은 `monster_places`가 같은 빠르기로 따로 그린다.
const NEAR: Mountains = Mountains {
    follow: 0.5,
    peaks: &[(480.0, 150.0, 250.0), (880.0, 122.0, 220.0), (1240.0, 164.0, 270.0), (1520.0, 128.0, 230.0), (2680.0, 84.0, 230.0), (3040.0, 96.0, 260.0), (3400.0, 80.0, 230.0), (4640.0, 88.0, 230.0)],
    floor: 48.0,
    waves: 22.0,
};
const PEAK_SLOPE: f32 = 1.15;

const STARS: u32 = 46;
/// 별이 있는 하늘 아래 끝 y
const STARS_BOTTOM: f32 = 250.0;
const STAR: Color = Color::new(1.0, 0.95, 0.86, 0.8);
/// 구름 (처음 x, 가운데 y, 모양 번호, 크기 배율). 옅은 보라이고 천천히 흐른다.
const CLOUDS: [(f32, f32, usize, f32); 4] = [(120.0, 210.0, 0, 0.62), (430.0, 150.0, 2, 0.8), (720.0, 232.0, 1, 0.5), (980.0, 172.0, 1, 0.7)];
const CLOUD: Color = Color::new(0.74, 0.60, 0.88, 0.45);
const CLOUD_SPEED: f32 = 5.0;
/// 땅 윗면과 조약돌은 땅 색을 이만큼 밝게 한 색이다 (안개 색을 섞는다)
const LIP_LIGHT: f32 = 0.42;
const PEBBLE_LIGHT: f32 = 0.30;
const PEBBLE_EVERY: f32 = 48.0;

fn rgb((r, g, b): (u8, u8, u8)) -> Color {
    Color::from_rgba(r, g, b, 255)
}

impl Mountains {
    fn period(&self) -> f32 {
        MONSTER_WORLD_WIDTH * self.follow
    }

    /// 이 겹의 `x`에서 땅 위로 솟은 높이.
    fn height(&self, x: f32) -> f32 {
        let period = self.period();
        let hills = self.floor * (1.0 + 0.16 * (x / period * self.waves * std::f32::consts::TAU).sin());
        self.peaks
            .iter()
            .map(|&(top, height, half_width)| {
                let from_top = (x - top + period / 2.0).rem_euclid(period) - period / 2.0;
                hump(from_top, 0.0, half_width, height, PEAK_SLOPE)
            })
            .fold(hills, f32::max)
    }

    /// 산 모양을 칠한다. 아래로 갈수록 안개 색이라 앞에 선 도깨비의 어두운 다리가 잘 보인다.
    fn draw(&self, camera_x: f32, ground_y: f32, color: Color, mist: Color) {
        let camera = camera_x * self.follow;
        Letterbox::current().look_at(camera);
        let color_at = |height: f32| mix(mist, color, (height / 150.0).min(1.0));
        draw_strip(camera, |x| ground_y - self.height(x), |_| ground_y, |x| color_at(self.height(x)), |_| mist);
    }
}

/// 하늘 색 줄 (가상 y, 색): 위에서 땅 선까지. 위는 늘 같고 아래쪽만 화면 가운데 `view_x`가 있는 곳을 따라 바뀐다.
pub fn sky_stops(ground_y: f32, view_x: f32) -> Vec<(f32, Color)> {
    let (top, bottom) = (rgb(MONSTER_WORLD_SKY_TOP_RGB), view_colors(view_x).sky);
    const ROWS: usize = 12;
    (0..=ROWS).map(|i| i as f32 / ROWS as f32).map(|t| (t * ground_y, mix(top, bottom, ramp(t, 0.0, 0.9)))).collect()
}

/// 땅 위 `x`의 땅 색 [땅 선 위, 가운데, 깊은 곳]
pub fn ground_colors(x: f32) -> [Color; 3] {
    let colors = ground_colors_at(x);
    [mix(colors.ground, colors.mist, LIP_LIGHT), colors.ground, mix(colors.ground, BLACK, 0.18)]
}

/// 하늘 → 산 두 겹 → 다섯 곳의 모습 → 땅 → 땅에 선 것. 끝나면 카메라가 `camera_x`에 걸려 있다. 달은 원래 맵과 같은 자리라 밤이 얼마나 지났는지 보인다.
pub fn draw_background(art: &SkyArt, text: &TextPainter, look: &SkyLook, ground_y: f32, camera_x: f32) {
    let mut canvas = GpuCanvas { art };
    let view_x = camera_x + VIRTUAL_WIDTH / 2.0;
    canvas.vgradient(0.0, VIRTUAL_WIDTH, &sky_stops(ground_y, view_x));
    for i in 0..STARS {
        let at = vec2(hash(i * 3 + 900) * VIRTUAL_WIDTH, hash(i * 3 + 901) * STARS_BOTTOM);
        let twinkle = 0.7 + 0.3 * (look.time * 1.3 + i as f32 * 2.1).sin();
        let size = 5.0 + hash(i * 3 + 902) * 7.0;
        canvas.image(Tex::Glow, Rect::new(at.x - size / 2.0, at.y - size / 2.0, size, size), Color { a: STAR.a * twinkle, ..STAR });
    }
    if let Some(moon) = look.moon {
        sky::draw_moon(&mut canvas, &moon);
    }
    for (x, y, kind, scale) in CLOUDS {
        let (w, h) = (256.0 * scale, 128.0 * scale);
        let x = (x + look.time * CLOUD_SPEED).rem_euclid(VIRTUAL_WIDTH + w) - w;
        sky::draw_cloud(&mut canvas, kind, Rect::new(x, y - h / 2.0, w, h), CLOUD);
    }
    let colors = view_colors(view_x);
    FAR.draw(camera_x, ground_y, colors.far, colors.mist);
    NEAR.draw(camera_x, ground_y, colors.near, colors.mist);
    Letterbox::current().look_at(camera_x);
    monster_places::draw_behind_ground(&mut canvas, view_x, ground_y, look.time);
    draw_ground(ground_y, camera_x);
    monster_places::draw_on_ground(&mut canvas, text, view_x, ground_y, look.time);
}

fn draw_ground(ground_y: f32, camera_x: f32) {
    // 화면을 흔들 때(쿵) 옆이 비지 않게 양옆으로 조금 더 칠한다
    let (left, right, lip_y) = (camera_x - 40.0, camera_x + VIRTUAL_WIDTH + 40.0, ground_y + GROUND_LIP);
    let shades = |from: usize| move |x: f32| (ground_colors(x)[from], ground_colors(x)[from + 1]);
    band(left, right, 60, |_| ground_y, |_| lip_y, shades(0));
    band(left, right, 60, |_| lip_y, |_| VIRTUAL_HEIGHT + 40.0, shades(1));
    let first = (camera_x / PEBBLE_EVERY).floor() as i32;
    for cell in first..=first + (VIRTUAL_WIDTH / PEBBLE_EVERY) as i32 + 1 {
        let n = pebble_number(cell) * 3;
        let at = vec2((cell as f32 + hash(n)) * PEBBLE_EVERY, lerp(ground_y + GROUND_LIP + 8.0, VIRTUAL_HEIGHT - 8.0, hash(n + 1)));
        let size = 2.5 + hash(n + 2) * 4.0;
        let colors = ground_colors_at(at.x);
        let pebble = mix(colors.ground, colors.mist, PEBBLE_LIGHT);
        draw_ellipse(at.x, at.y, size * 1.6, size * 0.8, 0.0, pebble);
    }
}

/// 조약돌 칸 번호를 땅 너비마다 되풀이한다 (이음매를 건너도 같은 돌이 있다).
fn pebble_number(cell: i32) -> u32 {
    cell.rem_euclid((MONSTER_WORLD_WIDTH / PEBBLE_EVERY) as i32) as u32
}

// ---- 하얀 화면 ----

/// 하얀 화면이 `press` 뒤에 logic에 하라고 하는 일.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GatePress {
    /// 평소처럼: 캐기·들어가기 누름을 그대로 넘긴다
    AsPressed,
    /// 하얘지는 중: 게임을 멈추고 누름을 넘기지 않는다
    Hold,
    /// 다 하얘졌다: 이번 프레임에 누름을 넘겨서 들어간다
    GoIn,
}

impl GatePress {
    /// 이번 프레임에 게임에 흐르는 시간. 하얘지는 동안과 들어가는 프레임은 0이라, 그 사이에 맞거나 06:00이 되어 못 들어가는 일이 없다.
    pub fn game_dt(self, dt: f32) -> f32 {
        if self == GatePress::AsPressed { dt } else { 0.0 }
    }
}

/// 오갈 때 화면이 하얘졌다가 천천히 걷힌다 (한 번만, 깜박이지 않는다). logic은 한 프레임에 옮기므로 옮기기 전에 먼저 하얗게 한다.
#[derive(Debug, Default)]
pub struct WhiteOut {
    /// 문에서 누른 뒤 지난 초
    entering: Option<f32>,
    /// 아침까지 남은 초 (몬스터 세계에서 `WHITE_RISE_SECONDS`보다 가까울 때만)
    to_morning: Option<f32>,
    /// 옮긴 뒤 지난 초
    clearing: Option<f32>,
    was_pressed: bool,
}

impl WhiteOut {
    /// 누름(`pressed`)을 logic에 넘기기 전에 부른다. 문 앞(`at_gate`)에서 새로 누르면 하얘지기 시작한다.
    pub fn press(&mut self, at_gate: bool, pressed: bool, dt: f32) -> GatePress {
        let newly = pressed && !self.was_pressed;
        self.was_pressed = pressed;
        match self.entering {
            Some(age) if age + dt >= WHITE_RISE_SECONDS => {
                self.entering = None;
                GatePress::GoIn
            }
            Some(age) => {
                self.entering = Some(age + dt);
                GatePress::Hold
            }
            None if at_gate && newly => {
                self.entering = Some(0.0);
                GatePress::Hold
            }
            None => GatePress::AsPressed,
        }
    }

    /// 몬스터 세계에 있으면 아침까지 남은 실제 초. 아니면 None.
    pub fn watch_morning(&mut self, seconds_left: Option<f32>) {
        self.to_morning = seconds_left.filter(|left| *left < WHITE_RISE_SECONDS);
    }

    /// 다른 세계로 옮겨졌다: 하얀 화면이 걷히기 시작한다.
    pub fn on_moved(&mut self) {
        *self = WhiteOut { clearing: Some(0.0), was_pressed: self.was_pressed, ..WhiteOut::default() };
    }

    pub fn update(&mut self, dt: f32) {
        self.clearing = self.clearing.map(|age| age + dt).filter(|age| *age < WHITE_FADE_SECONDS);
    }

    /// 하얀 막의 진하기 (0~1)
    pub fn alpha(&self) -> f32 {
        let rising = self.entering.or(self.to_morning.map(|left| WHITE_RISE_SECONDS - left)).map_or(0.0, |age| ramp(age, 0.0, WHITE_RISE_SECONDS));
        let clearing = self.clearing.map_or(0.0, |age| 1.0 - ramp(age, 0.0, WHITE_FADE_SECONDS));
        rising.max(clearing)
    }

    /// 창 전체(양옆 띠까지)를 하얗게 덮는다. 끝나면 카메라는 화면 좌표다.
    pub fn draw(&self) {
        let alpha = self.alpha();
        if alpha > 0.0 {
            let letterbox = Letterbox::current();
            letterbox.end();
            draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color { a: alpha, ..WHITE });
            letterbox.look_at(0.0);
        }
    }
}

// ---- 도깨비 첫인사 ----

/// 도착 글이 사라진 뒤 가까운 도깨비가 말하는 첫인사. 60마리가 다 말하지 않는다.
#[derive(Debug, Default)]
pub struct Hello {
    /// 첫인사가 시작되고 지난 초. 음수면 아직 기다리는 중이다.
    age: Option<f32>,
}

impl Hello {
    pub fn start_after(&mut self, seconds: f32) {
        self.age = Some(-seconds);
    }

    /// 아직 기다리는 중이면 `seconds`초 더 기다린다 (도착 글 뒤에 글이 하나 더 있을 때).
    pub fn wait_longer(&mut self, seconds: f32) {
        self.age = self.age.map(|age| if age < 0.0 { age - seconds } else { age });
    }

    pub fn stop(&mut self) {
        self.age = None;
    }

    pub fn update(&mut self, dt: f32) {
        self.age = self.age.map(|age| age + dt).filter(|age| *age < MONSTER_WORLD_HELLO_SECONDS);
    }

    /// 말풍선의 진하기. 말하는 때가 아니면 None.
    pub fn alpha(&self) -> Option<f32> {
        self.age.filter(|age| *age >= 0.0).map(|age| ((1.0 - age / MONSTER_WORLD_HELLO_SECONDS) * 3.0).min(1.0))
    }
}

/// 말할 도깨비의 자리: 주인공 왼쪽과 오른쪽에서 가장 가까운 하나씩. 둘의 말풍선이 겹칠 만큼 가까우면 더 가까운 하나만.
/// `from_player`는 도깨비마다 주인공에서 잰 거리다 (왼쪽이 음수).
pub fn hello_speakers(from_player: impl Iterator<Item = f32> + Clone) -> Vec<f32> {
    let left = from_player.clone().filter(|x| *x < 0.0).max_by(f32::total_cmp);
    let right = from_player.filter(|x| *x >= 0.0).min_by(f32::total_cmp);
    match (left, right) {
        (Some(left), Some(right)) if right - left < MONSTER_WORLD_HELLO_GAP => vec![if -left < right { left } else { right }],
        _ => left.into_iter().chain(right).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{MONSTER_WORLD_ARRIVAL_X, MONSTER_WORLD_LEFT};
    use crate::logic::monster_world::{dokkaebi_spots, MonsterPlace};

    const TICK: f32 = 1.0 / 60.0;

    #[test]
    fn mountains_and_pebbles_are_the_same_after_going_once_around() {
        for layer in [&FAR, &NEAR] {
            assert!(layer.peaks.iter().all(|p| (0.0..layer.period()).contains(&p.0) && p.0 % 8.0 == 0.0));
            for step in 0..240 {
                // 카메라가 오른쪽 끝에서 왼쪽 끝으로 건너뛰기 전과 뒤
                let camera = MONSTER_WORLD_LEFT - 480.0 + step as f32 * 4.0;
                let (before, after) = ((camera + MONSTER_WORLD_WIDTH) * layer.follow, camera * layer.follow);
                assert!((layer.height(before) - layer.height(after)).abs() < 0.1, "{camera}");
                assert_eq!(before.rem_euclid(8.0), after.rem_euclid(8.0), "띠 칸도 같은 자리에서 나뉜다");
            }
            // 되풀이되는 자리에서 뚝 끊기지 않는다
            assert!((layer.height(-0.5) - layer.height(0.5)).abs() < 3.0);
        }
        assert_eq!(MONSTER_WORLD_WIDTH % PEBBLE_EVERY, 0.0);
        assert_eq!(pebble_number(-1), pebble_number((MONSTER_WORLD_WIDTH / PEBBLE_EVERY) as i32 - 1));
    }

    #[test]
    fn mountains_stay_below_the_info_panel() {
        let highest = (0..FAR.period() as i32).map(|x| FAR.height(x as f32)).fold(0.0, f32::max);
        assert!(crate::config::GROUND_Y - highest > 110.0, "{highest}");
    }

    /// 화면 가운데가 그 곳 가운데에 있을 때, 가운데 절반에 보이는 뒤쪽 산의 가장 높은 곳
    fn mountains_behind(place: MonsterPlace) -> f32 {
        let middle = (place.area().center().x - VIRTUAL_WIDTH / 2.0) * FAR.follow + VIRTUAL_WIDTH / 2.0;
        (-240..=240).map(|dx| FAR.height(middle + dx as f32)).fold(0.0, f32::max)
    }

    #[test]
    fn the_big_mountains_are_in_the_mountain_place() {
        let mountain = mountains_behind(MonsterPlace::Mountain);
        assert!(mountain > 280.0, "{mountain}");
        for place in MonsterPlace::ALL.into_iter().filter(|p| *p != MonsterPlace::Mountain) {
            assert!(mountains_behind(place) < mountain - 80.0, "{place:?}");
        }
        assert!(mountains_behind(MonsterPlace::Sea) < 160.0, "바다 뒤는 낮다");
    }

    #[test]
    fn pressing_at_the_gate_turns_white_first_and_then_goes_in_once() {
        let mut white = WhiteOut::default();
        assert_eq!(white.press(true, true, TICK), GatePress::Hold);
        let mut alphas = vec![white.alpha()];
        let mut went_in = 0;
        for _ in 0..120 {
            match white.press(went_in == 0, true, TICK) {
                GatePress::GoIn => {
                    went_in += 1;
                    white.on_moved();
                }
                GatePress::Hold => assert_eq!(went_in, 0),
                GatePress::AsPressed => assert_eq!(went_in, 1),
            }
            alphas.push(white.alpha());
            white.update(TICK);
        }
        assert_eq!(went_in, 1);
        assert_eq!(*alphas.last().unwrap(), 0.0);
        assert!(alphas.windows(2).all(|w| (w[1] - w[0]).abs() < 0.12), "한 프레임에 확 바뀌지 않는다");
        let peak = alphas.iter().position(|a| *a >= 1.0).expect("한 번은 다 하얗다");
        assert!(alphas[..peak].windows(2).all(|w| w[1] >= w[0]) && alphas[peak..].windows(2).all(|w| w[1] <= w[0]), "하얘졌다 걷히는 것은 한 번뿐");
    }

    #[test]
    fn a_key_held_since_before_the_gate_does_not_turn_white() {
        let mut white = WhiteOut::default();
        assert_eq!(white.press(false, true, TICK), GatePress::AsPressed);
        for _ in 0..60 {
            assert_eq!(white.press(true, true, TICK), GatePress::AsPressed, "logic처럼 새로 누를 때만");
        }
        assert_eq!(white.alpha(), 0.0);
    }

    #[test]
    fn turns_white_just_before_the_morning_and_clears_after_coming_back() {
        let mut white = WhiteOut::default();
        white.watch_morning(Some(2.0));
        assert_eq!(white.alpha(), 0.0);
        white.watch_morning(Some(WHITE_RISE_SECONDS / 2.0));
        assert!((0.3..0.7).contains(&white.alpha()));
        white.watch_morning(Some(0.001));
        assert!(white.alpha() > 0.99);
        white.on_moved();
        assert_eq!(white.alpha(), 1.0);
        white.watch_morning(None);
        for _ in 0..(WHITE_FADE_SECONDS / TICK) as usize + 2 {
            white.update(TICK);
        }
        assert_eq!(white.alpha(), 0.0);
    }

    #[test]
    fn only_one_or_two_near_dokkaebis_say_hello() {
        assert_eq!(hello_speakers([-400.0, -190.0, 187.0, 278.0].into_iter()), vec![-190.0, 187.0]);
        assert_eq!(hello_speakers([-120.0, -60.0, 90.0].into_iter()), vec![-60.0], "말풍선이 겹치면 가까운 하나만");
        assert_eq!(hello_speakers([300.0, 90.0].into_iter()), vec![90.0]);
        assert!(hello_speakers(std::iter::empty()).is_empty());
        let spots = dokkaebi_spots().into_iter().map(|x| crate::logic::world::shortest_dx(MONSTER_WORLD_ARRIVAL_X, x));
        assert!(!hello_speakers(spots.collect::<Vec<_>>().into_iter()).is_empty());
    }

    #[test]
    fn hello_waits_for_the_arrival_words_then_ends() {
        let mut hello = Hello::default();
        assert_eq!(hello.alpha(), None);
        hello.start_after(1.0);
        assert_eq!(hello.alpha(), None);
        (0..61).for_each(|_| hello.update(TICK));
        assert!(hello.alpha().is_some());
        (0..300).for_each(|_| hello.update(TICK));
        assert_eq!(hello.alpha(), None);
    }
}
