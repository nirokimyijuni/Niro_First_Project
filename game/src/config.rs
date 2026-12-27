//! 게임 수치를 한 곳에 모은다. 원본: docs/02-plan.md "결정 사항".
//! 숫자를 바꿀 때는 이 파일만 고치면 된다.

// 아직 logic/에서 쓰지 않는 상수가 있어서 경고를 끈다. 쓰기 시작하면 지워도 된다.
#![allow(dead_code)]

/// 낮 길이 (초) — 5분. 부모님 피드백의 임시 값 (D1은 10분). 시계는 낮 12시간에 맞춰 밤보다 2배 빨리 간다.
pub const DAY_SECONDS: f32 = 5.0 * 60.0;
/// D1 밤 길이 (초) — 10분
pub const NIGHT_SECONDS: f32 = 10.0 * 60.0;

/// D2 시작 체력(하트)
pub const PLAYER_START_HP: u32 = 7;
/// D2 레벨이 오를 때마다 늘어나는 체력
pub const PLAYER_HP_PER_LEVEL: u32 = 5;

/// D3 좀비 체력 (3번 때리면 쓰러짐). 몬스터 레벨이 올라도 그대로.
pub const ZOMBIE_HP: u32 = 3;
/// D32 좀비 공격력. 몬스터 레벨이 올라도 그대로.
pub const ZOMBIE_ATTACK: u32 = 2;

/// M8 상점에서도 쓰는 코인 최대 개수
pub const COIN_MAX: u32 = 5000;

/// D5 광석 하나 캐는 시간 (초). 맨손은 곡괭이보다 느리다. M7(제작과 동굴)에서 해 보고 조절한다.
pub const MINE_SECONDS_BARE_HAND: f32 = 3.0;
pub const MINE_SECONDS_PICKAXE: f32 = 1.0;

/// D5 제작대 크기: 가로 4칸 × 세로 3칸
pub const CRAFT_GRID_WIDTH: usize = 4;
pub const CRAFT_GRID_HEIGHT: usize = 3;


// ---- M1 이동 ----
// 좌표: 화면 픽셀 단위, 왼쪽 위가 (0, 0), 아래로 갈수록 y가 커진다.

/// M1 연습 맵 가로 길이 — 화면 폭(960)과 같게. 게임의 긴 맵은 `MAP_WIDTH`.
pub const WORLD_WIDTH: f32 = 960.0;
/// M1 땅 윗면의 y 위치. 캐릭터 발이 여기 닿으면 땅 위에 서 있다.
pub const GROUND_Y: f32 = 440.0;

/// M1 캐릭터 크기 (가로, 세로)
pub const PLAYER_WIDTH: f32 = 48.0;
pub const PLAYER_HEIGHT: f32 = 64.0;

/// M1 좌우로 걷는 속도 (초당 픽셀)
pub const PLAYER_WALK_SPEED: f32 = 220.0;
/// BUG-006 몸 가운데가 상자 밖일 때 상자 바깥쪽으로 미끄러지는 속도 (초당 픽셀).
/// 걷는 속도보다 느려야 상자 쪽으로 걸어서 다시 올라설 수 있다 (같으면 공중에 멈춘다).
pub const PLAYER_EDGE_SLIDE_SPEED: f32 = 120.0;
/// M1 점프할 때 위로 튀어 오르는 속도 (초당 픽셀). 최고 높이 ≈ 속도² / (2 × 중력) ≈ 97픽셀.
pub const PLAYER_JUMP_SPEED: f32 = 520.0;
/// M1 중력: 매초 아래쪽 속도가 이만큼 커진다 (초당 픽셀²)
pub const GRAVITY: f32 = 1400.0;
/// M1 떨어지는 속도의 최대값 (초당 픽셀). 너무 빨라 상자를 뚫지 않게.
pub const MAX_FALL_SPEED: f32 = 900.0;
/// M1 한 번에 계산하는 가장 긴 시간 (초). 프레임이 길면 이만큼씩 잘게 나눠 계산한다.
pub const PHYSICS_STEP_SECONDS: f32 = 1.0 / 120.0;
/// 전투가 한 프레임에 나누어 움직이는 최대 횟수. 한 프레임은 0.25초라 정상일 때 30번이면 끝난다.
/// 10000번이면 83초치라, 시험이 몇 초를 한 번에 넣어도(5초 = 600번) 잘리지 않는다.
/// 한도에 걸리면 남은 시간은 버린다 (다음 프레임으로 넘기지 않는다).
pub const COMBAT_STEP_LIMIT: u32 = 10_000;
/// 시계가 한 번에 넘기는 낮/밤 구간의 최대 수. 정상 프레임은 많아야 1번이고, 시험의 가장 큰 값도 20번대라 1000이면 충분하다.
/// 한도에 걸리면 남은 시간은 버리고 지금 구간의 처음(0초)으로 정리한다.
pub const CLOCK_PHASE_STEP_LIMIT: u32 = 1000;

// ---- M2 낮과 밤 ----

/// M2 노을 길이 (초). US-011: 낮의 마지막 1분. 낮의 마지막 이만큼 동안 하늘이 천천히 어두워진다.
pub const DUSK_SECONDS: f32 = 60.0;
/// M2 새벽 길이 (초). US-011: 밤의 마지막 1분. 밤의 마지막 이만큼 동안 하늘이 천천히 밝아진다.
pub const DAWN_SECONDS: f32 = 60.0;
/// 해가 지는 18:00의 하늘 어둠 (0 한낮 ~ 1 한밤). 노을빛이 가장 센 때쯤이다 (sky.rs `dusk_glow`).
pub const SUNSET_DARKNESS: f32 = 0.6;
/// 해가 진 뒤 한밤처럼 어두워질 때까지 (초). 20초 = 게임 시계 24분.
pub const NIGHTFALL_SECONDS: f32 = 20.0;
/// D12 빨리감기(F 키)를 켰을 때 시간이 몇 배 빨리 가는지. 호출하는 쪽이 dt에 곱한다.
pub const DEV_FAST_FORWARD_SCALE: f32 = 10.0;
/// D33 새 게임을 빨리감기가 켜진 채로 시작하는지. 정식 릴리즈 전에 다시 정한다.
pub const DEV_FAST_FORWARD_AT_START: bool = true;

/// M2 한 프레임에 흘려 보내는 가장 긴 시간 (초). 다른 탭에 다녀오면 프레임 시간이 수십 초가 될 수 있는데,
/// 그만큼 한꺼번에 흘리지 않고 여기서 자른다 → 탭을 떠나 있는 동안은 게임이 멈춘 것처럼 된다 (US-009).
pub const MAX_FRAME_SECONDS: f32 = 0.25;

/// D14 하루가 몇 분인지 (게임 시계). 24시간 × 60분.
pub const MINUTES_PER_GAME_DAY: u32 = 24 * 60;
/// D14 낮이 시작되는 시각 (시). 06:00에 해가 뜨고 N일째·버틴 날이 1 는다.
pub const DAY_START_HOUR: u32 = 6;
/// D14 밤이 시작되는 시각 (시). 낮은 06:00~18:00, 밤은 18:00~06:00.
pub const NIGHT_START_HOUR: u32 = 18;
/// D14 게임 시계에서 낮이 차지하는 분 (06:00~18:00 = 12시간).
/// 실제 낮 길이(DAY_SECONDS)가 바뀌어도 이 12시간에 맞춰 시계가 빨라지거나 느려진다.
pub const DAY_GAME_MINUTES: u32 = (NIGHT_START_HOUR - DAY_START_HOUR) * 60;
/// D14 게임 시계에서 밤이 차지하는 분 (18:00~다음 날 06:00 = 12시간).
pub const NIGHT_GAME_MINUTES: u32 = MINUTES_PER_GAME_DAY - DAY_GAME_MINUTES;
/// D31 정보판 시간대 이름: (시작 시각, 이름). 시작 시각이 커지는 순서로 둔다.
pub const DAY_PERIODS: [(u32, &str); 6] = [
    (0, "새벽"),
    (DAY_START_HOUR, "아침"),
    (10, "낮"),
    (14, "오후"),
    (NIGHT_START_HOUR, "저녁"),
    (21, "밤"),
];

/// M2 게임을 시작할 때 캐릭터 왼쪽 위 x 위치 (상자가 없는 왼쪽).
pub const PLAYER_SPAWN_X: f32 = 120.0;

// ---- D36 랜덤 상자 (개수 말고는 수산나가 정한 처음 값. 해 보고 조절한다) ----

/// D36 새 게임의 상자 수
pub const BOX_COUNT_MIN: usize = 3;
pub const BOX_COUNT_MAX: usize = 10;
/// D36 상자 한 변 (픽셀). 큰 상자도 점프 최고 높이(약 97)보다 낮아야 넘을 수 있다.
pub const BOX_SMALL_SIZE: f32 = 48.0;
pub const BOX_BIG_SIZE: f32 = 64.0;
/// D36 상자가 큰 상자일 확률
pub const BOX_BIG_CHANCE: f32 = 0.5;
/// D36 상자를 놓을 수 있는 곳의 왼쪽·오른쪽 끝 (x). 바깥은 시작 자리와 몬스터가 나오는 곳이라 비운다.
/// 큰 상자 10개를 붙이면 640이라 이 안(648)에 꼭 들어간다.
pub const BOX_AREA_LEFT: f32 = 216.0;
pub const BOX_AREA_RIGHT: f32 = 864.0;
/// D36 상자 사이 틈은 0(붙음)이거나 이 폭 이상이다. 몸 폭과 딱 맞으면 끼어서 못 내려간다.
pub const BOX_MIN_GAP: f32 = PLAYER_WIDTH + 16.0;
/// D36 이웃한 상자 사이에 틈을 둘 확률. 나머지는 붙는다. 자리가 모자라면 더 붙는다.
pub const BOX_GAP_CHANCE: f32 = 0.5;

/// D11 코인 크기 (가로 = 세로, 픽셀)
pub const COIN_SIZE: f32 = 24.0;
/// D11 코인 아래쪽과 상자 윗면 사이 틈 (픽셀). 상자 위에 서면 몸이 코인에 닿는 높이.
pub const COIN_GAP_ABOVE_BOX: f32 = 8.0;
/// D11 코인을 주운 뒤 같은 자리에 다시 생길 때까지 (초)
pub const COIN_RESPAWN_SECONDS: f32 = 10.0;

// ---- M4 좀비 카스테라 (처음 값은 니로가 정했다. 해 보고 조절한다) ----

/// US-039 좀비 크기 (가로, 세로). 수산나가 정한 처음 값: 플레이어와 같다.
pub const ZOMBIE_WIDTH: f32 = 48.0;
pub const ZOMBIE_HEIGHT: f32 = 64.0;
/// US-039 좀비가 걷는 속도 (초당 픽셀). 플레이어보다 느려야 한다. 수산나가 정한 처음 값.
pub const ZOMBIE_WALK_SPEED: f32 = 80.0;
/// US-039 다음 몬스터가 나올 때까지 (초). 스켈레톤도 같이 쓴다. 화면이 꽉 차 있는 동안은 세지 않는다.
pub const ZOMBIE_SPAWN_SECONDS: f32 = 10.0;
/// 부모님 피드백의 임시 값: 한 차례에 나오는 몬스터 수. 첫 마리 쪽은 랜덤이고, 다음은 번갈아 반대쪽이다.
pub const MONSTERS_PER_SPAWN: usize = 2;
/// US-039 화면에 함께 있을 수 있는 좀비 수
pub const ZOMBIE_MAX_ON_SCREEN: usize = 4;
/// 몬스터가 왼쪽 끝에서 나올 확률. 나머지는 오른쪽 끝 (D36: 플레이어 위치와 상관없다).
/// 플레이어가 그 끝 자리에 서 있을 때만 겹치지 않게 반대쪽 끝에서 나온다.
pub const ZOMBIE_SPAWN_LEFT_CHANCE: f32 = 0.5;
/// US-042 나타난 좀비가 날아오르는 좀비일 확률 (3마리 중 1마리쯤)
pub const ZOMBIE_FLOAT_CHANCE: f32 = 1.0 / 3.0;
/// US-042 나타나고 몇 초 뒤 떠오르는지
pub const ZOMBIE_FLOAT_START_SECONDS: f32 = 10.0;
/// US-042 떠오르고 몇 초 뒤 팔을 내려 펑 터지는지
pub const ZOMBIE_FLOAT_SECONDS: f32 = 5.0;
/// US-042 떠오르는 속도 (초당 픽셀). 수산나가 정한 처음 값.
pub const ZOMBIE_FLOAT_RISE_SPEED: f32 = 30.0;
/// US-040 맞은 좀비가 반짝이는 시간 (초). 수산나가 정한 처음 값.
pub const ZOMBIE_HIT_FLASH_SECONDS: f32 = 0.2;

/// US-040 플레이어 앞쪽으로 공격이 닿는 거리 (픽셀). 수산나가 정한 처음 값.
pub const PLAYER_ATTACK_RANGE: f32 = 60.0;
/// 몸 가운데끼리 이만큼 안이면 딱 겹친 것으로 치고, 어느 쪽을 보고 때려도 맞는다 (픽셀). 소수점 오차로 안 맞지 않게 한다 (D141).
pub const PLAYER_ATTACK_SAME_SPOT: f32 = 1.0;
/// US-041 맞은 뒤 다시 맞지 않는 시간 (초). 아이가 정한 임시 값이고 실제 시간이다. 시민의 펑도 같다.
pub const PLAYER_HURT_INVINCIBLE_SECONDS: f32 = 5.0;

// ---- M5 스켈레톤과 레벨업 (D35 말고는 수산나가 정한 처음 값. 해 보고 조절한다) ----

/// US-045 몬스터를 쓰러뜨리면 얻는 경험치
pub const EXPERIENCE_PER_DEFEAT: u32 = 1;
/// D35 레벨이 오르는 경험치. 오르면 0부터 다시 센다.
pub const EXPERIENCE_PER_LEVEL: u32 = 5;

/// M5 좀비와 스켈레톤을 합쳐 화면에 함께 있을 수 있는 수. 좀비만은 `ZOMBIE_MAX_ON_SCREEN`까지.
pub const MONSTER_MAX_ON_SCREEN: usize = 6;
/// M5 나올 차례에 좀비 대신 스켈레톤이 나올 확률. 나오는 시간은 `ZOMBIE_SPAWN_SECONDS`를 같이 쓴다.
pub const SKELETON_SPAWN_CHANCE: f32 = 0.5;

// ---- 날이 지날수록 몬스터가 많아진다 ([임시] 부모님 요청 2026-11-21, 해 보고 고친다) ----
// 1일째는 위의 값(`ZOMBIE_SPAWN_SECONDS`, `MONSTERS_PER_SPAWN`, `MONSTER_MAX_ON_SCREEN`, `ZOMBIE_MAX_ON_SCREEN`) 그대로다.
// 날 번호는 시계의 날(1일째 낮·밤 = 1)이다. 상자에서 나오는 몬스터도 같은 상한을 쓴다.
//
// 날  | 나오는 간격(초) | 한 번에 | 화면 최대 | 좀비 최대
//  1  | 10.0           | 2       | 6         | 4
//  2  |  9.3           | 2       | 7         | 4
//  3  |  8.6           | 2       | 8         | 5
//  4  |  7.9           | 3       | 9         | 6
//  5  |  7.2           | 3       | 10        | 6
//  6  |  6.5           | 3       | 11        | 7
//  7  |  6.0 (하한)    | 4       | 12 (상한) | 8

/// 하루마다 나오는 간격이 이만큼 짧아진다 (초).
pub const SPAWN_SECONDS_SHORTER_PER_DAY: f32 = 0.7;
/// 나오는 간격은 이보다 짧아지지 않는다 (초).
pub const SPAWN_SECONDS_SHORTEST: f32 = 6.0;
/// 이 날 수마다 한 번에 나오는 수가 1 는다 (1일째부터 센다: 4일째 +1, 7일째 +2).
pub const MONSTERS_PER_SPAWN_MORE_EVERY_DAYS: u32 = 3;
/// 한 번에 나오는 수는 이보다 많아지지 않는다.
pub const MONSTERS_PER_SPAWN_MOST: usize = 4;
/// 하루마다 화면 최대 수가 이만큼 는다.
pub const MONSTER_MAX_MORE_PER_DAY: usize = 1;
/// 화면 최대 수는 이보다 많아지지 않는다. 좀비 최대는 1일째 비율(4/6)대로 따라간다 (내림).
pub const MONSTER_MAX_MOST: usize = 12;

/// M5 스켈레톤 크기 (가로, 세로)
pub const SKELETON_WIDTH: f32 = 48.0;
pub const SKELETON_HEIGHT: f32 = 64.0;
/// D35 스켈레톤 체력. 세 단계 모두 같다.
pub const SKELETON_HP: u32 = 3;
/// US-135 (임시-166): 2일째부터 하루마다 새로 나오는 몬스터(좀비·스켈레톤) 체력이 이만큼 는다.
/// 1일째는 `ZOMBIE_HP`·`SKELETON_HP` 그대로다. 연습용 몬스터와 플레이어 체력은 상관없다.
pub const MONSTER_HP_MORE_PER_DAY: u32 = 1;
/// US-135: 몬스터 체력은 이보다 커지지 않는다 (7일째 9, 그 뒤로도 9).
pub const MONSTER_HP_MOST: u32 = 9;
/// D35 단계가 나오는 몬스터 레벨. 레벨마다 그 단계만 나온다.
pub const SKELETON_HALF_MIN_LEVEL: u32 = 2;
pub const SKELETON_FULL_MIN_LEVEL: u32 = 3;
/// D35 단계별 공격력 (일반 화살, 절반 손, 완전체 총)
pub const SKELETON_NORMAL_ATTACK: u32 = 2;
pub const SKELETON_HALF_ATTACK: u32 = 3;
pub const SKELETON_FULL_ATTACK: u32 = 4;
/// 절반 스켈레톤의 손이 몸 앞으로 닿는 거리 (픽셀). 부모님이 정한 임시 값.
pub const SKELETON_HAND_RANGE: f32 = 60.0;
/// M5 스켈레톤이 걷는 속도 (초당 픽셀). 플레이어보다 느려야 한다.
pub const SKELETON_WALK_SPEED: f32 = 70.0;
/// M5 활·총을 든 스켈레톤이 플레이어와 이만큼 가까워지면 걸음을 멈춘다 (픽셀, 몸 가운데끼리).
pub const SKELETON_SHOOT_DISTANCE: f32 = 240.0;
/// US-040 맞은 스켈레톤이 반짝이는 시간 (초)
pub const SKELETON_HIT_FLASH_SECONDS: f32 = ZOMBIE_HIT_FLASH_SECONDS;
/// US-049 튕겨 오는 공격이 이만큼 가까워지면 점프한다 (픽셀).
/// D36 둔하게: 52보다 작으면 총알은 늘 맞고, 30보다 크면 화살은 멀리서 튕겨 오면 피한다.
/// 상자 바로 옆에 선 스켈레톤은 화살도 맞는다.
pub const SKELETON_DODGE_SENSE_DISTANCE: f32 = 40.0;
/// US-049 피할 때 뛰어오르는 속도 (초당 픽셀). 발이 화살 높이보다 높이 올라가야 한다.
pub const SKELETON_DODGE_JUMP_SPEED: f32 = 560.0;

// ---- M13 도깨비 (US-147, D118). 뿔 0·방망이 1은 아이가 말한 값, 나머지는 니로·수산나가 정한 임시값 (임시-207) ----

