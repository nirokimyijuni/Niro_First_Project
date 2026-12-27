//! 몬스터 세계에서 쓰는 글자를 판이 시작될 때 미리 그려 둔다 (US-162, 로건).
//! 새 글자가 나올 때마다 글꼴 그림을 통째로 GPU에 올리고, 꽉 차면 더 큰 그림으로 옮긴다 (BUG-029).
//! 느린 폰에서는 큐브나 감투를 처음 쓰는 순간 그 일이 몰려 멈칫했다. 장면이 바뀌는 때에 한 번에 해 두면 놀이 중에는 멈추지 않는다.

use super::map;
use super::postbox;
use super::text::TextPainter;
use macroquad::prelude::Font;
use crate::config::*;
use crate::logic::monster_world::MonsterPlace;
use crate::logic::shop::{ShopItem, ShopKind};

/// 큰 문구, 상점 이름, 설명·이유, 정보판·가방 숫자, 말풍선·이름표 크기 (`effects`, `shop`, `bag`, `hud`, `cube`, `gate`)
const BIG: f32 = 56.0;
const TITLE: f32 = 46.0;
const NAME: f32 = 34.0;
const SMALL: f32 = 26.0;
const TAG: f32 = 28.0;
const BUBBLE: f32 = 24.0;

/// 미리 그려 둘 (글, 크기).
fn words() -> Vec<(&'static str, f32)> {
    let mut words: Vec<(&str, f32)> = [
        ANTENNA_FOUND_TEXT,
        ANTENNA_HOW_TEXT,
        ANTENNA_NEW_TEXT,
        GATE_OPENED_TEXT,
        GATE_DAYTIME_TEXT,
        GATE_FIRST_NIGHT_TEXT,
        MONSTER_WORLD_ARRIVED_TEXT,
        MONSTER_WORLD_ALL_DEFEATED_TEXT,
        MONSTER_WORLD_ROOSTER_TEXT,
        MONSTER_WORLD_RETURNED_TEXT,
        MONSTER_WORLD_LEFT_BY_GATE_TEXT,
        RETURN_GATE_OPENED_TEXT,
        HOT_SEA_TEXT,
        CUBE_MINED_TEXT,
        CUBE_CAUGHT_TEXT,
        ORES_LEFT_IN_BAG_TEXT,
        DIA_RARELITE_ARMOR_GOT_TEXT,
        DOKKAEBI_HAT_ON_TEXT,
        DOKKAEBI_HAT_ALMOST_OFF_TEXT,
        DOKKAEBI_HAT_OFF_TEXT,
        LETTER_RECEIVED_TEXT,
        postbox::MAP_GOT_TEXT,
        ANTENNA_HOW_FIRST_DAY_TEXT,
        LETTER_TITLE,
        "0123456789",
    ]
    .into_iter()
    .chain(MONSTER_PLACE_ENTERED_TEXTS)
    .map(|text| (text, BIG))
    .collect();
    words.extend(MonsterPlace::ALL.map(|place| (place.name(), NAME)));
    words.extend([(MonsterPlace::Shop.name(), TITLE), (BAG_NAME_TEXT, TITLE), ("닫기 0123456789", TITLE)]);
    for item in ShopKind::Dokkaebi.items() {
        words.extend([(item.name(), NAME), (item.description().unwrap_or_default(), TAG)]);
    }
    // 초대장과 지도 창 (US-148·149)
    words.extend(LETTER_LINES.map(|line| (line, postbox::LINE_SIZE)));
    words.extend(MAP_ANTENNA_TEXTS.into_iter().chain([ANTENNA_FOUND_TEXT, MAP_ANTENNA_ALL_USED_TEXT]).map(|line| (line, map::WORDS_SIZE)));
    words.push((MAP_ANTENNA_TOMORROW_TEXT, map::LONG_WORDS_SIZE));
    words.extend(PLACE_NAMES.map(|name| (name, NAME)));
    words.extend([(postbox::TO_MAP_TEXT, postbox::BUTTON_SIZE), ("닫기", postbox::BUTTON_SIZE), (map::TITLE_TEXT, TITLE)]);
    words.extend([(LETTER_FROM_TEXT, NAME), (MAP_IN_MONSTER_WORLD_TEXT, NAME), (map::ME_TEXT, NAME), (map::RING_TEXT, map::RING_SIZE), (map::TITLE_TEXT, SMALL), (POSTBOX_BUTTON_TEXT, BUBBLE)]);
    words.extend([ShopItem::RainbowArmor, ShopItem::DiamondArmor].map(|item| (item.name(), NAME)));
    words.extend([ORES_PICKED_TEXT, SHOP_ALREADY_OWNED_TEXT, SHOP_HINT_TEXT, RETURN_GATE_ENTER_TAG_TEXT, GATE_ENTER_TAG_TEXT].map(|text| (text, TAG)));
    words.extend([("0123456789", SMALL), ("쓰기", SMALL), ("저녁 밤 새벽 분 초", SMALL), (ANTENNA_BEEP_TEXT, BUBBLE), (ANTENNA_BUTTON_TEXT, BUBBLE)]);
    words
}

