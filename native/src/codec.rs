//! The offline page's Python-compatible GBK converter, implemented in Rust.
//!
//! Lossy GBK output cannot be uniquely decoded. Keep only this session's known
//! originals, and explicitly mark missing bytes when no unique original exists.

use regex::Regex;
use std::collections::{HashMap, VecDeque};
use std::sync::OnceLock;

const MISSING: &str = "［缺字］";
const MEMORY_LIMIT: usize = 256;
// 126 leads × 190 trails, UTF-16LE. Zero marks an invalid GBK pair.
// Extracted from web/转码器.html; exhaustively checked against Python's gbk codec.
const GBK: &[u8; 47_880] = include_bytes!("gbk-table.bin");

#[derive(Default)]
struct Tables {
    forward: HashMap<char, char>,
    reverse: HashMap<char, char>,
}

/// One application session. Lossy-output memory is never saved to disk.
#[derive(Default)]
pub struct Converter {
    tables: Option<Tables>,
    memory: HashMap<String, Option<String>>,
    insertion_order: VecDeque<String>,
}

impl Converter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn convert(&mut self, text: &str) -> String {
        let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
        normalized
            .trim_matches(js_whitespace)
            .split('\n')
            .map(|line| self.convert_line(line))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Load two whitespace-delimited, bijective single-character tables.
    /// A rejected import leaves the currently active table unchanged.
    pub fn import_tables(&mut self, plain: &[u8], coded: &[u8]) -> Result<usize, String> {
        let plain = read_table(plain)?;
        let coded = read_table(coded)?;
        if plain.is_empty() || plain.len() != coded.len() {
            return Err("两张码表须有相同的字数，且不能为空。".into());
        }
        let plain = validate_tokens(&plain)?;
        let coded = validate_tokens(&coded)?;
        let count = plain.len();
        self.tables = Some(Tables {
            forward: plain.iter().copied().zip(coded.iter().copied()).collect(),
            reverse: coded.into_iter().zip(plain).collect(),
        });
        Ok(count)
    }

    pub fn reset_tables(&mut self) {
        self.tables = None;
    }

    fn convert_line(&mut self, line: &str) -> String {
        if let Some(tables) = &self.tables {
            if timestamp(line) {
                return line.to_owned();
            }
            let table = if line.chars().next().is_some_and(|c| tables.reverse.contains_key(&c)) {
                &tables.reverse
            } else {
                &tables.forward
            };
            return line.chars().map(|c| *table.get(&c).unwrap_or(&'□')).collect();
        }

        if let Some(restored) = self.reverse(line) {
            return restored;
        }
        let parts = split_encoding_parts(line);
        let restored: Vec<_> = parts.iter().map(|part| self.reverse(part)).collect();
        if restored.iter().zip(&parts).any(|(value, part)| {
            value.as_deref().is_some_and(|value| value != *part)
        }) {
            return restored.iter().zip(&parts)
                .map(|(value, part)| value.as_deref().unwrap_or(part))
                .collect();
        }
        // Try decoding before protecting chat headers: their bodies may be coded.
        if timestamp(line) {
            return line.to_owned();
        }
        if line.contains('�') {
            return replace_missing_runs(line);
        }
        let coded = decode_gbk(line.as_bytes(), false).expect("replacement decoding cannot fail");
        if coded.contains('�') {
            match self.memory.get_mut(&coded) {
                Some(original) => {
                    if original.as_deref() != Some(line) {
                        *original = None;
                    }
                }
                None => {
                    self.memory.insert(coded.clone(), Some(line.to_owned()));
                    self.insertion_order.push_back(coded.clone());
                    if self.memory.len() > MEMORY_LIMIT {
                        if let Some(oldest) = self.insertion_order.pop_front() {
                            self.memory.remove(&oldest);
                        }
                    }
                }
            }
        }
        coded
    }

    fn reverse(&self, text: &str) -> Option<String> {
        if let Some(Some(original)) = self.memory.get(text) {
            return Some(original.clone());
        }
        if text.contains('�') {
            reverse_partial(text)
        } else {
            reverse_exact(text)
        }
    }
}

fn gbk_character(index: usize) -> u16 {
    u16::from_le_bytes([GBK[index * 2], GBK[index * 2 + 1]])
}