/// 도깨비 크기 (가로, 세로). 그림 96x128의 절반 비율이고 스켈레톤보다 조금 크다 (임시).
pub const DOKKAEBI_WIDTH: f32 = 54.0;
pub const DOKKAEBI_HEIGHT: f32 = 72.0;
/// 도깨비 체력 (1일째). 임시-207.
pub const DOKKAEBI_HP: u32 = 2;
/// true면 날이 갈수록 새로 나오는 도깨비 체력도 좀비·스켈레톤처럼 는다 (`MONSTER_HP_*`). false면 늘 `DOKKAEBI_HP`.
pub const DOKKAEBI_HP_GROWS_WITH_DAYS: bool = true;
/// 느리게 걷는 속도 (초당 픽셀). 카스테라(`ZOMBIE_WALK_SPEED`)와 스켈레톤보다 느리다. "활동력이 없어"의 임시 뜻 (임시-207).
pub const DOKKAEBI_WALK_SPEED: f32 = 36.0;
/// 맞은 도깨비가 반짝이는 시간 (초)
pub const DOKKAEBI_HIT_FLASH_SECONDS: f32 = ZOMBIE_HIT_FLASH_SECONDS;
/// 뿔 공격력: 뿔에 닿아도 체력이 줄지 않는다 (아이가 말한 값). 0이면 닿아도 아무 일이 없고 무적 시간도 생기지 않는다.
pub const DOKKAEBI_HORN_ATTACK: u32 = 0;
/// 방망이 공격력 (아이가 말한 값)
pub const DOKKAEBI_CLUB_ATTACK: u32 = 1;
/// 방망이가 몸 앞으로 닿는 거리 (픽셀)
pub const DOKKAEBI_CLUB_REACH: f32 = 56.0;
/// 플레이어가 몸 앞 이만큼 안에 들어오면 방망이를 들기 시작한다 (픽셀, 몸 모서리끼리)
pub const DOKKAEBI_CLUB_START_DISTANCE: f32 = 48.0;
/// 방망이를 들어 올리고 내리치기 전까지 (초). 이 동안 도깨비는 멈춰 서서 플레이어가 피할 수 있다.
pub const DOKKAEBI_CLUB_WINDUP_SECONDS: f32 = 0.6;
/// 내리친 뒤 다시 걷기 전까지 쉬는 시간 (초)
pub const DOKKAEBI_CLUB_REST_SECONDS: f32 = 1.2;
/// 쓰러뜨리면 떨어뜨리는 코인 수 (임시-207)
pub const DOKKAEBI_COIN_DROP: u32 = 1;
/// `?qa`로 해변에 불러낼 수 있는 도깨비 수. 몬스터 세계는 `MONSTER_WORLD_DOKKAEBI_COUNT`마리다.
pub const DOKKAEBI_MAX_ON_SCREEN: usize = 4;
/// 도깨비끼리 몸 가운데가 적어도 이만큼 떨어져 있다 (픽셀, D142, 임시). 몸 폭(54)보다 좁아서 겹쳐 서지만, 조금씩 어긋나 몇 마리인지 보인다.
pub const DOKKAEBI_MIN_GAP: f32 = 20.0;
/// 도깨비가 스스로 맞추는 간격에 더하는 여유 (픽셀). 소수점 오차로 `DOKKAEBI_MIN_GAP` 안에 들어가지 않게 한다.
pub const DOKKAEBI_GAP_SPARE: f32 = 1.0;
/// 동시에 방망이를 들 수 있는 도깨비 수 (D128, 임시). 나머지는 가까이에서 기다린다.
pub const DOKKAEBI_MAX_CLUBS_UP: usize = 4;
/// 걷는 그림과 선 그림이 바뀌면 적어도 이만큼 그대로 둔다 (초, REVIEW-039 4번). 이보다 짧게 걷다 말면 계속 선 그림이다.
pub const DOKKAEBI_LOOK_HOLD_SECONDS: f32 = 0.2;
/// `?qa`로 불러낼 때 플레이어 앞 이만큼 떨어진 곳에 선다 (픽셀)
pub const DOKKAEBI_QA_SPAWN_DISTANCE: f32 = 220.0;
/// 도깨비 첫 등장 말 (임시, 아이가 바꿀 수 있음)
pub const DOKKAEBI_HELLO_TEXT: &str = "헤헤, 방망이 나가신다!";
/// 도깨비가 쓰러질 때 나오는 글 ("쓰러졌어요"만 쓴다, 피는 없다)
pub const DOKKAEBI_DEFEATED_TEXT: &str = "도깨비가 쓰러졌어요";

/// US-046 화살 쏘는 간격(초), 속도(초당 픽셀), 길이(픽셀)
pub const ARROW_INTERVAL_SECONDS: f32 = 3.0;
pub const ARROW_SPEED: f32 = 240.0;
pub const ARROW_WIDTH: f32 = 24.0;
/// US-048 총알 쏘는 간격(초), 속도(초당 픽셀), 길이(픽셀). 화살보다 빠르다.
pub const BULLET_INTERVAL_SECONDS: f32 = 2.0;
pub const BULLET_SPEED: f32 = 420.0;
pub const BULLET_WIDTH: f32 = 12.0;
/// M5 화살·총알의 두께 (픽셀)
pub const PROJECTILE_HEIGHT: f32 = 6.0;
/// US-049 화살·총알 가운데가 땅에서 떠 있는 높이 (픽셀).
/// 작은 상자(48)보다 높고 큰 상자(64)보다 낮아서, 작은 상자는 넘어가고 큰 상자에서는 튕긴다.
pub const PROJECTILE_FLIGHT_HEIGHT: f32 = 56.0;
/// US-049 튕긴 공격이 사라질 때까지 날아가는 거리 (픽셀)
pub const PROJECTILE_BOUNCED_RANGE: f32 = 400.0;

// ---- M6 미스를 찾아라 (stories/backlog.md M6 맨 위 표. 임시-N은 아이·부모가 언제든 바꿀 수 있다) ----

/// M6 보이는 화면의 폭. 카메라와 몬스터 나오는 자리를 이 값으로 계산한다.
pub const SCREEN_WIDTH: f32 = 960.0;
/// D22 장소 이름. 왼쪽부터 화면 하나씩이다. 아이가 순서를 바꾸면 여기와 아래 x 값들을 같이 옮긴다.
pub const PLACE_NAMES: [&str; 4] = ["해변", "화산", "산", "집"];
/// US-050 긴 맵 가로 길이 (해변 → 화산 → 산 → 집). M1 연습 맵은 `WORLD_WIDTH`를 그대로 쓴다.
pub const MAP_WIDTH: f32 = SCREEN_WIDTH * PLACE_NAMES.len() as f32;

/// 임시-5 숨는 곳·시민·구조물 양옆으로 이만큼 안에는 상자를 놓지 않는다 (픽셀).
pub const NO_BOX_MARGIN: f32 = 64.0;
/// 부모님 결정 2026-11-15: 동굴 입구와 집 문 양옆으로 이만큼 안에는 상자를 놓지 않는다 (픽셀). `NO_BOX_MARGIN` 대신 쓴다.
/// 처음 값: 캐릭터 몸 2개 + 그곳의 들어가기 범위. 동굴은 `MINE_REACH`라서 화산에는 상자가 0개가 된다 (부모님 승인).
pub const BOX_CLEAR_AROUND_CAVE: f32 = PLAYER_WIDTH * 2.0 + MINE_REACH;
/// 집 문은 `HOUSE_DOOR_REACH`. 이보다 넓히면 집(시민·집 뒤 숨는 곳 사이)에 상자 자리가 없어진다.
pub const BOX_CLEAR_AROUND_DOOR: f32 = PLAYER_WIDTH * 2.0 + HOUSE_DOOR_REACH;

/// US-051 화산의 구멍: 왼쪽 x, 폭, 깊이. 깊이는 점프 최고 높이(약 97)보다 낮아야 나올 수 있다.
pub const HOLE_LEFT: f32 = 1620.0;
pub const HOLE_WIDTH: f32 = 160.0;
pub const HOLE_DEPTH: f32 = 64.0;

/// US-051 한 칸 높이. 점프 최고 높이(약 97)보다 낮아야 다음 칸에 오를 수 있다.
pub const CLIMB_STEP: f32 = 64.0;
/// US-051 나무 발판 (왼쪽 x, 땅에서 윗면까지 높이, 폭, 두께). 맨 아래는 땅까지 닿는 그루터기다.
/// 칸 사이를 벌린 까닭: 오른쪽에서 온 캐릭터가 그루터기 옆에서 머리를 박지 않고 뛰어넘게 하려고.
pub const TREE_BRANCHES: [(f32, f32, f32, f32); 3] = [
    (1920.0, CLIMB_STEP, 64.0, CLIMB_STEP),
    (2036.0, CLIMB_STEP * 2.0, 64.0, 16.0),
    (2152.0, CLIMB_STEP * 3.0, 64.0, 16.0),
];
/// US-051 바위 계단 (왼쪽 x, 땅에서 윗면까지 높이, 폭, 두께). 땅까지 닿는 산 모양이다.
/// 양쪽이 계단이어야 오른쪽에서 왼쪽으로도 넘어갈 수 있다 (US-050 왕복).
pub const ROCK_STEPS: [(f32, f32, f32, f32); 5] = [
    (2440.0, CLIMB_STEP, 64.0, CLIMB_STEP),
    (2504.0, CLIMB_STEP * 2.0, 64.0, CLIMB_STEP * 2.0),
    (2568.0, CLIMB_STEP * 3.0, 64.0, CLIMB_STEP * 3.0),
    (2632.0, CLIMB_STEP * 2.0, 64.0, CLIMB_STEP * 2.0),
    (2696.0, CLIMB_STEP, 64.0, CLIMB_STEP),
];

/// US-051 숨는 곳 (이름, 미스 몸 가운데 x, 땅에서 발까지 높이). 구멍 바닥은 땅보다 낮아서 음수다.
/// 줄을 더하면 그대로 새 숨는 곳이 된다 (갈 수 있는 자리여야 한다).
pub const HIDE_SPOTS: [(&str, f32, f32); 6] = [
    ("큰 돌 뒤", 700.0, 0.0),
    ("화산 뒤", 1300.0, 0.0),
    ("지하", 1700.0, -HOLE_DEPTH),
    ("나무 꼭대기", 2200.0, CLIMB_STEP * 3.0),
    ("산꼭대기", 2600.0, CLIMB_STEP * 3.0),
    ("집 뒤", 3700.0, 0.0),
];
/// US-051 미스 크기 (가로, 세로). 수산나가 정한 처음 값.
pub const MISS_WIDTH: f32 = 40.0;
pub const MISS_HEIGHT: f32 = 56.0;
/// US-051 찾았을 때 미스 대사. 아이가 정했다.
pub const MISS_FOUND_TEXT: &str = "아이템을 줄게!";
/// 찾은 미스가 다른 곳에 다시 숨을 때까지 (초). 아이가 정한 임시 값이고 실제 시간이다.
pub const MISS_RETURN_SECONDS: f32 = 20.0;

/// US-053 무기별 공격력. 아이가 정한 순서: 총 > 도끼 > 칼.
pub const HANDS_ATTACK: u32 = 1;
pub const SWORD_ATTACK: u32 = 2;
pub const AXE_ATTACK: u32 = 3;
pub const GUN_ATTACK: u32 = 4;
/// US-053 칼·도끼가 닿는 거리 (픽셀). 맨손과 같다.
pub const SWORD_RANGE: f32 = PLAYER_ATTACK_RANGE;
pub const AXE_RANGE: f32 = PLAYER_ATTACK_RANGE;
/// 임시-8 총이 닿는 거리 (픽셀)
pub const GUN_RANGE: f32 = 300.0;
/// US-127~129 (D115) 무기 강화: 이미 가진 칼·도끼·총을 또 주울 때마다 공격력이 이만큼 는다. 맨손은 강화가 없다.
pub const WEAPON_ATTACK_PER_UPGRADE: u32 = 1;
/// US-128 총을 또 주울 때마다 닿는 거리가 이만큼(픽셀) 는다.
pub const GUN_RANGE_PER_UPGRADE: f32 = 36.0;
/// US-129 총이 닿는 거리의 끝 (픽셀). 주인공 앞쪽 화면 끝이다. 300에서 5번 강화하면 닿는다. 공격력은 이 뒤로도 계속 는다.
pub const GUN_RANGE_MAX: f32 = SCREEN_WIDTH / 2.0;
/// US-129 빛줄기가 몸 앞 끝에서 가장 멀리 닿는 거리. `GUN_RANGE_MAX`는 몸 가운데에서 화면 끝까지라서 몸 폭의 절반을 뺀다.
pub const GUN_REACH_MAX_FROM_FRONT: f32 = GUN_RANGE_MAX - PLAYER_WIDTH / 2.0;
/// US-127 화면에 보이는 강화 숫자의 끝. 이보다 크면 "99+"처럼 보인다 (칼·도끼는 강화에 끝이 없다, 임시-142).
pub const WEAPON_LEVEL_DISPLAY_CAP: u32 = 99;
/// US-130 화면에 보이는 공격력 숫자의 끝 (칸 폭). 이보다 크면 "999+"처럼 보인다. 강화 횟수가 커져도 글자가 칸을 넘지 않게.
pub const WEAPON_ATTACK_DISPLAY_CAP: u32 = 999;
/// US-130 무기를 강화하면 보이는 큰 알림 글 (임시 문구, 아이가 나중에 정한다). 무섭지 않게.
pub const SWORD_UPGRADED_TEXT: &str = "칼이 더 세졌어요!";
pub const AXE_UPGRADED_TEXT: &str = "도끼가 더 세졌어요!";
pub const GUN_UPGRADED_TEXT: &str = "총이 더 멀리 더 세게!";
/// US-130 가방 무기 줄 오른쪽 안내와 총 범위 글 (총 범위 줄: "총 범위 408", 끝에 닿으면 "총 범위 480 (최대)")
pub const WEAPON_NUMBERS_HELP_TEXT: &str = "Lv는 레벨, 숫자는 공격력";
pub const GUN_RANGE_LABEL_TEXT: &str = "사거리";
pub const GUN_RANGE_MAX_TEXT: &str = "최대";
/// US-130 강화 효과 ("+n" 글자가 올라가며 사라지고 별이 퍼진다) 보이는 실제 초, 올라가는 높이(픽셀), 별 수
pub const WEAPON_UPGRADE_SECONDS: f32 = 1.4;
pub const WEAPON_UPGRADE_RISE: f32 = 64.0;
pub const WEAPON_UPGRADE_STARS: usize = 6;
/// US-130 한꺼번에 떠 있을 수 있는 "+n" 수 (빨리 여러 번 주울 때 쌓이지 않게)
pub const WEAPON_UPGRADE_MAX_FLOATS: usize = 3;
/// US-130 강화한 무기 칸(가방·손에 든 칸)이 반짝이는 실제 초 (가방 반짝이와 같다, 임시-77)
pub const WEAPON_UPGRADE_FLASH_SECONDS: f32 = BAG_FLASH_SECONDS;
/// US-130 "+n"과 별과 반짝이 색 (노랑, RGB 0~1). 아이가 "무지개"를 고르면 여기서 바꾼다
pub const WEAPON_UPGRADE_COLOR: [f32; 3] = [1.0, 0.86, 0.22];
/// D115 총을 이미 가졌을 때 미스에게서 또 총이 나올 확률 (강화 재료). 칼·도끼가 나머지를 반반 나눈다.
pub const GUN_UPGRADE_DROP_CHANCE: f32 = 1.0 / 3.0;
/// US-052 무기 줍는 문구
pub const SWORD_PICKED_TEXT: &str = "칼을 주웠어요!";
pub const AXE_PICKED_TEXT: &str = "도끼를 주웠어요!";
pub const GUN_PICKED_TEXT: &str = "총을 주웠어요!";
/// US-052 땅에 놓인 무기 한 변 (픽셀). 수산나가 정한 처음 값.
pub const WEAPON_SIZE: f32 = 32.0;
/// 칼과 도끼가 다 있을 때 미스에게서 총이 나올 확률. 임시 값이다. 이미 가졌으면 나오지 않는다.
pub const GUN_DROP_CHANCE: f32 = 0.1;
/// 땅에 닿은 무기를 줍지 않으면 사라질 때까지 (초). 임시 값이고 실제 시간이다.
pub const WEAPON_GROUND_SECONDS: f32 = 15.0;
/// US-052 떨어지는 속도 (초당 픽셀). 실제 시간이다 (빨리감기로 빨라지지 않는다).
pub const WEAPON_FALL_SPEED: f32 = 300.0;

/// 폭발 시민 자리 (몸 가운데 x). 아이가 정한 임시 값: 화산과 집에 1명씩.
pub const CITIZEN_XS: [f32; 2] = [1500.0, 3200.0];
/// BUG-019 폭발 시민 몸 가운데에서 양옆으로 이만큼 안에는 상자를 놓지 않는다 (픽셀).
/// 상자에서 내려와 달리다가 시민을 뛰어넘을 자리다. 달려 뛰면 약 163픽셀을 날아간다.
pub const CITIZEN_RUN_UP_ROOM: f32 = 160.0;
/// US-054 시민 크기 (가로, 세로). 미스와 같다.
pub const CITIZEN_WIDTH: f32 = MISS_WIDTH;
pub const CITIZEN_HEIGHT: f32 = MISS_HEIGHT;
/// 임시-9 펑이 닿는 거리 (픽셀, 몸 가운데끼리)
pub const CITIZEN_BLAST_RANGE: f32 = 120.0;
/// US-054 펑에 줄어드는 플레이어 체력
pub const CITIZEN_BLAST_DAMAGE: u32 = 2;
/// US-054 터진 시민이 다시 나타날 때까지 (초). 실제 시간이다.
pub const CITIZEN_RESPAWN_SECONDS: f32 = 30.0;
/// US-054 터질 때 문구
pub const CITIZEN_POP_TEXT: &str = "펑!";
/// 일반 시민이 멈췄을 때 말을 할 확률. 임시 값이다.
pub const CITIZEN_TALK_SHARE: f32 = 0.5;
/// 아이가 정한 문구. 화면이 쓴다.
pub const ZOMBIE_APPEAR_TEXT: &str = "얍얍 공격하라";
pub const SKELETON_DODGE_TEXT: &str = "만세";
pub const CITIZEN_HELP_TEXT: &str = "도움이 필요해요";
/// 세로로 열렸을 때 "가로로 돌려 주세요" 아래 한 줄. 안드로이드는 "자동 회전", 아이폰은 "세로 방향 잠금"이라 한 문장에 둘 다 담는다.
pub const ROTATE_HINT_LOCK_TEXT: &str = "자동 회전(세로 잠금)이 켜져 있으면 꺼 주세요";

/// 임시 일반 시민: 장소마다 1명, 모두 `PLACE_NAMES` 수만큼. 크기는 미스와 같고, 걷는 속도는 초당 픽셀이다.
pub const WALKING_CITIZEN_WIDTH: f32 = MISS_WIDTH;
pub const WALKING_CITIZEN_HEIGHT: f32 = MISS_HEIGHT;
pub const WALKING_CITIZEN_SPEED: f32 = 40.0;
/// BUG-016 임시 값 (부모님 답을 기다린다): 이만큼 걷고, 이만큼 멈춘다 (초). 실제 시간이다.
pub const WALKING_CITIZEN_WALK_SECONDS: f32 = 6.0;
pub const WALKING_CITIZEN_PAUSE_SECONDS: f32 = 2.0;

/// 부모님이 정한 임시 값: 벽 안쪽에서 나오는 몬스터는 주인공에게서 이만큼은 떨어진다 (픽셀, 몸 가운데끼리).
pub const MONSTER_SPAWN_MIN_DISTANCE: f32 = 160.0;

/// D63 버틴 날이 이 값이 되는 아침에 게임을 클리어한다. 바꾸면 `GAME_CLEAR_TEXT`의 숫자도 같이 고친다.
pub const DAYS_TO_CLEAR: u32 = 7;
/// US-068 클리어 축하 문구
pub const GAME_CLEAR_TEXT: &str = "축하해요! 7일을 버텼어요!";

/// 점수 가중치. 주운 코인, 레벨업, 해치운 몬스터 하나마다 얻는 점수.
pub const SCORE_PER_COIN: u32 = 1;
pub const SCORE_PER_LEVEL_UP: u32 = 1;
pub const SCORE_PER_MONSTER: u32 = 1;

/// 임시-3, 임시-4 주인공에게서 이만큼 넘게 멀어진 몬스터와 화살·총알은 사라진다 (픽셀, 몸 가운데끼리)
pub const FORGET_DISTANCE: f32 = 1200.0;