/// 이만큼 큰 밑줄 한 글자는 폭이 1024를 조금 넘는다 (Jua의 "_" 폭은 글자 크기의 0.53배, 높이는 아주 낮다).
const RESERVE_GLYPH: (char, u16) = ('_', 2400);

/// 글꼴 그림을 처음부터 2048×2048로 만든다. 글꼴을 받자마자, 다른 글자를 그리기 전에 한 번 부른다.
/// macroquad는 그림이 꽉 차면 두 배로 늘리며 글자를 뒤섞어 다시 넣는데, 큰 글자와 작은 글자가 한 줄에 섞여 자리를 많이 버린다.
/// 512에서 시작해 여러 번 늘리면 8192(256MB)까지 커지는 것을 봤다. 넓은 글자 하나로 늘리는 일을 미리 끝낸다.
pub fn reserve_font_picture(font: &Font) {
    font.populate_font_cache(&[RESERVE_GLYPH.0], RESERVE_GLYPH.1);
}

/// 글자를 글꼴 그림에 넣어 둔다. 이미 넣은 글자는 건너뛰어서 두 번째부터는 거의 공짜다.
/// 큰 글자부터 넣어야 한 줄에 비슷한 크기가 모여 자리를 덜 버린다.
pub fn warm_monster_world_words(text: &TextPainter) {
    let mut words = words();
    words.sort_by(|a, b| b.1.total_cmp(&a.1));
    for (word, size) in words {
        text.width(word, size);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 이 글자 하나로 글꼴 그림이 512에서 2048까지만 커진다 (REVIEW-043 4번). 글꼴을 바꿔 폭이 벗어나면 여기서 안다.
    #[test]
    fn reserve_glyph_is_wider_than_1024_and_fits_in_2048() {
        let bytes = include_bytes!("../../assets/fonts/Jua-Regular.ttf").as_slice();
        let font = fontdue::Font::from_bytes(bytes, fontdue::FontSettings::default()).expect("글꼴");
        let size = font.metrics(RESERVE_GLYPH.0, RESERVE_GLYPH.1 as f32);
        assert!(size.width > 1024 && size.width < 2040 && size.height < 2040, "{} x {}", size.width, size.height);
    }

    #[test]
    fn every_word_can_be_drawn_and_the_list_stays_small() {
        let words = words();
        assert!(words.iter().all(|(word, size)| !word.is_empty() && *size > 0.0));
        let glyphs: std::collections::HashSet<(char, u16)> = words.iter().flat_map(|(w, s)| w.chars().map(|c| (c, *s as u16))).collect();
        // 폰에서 가장 큰 단계(한 변 96픽셀 안팎)로도 2048 그림 한 장의 반을 넘지 않는다
        let area: f32 = glyphs.iter().map(|(_, size)| (*size as f32 * 1.75).powi(2)).sum();
        assert!(area < 2048.0 * 2048.0 * 0.5, "글자 {}개, 넓이 {area}", glyphs.len());
    }
}