fn gbk_code(character: char) -> Option<u16> {
    if character.is_ascii() {
        return Some(character as u16);
    }
    if character as u32 > u16::MAX as u32 {
        return None;
    }
    static ENCODING: OnceLock<Box<[u16]>> = OnceLock::new();
    let table = ENCODING.get_or_init(|| {
        let mut table = vec![0u16; 65_536];
        for index in 0..23_940 {
            let character = gbk_character(index) as usize;
            if character == 0 || character < 128 || table[character] != 0 {
                continue;
            }
            let trail = index % 190;
            table[character] = (((0x81 + index / 190) << 8)
                | (0x40 + trail + usize::from(trail >= 63))) as u16;
        }
        table.into_boxed_slice()
    });
    let code = table[character as usize];
    (code != 0).then_some(code)
}

fn append_gbk_code(bytes: &mut Vec<u8>, code: u16) {
    if code > 0x7f {
        bytes.push((code >> 8) as u8);
    }
    bytes.push(code as u8);
}

fn encode_gbk(text: &str) -> Option<Vec<u8>> {
    let mut bytes = Vec::with_capacity(text.len());
    for character in text.chars() {
        append_gbk_code(&mut bytes, gbk_code(character)?);
    }
    Some(bytes)
}

fn decode_gbk(bytes: &[u8], fatal: bool) -> Result<String, &'static str> {
    let mut text = String::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        let lead = bytes[index];
        if lead < 0x80 {
            text.push(lead as char);
            index += 1;
            continue;
        }
        if (0x81..=0xfe).contains(&lead) {
            if let Some(&trail) = bytes.get(index + 1) {
                if (0x40..=0xfe).contains(&trail) && trail != 0x7f {
                    let offset = (lead as usize - 0x81) * 190 + trail as usize - 0x40
                        - usize::from(trail > 0x7f);
                    let code = gbk_character(offset);
                    if code != 0 {
                        text.push(char::from_u32(code as u32).expect("GBK maps to BMP scalars"));
                        index += 2;
                        continue;
                    }
                }
            }
        }
        if fatal {
            return Err("文件包含无效的 GBK 字节。");
        }
        // Python GBK errors='replace' consumes one byte on an invalid pair.
        text.push('�');
        index += 1;
    }
    Ok(text)
}

fn reverse_exact(text: &str) -> Option<String> {
    // String::from_utf8 preserves BOM, like TextDecoder(ignoreBOM: true).
    let restored = String::from_utf8(encode_gbk(text)?).ok()?;
    (decode_gbk(restored.as_bytes(), false).ok()? == text).then_some(restored)
}

// States 0..3 are the remaining continuation-byte count; 4..7 constrain
// the first continuation after E0, ED, F0, F4 respectively.
fn utf8_step(state: u8, byte: u8) -> Option<u8> {
    if state != 0 {
        let (lower, upper, next) = match state {
            4 => (0xa0, 0xbf, 1),
            5 => (0x80, 0x9f, 1),
            6 => (0x90, 0xbf, 2),
            7 => (0x80, 0x8f, 2),
            _ => (0x80, 0xbf, state - 1),
        };
        return (lower..=upper).contains(&byte).then_some(next);
    }
    match byte {
        0x00..=0x7f => Some(0),
        0xc2..=0xdf => Some(1),
        0xe0 => Some(4),
        0xed => Some(5),
        0xe1..=0xef => Some(2),
        0xf0 => Some(6),
        0xf4 => Some(7),
        0xf1..=0xf3 => Some(3),
        _ => None,
    }
}

fn reverse_partial(text: &str) -> Option<String> {
    if !text.contains('�') {
        return None;
    }
    let mut bytes = Vec::with_capacity(text.len());
    for character in text.chars() {
        if character == '�' {
            bytes.push(None);
        } else {
            let code = gbk_code(character)?;
            if code > 0x7f {
                bytes.push(Some((code >> 8) as u8));
            }
            bytes.push(Some(code as u8));
        }
    }
    // A replacement consumes one unknown non-ASCII GBK byte. These
    // representatives cover all possible UTF-8 transitions for such a byte.
    const UNKNOWN: &[u8] = &[0x80, 0x90, 0xa0, 0xc2, 0xe0, 0xe1, 0xed, 0xf0, 0xf1, 0xf4];
    let mut states = 1u8;
    for byte in &bytes {
        let mut next = 0u8;
        let known = [byte.unwrap_or(0)];
        let candidates = if byte.is_some() { &known[..] } else { UNKNOWN };
        for state in 0..8 {
            if states & (1 << state) != 0 {
                for candidate in candidates {
                    if let Some(advanced) = utf8_step(state, *candidate) {
                        next |= 1 << advanced;
                    }
                }
            }
        }
        if next == 0 {
            return None;
        }
        states = next;
    }
    if states & 1 == 0 {
        return None;
    }

    let mut restored = String::new();
    let mut previous_missing = false;
    let mut index = 0;
    while index < bytes.len() {
        let size = match bytes[index] {
            Some(0x00..=0x7f) => 1,
            Some(0xc2..=0xdf) => 2,
            Some(0xe0..=0xef) => 3,
            Some(0xf0..=0xf4) => 4,
            _ => 0,
        };
        if size > 0 && index + size <= bytes.len() {
            let sequence = &bytes[index..index + size];
            if sequence.iter().all(Option::is_some) {
                let mut buffer = [0u8; 4];
                for (destination, source) in buffer.iter_mut().zip(sequence) {
                    *destination = source.unwrap();
                }
                if let Ok(character) = std::str::from_utf8(&buffer[..size]) {
                    restored.push_str(character);
                    previous_missing = false;
                    index += size;
                    continue;
                }
            }
        }
        if !previous_missing {
            restored.push_str(MISSING);
        }
        previous_missing = true;
        index += 1;
    }
    Some(restored)
}