/// D67 수학 문제 (US-074~076). 부모님 답(2026-11-08)으로 바꾼 임시 값이다. 부모님이 바꿀 수 있다.
/// 종류마다 켜고 끈다. false면 그 종류는 나오지 않는다.
pub const MATH_MULTIPLY_ON: bool = true;
pub const MATH_ADD_TWO_ON: bool = true;
pub const MATH_ADD_THREE_ON: bool = true;
pub const MATH_SUBTRACT_ON: bool = true;
/// 곱셈: 이 단들에 1 ~ `MATH_TIMES_MAX`를 곱한다 (한 자리 곱하기 전부)
pub const MATH_TIMES_TABLES: [u32; 8] = [2, 3, 4, 5, 6, 7, 8, 9];
pub const MATH_TIMES_MAX: u32 = 9;
/// 두 자리 수 더하기: 두 수 모두 이 범위 (예: 47 + 85). 부모님 말(2026-11-08): 두 자리 수끼리만.
pub const MATH_ADD_TWO_RANGE: (u32, u32) = (10, 99);
/// 세 수 연속 더하기: 세 수 모두 이 범위 (예: 7 + 15 + 3). 부모님 말(2026-11-08): 20 이하, 가장 작은 수 1은 임시.
pub const MATH_ADD_THREE_RANGE: (u32, u32) = (1, 20);
/// 뺄셈 (US-074 표): 빼지는 수는 이 범위, 빼는 수는 `MATH_SUBTRACT_TAKE_MIN` ~ (빼지는 수 - 1). 답은 1 이상이다.
/// D88 (부모님 결정 2026-11-14): 두 수 모두 두 자리(10~99)로만 뺀다 (예: 52 - 17). 빼는 수가 10 이상이고 답이 1 이상이라 빼지는 수는 11부터다.
pub const MATH_SUBTRACT_RANGE: (u32, u32) = (11, 99);
pub const MATH_SUBTRACT_TAKE_MIN: u32 = 10;
/// 답은 0 ~ 이 값. 숫자판으로 넣는 자리 수는 `MATH_ANSWER_DIGITS`까지다.
pub const MATH_ANSWER_MAX: u32 = 999;
pub const MATH_ANSWER_DIGITS: usize = 3;
/// 문제 주사위를 상자·무기 뽑기와 따로 굴리려고 게임 시드에 섞는 값
pub const MATH_SEED_MIX: u32 = 0x5EED_0067;
/// 아이템(지금은 미스가 준 무기)을 이만큼 얻을 때마다 한 번 문제가 나온다. 밤이 될 때(18:00)도 한 번 나온다.
pub const MATH_ITEMS_PER_QUESTION: u32 = 2;
/// 한 문제에 답할 기회. 다 틀리면 정답을 보여 주고 체력이 준다.
pub const MATH_TRIES: u32 = 3;
/// 결과를 보여 주는 시간 (실제 초). 이 동안도 게임은 멈춰 있다.
pub const MATH_RIGHT_SHOW_SECONDS: f32 = 2.0;
pub const MATH_WRONG_SHOW_SECONDS: f32 = 3.0;
/// 기회를 다 쓰고 틀리면 줄어드는 체력. 0이 되면 보통 쓰러짐과 같다. 무적 시간은 생기지 않는다.
pub const MATH_WRONG_HP_LOSS: u32 = 2;
/// 문제 창 글. 틀림 글의 "□이야"는 정답에 맞춰 "13이야", "2야"가 된다.
pub const MATH_TITLE_TEXT: &str = "잠깐 퀴즈!";
/// 미스가 문제를 낼 때 하는 말 (감독이 정한 임시 말)
pub const MATH_MISS_ASK_TEXT: &str = "나랑 같이 풀어 볼래?";
pub const MATH_RIGHT_TEXT: &str = "넌 최고야!";
pub const MATH_TRY_AGAIN_TEXT: &str = "너무 아쉽다! 다시 해 볼까?";
pub const MATH_WRONG_TEXT: &str = "너무 아쉽다! 정답은 □이야";
/// 틀린 뒤 남은 기회 글. □ 자리에 남은 기회 수가 들어간다 (예: "기회가 2번 남았어").
pub const MATH_TRIES_LEFT_TEXT: &str = "기회가 □번 남았어";
/// 문제 이야기에 나오는 이름 (부모님 답: 우리 팀과 미스, 카스테라). 아무거나 하나가 이름 자리에 들어간다.
pub const MATH_STORY_NAMES: &[&str] = &["니로", "엘리", "로건", "수산나", "헤일리", "밥", "케빈", "미스", "카스테라"];
/// 상황 문제 문장 틀. {a}, {b}, {c} 자리에 수가, {이름:이}·{이름:은}·{이름:을} 자리에 이름과
/// 받침에 맞는 말(이/가, 은/는, 을/를)이 들어간다. 수는 늘 a, b, c 순서로 쓴다.
/// 종류마다 3개 이상 둔다 (같은 문장이 연달아 나오지 않게).
/// 곱셈: {a}개씩 {b}묶음
pub const MATH_MULTIPLY_STORIES: &[&str] = &[
    "{이름:이} 보니 좀비 카스테라가 한 줄에 {a}마리씩 {b}줄 있어요. 모두 몇 마리일까요?",
    "{이름:이} 상자마다 코인을 {a}개씩 넣었어요. 상자가 {b}개예요. 코인은 모두 몇 개일까요?",
    "{이름:은} 하루에 코인을 {a}개씩 주웠어요. {b}일 동안 주우면 모두 몇 개일까요?",
    "{이름:이} 사탕을 {a}개씩 친구 {b}명에게 줬어요. 사탕은 모두 몇 개일까요?",
];
/// 두 수 더하기: {a} + {b}
pub const MATH_ADD_TWO_STORIES: &[&str] = &[
    "{이름:이} 코인 {a}개를 모았어요. 오늘 {b}개를 더 주웠어요. 모두 몇 개일까요?",
    "{이름:은} 어제 좀비 카스테라를 {a}마리, 오늘 {b}마리 만났어요. 모두 몇 마리일까요?",
    "가게에 사탕이 {a}개 있었어요. {이름:이} {b}개를 더 가져왔어요. 사탕은 모두 몇 개일까요?",
];
/// 세 수 더하기: {a} + {b} + {c}
pub const MATH_ADD_THREE_STORIES: &[&str] = &[
    "{이름:이} 첫째 날 코인 {a}개, 둘째 날 {b}개, 셋째 날 {c}개를 주웠어요. 모두 몇 개일까요?",
    "{이름:은} 꽃을 {a}송이, {b}송이, {c}송이 땄어요. 꽃은 모두 몇 송이일까요?",
    "{이름:을} 도우려고 친구들이 별을 {a}개, {b}개, {c}개 모았어요. 별은 모두 몇 개일까요?",
];
/// 뺄셈: {a} - {b}
pub const MATH_SUBTRACT_STORIES: &[&str] = &[
    "{이름:은} 화살을 {a}개 가지고 있었는데 {b}개를 쐈어요. 몇 개 남았을까요?",
    "{이름:이} 코인 {a}개를 가지고 있었어요. 가게에서 {b}개를 썼어요. 몇 개 남았을까요?",
    "{이름:이} 사탕 {a}개 중에서 {b}개를 친구에게 나눠 줬어요. 몇 개 남았을까요?",
];

// ---- D82·D106 잠깐 퀴즈 영어 낱말 문제 (US-087·088, [임시-56]~[임시-62]) ----
// 나오는 때, 멈춤, 맞힘·정답 글 시간(MATH_RIGHT_SHOW_SECONDS, MATH_WRONG_SHOW_SECONDS),
// 제목, 미스의 말, 남은 기회 글은 수학 문제와 같은 값을 쓴다.

/// 임시-198 (D116) 잠깐 퀴즈가 열릴 때 수학 : 영어 : 새 문제의 비율. 40 : 30 : 30.
/// 합이 100이 아니면 비율대로 나눈다. 0이면 그 쪽은 나오지 않고, 하나만 100이면 그것만 나온다.
/// (옛 임시-56은 영어 50%였다. D116으로 30%가 되었다.)
pub const QUIZ_MATH_PERCENT: u32 = 40;
pub const QUIZ_ENGLISH_PERCENT: u32 = 30;
pub const QUIZ_PUZZLE_PERCENT: u32 = 30;
/// 임시-58 영어 문제 한 문제의 기회 (부모님 확정)
pub const ENGLISH_TRIES: u32 = 2;
/// 임시-58 두 번 다 틀리면 줄어드는 체력. 갑옷이어도 준다 (수학과 같다)
pub const ENGLISH_WRONG_HP_LOSS: u32 = 2;
/// 임시-57 한 문제의 보기 수 (2×2 칸)
pub const ENGLISH_CHOICE_COUNT: usize = 4;
/// 수학·영어 고르기와 영어 문제 뽑기를 상자·미스·광석·수학·미션 뽑기와 따로 굴리려고 게임 시드에 섞는 값
pub const QUIZ_SUBJECT_SEED_MIX: u32 = 0x5EED_0056;
pub const ENGLISH_SEED_MIX: u32 = 0x5EED_0082;
/// 임시-61 묻는 글. (가) 그림 보고 낱말 고르기, (나) 낱말 보고 그림 고르기
pub const ENGLISH_PICTURE_TO_WORD_ASK_TEXT: &str = "이 그림은 영어로 뭘까?";
pub const ENGLISH_WORD_TO_PICTURE_ASK_TEXT: &str = "이 낱말에 맞는 그림은?";
/// 임시-58 두 번 다 틀렸을 때 글. □에 정답 낱말이 들어간다 ("너무 아쉽다! 정답은 Kite 야")
pub const ENGLISH_WRONG_TEXT: &str = "너무 아쉽다! 정답은 □ 야";

// ---- D116 잠깐 퀴즈 새 문제 5종류 (US-141~146, [임시-193]~[임시-205]) ----
// 창 모양, 제목, 미스의 말, 맞힘·정답 글과 그 시간, 남은 기회 글은 수학과 같은 값을 쓴다.
// 문제 글은 한 문제에 60자 이하, 쉬운 한글이다. 글 속 {…} 자리는 `logic/puzzle.rs`가 채운다.

/// 새 문제용 주사위. 수학·영어·상자·무기 뽑기와 따로 굴리려고 게임 시드에 섞는 값 (임시-194)
pub const PUZZLE_SEED_MIX: u32 = 0x5EED_0116;
/// 종류마다 켜고 끈다. false면 그 종류는 나오지 않는다 (임시-199)
pub const PUZZLE_LENGTH_ON: bool = true;
pub const PUZZLE_TOWER_ON: bool = true;
pub const PUZZLE_SEESAW_ON: bool = true;
pub const PUZZLE_CUP_ON: bool = true;
pub const PUZZLE_AREA_ON: bool = true;
/// 임시-195 고르기 문제의 기회(영어와 같다)와 숫자 입력 문제의 기회(수학과 같다), 끝까지 틀리면 줄어드는 체력
pub const PUZZLE_CHOICE_TRIES: u32 = 2;
pub const PUZZLE_TYPE_TRIES: u32 = 3;
pub const PUZZLE_WRONG_HP_LOSS: u32 = 2;
/// 임시-200 고르기 칸 이름 (PC는 숫자 키 1~4로도 고른다. 가=1). Jua 글꼴에 ㉮㉯㉰㉱가 없어서 가나다라를 쓴다.
pub const PUZZLE_CHOICE_LABELS: [&str; 4] = ["가", "나", "다", "라"];
/// 고르기 문제를 끝까지 틀렸을 때 글. □에 칸 이름이 들어간다 ("너무 아쉽다! 정답은 나 칸이야")
pub const PUZZLE_WRONG_SLOT_TEXT: &str = "너무 아쉽다! 정답은 □ 칸이야";
/// 시소 문제를 끝까지 틀렸을 때 글. □에 물건 이름과 "야"/"이야"가 들어간다 ("너무 아쉽다! 정답은 도끼야")
pub const PUZZLE_WRONG_TEXT: &str = "너무 아쉽다! 정답은 □";
/// 문제를 만들다 조건에 안 맞으면 다시 만드는 최대 횟수. 넘으면 그 문제는 건너뛰고 수학 문제를 낸다.
pub const PUZZLE_MAKE_TRIES: u32 = 500;
/// 문제에 나오는 이름: 미스, 카스테라, 팀 친구들 (수학 문제와 같다)
pub const PUZZLE_NAMES: &[&str] = MATH_STORY_NAMES;

/// 임시-201 (US-141) 길이 말 단서: 막대 수(3~4), 길이 범위(칸), 막대에 붙는 물건 이름 (막대 수보다 많거나 같게)
pub const PUZZLE_BAR_COUNT: usize = 4;
pub const PUZZLE_BAR_LENGTH_RANGE: (u32, u32) = (2, 12);
pub const PUZZLE_BAR_ITEMS: &[&str] = &["칼", "도끼", "총", "곡괭이"];
/// 묻는 말 앞에 붙는 주인 이름 ("미스의 칼은"). 문제 글이 60자 안에 들도록 이름이 긴 카스테라는 뺐다.
pub const PUZZLE_BAR_OWNERS: &[&str] = &["미스", "니로", "엘리", "로건", "수산나", "헤일리", "밥", "케빈"];
/// 단서 문장. {a:은}은 "칼은"/"도끼는", {b}·{c}는 이름 그대로.
pub const PUZZLE_BAR_LONGER_CLUE: &str = "{a:은} {b}보다 길어요.";
pub const PUZZLE_BAR_SHORTER_CLUE: &str = "{a:은} {b}보다 짧아요.";
/// 막대가 3개일 때 한 문장 단서: 가운데 물건 a는 b보다 길고 c보다 짧다
pub const PUZZLE_BAR_MIDDLE_CLUE: &str = "{a:은} {b}보다 길고 {c}보다 짧아요.";
/// 묻는 말 틀 ({주인}은 미스나 팀 이름). 단서 뒤에 붙는다.
pub const PUZZLE_BAR_ASK_TEXTS: &[&str] =
    &["{주인}의 {물건:은} 어느 칸일까요?", "{주인}의 {물건:은} 어느 쪽일까요?", "{주인}의 {물건:을} 찾아 볼까요?"];

/// 임시-202 (US-142) 키 칸 세기: 탑 높이 범위와 두 탑의 높이 차 범위 (칸)
pub const PUZZLE_TOWER_HEIGHT_RANGE: (u32, u32) = (4, 7);
pub const PUZZLE_TOWER_DIFF_RANGE: (u32, u32) = (1, 3);
/// 묻는 말 틀. {높은}은 더 높은 탑 주인, {낮은}은 낮은 탑 주인
pub const PUZZLE_TOWER_ASK_TEXTS: &[&str] = &[
    "{높은}의 탑이 {낮은}의 탑보다 몇 칸 더 높을까요?",
    "{높은}의 탑은 {낮은}의 탑보다 몇 칸 더 높을까요?",
    "{낮은}의 탑보다 {높은}의 탑은 몇 칸 더 높을까요?",
];

/// 임시-203 (US-143) 무게 시소: 물건 목록, 한 문제의 물건 수(보기 수)와 시소 수 (시소 수 = 물건 수 - 1)
/// 부모 결정(2026-12-06): 시소에는 물건 대신 게임 캐릭터를 올린다. 이미 그림이 있는 무섭지 않은 캐릭터만 쓴다.
pub const PUZZLE_SEESAW_ITEMS: &[&str] = &["니로", "엘리", "로건", "미스", "카스테라"];
/// 위 이름과 같은 차례의 그림 (이름, 그림 이름). 그림 이름: "character:Niro"는 `characters.png`의 그 캐릭터 손그림
/// (`CharacterKind::name()`), 나머지는 `assets/sprites/` 안의 파일 이름. 카스테라는 둥근 좀비 카스테라 그림.
pub const PUZZLE_SEESAW_PICTURES: &[(&str, &str)] = &[
    ("니로", "character:Niro"),
    ("엘리", "character:Ellie"),
    ("로건", "character:Logan"),
    ("미스", "miss.png"),
    ("카스테라", "zombie-round.png"),
];
pub const PUZZLE_SEESAW_ITEM_COUNT: usize = 4;
pub const PUZZLE_SEESAW_COUNT: usize = 3;
pub const PUZZLE_SEESAW_ASK_TEXTS: &[&str] = &[
    "시소를 보고 가장 무거운 것을 찾아요. 어느 것일까요?",
    "시소가 이렇게 기울었어요. 가장 무거운 것은 무엇일까요?",
    "가장 무거운 것은 어느 것일까요?",
];

/// 임시-204 (US-144) 들이: 컵 수(3~4), 컵 폭 범위, 컵 높이 범위 (칸). 물높이는 1칸 ~ 컵 높이. 물의 양 = 폭 × 물높이
pub const PUZZLE_CUP_COUNT: usize = 4;
pub const PUZZLE_CUP_WIDTH_RANGE: (u32, u32) = (2, 5);
pub const PUZZLE_CUP_HEIGHT_RANGE: (u32, u32) = (4, 8);
pub const PUZZLE_CUP_ASK_TEXTS: &[&str] = &[
    "물이 가장 많은 컵은 어느 컵일까요?",
    "물이 제일 많이 담긴 컵은 어느 것일까요?",
    "물을 가장 많이 담은 컵을 찾아 볼까요?",
];

/// 임시-205 (US-145) 넓이: 고르기와 숫자 입력이 나오는 비율 (고르기 %), 모양 수, 온칸 범위, 반칸 최대 개수(짝수), 격자 칸 수
/// 온칸 1개 = 1칸, 반칸 2개 = 1칸.
pub const PUZZLE_AREA_CHOOSE_PERCENT: u32 = 50;
pub const PUZZLE_AREA_SHAPE_COUNT: usize = 4;
pub const PUZZLE_AREA_FULL_RANGE: (u32, u32) = (0, 12);
pub const PUZZLE_AREA_HALF_MAX: u32 = 8;
pub const PUZZLE_AREA_GRID: (u32, u32) = (6, 5);
/// 고르기 문제 중 이만큼(%)은 "칠한 칸이 가장 많은 모양이 정답이 아닌" 문제로 일부러 만든다 (반칸 때문에)
pub const PUZZLE_AREA_TRAP_PERCENT: u32 = 50;
pub const PUZZLE_AREA_CHOOSE_ASK_TEXTS: &[&str] = &["가장 넓은 모양은 어느 것일까요?", "넓이가 가장 큰 모양은 어느 것일까요?"];
pub const PUZZLE_AREA_TYPE_ASK_TEXTS: &[&str] = &["색칠한 모양은 몇 칸일까요?", "온칸과 반칸을 세면 모두 몇 칸일까요?"];
/// 문제 아래 작은 글 (로건이 그릴지 정한다)
pub const PUZZLE_AREA_HINT_TEXT: &str = "반쪽 2개는 1칸";

/// 임시-60 Tree는 그림 파일 대신 게임의 나무 그림(코드로 그린 것)을 쓴다. 로건은 이 이름을 보면 나무를 그린다.
pub const ENGLISH_GAME_TREE_PICTURE: &str = "game-tree";
/// 임시-59 영어 낱말 표 (48개, 부모님이 준 차례. Pole은 2026-11-20 부모님 결정으로 뺌). 한 줄에 (낱말, 그림 이름) 하나.
/// 낱말은 앞 글자만 대문자. 그림은 헤일리가 그린 `en-<소문자 낱말>.png` (D106).
/// 줄을 더하면 문제에 나오고, 빼면 안 나온다. 그림이 늦은 낱말은 잠시 빼 둔다.
/// 움직임 낱말(cry, fly 등)은 나중에 넣는다 (D104).
pub const ENGLISH_WORDS: &[(&str, &str)] = &[
    ("Acorn", "en-acorn.png"),
    ("Apron", "en-apron.png"),
    ("Baby", "en-baby.png"),
    ("Fan", "en-fan.png"),
    ("Jacket", "en-jacket.png"),
    ("Kangaroo", "en-kangaroo.png"),
    ("Lamp", "en-lamp.png"),
    ("Maple", "en-maple.png"),
    ("Paper", "en-paper.png"),
    ("Radio", "en-radio.png"),
    ("Table", "en-table.png"),
    ("Beehive", "en-beehive.png"),
    ("Cheek", "en-cheek.png"),
    ("Cheese", "en-cheese.png"),
    ("Elephant", "en-elephant.png"),
    ("Feet", "en-feet.png"),
    ("Hen", "en-hen.png"),
    ("Net", "en-net.png"),
    ("Seed", "en-seed.png"),
    ("Teeth", "en-teeth.png"),
    ("Tree", ENGLISH_GAME_TREE_PICTURE),
    ("Vest", "en-vest.png"),
    ("Dish", "en-dish.png"),
    ("Fire", "en-fire.png"),
    ("Kite", "en-kite.png"),
    ("Knife", "en-knife.png"),
    ("Lizard", "en-lizard.png"),
    ("Pine", "en-pine.png"),
    ("Slide", "en-slide.png"),
    ("Bib", "en-bib.png"),
    ("Bone", "en-bone.png"),
    ("Cone", "en-cone.png"),
    ("Doll", "en-doll.png"),
    ("Hole", "en-hole.png"),
    ("Hose", "en-hose.png"),
    ("Mole", "en-mole.png"),
    ("Mop", "en-mop.png"),
    ("Phone", "en-phone.png"),
    ("Rope", "en-rope.png"),
    ("Rose", "en-rose.png"),
    ("Smoke", "en-smoke.png"),
    ("Ice", "en-ice.png"),
    ("King", "en-king.png"),
    ("Sky", "en-sky.png"),
    ("Watch", "en-watch.png"),
    ("Candy", "en-candy.png"),
    ("Insect", "en-insect.png"),
    ("Tent", "en-tent.png"),
];
/// 임시-62 그림이 비슷해 헷갈리는 묶음 (D106). 한 묶음의 두 낱말은 한 문제의 보기 4개에 함께 나오지 않는다.
/// 한 낱말이 여러 묶음에 들 수 있다 (Pine). 줄을 더하면 묶음이 는다.
pub const ENGLISH_CONFUSING_GROUPS: &[&[&str]] = &[
    &["Pine", "Tree", "Maple"],
    &["Feet", "Teeth", "Cheek"],
    &["Hole", "Mole"],
    &["Apron", "Bib", "Vest", "Jacket"],
    &["Baby", "Doll", "King"],
    &["Fire", "Smoke", "Sky"],
    &["Hose", "Rope", "Mop"],
    &["Watch", "Phone"],
    &["Acorn", "Seed"],
    &["Cone", "Tent", "Pine"],
    &["Insect", "Beehive"],
    &["Ice", "Candy"],
];

// ---- M7 제작과 동굴 (stories/backlog.md M7 맨 위 표. 임시-N은 아이·부모가 언제든 바꿀 수 있다) ----
// x는 모두 몸 가운데다. 시간은 모두 실제 시간이라 빨리감기로 빨라지지 않는다.

/// 임시-16, 임시-36 캐기와 입구·출구·제작대 쓰기가 몸 양쪽(등 뒤 포함)으로 닿는 거리 (픽셀).
/// 닿는 것 중 가장 가까운 하나만 쓰고, 거리가 같으면 바라보는 쪽을 먼저 쓴다.
pub const MINE_REACH: f32 = 100.0;

/// 임시-14 나무 자리. 산의 나뭇가지 발판과는 다른 나무다. 줄을 더하면 그대로 새 나무가 된다.
pub const TREE_XS: [f32; 4] = [900.0, 1850.0, 2840.0, 3040.0];
/// M7 나무 크기 (가로, 세로). 수산나가 정한 처음 값.
pub const TREE_WIDTH: f32 = 48.0;
pub const TREE_HEIGHT: f32 = 96.0;
/// 임시-14 캔 나무가 다시 자랄 때까지 (초)
pub const TREE_REGROW_SECONDS: f32 = 30.0;

/// 임시-11 화산의 동굴 입구 자리와 크기. 크기는 수산나가 정한 처음 값.
pub const CAVE_ENTRANCE_X: f32 = 1060.0;
pub const CAVE_ENTRANCE_WIDTH: f32 = 96.0;
pub const CAVE_ENTRANCE_HEIGHT: f32 = 96.0;
/// 임시-12 동굴 안 출구 자리. 크기는 입구와 같다.
pub const CAVE_EXIT_X: f32 = 60.0;
/// 임시-12 동굴 안 광석 덩이 자리. 줄을 더하면 그대로 새 덩이가 된다.
pub const ORE_LUMP_XS: [f32; 6] = [300.0, 400.0, 500.0, 620.0, 740.0, 860.0];
/// M7 광석 덩이 크기 (가로, 세로). 수산나가 정한 처음 값.
pub const ORE_LUMP_WIDTH: f32 = 48.0;
pub const ORE_LUMP_HEIGHT: f32 = 48.0;
/// 임시-15 캔 덩이가 다시 생길 때까지 (초)
pub const ORE_REGROW_SECONDS: f32 = 30.0;
/// 임시-15, D75 광석이 나올 확률. 일곱을 더하면 1이어야 한다.
/// 희귀한 순서 다이아몬드 > 에메랄드 > 루비는 아이가 정했다 (US-079).
pub const ORE_IRON_CHANCE: f32 = 0.60;
pub const ORE_COPPER_CHANCE: f32 = 0.15;
pub const ORE_SILVER_CHANCE: f32 = 0.10;
pub const ORE_RUBY_CHANCE: f32 = 0.07;
pub const ORE_GOLD_CHANCE: f32 = 0.05;
pub const ORE_EMERALD_CHANCE: f32 = 0.025;
pub const ORE_DIAMOND_CHANCE: f32 = 0.005;
/// 임시-13 밤에도 동굴에 들어갈지. false면 18:00에 입구 앞으로 나온다.
/// true면 밤에도 있을 수 있고, 몬스터는 입구 앞에서 기다린다.
pub const CAVE_OPEN_AT_NIGHT: bool = false;
/// 동굴에 있는 동안 맵이 보는 주인공 몸의 y. 입구 위 먼 하늘이라서 코인·미스·시민·몬스터에 닿지 않는다.
pub const CAVE_AWAY_Y: f32 = -10000.0;

/// 임시-18 집의 제작대 자리와 크기. 크기는 수산나가 정한 처음 값.
pub const WORKBENCH_X: f32 = 2930.0;
pub const WORKBENCH_WIDTH: f32 = 64.0;
pub const WORKBENCH_HEIGHT: f32 = 64.0;
/// 임시-18 제작대를 여는 동안 시계·몬스터·코인이 멈추는지.
/// false면 게임은 흐르고 주인공만 서 있다.
pub const CRAFTING_PAUSES_GAME: bool = true;
/// 임시-19 곡괭이 모양. D5 그림이고 아이 그림이 오면 바꾼다 (D53). 칸이 어긋나도 안 나온다.
pub const CRAFT_WOOD_MARK: char = '나';
pub const CRAFT_IRON_MARK: char = '철';
pub const PICKAXE_SHAPE: [[char; CRAFT_GRID_WIDTH]; CRAFT_GRID_HEIGHT] = [
    ['철', '나', '철', ' '],
    [' ', '나', ' ', ' '],
    [' ', '나', '나', ' '],
];

/// M7 재료 이름. 정보판이 쓴다.
pub const WOOD_NAME: &str = "나무";
pub const IRON_NAME: &str = "철광석";
pub const COPPER_NAME: &str = "동";
pub const SILVER_NAME: &str = "은";
pub const GOLD_NAME: &str = "금";
/// D75 새 광물 이름 (US-079)
pub const RUBY_NAME: &str = "루비";
pub const EMERALD_NAME: &str = "에메랄드";
pub const DIAMOND_NAME: &str = "다이아몬드";
pub const RUBY_MINED_TEXT: &str = "루비를 캤어요!";
pub const EMERALD_MINED_TEXT: &str = "에메랄드를 캤어요!";
pub const DIAMOND_MINED_TEXT: &str = "영차! 다이아몬드를 캤어요!";
/// US-065 캤을 때 문구
pub const WOOD_MINED_TEXT: &str = "나무를 캤어요!";
pub const IRON_MINED_TEXT: &str = "철광석을 캤어요!";
pub const COPPER_MINED_TEXT: &str = "동을 캤어요!";
pub const SILVER_MINED_TEXT: &str = "은을 캤어요!";
pub const GOLD_MINED_TEXT: &str = "금을 캤어요!";
/// US-064 동굴 문구와 장소 이름
pub const CAVE_NAME: &str = "동굴";
pub const CAVE_NIGHT_OUT_TEXT: &str = "밤이 왔어요! 밖으로 나왔어요";
pub const CAVE_CLOSED_TEXT: &str = "동굴은 낮에 열려요";
/// 임시-36 폰 버튼 글. 그때 쓸 것에 맞게 바뀐다 (`Usable::button_text`).
pub const MINE_BUTTON_TEXT: &str = "캐기";
pub const CAVE_ENTER_BUTTON_TEXT: &str = "들어가기";
pub const CAVE_EXIT_BUTTON_TEXT: &str = "나가기";
pub const WORKBENCH_BUTTON_TEXT: &str = "만들기";

// ---- M13 안테나 (US-151, D123·D124) ----

/// 일반 플레이에서 안테나가 보이고 주워지는지. 몬스터 세계로 가는 첫 고리다 (D136, US-162: 부모님 결정 2026-12-27로 켰다).
/// false로 바꾸면 `?qa`에서만 갈 수 있다.
pub const ANTENNA_IN_NORMAL_PLAY: bool = true;
/// 안 주운 안테나가 이만큼 안에 있으면 힌트를 준다 (픽셀, 임시). 화면 하나는 960이다 (D136, `Game::antenna_hint`).
pub const ANTENNA_HINT_RANGE: f32 = 600.0;
/// 그때 주인공 머리 위에 잠깐씩 뜨는 글 (소리는 없다)
pub const ANTENNA_BEEP_TEXT: &str = "삐삐";
/// "삐삐"가 다시 뜰 때까지 걸리는 초: (끝자락, 바로 앞). 가까울수록 자주 뜬다 (임시)
pub const ANTENNA_BEEP_SECONDS: (f32, f32) = (2.6, 1.0);
/// 안테나 자리를 상자·몬스터·문제 뽑기와 따로 굴리려고 게임 시드에 섞는 값
pub const ANTENNA_SEED_MIX: u32 = 0x5EED_0151;
/// 안테나 크기 (가로와 세로가 같다, 픽셀)
pub const ANTENNA_SIZE: f32 = 48.0;
/// 안테나 양옆으로 이만큼 안에는 상자·나무·문 같은 것이 없다 (픽셀)
pub const ANTENNA_CLEAR_AROUND: f32 = 16.0;
/// 빈자리를 찾아보는 최대 횟수. 다 써도 없으면 `ANTENNA_FALLBACK_X`에 놓는다.
pub const ANTENNA_SPOT_TRIES: usize = 200;
/// 기본 자리 (몸 가운데 x): 동굴 입구와 화산 바위 사이. 상자가 절대 놓이지 않는 곳이다 (`BOX_CLEAR_AROUND_CAVE`).
pub const ANTENNA_FALLBACK_X: f32 = 1180.0;
/// 미스가 숨는 큰 돌·바위 그림의 폭 (픽셀). 안테나가 그 뒤에 가리지 않게 비운다.
pub const ANTENNA_HIDE_SPOT_WIDTH: f32 = 116.0;
/// 집 그림의 왼쪽·오른쪽 끝 (지붕 처마까지, `view/places.rs`의 집과 같다). 안테나는 이 안에 놓지 않는다 (아이 결정: 집은 아니야).
pub const ANTENNA_HOUSE_LEFT: f32 = 3379.0;
pub const ANTENNA_HOUSE_RIGHT: f32 = 3731.0;
/// `?qa`로 안테나를 놓을 때 플레이어 몸 가운데에서 떨어진 거리 (픽셀). `MINE_REACH` 안이라 바로 주울 수 있다.
pub const ANTENNA_QA_DISTANCE: f32 = 80.0;
/// `?qa`로 놓을 때 자리가 막혀 있으면 안테나 폭만큼씩 멀리, 앞뒤로 이만큼 번 찾아본다.
pub const ANTENNA_QA_TRIES: usize = 20;
/// 폰 버튼 글과 주웠을 때 글
pub const ANTENNA_BUTTON_TEXT: &str = "줍기";
pub const ANTENNA_FOUND_TEXT: &str = "안테나를 찾았어요!";
/// 그다음에 한 번 이어지는 글 (US-162): 무엇을 하면 되는지
pub const ANTENNA_HOW_TEXT: &str = "밤에 가방에서 안테나를 써 보세요!";
/// 안테나를 쓴 다음 날 아침 새 안테나가 생겼을 때 글 (US-163, D140, 임시)
pub const ANTENNA_NEW_TEXT: &str = "새 안테나가 나타났어요!";
/// 아직 문을 열 수 없는 날(`GATE_FIRST_DAY` 전)에 주웠을 때는 이 글이다. 어느 글인지는 `Game::antenna_how_text`가 고른다.
pub const ANTENNA_HOW_FIRST_DAY_TEXT: &str = "내일 밤에 가방에서 안테나를 써 보세요!";

// ---- M13 귀요미 우체통의 편지와 지도 (US-148·149, D138) ----

/// 우체통 가운데 x [임시]: 집 앞, 문 오른쪽. 문에 닿는 거리(3597까지)보다 멀고, 상자·안테나·저승문이 놓이지 않는 곳이다.
pub const POSTBOX_X: f32 = 3650.0;
/// 우체통 크기 (픽셀) [임시]. 그림(96×128)의 절반이다.
pub const POSTBOX_WIDTH: f32 = 48.0;
pub const POSTBOX_HEIGHT: f32 = 64.0;
/// 며칠째 아침부터 편지가 와 있는지 (부모님 결정: 첫날 아침)
pub const LETTER_FIRST_DAY: u32 = 1;
/// 폰 버튼 글
pub const POSTBOX_BUTTON_TEXT: &str = "편지 보기";
/// 편지 글 [임시]. 아이가 정한 것: 몬스터 세상으로 초대하는 초대장. "둘째 날"은 `GATE_FIRST_DAY`와 같아야 한다 (시험이 지킨다).
pub const LETTER_TITLE: &str = "초대장";
pub const LETTER_LINES: [&str; 3] =
    ["너를 몬스터 세상에 초대할게!", "안테나를 찾아 봐. 둘째 날 밤부터 문을 열 수 있어.", "지도도 같이 보낼게!"];
pub const LETTER_FROM_TEXT: &str = "귀요미 우체통이";
/// 처음 읽고 닫았을 때 한 번 나오는 글
pub const LETTER_RECEIVED_TEXT: &str = "편지를 받았어요!";
/// 지도에 나오는 글. `AntennaPlace::ALL` 순서다 (아이 답: "안테나는 ○○에 있어요!"). 주웠으면 `ANTENNA_FOUND_TEXT`다.
pub const MAP_ANTENNA_TEXTS: [&str; 5] = [
    "안테나는 해변에 있어요!",
    "안테나는 화산에 있어요!",
    "안테나는 산에 있어요!",
    "안테나는 집 근처에 있어요!",
    "안테나는 동굴에 있어요!",
];
/// 안테나를 쓴 뒤 다음 날 아침까지 지도에 나오는 글 (US-163, D140, 임시)
pub const MAP_ANTENNA_TOMORROW_TEXT: &str = "내일 아침에 새 안테나가 나와요!";
/// 마지막 밤(`DAYS_TO_CLEAR`일째)에 썼을 때의 지도 글. 아침이면 클리어라 새 안테나가 없다 (임시)
pub const MAP_ANTENNA_ALL_USED_TEXT: &str = "안테나를 다 썼어요!";
/// 지도를 펼 수 없을 때 글
pub const MAP_IN_MONSTER_WORLD_TEXT: &str = "여기서는 지도를 볼 수 없어요";
pub const MAP_NO_MAP_TEXT: &str = "우체통 편지를 먼저 읽어요";

// ---- M13 저승문 (US-152, D121~D125) ----

/// 며칠째 밤부터 저승문을 열 수 있는지 (아이 답: 1일째는 안 되고 2일째부터). 밤은 18:00부터 다음 06:00까지가 한 날이다.
pub const GATE_FIRST_DAY: u32 = 2;
/// 저승문이 서는 자리의 크기 (픽셀). 빈자리를 찾을 때 쓴다. 그림(208×192)은 1배로 그려서 이 네모보다
/// 양옆으로 약 20픽셀, 위로 약 27픽셀 더 나간다 (막는 것이 아니라 그림뿐이다). 입구의 가운데가 이 네모의 가운데다.
pub const GATE_WIDTH: f32 = 150.0;
pub const GATE_HEIGHT: f32 = 146.0;
/// 하얀 입구의 크기 (픽셀, 그림 안 x 59~148, y 108~186). 캐릭터 몸(48×64)이 넉넉히 들어간다. 들어가기는 이 네모로 본다.
pub const GATE_DOOR_WIDTH: f32 = 89.0;
pub const GATE_DOOR_HEIGHT: f32 = 78.0;
/// 안테나를 쓴 자리에서 문 가운데까지의 거리 (픽셀). 열리자마자 몸에 닿지 않는다.
pub const GATE_DISTANCE: f32 = 100.0;
/// 바로 옆이 막혔으면 이만큼씩 더 멀리, 오른쪽과 왼쪽을 이만큼 번 찾아본다. 가장 먼 자리(400픽셀)도 문 네모는 화면 안에 다 보이고, 그림의 지붕 끝만 약 15픽셀 나갈 수 있다.
pub const GATE_SEARCH_STEP: f32 = 20.0;
pub const GATE_SEARCH_TRIES: usize = 16;
/// 열렸을 때 글과 열 수 없을 때 글
pub const GATE_OPENED_TEXT: &str = "저승문이 열렸어요!";
pub const GATE_NO_ANTENNA_TEXT: &str = "안테나를 먼저 찾아요";
pub const GATE_INSIDE_TEXT: &str = "밖에서 써요";
pub const GATE_DAYTIME_TEXT: &str = "밤에 써요";
pub const GATE_FIRST_NIGHT_TEXT: &str = "아직은 안 돼요. 내일 밤에 가요";
pub const GATE_ALREADY_OPEN_TEXT: &str = "저승문이 벌써 열려 있어요";
/// 폰 버튼 글
pub const GATE_ENTER_BUTTON_TEXT: &str = "들어가기";
/// 문 위에 뜨는 글. 옆에 있는 동굴의 "들어가기"와 헷갈리지 않게 문 이름을 넣는다 (화면 전용).
pub const GATE_ENTER_TAG_TEXT: &str = "저승문 들어가기";

// ---- M13 몬스터 세계 (US-153, US-157, D126~D132. 도깨비 60마리는 아이 답, 나머지는 임시) ----