fn js_whitespace(c: char) -> bool {
    // ECMAScript includes FEFF and excludes 0085, unlike Rust's is_whitespace.
    matches!(c, '\u{0009}'..='\u{000d}' | '\u{0020}' | '\u{00a0}' | '\u{1680}'
        | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}'
        | '\u{205f}' | '\u{3000}' | '\u{feff}')
}

fn timestamp(line: &str) -> bool {
    static TIMESTAMP: OnceLock<Regex> = OnceLock::new();
    TIMESTAMP.get_or_init(|| Regex::new(r"\p{Nd}+:\p{Nd}{2}:\p{Nd}{2}\z").unwrap())
        .is_match(line)
}

fn split_encoding_parts(line: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0;
    for (index, character) in line.char_indices() {
        if character != '�' && (js_whitespace(character)
            || ":;,!?()[]{}\"'，。！？；：“”‘’、（）【】《》".contains(character)
            || gbk_code(character).is_none())
        {
            if start != index {
                parts.push(&line[start..index]);
            }
            start = index + character.len_utf8();
            parts.push(&line[index..start]);
        }
    }
    if start != line.len() {
        parts.push(&line[start..]);
    }
    parts
}

fn replace_missing_runs(text: &str) -> String {
    let mut result = String::new();
    let mut previous_missing = false;
    for c in text.chars() {
        if c == '�' {
            if !previous_missing {
                result.push_str(MISSING);
            }
            previous_missing = true;
        } else {
            result.push(c);
            previous_missing = false;
        }
    }
    result
}

fn read_table(bytes: &[u8]) -> Result<Vec<String>, String> {
    let text = match std::str::from_utf8(bytes) {
        Ok(text) => text.strip_prefix('\u{feff}').unwrap_or(text).to_owned(),
        Err(_) => decode_gbk(bytes, true)
            .map_err(|_| "无法读取码表，请检查文件是否为 GBK 或 UTF-8 文本。".to_owned())?,
    };
    Ok(text.split(js_whitespace).filter(|token| !token.is_empty()).map(str::to_owned).collect())
}