/// 한 번에 나오는 도깨비 수 (아이 답, D128). 쓰러지면 그 밤에는 다시 안 나온다.
pub const MONSTER_WORLD_DOKKAEBI_COUNT: usize = 60;
/// 땅 너비 (픽셀, 다섯 곳 = 9,600). 해변 맵처럼 옆으로 이어진다. 60마리가 약 156픽셀씩 떨어져 선다.
pub const MONSTER_WORLD_WIDTH: f32 = MONSTER_PLACE_WIDTH * MONSTER_PLACE_NAMES.len() as f32;
/// 땅의 왼쪽 끝 x. 원래 맵(0 ~ `MAP_WIDTH`)과 아주 멀리 두어서, x만 보고도 어느 세계인지 알고 두 세계의 것이 서로 닿지 않는다.
pub const MONSTER_WORLD_LEFT: f32 = 20_000.0;
/// x가 이보다 크면 몬스터 세계다. 두 세계 사이의 빈 곳이다.
pub const MONSTER_WORLD_BORDER_X: f32 = MONSTER_WORLD_LEFT / 2.0;
/// 도착하는 자리 (몸 가운데 x). 첫 곳인 도깨비산 안이다 (확정, D133).
pub const MONSTER_WORLD_ARRIVAL_X: f32 = MONSTER_WORLD_LEFT + SCREEN_WIDTH / 2.0;
/// 도착 자리에서 이만큼 안에는 처음에 도깨비 몸이 없다 (픽셀)
pub const MONSTER_WORLD_CLEAR_AROUND: f32 = 160.0;
/// 아침에 돌아온 뒤 다치지 않는 시간 (초, 임시-226)
pub const MONSTER_WORLD_RETURN_SAFE_SECONDS: f32 = 2.0;
/// 하늘(위, 아래)과 땅 색 (빨강, 초록, 파랑). 보랏빛 하늘과 어두운 보라 땅 (임시-220, 아이에게 묻는 중)
pub const MONSTER_WORLD_SKY_TOP_RGB: (u8, u8, u8) = (58, 36, 104);
pub const MONSTER_WORLD_SKY_BOTTOM_RGB: (u8, u8, u8) = (150, 104, 190);
pub const MONSTER_WORLD_GROUND_RGB: (u8, u8, u8) = (62, 42, 84);
/// 뒤쪽 산, 앞쪽 산, 산 아래 안개 색 (화면 전용, 임시-220). 안개가 밝아서 앞에 선 도깨비의 어두운 다리가 보인다.
pub const MONSTER_WORLD_FAR_MOUNTAIN_RGB: (u8, u8, u8) = (112, 76, 160);
pub const MONSTER_WORLD_NEAR_MOUNTAIN_RGB: (u8, u8, u8) = (88, 58, 130);
pub const MONSTER_WORLD_MIST_RGB: (u8, u8, u8) = (172, 136, 206);
/// 도착했을 때, 모두 잡았을 때 글
pub const MONSTER_WORLD_ARRIVED_TEXT: &str = "몬스터 세계에 왔어요!";
pub const MONSTER_WORLD_ALL_DEFEATED_TEXT: &str = "도깨비를 모두 잡았어요! 광석이 쏟아져요!";
/// 아침에 돌아올 때 글. 꼬끼오가 먼저 나오고 다음 글이 이어진다 (아이 말)
pub const MONSTER_WORLD_ROOSTER_TEXT: &str = "꼬끼오~ 도깨비들이 없어졌어요";
pub const MONSTER_WORLD_RETURNED_TEXT: &str = "아침이 되어서 몬스터 세계에서 원래 세상으로 돌아왔어요";
/// `?qa`로 아침 바로 앞으로 갈 때 06:00까지 남기는 시간 (초). 게임 시계로 05:57쯤이다.
pub const MONSTER_WORLD_QA_SECONDS_BEFORE_MORNING: f32 = 2.0;
/// `?qa`에서 원래 맵에서만 되는 칸을 몬스터 세계에서 눌렀을 때 글
pub const MONSTER_WORLD_QA_BLOCKED_TEXT: &str = "몬스터 세계에서는 안 돼요";
/// 오갈 때 화면이 하얘지는 시간과 걷히는 시간 (초, 화면 전용). 부드럽게 한 번뿐이다.
pub const WHITE_RISE_SECONDS: f32 = 0.35;
pub const WHITE_FADE_SECONDS: f32 = 0.9;
/// 돌아온 글 하나가 보이는 시간 (초). 두 글이 차례로 나온다. 다른 큰 글(2.2초)보다 길어서 아이가 끝까지 읽는다.
pub const MONSTER_WORLD_WORDS_SECONDS: f32 = 3.2;
/// 도착 글이 사라진 뒤 가까운 도깨비의 첫인사가 보이는 시간 (초)
pub const MONSTER_WORLD_HELLO_SECONDS: f32 = 2.2;
/// 인사하는 두 도깨비가 이보다 가까우면 말풍선이 겹쳐서 하나만 말한다 (픽셀)
pub const MONSTER_WORLD_HELLO_GAP: f32 = 300.0;
/// D132 빨리감기가 켜져 있을 때 몬스터 세계의 시계 배속 (원래 맵은 `DEV_FAST_FORWARD_SCALE`).
/// 밤 600초를 2배로 지나서 밤이 시작될 때 들어가면 실제로 약 5분 논다. 빨리감기를 껐으면 1배 그대로다.
pub const MONSTER_WORLD_FAST_FORWARD_SCALE: f32 = 2.0;

// ---- M13 몬스터 세계 다섯 곳 (US-154, D133. 도깨비 동굴은 뺐다. 이름은 아이 그림 목록, 순서와 크기와 자리는 임시) ----

/// 곳 이름, 왼쪽부터 오른쪽 차례. 마지막 곳 다음은 다시 첫 곳이다.
pub const MONSTER_PLACE_NAMES: [&str; 5] = ["도깨비산", "도깨비 화산", "도깨비 상점", "도깨비 바다", "도깨비 강"];
/// 다른 곳에 들어섰을 때 글 (이름과 같은 차례)
pub const MONSTER_PLACE_ENTERED_TEXTS: [&str; 5] =
    ["도깨비산에 왔어요!", "도깨비 화산에 왔어요!", "도깨비 상점에 왔어요!", "도깨비 바다에 왔어요!", "도깨비 강에 왔어요!"];
/// 한 곳의 너비 (픽셀, 화면 2개)
pub const MONSTER_PLACE_WIDTH: f32 = SCREEN_WIDTH * 2.0;
/// 들어선 글이 나온 자리에서 이만큼 움직이기 전에는 다음 들어선 글이 안 나온다 (픽셀). 경계에서 왔다 갔다 해도 되풀이되지 않는다.
/// 걸어서 약 2.2초라 앞 글이 다 보인 뒤다.
pub const MONSTER_PLACE_TELL_AGAIN_DISTANCE: f32 = 480.0;
/// 이름표 크기와, 곳의 왼쪽 끝에서 이름표 가운데까지 (픽셀). 땅 위에 서고 아무것도 막지 않는다.
pub const MONSTER_SIGN_WIDTH: f32 = 180.0;
pub const MONSTER_SIGN_HEIGHT: f32 = 120.0;
pub const MONSTER_SIGN_X: f32 = 200.0;
/// 바다와 강 다리: 곳의 왼쪽 끝에서 다리 왼쪽 끝까지, 다리 길이 (픽셀). 다리 아래가 물이다.
/// 600보다 길면 다리 가운데에서 60마리를 다 잡았을 때 돌아가는 문이 화면 밖에 열린다. 다리가 이름표에 더 가까워도 그 사이에 문이 설 자리가 모자란다.
pub const MONSTER_SEA_BRIDGE_X: f32 = 820.0;
pub const MONSTER_SEA_BRIDGE_LENGTH: f32 = 600.0;
pub const MONSTER_RIVER_BRIDGE_X: f32 = 820.0;
pub const MONSTER_RIVER_BRIDGE_LENGTH: f32 = 480.0;
/// 다리 두께 (픽셀). 윗면이 걷는 땅과 같은 높이다.
pub const MONSTER_BRIDGE_THICKNESS: f32 = 24.0;
/// 바다 다리에 올라섰을 때 글. 체력은 줄지 않는다 (D133).
pub const HOT_SEA_TEXT: &str = "앗 뜨거워!";
/// 바다 다리에서 이만큼 벗어났다가 다시 올라서야 또 말한다 (픽셀)
pub const HOT_SEA_TELL_AGAIN_DISTANCE: f32 = 240.0;
/// `?qa`로 곳을 골라 옮길 때 서는 자리: 곳의 왼쪽 끝에서 몸 가운데까지 (픽셀). 이름표 바로 옆이고 다리 앞이다.
pub const MONSTER_PLACE_QA_X: f32 = 340.0;

// ---- M13 돌아가는 문 (US-159, D134. 60마리를 다 잡으면 열리는 것은 확정, 나머지는 임시) ----

/// 주인공 몸 가운데에서 돌아가는 문 가운데까지 (픽셀). 막혔으면 저승문처럼 `GATE_SEARCH_STEP`씩 더 멀리 찾는다.
/// `MINE_REACH`가 닿지 않을 만큼 멀어서, 쿵이나 캐기를 연달아 누르던 버튼으로 바로 들어가 버리지 않는다.
pub const RETURN_GATE_DISTANCE: f32 = 180.0;
pub const RETURN_GATE_OPENED_TEXT: &str = "돌아가는 문이 열렸어요!";
/// 문 위에 뜨는 글 (화면 전용)
pub const RETURN_GATE_ENTER_TAG_TEXT: &str = "돌아가는 문 들어가기";
/// 돌아가는 문으로 나왔을 때 글. 아침이 아니라서 꼬끼오는 없다.
pub const MONSTER_WORLD_LEFT_BY_GATE_TEXT: &str = "원래 세상으로 돌아왔어요!";

// ---- M13 도깨비 골 큐브 (US-155, D127·D128. 20마리는 아이 답, 나머지는 임시) ----

pub const CUBE_NAME: &str = "도깨비 골 큐브";
/// 큐브 크기 (가로와 세로가 같다, 픽셀)
pub const CUBE_SIZE: f32 = 40.0;
/// 몬스터 세계에 들어갈 때마다 땅에 놓이는 큐브 수. 캐면 그 밤에는 다시 안 생긴다.
pub const CUBE_COUNT: usize = 3;
/// 도착 자리에서 큐브 가운데까지 적어도 이만큼 떨어진다 (픽셀)
pub const CUBE_CLEAR_AROUND_ARRIVAL: f32 = 400.0;
/// 큐브끼리 적어도 이만큼 떨어진다 (픽셀). 아래 두 값을 더한 것이다: 곳마다 많아야 하나라서 이만큼은 늘 떨어진다.
pub const CUBE_MIN_GAP: f32 = CUBE_PLACE_LEFT_ROOM + CUBE_PLACE_RIGHT_ROOM;
/// 한 곳에서 큐브 가운데가 놓일 수 있는 범위: 곳의 왼쪽 끝에서 이만큼 뒤부터 (이름표를 지난 자리), 오른쪽 끝에서 이만큼 앞까지 (픽셀). 큐브와 다음 곳 이름표 사이에도 돌아가는 문이 설 만큼이다.
pub const CUBE_PLACE_LEFT_ROOM: f32 = 560.0;
pub const CUBE_PLACE_RIGHT_ROOM: f32 = 100.0;
/// 바다와 강에서는 다리 오른쪽 끝에서 이만큼 지난 자리부터 놓인다. 다리와 큐브 사이에 돌아가는 문이 설 만큼이다.
pub const CUBE_CLEAR_AFTER_BRIDGE: f32 = 200.0;
/// 큐브 자리를 다른 뽑기와 따로 굴리려고 게임 시드에 섞는 값
pub const CUBE_SEED_MIX: u32 = 0x5EED_0155;
/// 큐브 하나가 한 번에 넣는 가장 많은 도깨비 수 (아이 답, D128)
pub const CUBE_CATCH_MOST: usize = 20;
/// 주인공 몸 가운데에서 이 거리(픽셀) 안에 몸 가운데가 있는 도깨비가 들어간다 (임시-227).
/// 도깨비들은 서로 떨어져 서므로 이만큼은 되어야 20마리가 들어간다. 화면 밖 240픽셀까지다.
pub const CUBE_CATCH_RANGE: f32 = 720.0;
/// 다 캤을 때 글과 쓸 수 없을 때 글
pub const CUBE_MINED_TEXT: &str = "도깨비 골 큐브를 캤어요!";
/// 큐브로 잡은 마릿수 글. `{}` 자리에 수가 들어간다.
pub const CUBE_CAUGHT_TEXT: &str = "도깨비 {}마리를 잡았어요!";
/// 광석 비를 이어서 주운 개수 글과, 아침에 저절로 가방에 들어온 광석 글 (US-158). `{}` 자리에 수가 들어간다.
pub const ORES_PICKED_TEXT: &str = "광석 {}개를 주웠어요!";
pub const ORES_LEFT_IN_BAG_TEXT: &str = "남은 광석 {}개도 가방에 넣었어요";
pub const USE_NO_DOKKAEBI_NEAR_TEXT: &str = "가까이에 도깨비가 없어요";
pub const USE_ONLY_IN_MONSTER_WORLD_TEXT: &str = "몬스터 세계에서 써요";

// ---- M13 도깨비 60마리 상 (US-158, D130. 갑옷 이름과 24분은 아이 답, 나머지는 임시) ----

/// 광석 비: 나무를 뺀 광석 7종이 종류마다 이만큼 떨어진다.
pub const ORE_RAIN_EACH: usize = 3;
/// 떨어지는 광석 크기 (가로와 세로가 같다, 픽셀)
pub const ORE_RAIN_SIZE: f32 = 28.0;
/// 떨어지는 빠르기 (초당 픽셀)
pub const ORE_RAIN_FALL_SPEED: f32 = 300.0;
/// 주인공을 가운데 두고 옆으로 이만큼씩 떨어져 내린다 (픽셀). 21개가 800픽셀이라 한 화면에 다 보인다.
pub const ORE_RAIN_GAP: f32 = 40.0;
/// 하나씩 차례로 떨어지게 화면 위에서 이만큼씩 더 높은 곳에서 시작한다 (픽셀).
pub const ORE_RAIN_HEIGHT_STEP: f32 = 40.0;
/// 왼쪽부터 차례로 떨어지지 않게 섞는 수: 왼쪽에서 n번째는 (n × 이 수)를 개수로 나눈 나머지 차례에 떨어진다.
pub const ORE_RAIN_MIX: usize = 8;
/// 다이아몬드 갑옷(12분)의 두 배 (게임 속 초, D71 방식)
pub const DIA_RARELITE_ARMOR_SECONDS: f32 = 24.0 * 60.0;
pub const DIA_RARELITE_ARMOR_NAME: &str = "다이아레어라이트 갑옷";
/// 이미 입고 있어서 또 입지 않을 때, 상점 갑옷의 시간이 지금 남은 시간보다 짧아서 팔지 않을 때 글
pub const USE_ALREADY_WEARING_TEXT: &str = "벌써 입고 있어요";
pub const SHOP_BETTER_ARMOR_ON_TEXT: &str = "지금 갑옷이 더 좋아요";
pub const DIA_RARELITE_ARMOR_GOT_TEXT: &str = "다이아레어라이트 갑옷을 얻었어요!";

// ---- M13 도깨비 상점 (US-160·161, D135. 감투 30초(D139)와 "때려도 안 풀림"은 확정, 나머지는 임시) ----

/// 도깨비 상점 곳의 왼쪽 끝에서 상점 문 가운데까지 (픽셀). 문 크기와 닿는 거리는 집 문(`HOUSE_DOOR_*`)과 같다.
pub const DOKKAEBI_SHOP_DOOR_X: f32 = 470.0;
/// 도깨비 방망이 (플레이어 무기). 강화하지 않은 도끼와 같고 강화는 없다. `DOKKAEBI_CLUB_*`은 도깨비가 휘두르는 방망이다.
pub const PLAYER_CLUB_NAME: &str = "도깨비 방망이";
pub const PLAYER_CLUB_HELP_TEXT: &str = "쓰러진 몬스터가 동전으로 변해요";
pub const PLAYER_CLUB_PRICE: u32 = 3000;
pub const PLAYER_CLUB_ATTACK: u32 = AXE_ATTACK;
pub const PLAYER_CLUB_RANGE: f32 = AXE_RANGE;
/// 방망이로 쓰러뜨린 몬스터 하나가 변하는 동전 수. 원래 주던 코인 대신이고 바로 지갑에 들어온다.
pub const PLAYER_CLUB_COINS: u32 = 10;
/// 도깨비 감투: 쓰면 몬스터가 이만큼(실제 초) 주인공을 못 본다. 빨리감기와 상관없다.
pub const DOKKAEBI_HAT_NAME: &str = "도깨비 감투";
pub const DOKKAEBI_HAT_HELP_TEXT: &str = "30초 동안 몬스터가 못 봐요. 도깨비도 안 와요";
pub const DOKKAEBI_HAT_PRICE: u32 = 2000;
pub const DOKKAEBI_HAT_SECONDS: f32 = 30.0;
/// 끝나기 이만큼(실제 초) 전에 미리 알려 준다.
pub const DOKKAEBI_HAT_WARNING_SECONDS: f32 = 10.0;
pub const DOKKAEBI_HAT_ON_TEXT: &str = "스르륵! 이제 몬스터가 못 봐요";
pub const DOKKAEBI_HAT_ALMOST_OFF_TEXT: &str = "감투가 곧 사라져요!";
pub const DOKKAEBI_HAT_OFF_TEXT: &str = "감투가 사라졌어요. 이제 몬스터가 볼 수 있어요";
pub const USE_HAT_ALREADY_ON_TEXT: &str = "벌써 감투를 쓰고 있어요";
/// 하나만 가질 수 있는 도깨비 상점 물건을 또 사려고 할 때
pub const SHOP_ALREADY_OWNED_TEXT: &str = "벌써 있어요";
/// `?qa`로 한 번에 받는 감투 수
pub const DOKKAEBI_HAT_QA_COUNT: u32 = 3;

// ---- M8 상점 (stories/backlog.md M8 맨 위 표, docs/02-plan.md D65·D71. 임시-N은 아이·부모가 언제든 바꿀 수 있다) ----

/// 임시-22 집 문 가운데 x (집 그림 가운데). 크기는 집 그림의 문과 같다.
pub const HOUSE_DOOR_X: f32 = 3555.0;
pub const HOUSE_DOOR_WIDTH: f32 = 68.0;
pub const HOUSE_DOOR_HEIGHT: f32 = 112.0;
/// [임시] 부모님 결정 2026-11-15: 집 문은 바로 앞에서만 들어간다. 몸 가운데가 문 폭 안이거나 문 좌우로 이만큼(픽셀) 안일 때.
/// 다른 것(나무·제작대·동굴 입구)은 그대로 `MINE_REACH`를 쓴다.
pub const HOUSE_DOOR_REACH: f32 = 8.0;
/// 임시-36 폰 버튼 글
pub const HOUSE_DOOR_BUTTON_TEXT: &str = "들어가기";
/// 임시-24 상점 화면이 열려 있는 동안 게임 속 시간이 모두 멈춘다
pub const SHOP_PAUSES_GAME: bool = true;

/// 가격 (코인, D65, 아이가 정함). 칼·도끼·총은 상점에서 팔지 않는다 (부모님 결정 2026-11-14).
pub const HEALTH_POTION_PRICE: u32 = 100;
pub const POISON_POTION_PRICE: u32 = 100;
pub const SKATES_PRICE: u32 = 200;
pub const RAINBOW_ARMOR_PRICE: u32 = 500;
pub const DIAMOND_ARMOR_PRICE: u32 = 1000;

/// 상점 물건 이름
pub const HEALTH_POTION_NAME: &str = "체력 포션";
pub const POISON_POTION_NAME: &str = "독약 포션";
pub const SKATES_NAME: &str = "스케이트";
pub const RAINBOW_ARMOR_NAME: &str = "무지개 갑옷";
pub const DIAMOND_ARMOR_NAME: &str = "다이아몬드 갑옷";

/// 상점 문구
pub const SHOP_NOT_ENOUGH_COINS_TEXT: &str = "코인이 모자라요";
pub const SHOP_ALREADY_HAVE_TEXT: &str = "가지고 있어요";
pub const SHOP_NONE_TO_SELL_TEXT: &str = "팔 것이 없어요";
/// 상점 화면 안내 글
pub const SHOP_HINT_TEXT: &str = "물건을 눌러서 사요";
/// 산 뒤, 판 뒤 잠깐 나오는 글
pub const SHOP_BOUGHT_TEXT: &str = "샀어요!";
pub const SHOP_SOLD_TEXT: &str = "팔았어요!";
/// 06:00에 스케이트가 벗겨질 때 나오는 글 (`ShopEvent::SkatesOff`)
pub const SKATES_OFF_TEXT: &str = "아침이 되어 스케이트를 벗었어요";
/// 갑옷 시간이 끝날 때 나오는 글 (`ShopEvent::ArmorOff`)
pub const ARMOR_OFF_TEXT: &str = "갑옷 시간이 끝났어요";

/// 임시-25 스케이트를 신으면 걷는 빠르기가 이만큼 곱해진다.
pub const SKATES_SPEED_MULTIPLIER: f32 = 1.5;
/// 스케이트가 벗겨지는 아침 (부모님 결정 2026-11-21): 낮에 신으면 다음 06:00(1번째 아침),
/// 밤(18:00~06:00)에 신으면 하루 더 지난 06:00(2번째 아침)에 벗겨진다. 상자에서 얻어 신어도 같다.
pub const SKATES_MORNINGS_WHEN_WORN_BY_DAY: u32 = 1;
pub const SKATES_MORNINGS_WHEN_WORN_AT_NIGHT: u32 = 2;

/// 임시-26 갑옷 무적 시간 (게임 속 초 = 빨리감기 배수만큼 빨리 준다, D71). 다이아몬드 12분, 무지개 72초.
pub const DIAMOND_ARMOR_SECONDS: f32 = 12.0 * 60.0;
pub const RAINBOW_ARMOR_SECONDS: f32 = 72.0;

/// 임시-27 체력 포션이 채우는 체력
pub const HEALTH_POTION_HEAL: u32 = 5;
/// 임시-28 독약 포션: 주인공 몸 가운데에서 이 거리(픽셀) 안의 몬스터 몸 가운데에 뿌린다
pub const POISON_RANGE: f32 = 200.0;
/// 임시-28 독에 걸린 몬스터는 이 실제 초마다 체력이 `POISON_DAMAGE`씩 준다
pub const POISON_TICK_SECONDS: f32 = 1.0;
pub const POISON_DAMAGE: u32 = 1;

/// 임시-38 광물 파는 값 (코인). 철광석은 팔지 않는다.
pub const GOLD_SELL_PRICE: u32 = 1000;
pub const SILVER_SELL_PRICE: u32 = 500;
pub const COPPER_SELL_PRICE: u32 = 200;
// 팔아서 코인이 `COIN_MAX`를 넘어도 막지 않는다. 코인은 `COIN_MAX`에서 멈춘다 (부모님 결정, US-072).

// ---- M8 새 조합 네 가지 (D74~D80, stories/backlog.md US-078~US-083, 임시-39~48) ----

/// 임시-39 조합판 표시. 곡괭이의 '나'·'철'(`CRAFT_WOOD_MARK`, `CRAFT_IRON_MARK`)과 함께 쓴다. ' '는 빈칸이다.
pub const CRAFT_COPPER_MARK: char = '동';
pub const CRAFT_SILVER_MARK: char = '은';
pub const CRAFT_GOLD_MARK: char = '금';
pub const CRAFT_RUBY_MARK: char = '루';
pub const CRAFT_EMERALD_MARK: char = '에';
pub const CRAFT_DIAMOND_MARK: char = '다';
/// D76 자동차 (철광석 4, 나무 3). 모든 조합은 왼쪽 3칸이고 4번째 칸은 비운다 (D74).
pub const CAR_SHAPE: [[char; CRAFT_GRID_WIDTH]; CRAFT_GRID_HEIGHT] = [
    ['철', '나', '철', ' '],
    [' ', '나', ' ', ' '],
    ['철', '나', '철', ' '],
];
/// D77 엔더열매 (동 9)
pub const ENDER_FRUIT_SHAPE: [[char; CRAFT_GRID_WIDTH]; CRAFT_GRID_HEIGHT] = [
    ['동', '동', '동', ' '],
    ['동', '동', '동', ' '],
    ['동', '동', '동', ' '],
];
/// D78 다이아래더라이트 곡괭이 (철광석 2, 다이아몬드 1, 나무 3)
pub const DIAMOND_PICKAXE_SHAPE: [[char; CRAFT_GRID_WIDTH]; CRAFT_GRID_HEIGHT] = [
    ['철', '다', '철', ' '],
    [' ', '나', ' ', ' '],
    [' ', '나', '나', ' '],
];
/// D79 주사기총 (은 3, 나무 2, 에메랄드 3, 루비 1)
pub const SYRINGE_GUN_SHAPE: [[char; CRAFT_GRID_WIDTH]; CRAFT_GRID_HEIGHT] = [
    ['은', '나', '나', ' '],
    ['은', '에', '에', ' '],
    ['은', '에', '루', ' '],
];

/// 만들 것 이름 (아이가 지은 이름 그대로)
pub const PICKAXE_NAME: &str = "곡괭이";
pub const CAR_NAME: &str = "자동차";
pub const ENDER_FRUIT_NAME: &str = "애서열매";
pub const DIAMOND_PICKAXE_NAME: &str = "다이아레어라이트 곡괭이";
pub const SYRINGE_GUN_NAME: &str = "주사기총";
/// 만들었을 때 문구. 자동차는 만들면 바로 타서 `CAR_ON_TEXT`가 나온다.
pub const PICKAXE_CRAFTED_TEXT: &str = "곡괭이를 만들었어요!";
pub const ENDER_FRUIT_CRAFTED_TEXT: &str = "애서열매를 만들었어요!";
pub const DIAMOND_PICKAXE_CRAFTED_TEXT: &str = "다이아레어라이트 곡괭이를 만들었어요!";
pub const SYRINGE_GUN_CRAFTED_TEXT: &str = "주사기총을 만들었어요!";
/// 재료가 모자랄 때. {모자란 것}은 "에메랄드가 2개", 여러 개면 "철광석이 1개, 나무가 2개"가 된다.
pub const CRAFT_NEED_MORE_TEXT: &str = "{모자란 것} 더 필요해요";
/// 이미 가진 것 (결과 칸에 나오지 않는다)
pub const CRAFT_ALREADY_HAVE_TEXT: &str = "벌써 가지고 있어요";
/// 임시-39 순서 안내
pub const CRAFT_STEPS_TEXT: &str = "① 만들 것을 골라요 → ② 재료를 골라요 → ③ 흐린 칸을 눌러 채워요 → ④ 결과를 눌러 가져가요";

/// 임시-41 자동차를 타면 걷는 빠르기가 이만큼 곱해진다 (부모님: 3배, 220 → 660). 스케이트와 겹쳐 곱하지 않는다.
pub const CAR_SPEED_MULTIPLIER: f32 = 3.0;
pub const CAR_ON_TEXT: &str = "자동차를 탔어요! 슝!";
pub const CAR_OFF_TEXT: &str = "아쉽다! 아침이 와서 자동차에서 내렸어요";
/// 자동차를 타고 움직이는 동안 떠오르는 글 (아이: 자동차 소리).
pub const CAR_VROOM_TEXT: &str = "부릉!";

/// Esc(PC)·멈춤 버튼(폰)으로 여는 멈춤 창 글 (부모님 요청).
pub const PAUSE_TITLE_TEXT: &str = "잠깐 멈췄어요";
pub const PAUSE_RESUME_TEXT: &str = "이어서 하기";
pub const PAUSE_QUIT_TEXT: &str = "처음으로";
pub const PAUSE_QUIT_SUB_TEXT: &str = "(캐릭터 고르기)";

/// 임시-45 다이아래더라이트 곡괭이로 하나 캐는 시간 (초, 실제 시간)
pub const MINE_SECONDS_DIAMOND_PICKAXE: f32 = 0.5;

/// 임시-42 바다에 쿵 하는 자리: 긴 맵 해변 모래밭, 몸 가운데 x가 이 안이면 된다.
pub const SLAM_BEACH_LEFT: f32 = 40.0;
pub const SLAM_BEACH_RIGHT: f32 = 780.0;
/// 임시-42 폰 쿵 버튼 글. 캐기 버튼 자리에 나온다.
pub const SLAM_BUTTON_TEXT: &str = "쿵!";
pub const SLAM_TEXT: &str = "쿵! 몬스터들을 다 없애버려!";
/// 임시-44, 임시-45 쿵 하면 얻는 다이아몬드 (몬스터가 없어도 얻는다)
pub const ENDER_FRUIT_SLAM_DIAMONDS: u32 = 10;
pub const DIAMOND_PICKAXE_SLAM_DIAMONDS: u32 = 1;
pub const ENDER_FRUIT_SLAM_DIAMONDS_TEXT: &str = "다이아몬드를 10개 얻었어요!";
pub const DIAMOND_PICKAXE_SLAM_DIAMONDS_TEXT: &str = "다이아몬드를 1개 얻었어요!";
pub const DIAMOND_PICKAXE_GONE_TEXT: &str = "곡괭이가 쿵 하고 사라졌어요";
/// 임시-44 엔더열매 먹기
pub const ENDER_FRUIT_EATEN_TEXT: &str = "애서열매를 먹었어요! 해변 바닷가에서 쿵 해 봐요";
/// 몬스터 세계에서 먹었을 때: 거기서는 어디서나 쿵이 된다 (BUG-050)
pub const ENDER_FRUIT_EATEN_IN_MONSTER_WORLD_TEXT: &str = "애서열매를 먹었어요! 여기서 쿵 해 봐요";
pub const ENDER_FRUIT_ALREADY_EATEN_TEXT: &str = "벌써 먹었어요";

/// 부모님 결정 2026-11-15: 쓰는 물건을 쓸 수 없을 때 안내 글 (`CantUse::text`)
pub const USE_HEALTH_FULL_TEXT: &str = "체력이 가득해요";
/// 독약 포션: `POISON_RANGE` 안에 몬스터가 없을 때
pub const USE_NO_MONSTER_NEAR_TEXT: &str = "가까이에 몬스터가 없어요";
/// 주사기총: 화면에 몬스터가 없을 때 (동굴 안 포함)
pub const USE_NO_MONSTER_ON_SCREEN_TEXT: &str = "화면에 몬스터가 없어요";
/// 가진 개수가 0일 때 (문구는 부모님 확정 2026-11-15)
pub const USE_NONE_LEFT_TEXT: &str = "남은 게 없어요";

/// D97 (US-091) 가방에서 곡괭이 칸을 누르면 보이는 쓰는 법. 폰은 E 대신 캐기·쿵! 버튼이라 _TOUCH 글을 쓴다.
pub const PICKAXE_HOW_TEXT: &str = "나무나 광석 가까이에서 E를 누르고 있으면 캐요";
pub const PICKAXE_HOW_TOUCH_TEXT: &str = "나무나 광석 가까이에서 캐기 버튼을 누르고 있으면 캐요";
pub const DIAMOND_PICKAXE_HOW_TEXT: &str = "더 빨리 캐요. 해변 바닷가에서 E를 누르면 쿵!";
pub const DIAMOND_PICKAXE_HOW_TOUCH_TEXT: &str = "더 빨리 캐요. 해변 바닷가에서 쿵! 버튼을 누르면 쿵!";

/// US-091 가방 (REVIEW-022 2번)
pub const BAG_NAME_TEXT: &str = "가방";
/// [임시-76] 화면 아래 키 안내 한 줄이 보이는 실제 초 (끝에 흐려진다)
pub const KEY_HINT_SECONDS: f32 = 8.0;
/// [임시-77] 새 물건을 얻으면 가방 상자가 반짝이는 실제 초
pub const BAG_FLASH_SECONDS: f32 = 2.0;

/// 임시-47, D80 한 번 쓸 때 점수의 "해치운 몬스터 수"에 더하는 수. 쓰러진 몬스터가 0마리면 더하지 않는다.
pub const ENDER_FRUIT_SLAM_SCORE: u32 = 700;
pub const DIAMOND_PICKAXE_SLAM_SCORE: u32 = 600;
pub const SYRINGE_GUN_SCORE: u32 = 500;

/// D87 상자 부수기 (US-089). 도끼를 들었을 때만 공격으로 부순다. 처음 값은 임시다.
/// [임시-63] 이만큼 치면 부서진다 (아이 확정: 3번)
pub const BOX_HITS_TO_BREAK: u32 = 3;
/// [임시-65] [임시-69] 부서질 때 나오는 것: 아이템 15%, 몬스터 15%, 나머지 70%는 아무것도 없음 (부모님 확정, 2026-11-15에 아이템 30%→15%)
pub const BOX_ITEM_CHANCE: f32 = 0.15;
pub const BOX_MONSTER_CHANCE: f32 = 0.15;
/// [임시-65] 아이템 안의 비율 (감독 임시): 총 10%, 아주 센 것(다이아몬드 갑옷, 다이아래더라이트 곡괭이, 엔더열매, 자동차) 각 1%.
/// 나머지 7개(칼, 도끼, 체력 포션, 독약 포션, 스케이트, 무지개 갑옷, 주사기총)가 남은 몫을 똑같이 나눈다.
pub const BOX_ITEM_GUN_SHARE: f32 = 0.10;
pub const BOX_ITEM_VERY_STRONG_SHARE: f32 = 0.01;
/// [임시-69] 몬스터가 나올 때 스켈레톤일 확률 (나머지는 좀비, 감독 임시 반반)
pub const BOX_SKELETON_CHANCE: f32 = 0.5;
/// [임시-69] 상자에서 나온 몬스터가 가만히 있는 시간 (실제 초). 이동안 공격하지 않는다.
pub const BOX_MONSTER_WAIT_SECONDS: f32 = 1.0;
/// [임시-65] 깜짝 아이템 크기, 떨어지는 빠르기, 땅에 닿은 뒤 사라질 때까지 (실제 초)
pub const BOX_ITEM_SIZE: f32 = 32.0;
pub const BOX_ITEM_FALL_SPEED: f32 = 300.0;
pub const BOX_ITEM_GROUND_SECONDS: f32 = 15.0;
/// [임시-68] 도끼가 아닌 것으로 상자를 처음 쳤을 때 한 번 나오는 안내
pub const BOX_NEED_AXE_TEXT: &str = "도끼로 부술 수 있어요";
/// 아주 센 것이 나오면 캐릭터 머리 위에 (아이)
pub const BOX_WOW_TEXT: &str = "와우!";
/// [임시-69] 상자에서 몬스터가 나오면 몬스터 머리 위에 (아이)
pub const BOX_MONSTER_TEXT: &str = "공격!";
/// [임시-65] 깜짝 아이템을 주웠을 때 ("○○을 얻었어요!")
pub const BOX_GOT_SWORD_TEXT: &str = "칼을 얻었어요!";
pub const BOX_GOT_AXE_TEXT: &str = "도끼를 얻었어요!";
pub const BOX_GOT_GUN_TEXT: &str = "총을 얻었어요!";
pub const BOX_GOT_HEALTH_POTION_TEXT: &str = "체력 포션을 얻었어요!";
pub const BOX_GOT_POISON_POTION_TEXT: &str = "독약 포션을 얻었어요!";
pub const BOX_GOT_SKATES_TEXT: &str = "스케이트를 얻었어요!";
pub const BOX_GOT_RAINBOW_ARMOR_TEXT: &str = "무지개 갑옷을 얻었어요!";
pub const BOX_GOT_DIAMOND_ARMOR_TEXT: &str = "다이아몬드 갑옷을 얻었어요!";
pub const BOX_GOT_SYRINGE_GUN_TEXT: &str = "주사기총을 얻었어요!";
pub const BOX_GOT_ENDER_FRUIT_TEXT: &str = "애서열매를 얻었어요!";
pub const BOX_GOT_CAR_TEXT: &str = "자동차를 얻었어요!";
pub const BOX_GOT_DIAMOND_PICKAXE_TEXT: &str = "다이아레어라이트 곡괭이를 얻었어요!";

/// D81, D103 깜짝 미션 (US-084~086). 니로(에이전트)의 임시 값 [임시-49]~[임시-55]. 부모님·아이가 바꿀 수 있다.
/// 미션 수 N = 처음 수 + 하루마다 늘어나는 수 × (날 − 1), 가장 큰 수를 넘지 않는다 ([임시-50]).
/// 종류마다 `_ON`을 false로 하면 그 종류는 나오지 않는다 ([임시-51]).
pub const MISSION_COINS_ON: bool = true;
pub const MISSION_COINS_START: u32 = 10;
pub const MISSION_COINS_PER_DAY: u32 = 2;
pub const MISSION_COINS_MAX: u32 = 20;
pub const MISSION_TREES_ON: bool = true;
pub const MISSION_TREES_START: u32 = 3;
pub const MISSION_TREES_PER_DAY: u32 = 1;
pub const MISSION_TREES_MAX: u32 = 6;
pub const MISSION_ORES_ON: bool = true;
pub const MISSION_ORES_START: u32 = 2;
pub const MISSION_ORES_PER_DAY: u32 = 1;
pub const MISSION_ORES_MAX: u32 = 5;
pub const MISSION_FIND_MISS_ON: bool = true;
pub const MISSION_FIND_MISS_START: u32 = 1;
pub const MISSION_FIND_MISS_PER_DAY: u32 = 0;
pub const MISSION_FIND_MISS_MAX: u32 = 1;
pub const MISSION_MONSTERS_ON: bool = true;
pub const MISSION_MONSTERS_START: u32 = 5;
pub const MISSION_MONSTERS_PER_DAY: u32 = 1;
pub const MISSION_MONSTERS_MAX: u32 = 10;
pub const MISSION_KEEP_HEALTH_ON: bool = true;
pub const MISSION_KEEP_HEALTH_START: u32 = 4;
pub const MISSION_KEEP_HEALTH_PER_DAY: u32 = 0;
pub const MISSION_KEEP_HEALTH_MAX: u32 = 4;
/// [임시-53] 성공하면 받는 코인 (부모님 결정). 지갑은 `COIN_MAX`를 넘지 않지만 점수의 "획득한 동전 수"에는 다 센다 (D103).
pub const MISSION_REWARD_COINS: u32 = 100;
/// [임시-53] 실패하면 줄어드는 체력 (부모님 확정 D103). 갑옷이어도 준다. 7일째 클리어 아침에는 줄이지 않는다 (니로 임시).
pub const MISSION_FAIL_HP_LOSS: u32 = 1;
/// [임시-51] 미션 뽑기는 상자·미스·광석·수학 문제와 따로 시드를 쓴다. 게임 seed에 이 수를 섞는다.
pub const MISSION_SEED_MIX: u32 = 0x5EED_0081;
/// [임시-55] 미스가 알려 주는 말. "{n}"은 그날 미션 수(N)로 바뀐다.
pub const MISSION_COINS_MISS_SAYS: &str = "깜짝 미션이야! 밤이 되기 전에 코인 {n}개를 모아 줘!";
pub const MISSION_TREES_MISS_SAYS: &str = "깜짝 미션이야! 밤이 되기 전에 나무 {n}개를 캐 줘!";
pub const MISSION_ORES_MISS_SAYS: &str = "깜짝 미션이야! 밤이 되기 전에 동굴에서 광석 {n}개를 캐 줘!";
pub const MISSION_FIND_MISS_MISS_SAYS: &str = "깜짝 미션이야! 밤이 되기 전에 나를 찾아 줘!";
pub const MISSION_MONSTERS_MISS_SAYS: &str = "깜짝 미션이야! 아침이 되기 전에 몬스터 {n}마리를 물리쳐 줘!";
pub const MISSION_KEEP_HEALTH_MISS_SAYS: &str = "깜짝 미션이야! 아침까지 체력을 {n} 이상 지켜 줘!";
/// [임시-55] 화면 위쪽 진행 글. "{now}"는 지금 수(체력 지키기는 지금 체력), "{n}"은 미션 수.
pub const MISSION_COINS_PROGRESS: &str = "깜짝 미션! 코인 {now}/{n} (밤 전까지)";
pub const MISSION_TREES_PROGRESS: &str = "깜짝 미션! 나무 {now}/{n} (밤 전까지)";
pub const MISSION_ORES_PROGRESS: &str = "깜짝 미션! 광석 {now}/{n} (밤 전까지)";
pub const MISSION_FIND_MISS_PROGRESS: &str = "깜짝 미션! 미스 찾기 {now}/{n} (밤 전까지)";
pub const MISSION_MONSTERS_PROGRESS: &str = "깜짝 미션! 몬스터 {now}/{n} (아침 전까지)";
pub const MISSION_KEEP_HEALTH_PROGRESS: &str = "깜짝 미션! 체력 {n} 이상 지키기, 지금 {now} (아침까지)";
/// [임시-55] 성공·실패 글. 꾸짖는 말은 쓰지 않는다. 성공 글의 "{reward}"는 `MISSION_REWARD_COINS`로 바뀐다.
pub const MISSION_SUCCESS_TEXT: &str = "잘했어! 코인 {reward}개를 줄게!";
pub const MISSION_FAIL_TEXT: &str = "아쉽다! 다음 미션도 해 보자";
/// [임시-55] 보여 주는 시간 (실제 초). 미스 말풍선과 글이 보이는 동안에도 게임은 멈추지 않는다.
pub const MISSION_MISS_SAYS_SECONDS: f32 = 3.0;
pub const MISSION_SUCCESS_SHOW_SECONDS: f32 = 3.0;
pub const MISSION_FAIL_SHOW_SECONDS: f32 = 2.0;
/// [BUG-034, 부모님 결정 2026-11-15] 18:00에 낮 미션이 실패했으면 실패 글을 먼저 이만큼(실제 초) 보여 주고
/// 그다음 잠깐 퀴즈를 연다. 기다리는 동안 퀴즈가 열린 것처럼 시계·몬스터·주인공이 멈춘다 (BUG-025: 퀴즈보다 몬스터가 먼저 나오지 않게).
pub const QUIZ_WAIT_AFTER_DAY_MISSION_FAIL_SECONDS: f32 = MISSION_FAIL_SHOW_SECONDS;