fn validate_tokens(tokens: &[String]) -> Result<Vec<char>, String> {
    let characters: Option<Vec<_>> = tokens.iter().map(|token| {
        let mut chars = token.chars();
        let first = chars.next()?;
        chars.next().is_none().then_some(first)
    }).collect();
    let characters = characters.ok_or("每个条目须为单个字符，请用空格或换行分隔。")?;
    let unique: std::collections::HashSet<_> = characters.iter().collect();
    if unique.len() != characters.len() {
        return Err("同一张码表内有重复字符，请检查文件。".into());
    }
    Ok(characters)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn js_golden_stateless_and_sessions() {
        let fixtures: serde_json::Value = serde_json::from_str(include_str!("../tests/fixtures/js-codec.json")).unwrap();
        for case in fixtures["stateless"].as_array().unwrap() {
            let input = case[0].as_str().unwrap();
            let expected = case[1].as_str().unwrap();
            assert_eq!(Converter::new().convert(input), expected, "input: {input:?}");
        }
        for session in fixtures["sessions"].as_array().unwrap() {
            let mut converter = Converter::new();
            for case in session.as_array().unwrap() {
                let input = case[0].as_str().unwrap();
                assert_eq!(converter.convert(input), case[1].as_str().unwrap(), "session input: {input:?}");
            }
        }
    }

    #[test]
    fn tables_are_strict_bijective_and_import_is_atomic() {
        let mut converter = Converter::new();
        assert_eq!(converter.import_tables("\u{feff}甲 乙 😀".as_bytes(), "丙\r\n丁\t戊".as_bytes()), Ok(3));
        assert_eq!(converter.convert("甲乙😀?"), "丙丁戊□");
        assert_eq!(converter.convert("丙丁戊"), "甲乙😀");
        assert_eq!(converter.convert("甲 １４:３１:００"), "甲 １４:３１:００");
        for (plain, coded) in [
            ("", ""), ("甲", "丙 丁"), ("甲甲 乙", "丙 丁"),
            ("甲 甲", "丙 丁"), ("甲 乙", "丙 丙"), ("甲\u{85}乙", "丙"),
        ] {
            assert!(converter.import_tables(plain.as_bytes(), coded.as_bytes()).is_err());
            assert_eq!(converter.convert("甲乙😀"), "丙丁戊");
        }
        assert!(converter.import_tables(&[0xff], b"A").is_err());
        let gbk_plain = encode_gbk("甲 乙").unwrap();
        let gbk_coded = encode_gbk("丙 丁").unwrap();
        assert_eq!(converter.import_tables(&gbk_plain, &gbk_coded), Ok(2));
        assert_eq!(converter.convert("甲乙\r\n丙丁"), "丙丁\n甲乙");
        converter.reset_tables();
        assert_eq!(converter.convert("你好"), "浣犲ソ");
    }

    #[test]
    fn gbk_error_consumption_and_all_mappings() {
        assert_eq!(decode_gbk(&[0x80, b'A', 0x81, 0x7f, 0xff], false).unwrap(), "�A�\u{7f}�");
        assert!(decode_gbk(&[0x81], true).is_err());
        assert_eq!(decode_gbk(&[0], true).unwrap(), "\0");
        assert_eq!(encode_gbk("\0"), Some(vec![0]));
        let mut valid = 0;
        for index in 0..23_940 {
            let trail = index % 190;
            let bytes = [(0x81 + index / 190) as u8, (0x40 + trail + usize::from(trail >= 63)) as u8];
            let code = gbk_character(index);
            if code == 0 {
                assert!(decode_gbk(&bytes, true).is_err());
            } else {
                valid += 1;
                let decoded = decode_gbk(&bytes, true).unwrap();
                assert_eq!(decoded, char::from_u32(code as u32).unwrap().to_string());
                assert_eq!(decode_gbk(&encode_gbk(&decoded).unwrap(), true).unwrap(), decoded);
            }
        }
        assert_eq!(valid, 21_791);
    }

    #[test]
    fn lossy_memory_is_bounded_fifo_and_collisions_remain_ambiguous() {
        let mut converter = Converter::new();
        assert_eq!(converter.convert("巫妖王之怒"), "宸�濡栫帇涔嬫��");
        assert_eq!(converter.convert("宸�濡栫帇涔嬫��"), "巫妖王之怒");
        assert_eq!(converter.convert("巫妖王之怨"), "宸�濡栫帇涔嬫��");
        assert_eq!(converter.convert("宸�濡栫帇涔嬫��"), "［缺字］妖王之［缺字］");
        assert_eq!(converter.memory.len(), 1);
        for index in 0..MEMORY_LIMIT {
            converter.convert(&format!("不知道{index}"));
        }
        assert_eq!(converter.memory.len(), MEMORY_LIMIT);
        assert_eq!(converter.insertion_order.len(), MEMORY_LIMIT);
        assert!(!converter.memory.contains_key("宸�濡栫帇涔嬫��"));
        // Reading or reproducing an entry does not change insertion order.
        converter.convert("涓嶇煡閬�0");
        converter.convert("不知道0");
        converter.convert("不知道256");
        assert!(!converter.memory.contains_key("涓嶇煡閬�0"));
        assert_eq!(converter.convert("涓嶇煡閬�0"), "不知［缺字］0");
    }

    #[test]
    fn partial_utf8_never_accepts_impossible_streams() {
        for invalid in ["你好�", "�你好", "A�", "�A", "涓你好�"] {
            assert_eq!(reverse_partial(invalid), None);
        }
        // Reject overlong sequences, surrogate codepoints, values beyond U+10FFFF.
        assert_eq!(utf8_step(4, 0x9f), None);
        assert_eq!(utf8_step(5, 0xa0), None);
        assert_eq!(utf8_step(6, 0x8f), None);
        assert_eq!(utf8_step(7, 0x90), None);
    }
}