// ---- 튜토리얼 말풍선 규칙 (US-119·120, 수산나: 숫자와 임시 문구. 그림은 로건) ----
/// ① 이동: 이만큼 걸으면 넘어간다 (픽셀, 임시)
pub const TUTORIAL_WALK_DISTANCE: f32 = 200.0;
/// 한 단계를 해내면 "잘했어요!"를 이만큼 보여 준 뒤 다음 말풍선 (실제 초, 임시)
pub const TUTORIAL_CHEER_SECONDS: f32 = 1.5;
/// ⑤ 미스 찾기: 말만 하고 이만큼 지나면 저절로 사라진다 (실제 초, 임시)
pub const TUTORIAL_FIND_MISS_SECONDS: f32 = 6.0;
/// 말풍선 글 (임시 문구. 캐릭터 Niro가 귀엽게 말한다. 아이와 같이 "이 말 쉬워?" 보고 고친다).
/// 순서: ① 이동 ② 공격 ③ 캐기 ④ 점프 ⑤ 미스 찾기. PC(키보드)와 폰(터치)은 따로 둔다 (D16).
pub const TUTORIAL_TEXT_PC: [&str; 5] = [
    "왼쪽, 오른쪽 화살표로 걸어 봐요~",
    "Q 키로 몬스터를 톡톡 쳐 봐요~",
    "나무나 돌 옆에서 E 키를 꾹 눌러 봐요~",
    "스페이스 키로 폴짝 뛰어 봐요~",
    "하얀 미스를 찾아 봐요~ 어디 있을까요?",
];
pub const TUTORIAL_TEXT_TOUCH: [&str; 5] = [
    "왼쪽 동그라미를 밀어서 걸어 봐요~",
    "공격 버튼을 눌러 몬스터를 쳐 봐요~",
    "나무나 돌 옆에서 캐기 버튼을 꾹 눌러 봐요~",
    // 폰에는 점프 버튼이 없다: 왼쪽 동그라미를 위로 밀면 뛴다 (US-063)
    "왼쪽 동그라미를 위로 밀어서 폴짝 뛰어 봐요~",
    "하얀 미스를 찾아 봐요~ 어디 있을까요?",
];
/// 단계를 해냈을 때 한 줄 (임시)
pub const TUTORIAL_CHEER_TEXT: &str = "와, 잘했어요! 짝짝!";
/// 건너뛰기 버튼 글 (임시. 다른 이름은 아이에게 물어볼 카드)
pub const TUTORIAL_SKIP_TEXT: &str = "건너뛰기";

// ---- 창 한 줄 안내 (US-121, 수산나: 임시 문구와 초. 그림은 로건) ----
/// 한 줄 안내가 보이는 초 (실제 초, 임시). 창을 닫으면 그 전에도 사라진다.
pub const WINDOW_TIP_SECONDS: f32 = 5.0;
/// 창 한 줄 안내 글 (임시. 캐릭터 Niro가 귀엽게, 25자 안쪽, 정답은 알려 주지 않는다).
/// 순서: 수학 퀴즈, 영어 퀴즈, 제작대, 상점, 가방, 깜짝 미션 (`TipWindow::index`).
pub const WINDOW_TIP_TEXT_PC: [&str; 6] = [
    "숫자 키로 답을 쓰고 Enter를 눌러요~",
    "그림이나 낱말을 보고 1~4 키로 골라요~",
    "칸을 클릭해서 재료를 놓아 봐요~",
    "코인으로 물건을 살 수 있어요~",
    "가진 물건을 보고 쓸 수 있어요~",
    "미스가 낸 숙제예요~ 위쪽에 진행이 보여요",
];
pub const WINDOW_TIP_TEXT_TOUCH: [&str; 6] = [
    "숫자판을 눌러 답을 넣어요~ 천천히 해요!",
    "그림이나 낱말을 보고 맞는 걸 눌러요~",
    "칸을 눌러서 재료를 놓아 봐요~",
    "코인으로 물건을 살 수 있어요~",
    "가진 물건을 보고 쓸 수 있어요~",
    "미스가 낸 숙제예요~ 위쪽에 진행이 보여요",
];

// ---- 물음표(?) 버튼과 조작 안내 한 장 (US-122, 수산나: 초와 임시 문구. 그림은 로건) ----
/// 물음표 버튼이 보이는 초 (실제 초, 부모님 값 2026-11-21). 플레이를 시작하고 이 시간 동안만 보인다.
pub const HELP_BUTTON_SECONDS: f32 = 30.0;
/// 조작 안내 한 장에 들어가는 줄 수 (넘지 않게)
pub const HELP_LINES_MAX: usize = 8;
/// 조작 안내 (무엇을 하는지, 어떻게 하는지). 지금 게임의 실제 키·버튼이다 (임시 문구).
pub const HELP_LINES_PC: [(&str, &str); 6] = [
    ("걷기", "← → 화살표 키"),
    ("점프", "Space 키 또는 ↑ 키"),
    ("공격", "Q 키"),
    ("캐기", "E 키를 꾹 눌러요"),
    ("가방", "I 키"),
    ("멈춤", "Esc 키"),
];
pub const HELP_LINES_TOUCH: [(&str, &str); 6] = [
    ("걷기", "왼쪽 동그라미를 밀어요"),
    ("점프", "동그라미를 위로 밀어요"),
    ("공격", "오른쪽 아래 공격 버튼"),
    ("캐기", "캐기 버튼을 꾹 눌러요"),
    ("가방", "가방 버튼을 눌러요"),
    ("멈춤", "왼쪽 위 멈춤 버튼"),
];

// ---- 튜토리얼 말풍선 화면 (US-119·120, 로건). 자리는 가상 화면 960×540 기준 ----
/// 말풍선 카드: 가로·세로, 위 끝. 미션 진행 줄(아래 끝 159)·성공/실패 글(아래 끝 165) 바로 아래, 캔 것 팝업(위 끝 228) 바로 위에 들어간다. 가운데 정렬.
/// 폰은 왼쪽 멈춤 버튼(오른쪽 끝 168)을 가로로 비켜서 PC와 같은 높이다.
pub const TUTORIAL_BUBBLE_WIDTH: f32 = 616.0;
pub const TUTORIAL_BUBBLE_HEIGHT: f32 = 62.0;
pub const TUTORIAL_BUBBLE_TOP_PC: f32 = 166.0;
pub const TUTORIAL_BUBBLE_TOP_TOUCH: f32 = 166.0;
/// 큰 알림 글이 말풍선 아래로 비켜 쌓이도록 말풍선 아래에 두는 틈
pub const TUTORIAL_BUBBLE_GAP_BELOW: f32 = 6.0;
/// 글자 크기와 줄 간격(글자 크기에 대한 비율). 폰 667×375에서 16 화면 픽셀 안팎
pub const TUTORIAL_TEXT_SIZE: f32 = 24.0;
pub const TUTORIAL_LINE_STEP: f32 = 1.1;
/// 말풍선 안 여백, Niro 얼굴 동그라미 반지름, 얼굴과 풍선 틈, 풍선 모서리
pub const TUTORIAL_PAD: f32 = 12.0;
pub const TUTORIAL_FACE_RADIUS: f32 = 28.0;
pub const TUTORIAL_FACE_GAP: f32 = 10.0;
pub const TUTORIAL_CORNER: f32 = 14.0;
/// 얼굴이 살랑 위아래로 움직이는 폭(픽셀)과 빠르기
pub const TUTORIAL_FACE_BOB: f32 = 1.5;
pub const TUTORIAL_FACE_BOB_SPEED: f32 = 4.0;
/// 건너뛰기 버튼 크기 (폰 667 폭에서도 가로 48 화면 픽셀 이상)
pub const TUTORIAL_SKIP_WIDTH: f32 = 132.0;
pub const TUTORIAL_SKIP_HEIGHT: f32 = 56.0;
pub const TUTORIAL_SKIP_TEXT_SIZE: f32 = 26.0;
/// 색 (r, g, b, a)
pub const TUTORIAL_BUBBLE_COLOR: [f32; 4] = [0.13, 0.16, 0.36, 0.88];
pub const TUTORIAL_TEXT_COLOR: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
pub const TUTORIAL_CHEER_COLOR: [f32; 4] = [1.0, 0.85, 0.25, 1.0];
pub const TUTORIAL_FACE_BACK_COLOR: [f32; 4] = [0.68, 0.85, 1.0, 1.0];
/// Niro 얼굴 둘레 (Niro 노란 상의)
pub const TUTORIAL_FACE_RING_COLOR: [f32; 4] = [1.0, 0.82, 0.20, 1.0];
pub const TUTORIAL_SKIP_FILL_COLOR: [f32; 4] = [1.0, 0.82, 0.25, 1.0];
pub const TUTORIAL_SKIP_TEXT_COLOR: [f32; 4] = [0.13, 0.16, 0.36, 1.0];

// ---- 창 한 줄 안내 그림 (US-121, 로건). 자리는 가상 화면 960×540 기준 ----
/// 한 줄 카드: 글자 크기, 높이, 글 양옆 여백, 왼쪽 별 그림 폭
pub const WINDOW_TIP_TEXT_SIZE: f32 = 21.0;
pub const WINDOW_TIP_HEIGHT: f32 = 34.0;
pub const WINDOW_TIP_PAD: f32 = 16.0;
pub const WINDOW_TIP_ICON_W: f32 = 30.0;
/// 창마다 카드 자리 (가운데 x, 위 y, 가장 넓을 때 폭). 순서는 `TipWindow::index`: 수학, 영어, 제작대, 상점, 가방, 깜짝 미션.
/// 창 글자·칸·버튼이 없는 빈 곳에 놓는다 (창 모양이 바뀌면 `view::window_tip`의 시험이 겹침을 잡는다).
pub const WINDOW_TIP_SPOTS: [(f32, f32, f32); 6] = [
    (640.0, 495.0, 600.0),
    (565.0, 16.0, 640.0),
    (632.0, 422.0, 576.0),
    (480.0, 482.0, 700.0),
    (520.0, 26.0, 440.0),
    (480.0, 236.0, 616.0),
];

// ---- 물음표(?) 버튼과 조작 안내 한 장 그림 (US-122, 로건). 자리는 가상 화면 960×540 기준 ----
/// 물음표 버튼 (왼쪽 위 얼굴·물건 칸 아래). PC는 물건 칸(아래 끝 117) 바로 아래, 폰은 "멈춤" 버튼(아래 끝 178) 바로 아래.
/// 폰 667×375에서 지름 56 화면 픽셀 (손가락으로 누르기 쉽게). 부모님이 고를 시안 값.
pub const HELP_BUTTON_LEFT: f32 = 14.0;
pub const HELP_BUTTON_TOP_PC: f32 = 126.0;
pub const HELP_BUTTON_TOP_TOUCH: f32 = 188.0;
pub const HELP_BUTTON_SIZE_PC: f32 = 64.0;
pub const HELP_BUTTON_SIZE_TOUCH: f32 = 80.0;
pub const HELP_BUTTON_COLOR: [f32; 4] = [1.0, 0.80, 0.22, 1.0];
pub const HELP_BUTTON_MARK_COLOR: [f32; 4] = [0.13, 0.16, 0.36, 1.0];
/// 조작 안내 한 장: 카드 자리, 제목, 닫기 버튼
pub const HELP_SHEET: [f32; 4] = [70.0, 22.0, 820.0, 496.0];
pub const HELP_TITLE_TEXT: &str = "이렇게 해요!";
pub const HELP_CLOSE_TEXT: &str = "알았어요!";
pub const HELP_CLOSE: [f32; 4] = [340.0, 436.0, 280.0, 70.0];

// ---- 연습용 몬스터 그림 (US-124, 로건). 이름·생김새·색은 아이 질문 카드라서 임시 모양 ----
/// 밤 좀비 그림에 곱하는 부드러운 민트색 (밤 몬스터와 한눈에 다르게)
pub const PRACTICE_TINT: [f32; 4] = [0.72, 1.0, 0.86, 1.0];
/// 머리 위 별 표시: 머리 위로 띄우는 높이, 반지름, 위아래 움직임 폭, 돌아가는 빠르기, 색
pub const PRACTICE_MARK_ABOVE: f32 = 12.0;
pub const PRACTICE_MARK_RADIUS: f32 = 9.0;
pub const PRACTICE_MARK_BOB: f32 = 3.0;
pub const PRACTICE_MARK_TURN_SPEED: f32 = 1.5;
pub const PRACTICE_MARK_COLOR: [f32; 4] = [1.0, 0.86, 0.30, 1.0];

// ---- 연습용 몬스터 (US-124, 수산나). 이름·생김새·색은 아이가 정한다: 지금은 "연습용" 임시 하나 ----
/// 연습용 몬스터를 맞춰서 쓰러뜨릴 때까지 맞는 횟수 (무기와 상관없이 한 번에 1, 임시)
pub const PRACTICE_MONSTER_HP: u32 = 2;
/// 한 번 맞을 때 주는 피해 (무기 힘과 상관없이 같다)
pub const PRACTICE_MONSTER_HIT_DAMAGE: u32 = 1;
/// 안 때리고 두면 저절로 사라지는 시간 (게임 속 시간 아닌 실제 초, 임시)
pub const PRACTICE_MONSTER_LIFE_SECONDS: f32 = 60.0;
/// 걷는 빠르기 (밤 좀비보다 느리다)
pub const PRACTICE_MONSTER_WALK_SPEED: f32 = 40.0;
/// 플레이어와 몸 가운데끼리 이만큼 가까워지면 더 안 따라온다 (공격이 닿는 거리 안쪽)
pub const PRACTICE_MONSTER_STOP_DISTANCE: f32 = 70.0;
/// 말풍선 ②가 시작될 때 플레이어 바라보는 쪽으로 이만큼 떨어져 나온다 (화면 안, 폭 960 안쪽)
pub const PRACTICE_MONSTER_SPAWN_DISTANCE: f32 = 220.0;
pub const PRACTICE_MONSTER_WIDTH: f32 = 40.0;
pub const PRACTICE_MONSTER_HEIGHT: f32 = 48.0;
/// 맞았을 때 반짝이는 시간
pub const PRACTICE_MONSTER_FLASH_SECONDS: f32 = ZOMBIE_HIT_FLASH_SECONDS;

/// 연습용 몬스터가 한 프레임에 나누어 움직이는 최대 횟수 (아주 긴 프레임에서도 끝나게)
pub const PRACTICE_STEP_LIMIT: u32 = 200;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decided_values_match_plan() {
        assert_eq!(DAY_SECONDS, 300.0);
        assert_eq!(NIGHT_SECONDS, 600.0);
        assert_eq!(PLAYER_START_HP, 7);
        assert_eq!(PLAYER_HP_PER_LEVEL, 5);
        assert_eq!(ZOMBIE_HP, 3);
        assert_eq!(ZOMBIE_ATTACK, 2);
        assert_eq!(EXPERIENCE_PER_LEVEL, 5);
        assert_eq!(SKELETON_HP, 3);
        assert_eq!((ZOMBIE_SPAWN_SECONDS, MONSTERS_PER_SPAWN, MONSTER_MAX_ON_SCREEN, ZOMBIE_MAX_ON_SCREEN), (10.0, 2, 6, 4));
        assert_eq!((SKELETON_HALF_MIN_LEVEL, SKELETON_FULL_MIN_LEVEL), (2, 3));
        assert_eq!((SKELETON_NORMAL_ATTACK, SKELETON_HALF_ATTACK, SKELETON_FULL_ATTACK), (2, 3, 4));
        assert_eq!(COIN_MAX, 5000);
        assert_eq!(COIN_RESPAWN_SECONDS, 10.0);
        assert_eq!(DEV_FAST_FORWARD_SCALE, 10.0);
        assert!(DEV_FAST_FORWARD_AT_START, "D33");
        assert_eq!((DUSK_SECONDS, DAWN_SECONDS), (60.0, 60.0));
        assert!(MINE_SECONDS_BARE_HAND > MINE_SECONDS_PICKAXE);
        assert_eq!((CRAFT_GRID_WIDTH, CRAFT_GRID_HEIGHT), (4, 3));
        assert_eq!((DAY_START_HOUR, NIGHT_START_HOUR), (6, 18));
        assert_eq!((DAY_GAME_MINUTES, NIGHT_GAME_MINUTES), (720, 720));
        assert_eq!(MAP_WIDTH, 3840.0);
        assert_eq!((HANDS_ATTACK, SWORD_ATTACK, AXE_ATTACK, GUN_ATTACK), (1, 2, 3, 4));
        assert_eq!((CITIZEN_BLAST_DAMAGE, CITIZEN_RESPAWN_SECONDS), (2, 30.0));
        // 낮은 실제 1초 = 게임 2.4분, 밤은 D14대로 1.2분
        assert_eq!(DAY_GAME_MINUTES as f32 / DAY_SECONDS, 2.4);
        assert_eq!(NIGHT_GAME_MINUTES as f32 / NIGHT_SECONDS, 1.2);
    }
}

// ---- 로고·시작 화면 (US-109, 로건: 화면 전용 시간 값. 그림 값은 view/logo.rs) ----
/// 로고 전체 길이 (초, [임시-105] 5~6초)
pub const LOGO_SECONDS: f32 = 5.8;
/// 1·2·3이 끝나는 때 (숫자 하나에 1/3씩)
pub const LOGO_COUNT_END: f32 = 2.5;
/// "Hey"가 끝나고 "Lucky Mis!"가 나오는 때
pub const LOGO_HEY_END: f32 = 3.5;
/// 글자가 통통 튀어나오는 시간
pub const LOGO_POP_SECONDS: f32 = 0.35;
/// 글자가 작아지며 사라지는 시간 (다음 글자 바로 전)
pub const LOGO_OUT_SECONDS: f32 = 0.18;
/// 미스가 아래에서 올라오는 때 (시작, 끝)
pub const LOGO_MIS_RISE: (f32, f32) = (3.65, 4.25);
/// 미스 눈 깜빡이는 때 (두 번)과 길이
pub const LOGO_BLINKS: [f32; 2] = [4.5, 4.85];
pub const LOGO_BLINK_SECONDS: f32 = 0.12;
/// 미스가 살짝 뿅 뛰는 때와 길이
pub const LOGO_HOP_START: f32 = 5.1;
pub const LOGO_HOP_SECONDS: f32 = 0.35;
/// "NIRO STUDIO"가 나타나는 때 (시작, 끝)
pub const LOGO_STUDIO_FADE: (f32, f32) = (4.0, 4.4);
/// "Now Loading..." 도는 점이 한 바퀴 도는 시간 (web/index.html의 CSS 1s와 같아야 한다)
pub const LOADING_SPINNER_TURN_SECONDS: f32 = 1.0;
/// "눌러서 시작" 글자가 천천히 깜빡이는 한 번 (진해졌다 흐려졌다 다시 진해지기까지)
pub const TAP_TO_START_BLINK_SECONDS: f32 = 1.6;
/// "눌러서 시작" 화면의 글 (US-118)
pub const TAP_TO_START_TEXT: &str = "눌러서 시작";

// ---- 로고 목소리 (US-118, D114: 가족 녹음. 로고 화면에서만 쓴다) ----
/// 목소리 파일 폴더 (`game/assets/` 아래). 만드는 명령은 art/sounds-synth/make_logo_voice.sh
pub const LOGO_VOICE_DIR: &str = "sounds/voice";
/// (로고 시계로 틀기 시작하는 때, 파일 이름). 글자가 나오는 때와 같다: 1, 2, 3, "Hey", "Lucky Mis!"
pub const LOGO_VOICE_CUES: [(f32, &str); 5] = [
    (0.0, "logo_1.wav"),
    (LOGO_COUNT_END / 3.0, "logo_2.wav"),
    (LOGO_COUNT_END * 2.0 / 3.0, "logo_3.wav"),
    (LOGO_COUNT_END, "logo_hey.wav"),
    (LOGO_HEY_END, "logo_lucky_mis.wav"),
];
/// "눌러서 시작"을 누른 뒤, 목소리를 낼 수 있을 때까지(브라우저 소리 풀림 + 파일 받기) 로고를 기다려 주는 가장 긴 시간.
/// 아이폰 Safari는 손가락을 "뗄 때" 소리가 풀린다. 이 시간이 지나면 로고는 그냥 시작하고, 못 낸 마디는 건너뛴다.
pub const LOGO_VOICE_WAIT_SECONDS: f32 = 1.0;

// ---- 설정 저장 (US-125, 수산나: 값 모양과 이름. 브라우저 읽기·쓰기는 로건) ----
/// 브라우저 저장소에 쓰는 키 이름 (새 틀 하나. 옛 best-days·best-score 키는 따로 그대로)
pub const SETTINGS_STORAGE_KEY: &str = "miss-game.settings";
/// 저장 글자의 모양 버전 (맨 앞에 쓴다. 모양이 바뀌면 올린다)
pub const SETTINGS_VERSION: u32 = 1;
/// 저장 글자가 이보다 길면 이상한 값으로 보고 새 게임 값으로 읽는다
pub const SETTINGS_MAX_CHARS: usize = 200;
/// 항목 사이를 가르는 글자와, 이름과 값 사이를 가르는 글자
pub const SETTINGS_ITEM_SEPARATOR: char = ';';
pub const SETTINGS_VALUE_SEPARATOR: char = '=';
/// 항목 이름 (글자에 쓰는 이름)
pub const SETTINGS_KEY_TUTORIAL_DONE: &str = "tutorial";
/// 창 한 줄 안내를 본 창들 (여섯 칸 숫자 0~63). 옛 `tip=`는 쓰지 않고, 있어도 읽을 때 무시한다.
pub const SETTINGS_KEY_WINDOW_TIPS_SEEN: &str = "tips";
pub const SETTINGS_KEY_SOUND_ON: &str = "sound";
pub const SETTINGS_KEY_MUSIC_PERCENT: &str = "music";
pub const SETTINGS_KEY_EFFECTS_PERCENT: &str = "effects";
/// 소리 크기는 0~100 정수(퍼센트)로 저장한다
pub const SETTINGS_VOLUME_MAX_PERCENT: u8 = 100;
/// 처음 값 (새 게임)
pub const SETTINGS_DEFAULT_SOUND_ON: bool = true;
pub const SETTINGS_DEFAULT_MUSIC_PERCENT: u8 = 70;
pub const SETTINGS_DEFAULT_EFFECTS_PERCENT: u8 = 80;

// ---- 최근 판 기록 (US-133, 수산나: 규칙과 글자 모양. 표 그리기는 로건) ----
/// 남기는 판 수 (임시-155). 넘으면 가장 오래된 판이 빠진다
pub const RECENT_RUNS_MAX: usize = 5;
/// 저장 글자의 항목 이름. 모양: `runs=3.120.0,7.2400.1` (판 사이는 `,`, 한 판 안은 `.`: 버틴 날.점수.클리어(0/1)), 오래된 판이 앞
pub const SETTINGS_KEY_RECENT_RUNS: &str = "runs";
pub const RECENT_RUN_SEPARATOR: char = ',';
pub const RECENT_RUN_FIELD_SEPARATOR: char = '.';
/// 판 하나의 버틴 날·점수 상한. 넘는 점수는 상한으로 저장하고, 읽을 때 상한을 넘은 판은 버린다 (글자 상한 계산은 시험)
pub const RECENT_RUN_DAYS_MAX: u32 = 9_999;
pub const RECENT_RUN_SCORE_MAX: u32 = 9_999_999;
/// 목록이 비었을 때 보여 줄 글
pub const RECENT_RUNS_EMPTY_TEXT: &str = "아직 없어요";
/// 클리어한 판 줄 끝에 붙는 글
pub const RECENT_RUN_CLEARED_TEXT: &str = "클리어";

// ---- 오늘 판 수·플레이 시간·1시간 안내 (US-137·139·140, 수산나: 규칙. 글과 자리는 로건) ----
/// 한국 시간은 UTC보다 9시간 빠르다. "오늘"은 한국 자정에 바뀐다 (임시-174)
pub const KST_OFFSET_MS: u64 = 9 * 60 * 60 * 1000;
pub const MS_PER_DAY: u64 = 24 * 60 * 60 * 1000;
/// 받을 수 있는 가장 큰 UTC 밀리초 (한국 시간 9999-12-31의 끝). 넘으면 날짜를 모르는 것으로 본다
pub const UTC_MS_MAX: f64 = 253_402_268_399_999.0;
/// 날짜 키(YYYYMMDD)의 해 범위
pub const DATE_KEY_YEAR_MIN: u32 = 1970;
pub const DATE_KEY_YEAR_MAX: u32 = 9999;
/// 오늘 판 수 상한과 오늘 총 초 상한 (하루 = 86,400초). 저장 글자가 이보다 크면 0으로 읽는다
pub const TODAY_PLAYS_MAX: u32 = 999;
pub const TODAY_SECS_MAX: u32 = 86_400;
/// 안내 간격 (초). 오늘 총 시간이 이 배수를 넘는 순간 한 번 안내한다 (임시-187·188)
pub const PLAY_NOTICE_SECONDS: u32 = 3600;
/// 하루 안내 상한 ("몇 시간"의 가장 큰 값)
pub const PLAY_NOTICE_MAX_PER_DAY: u32 = 24;
/// 플레이 중 시간을 저장하는 간격 (초, 임시-183)
pub const PLAY_TIME_SAVE_SECONDS: u32 = 30;
/// 저장 글자의 오늘 칸 이름. 모양: `today=20261122;plays=3;secs=740;notice=1` (날짜를 모르면 네 칸 다 안 쓴다)
pub const SETTINGS_KEY_TODAY_DAY: &str = "today";
pub const SETTINGS_KEY_TODAY_PLAYS: &str = "plays";
pub const SETTINGS_KEY_TODAY_SECS: &str = "secs";
pub const SETTINGS_KEY_TODAY_NOTICE: &str = "notice";

// ---- 오늘 글 (US-138·140, 로건: 글·시간·자리. 문구는 부모님 확정, 임시-192). {n} 숫자, {m} 분, {s} 초 ----
pub const TODAY_START_TEXT: &str = "오늘 {n}번째 판! 오늘 {m}분 했어요";
/// 오늘 1분이 안 됐을 때: 첫 판 / 그다음 판 (시간 말 없이)
pub const TODAY_START_FIRST_TEXT: &str = "오늘 {n}번째 판! 오늘 처음이에요";
pub const TODAY_START_SHORT_TEXT: &str = "오늘 {n}번째 판!";
/// 끝 화면 한 줄의 조각: "이번 판 3분 20초 · 오늘 3판 12분"
pub const TODAY_END_RUN_TEXT: &str = "이번 판 {t}";
pub const TODAY_END_SEPARATOR: &str = " · ";
pub const TODAY_END_TODAY_TEXT: &str = "오늘 {v}";
pub const TODAY_PLAYS_TEXT: &str = "{n}판";
pub const TODAY_MINUTES_TEXT: &str = "{m}분";
pub const TODAY_SECONDS_TEXT: &str = "{s}초";
pub const PLAY_NOTICE_TEXT: &str = "오늘 {n}시간 놀았어요! 눈도 쉬어 줄까요?";
/// 보이는 시간 (초): 시작 글, 1시간 안내
pub const TODAY_START_SECONDS: f32 = 3.0;
pub const PLAY_NOTICE_SHOW_SECONDS: f32 = 7.0;
pub const TODAY_FADE_IN_SECONDS: f32 = 0.2;
pub const TODAY_FADE_OUT_SECONDS: f32 = 0.3;
/// 시작 글과 안내의 자리 (가상 화면): 위쪽 가운데. 튜토리얼 말풍선(아래 끝 228) 아래, 땅에 선 시민 말풍선(위 끝 약 300) 위
pub const TODAY_BANNER_TOP: f32 = 238.0;
pub const TODAY_BANNER_HEIGHT: f32 = 50.0;
pub const TODAY_BANNER_MAX_WIDTH: f32 = 740.0;
pub const TODAY_BANNER_PAD: f32 = 24.0;
pub const TODAY_BANNER_ALPHA: f32 = 0.82;
/// 글자 크기 (667×375 폰 가로에서 화면 픽셀 22, 26)
pub const TODAY_START_SIZE: f32 = 32.0;
pub const PLAY_NOTICE_SIZE: f32 = 38.0;
/// 글 색 (빨강, 초록, 파랑): 따뜻한 연노랑
pub const TODAY_TEXT_COLOR: [f32; 3] = [1.0, 0.94, 0.62];
/// 끝 화면 한 줄 자리 (가운데 x, 위 y, 가장 넓은 폭, 높이): "다시 하기" 아래, "최근 5판" 표 왼쪽
pub const TODAY_END_SPOT: (f32, f32, f32, f32) = (360.0, 488.0, 632.0, 44.0);
pub const TODAY_END_SIZE: f32 = 32.0;
/// 끝 화면 줄의 가운뎃점 (글꼴에 없어서 동그라미로 그린다): 점이 차지하는 폭과 반지름
pub const TODAY_END_DOT_GAP: f32 = 30.0;
pub const TODAY_END_DOT_RADIUS: f32 = 4.0;

// ---- 새 기록 축하 소리 (US-132) ----
/// 새 기록 소리 파일 (`sounds/sfx/` 아래, 폭죽 느낌)
pub const NEW_RECORD_FILE: &str = "new_record.wav";

// ---- 소리 규칙 (US-112~117, 수산나: 이름과 수치. 소리 내기는 로건) ----
/// 소리 파일 폴더 (`game/assets/` 아래)
pub const SOUNDS_SFX_DIR: &str = "sounds/sfx";
pub const SOUNDS_MUSIC_DIR: &str = "sounds/music";
/// 소리 파일을 모두 합친 크기 한도 (바이트, 5MB). 시험이 폴더 크기를 잰다.
pub const SOUNDS_TOTAL_MAX_BYTES: u64 = 5 * 1024 * 1024;
/// 같은 효과음은 이 시간(초) 안에 또 나지 않는다 (임시-117)
pub const SFX_MIN_GAP_SECONDS: f32 = 0.05;
/// 효과음이 한꺼번에 나는 수 한도: `SFX_BURST_WINDOW_SECONDS` 안에 시작한 소리가 이 수를 넘지 않는다
pub const SFX_MAX_AT_ONCE: usize = 4;
pub const SFX_BURST_WINDOW_SECONDS: f32 = 0.25;
/// 중요한 소리(캐는 "톡톡" 포함)는 한도가 꽉 차도 이 수만큼 더 낼 수 있다 (밤에 몬스터 소리가 몰려도 안 묻히게)
pub const SFX_IMPORTANT_EXTRA_SLOTS: usize = 2;
/// 한 프레임에 모아 두는 효과음 요청 수 한도 (넘으면 버린다)
pub const SFX_PENDING_LIMIT: usize = 16;
/// 캐는 동안 "톡톡" 소리 사이 시간 (초)
pub const MINING_TICK_SECONDS: f32 = 0.35;
/// 소리 크기 4칸: 끔·작게·보통·크게 (퍼센트)
pub const SOUND_VOLUME_STEPS: [u8; 4] = [0, 25, 50, 80];
/// 멈춤 창이 열려 있을 때 음악 크기에 곱하는 수 ("작게 계속", 임시-115)
pub const SOUND_PAUSED_MUSIC_FACTOR: f32 = 0.4;
/// 음악이 바뀔 때 앞 곡이 작아지고 새 곡이 커지는 시간 (초, 임시-116). 실제 섞기는 로건.
pub const MUSIC_FADE_SECONDS: f32 = 2.0;

/// 음악 파일 이름 (`SOUNDS_MUSIC_DIR` 아래). 밤과 동굴은 같은 곡이다.
pub const MUSIC_TITLE_FILE: &str = "title_children_march.ogg";
pub const MUSIC_DAY_FILE: &str = "day_overworld.ogg";
pub const MUSIC_NIGHT_FILE: &str = "night_musicbox.ogg";
pub const MUSIC_CAVE_FILE: &str = MUSIC_NIGHT_FILE;
pub const MUSIC_SHOP_FILE: &str = "shop_urban.ogg";
/// 몬스터 세계 (아이가 고른 Spooky Tune, D129)
pub const MUSIC_MONSTER_WORLD_FILE: &str = "monster_world.ogg";

/// 아이가 고르는 소리 (파일 이름들 중 `*_CHOICE` 번째를 쓴다. 바꾸려면 번호만 고친다)
/// 몬스터 쓰러짐: 0 뿅, 1 퐁, 2 띠용
pub const MONSTER_DEFEATED_FILES: [&str; 3] = ["monster_down_pop.wav", "monster_down_bloop.wav", "monster_down_boing.wav"];
pub const MONSTER_DEFEATED_CHOICE: usize = 0;
/// 레벨업: 0 빰빠밤 나팔, 1 반짝 별, 2 뿅뿅 게임기
pub const LEVEL_UP_FILES: [&str; 3] = ["level_up_fanfare.wav", "level_up_star.wav", "level_up_chip.wav"];
pub const LEVEL_UP_CHOICE: usize = 0;
/// 내가 쓰러짐: 0 웃긴 "띠로리", 1 조용한 소리
pub const PLAYER_DOWN_FILES: [&str; 2] = ["fall_down_funny.wav", "wrong.wav"];
pub const PLAYER_DOWN_CHOICE: usize = 0;

// ---- 소리 화면 (US-112, 로건: 글과 크기. 소리 규칙 수치는 위 "소리 규칙") ----
/// M 키를 누르면 잠깐 보이는 글과 시간 (초)
pub const SOUND_TOAST_ON_TEXT: &str = "소리를 켰어요";
pub const SOUND_TOAST_OFF_TEXT: &str = "소리를 껐어요";
pub const SOUND_TOAST_SECONDS: f32 = 1.0;
/// 글이 뜨는 자리: 화면 아래 오른쪽 (손에 든 칸 오른쪽의 빈 모래밭). 위쪽 정보판·제목·로고·캐릭터와 안 겹친다.
/// 멈춤 창이 열려 있으면 글은 안 띄운다 (창 안의 켜짐/꺼짐 버튼이 바뀌어 보인다).
pub const SOUND_TOAST_CENTER_X: f32 = 750.0;
pub const SOUND_TOAST_Y: f32 = 468.0;
pub const SOUND_TOAST_H: f32 = 56.0;
/// 멈춤 창 소리 줄 글
pub const PAUSE_SOUND_ON_TEXT: &str = "소리 켜짐";
pub const PAUSE_SOUND_OFF_TEXT: &str = "소리 꺼짐";
pub const PAUSE_MUSIC_LABEL: &str = "음악";
pub const PAUSE_EFFECTS_LABEL: &str = "효과음";
/// 크기 4칸 이름 (`SOUND_VOLUME_STEPS` 순서)
pub const SOUND_STEP_LABELS: [&str; 4] = ["끔", "작게", "보통", "크게"];
/// 소리 파일 하나를 받는 데, 그리고 푸는 데 각각 기다리는 최대 시간 (초). 넘으면 그 소리는 건너뛴다.
pub const SOUND_LOAD_TIMEOUT_SECONDS: f64 = 15.0;

// ---- 끝 화면: 새 기록 폭죽 그림과 "최근 5판" 표 (US-132·133, 로건). 화면 크기는 가상 화면 960×540 기준 ----
/// 폭죽 그림 폴더와 파일 (모양 3 × 색 3, 번호 = 모양 * 3 + 색). 모양: 작은 별 터짐, 꽃 터짐, 떨어지는 반짝. 색: 노랑, 분홍, 하늘색
pub const FIREWORK_DIR: &str = "assets/sprites/fireworks";
pub const FIREWORK_FILES: [&str; 9] = [
    "burst_star_yellow.png",
    "burst_star_pink.png",
    "burst_star_blue.png",
    "burst_flower_yellow.png",
    "burst_flower_pink.png",
    "burst_flower_blue.png",
    "sparkle_fall_yellow.png",
    "sparkle_fall_pink.png",
    "sparkle_fall_blue.png",
];
/// 새 기록일 때만 뿌리는 폭죽 개수와, 처음 터지고 마지막이 사라질 때까지 걸리는 시간 (초)
pub const FIREWORKS_COUNT: usize = 8;
pub const FIREWORKS_TOTAL_SECONDS: f32 = 2.5;
/// 한 개가 커졌다 사라지는 시간 범위 (초)
pub const FIREWORK_LIFE_MIN_SECONDS: f32 = 0.6;
pub const FIREWORK_LIFE_MAX_SECONDS: f32 = 1.2;
/// 한 개의 그림 한 변 (가상 화면 픽셀, 가장 클 때)
pub const FIREWORK_SIZE: f32 = 110.0;
/// 커지는 데 쓰는 비율 (0~1, 이 뒤로는 줄어들며 사라진다), 사라질 때 크기 비율, 가장 진할 때 투명도
pub const FIREWORK_GROW_SHARE: f32 = 0.4;
pub const FIREWORK_END_SCALE: f32 = 0.8;
pub const FIREWORK_MAX_ALPHA: f32 = 0.95;
/// 뿌리는 자리 (가상 화면, 왼쪽 위 x, y, 가로, 세로): 화면 위쪽. 글자와 캐릭터는 이 위에 그려진다
pub const FIREWORK_AREA: (f32, f32, f32, f32) = (30.0, 14.0, 900.0, 250.0);

/// 최근 판 표 제목 (아이가 이름을 정하는 중: 내 기록 / 최근 판 / 기록판. 기본 "최근 5판")
pub const RECENT_TABLE_TITLE: &str = "최근 5판";
/// 표 자리 (가상 화면, 왼쪽 위 x, y, 가로, 세로): 다시 하기 버튼 오른쪽 아래
pub const RECENT_TABLE_RECT: (f32, f32, f32, f32) = (684.0, 352.0, 266.0, 188.0);
/// 줄 높이, 글자 크기 (폰 가로에서 화면 픽셀 18 이상이 되도록 가상 27 이상), 안쪽 가로 여백
pub const RECENT_TABLE_LINE_HEIGHT: f32 = 29.0;
pub const RECENT_TABLE_FONT: f32 = 27.0;
pub const RECENT_TABLE_PADDING: f32 = 10.0;

// ---- US-134 스케이트를 신으면 발에 스케이트 색이 보인다 (임시-163: 색은 아이가 고른다) ----
/// 스케이트 색 (빨강, 초록, 파랑, 투명도 0~1). 기본은 밝은 파랑 (상점 그림의 신발색과 같다). 아이가 고르면 이 한 줄만 바꾼다.
pub const SKATES_COLOR: [f32; 4] = [0.45, 0.75, 1.0, 1.0];
/// 바퀴 색, 테두리 색 (상점 그림과 같다)
pub const SKATES_WHEEL_COLOR: [f32; 4] = [1.0, 0.85, 0.25, 1.0];
pub const SKATES_OUTLINE_COLOR: [f32; 4] = [0.20, 0.25, 0.45, 1.0];
/// 발 한 쌍의 자리와 크기, 캐릭터 순서는 Niro, Ellie, Logan (`CharacterKind::ALL`).
/// (가운데가 그림 가운데에서 오른쪽을 볼 때 얼마나 옆인지, 날 길이, 땅에서 얼마나 위인지) 모두 그림 가로·세로에 대한 비율이다.
/// 왼쪽을 볼 때는 그림처럼 좌우가 뒤집힌다.
pub const SKATES_FEET: [(f32, f32, f32); 3] = [(-0.02, 0.70, 0.0), (0.04, 0.46, 0.0), (-0.13, 0.62, 0.0)];
/// 날(신발) 두께와 바퀴 반지름 (가상 화면 픽셀). 폰 가로에서도 작아 안 보이지 않는 가장 작은 값이다.
pub const SKATES_BLADE_THICKNESS: f32 = 7.0;
pub const SKATES_WHEEL_RADIUS: f32 = 4.5;
/// 날 길이의 가장 작은 값 (가상 화면 픽셀)
pub const SKATES_MIN_LENGTH: f32 = 26.0;
/// 테두리 두께 (가상 화면 픽셀)
pub const SKATES_OUTLINE: f32 = 1.5;
/// 그림·글꼴을 못 받았을 때 다시 받기 전에 쉬는 시간 (초). 적힌 개수만큼만 다시 받는다 (BUG-049, 로건).
pub const LOAD_RETRY_WAITS_SECONDS: [f64; 3] = [0.5, 1.0, 2.0];
