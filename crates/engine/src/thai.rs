// Copyright © 2026 INGODSTUDIO. SPDX-License-Identifier: BUSL-1.1. See LICENSE for the Additional Use Grant.
//! Text rules of OpenThai2.2-OCR-Text: the canonical Thai form (`runtime/thai_norm.py`) and the small text tests and
//! fix-ups of `runtime/line_engine.py` (fix_scripts, decimal commas, spelling checks, list starts).
//! Based on OpenThai2.2-OCR-Text by iApp Technology Co., Ltd. (Apache-2.0). Modified by INGODSTUDIO (ported to Rust).

use unicode_normalization::UnicodeNormalization;

fn pua(c: char) -> Option<char> {
    const MAP: [u32; 27] = [
        0x0E10, 0x0E34, 0x0E35, 0x0E36, 0x0E37, 0x0E48, 0x0E49, 0x0E4A, 0x0E4B, 0x0E4C, 0x0E48, 0x0E49, 0x0E4A, 0x0E4B,
        0x0E4C, 0x0E0D, 0x0E31, 0x0E4D, 0x0E47, 0x0E48, 0x0E49, 0x0E4A, 0x0E4B, 0x0E4C, 0x0E38, 0x0E39, 0x0E3A,
    ];
    let u = c as u32;
    (0xF700..=0xF71A).contains(&u).then(|| char::from_u32(MAP[(u - 0xF700) as usize]).unwrap_or(c))
}

const VOWEL_MARKS: &str = "\u{0E31}\u{0E34}\u{0E35}\u{0E36}\u{0E37}\u{0E3A}\u{0E38}\u{0E39}\u{0E47}";
const TONE_MARKS: &str = "\u{0E48}\u{0E49}\u{0E4A}\u{0E4B}\u{0E4C}\u{0E4E}";
const NIKHAHIT: char = '\u{0E4D}';

fn mark_class(c: char) -> Option<u8> {
    if VOWEL_MARKS.contains(c) {
        Some(0)
    } else if TONE_MARKS.contains(c) {
        Some(1)
    } else if c == NIKHAHIT {
        Some(2)
    } else {
        None
    }
}

fn is_tone(c: char) -> bool {
    ('\u{0E48}'..='\u{0E4B}').contains(&c)
}

/// thai_norm.canonical: one spelling for one rendering (see the module docs of thai_norm.py).
pub fn canonical(text: &str) -> String {
    let translated: String = text
        .chars()
        .filter_map(|c| match c {
            '\u{200B}' | '\u{200C}' | '\u{200D}' | '\u{2060}' | '\u{00AD}' | '\u{FEFF}' => None,
            '\u{00A0}' => Some(' '),
            c => Some(pua(c).unwrap_or(c)),
        })
        .collect();
    let nfc: Vec<char> = translated.nfc().collect();
    // Runs of 2+ marks: vowel, then tone, then nikhahit; a doubled mark kept once.
    let mut ordered = Vec::with_capacity(nfc.len());
    let mut i = 0;
    while i < nfc.len() {
        let mut j = i;
        while j < nfc.len() && mark_class(nfc[j]).is_some() {
            j += 1;
        }
        if j - i >= 2 {
            let mut run: Vec<char> = nfc[i..j].to_vec();
            run.sort_by_key(|&c| mark_class(c));
            for c in run {
                if ordered.last() != Some(&c) {
                    ordered.push(c);
                }
            }
            i = j;
        } else {
            ordered.push(nfc[i]);
            i += 1;
        }
    }
    // Sara am: ([tone]?) nikhahit ([tone]?) aa -> tones + sara am.
    let mut am = Vec::with_capacity(ordered.len());
    let mut i = 0;
    while i < ordered.len() {
        let t1 = (i < ordered.len() && is_tone(ordered[i])) as usize;
        let n = i + t1;
        if n < ordered.len() && ordered[n] == NIKHAHIT {
            let t2 = (n + 1 < ordered.len() && is_tone(ordered[n + 1])) as usize;
            let a = n + 1 + t2;
            if a < ordered.len() && ordered[a] == '\u{0E32}' {
                if t1 == 1 {
                    am.push(ordered[i]);
                }
                if t2 == 1 {
                    am.push(ordered[n + 1]);
                }
                am.push('\u{0E33}');
                i = a + 1;
                continue;
            }
        }
        am.push(ordered[i]);
        i += 1;
    }
    let s: String = am.into_iter().collect();
    let s = s.replace("\u{0E40}\u{0E40}", "\u{0E41}").replace("\u{0E33}\u{0E33}", "\u{0E33}");
    let s = s.replace("\r\n", "\n").replace('\r', "\n");
    s.split('\n').map(collapse_spaces).collect::<Vec<_>>().join("\n").trim().to_string()
}

fn collapse_spaces(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut space = false;
    for c in line.chars() {
        if matches!(c, ' ' | '\t' | '\u{0C}' | '\u{0B}') {
            space = true;
        } else {
            if space {
                out.push(' ');
                space = false;
            }
            out.push(c);
        }
    }
    if space {
        out.push(' ');
    }
    out.trim().to_string()
}

pub fn is_thai_digit(c: char) -> bool {
    ('\u{0E50}'..='\u{0E59}').contains(&c)
}

/// Python's str.isdigit for the characters the recognizer can emit.
pub fn is_digit(c: char) -> bool {
    c.is_ascii_digit() || is_thai_digit(c)
}

pub fn is_latin(c: char) -> bool {
    c.is_ascii_alphabetic()
}

/// fix_scripts: a lone W glued to Thai letters is พ; O/o/0 inside a Thai-digit number is ๐.
pub fn fix_scripts(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let thai_letter = |c: char| ('\u{0E01}'..='\u{0E2E}').contains(&c) || ('\u{0E40}'..='\u{0E44}').contains(&c);
    let mut step: Vec<char> = Vec::with_capacity(chars.len());
    for (i, &c) in chars.iter().enumerate() {
        let lone_w = (c == 'W' || c == 'w')
            && !(i > 0 && is_latin(chars[i - 1]))
            && match chars.get(i + 1) {
                Some('.') => chars.get(i + 2).is_some_and(|&n| thai_letter(n)),
                Some(&n) => thai_letter(n),
                None => false,
            };
        step.push(if lone_w { 'พ' } else { c });
    }
    let mut out = String::with_capacity(text.len());
    for (i, &c) in step.iter().enumerate() {
        let zeroish = matches!(c, 'O' | 'o' | '0');
        let near = (i > 0 && is_thai_digit(step[i - 1])) || step.get(i + 1).is_some_and(|&n| is_thai_digit(n));
        out.push(if zeroish && near { '๐' } else { c });
    }
    out
}

/// _DECIMAL_COMMA: "88,226,21" -> "88,226.21", "280,00" -> "280.00".
pub fn decimal_comma(text: &str) -> String {
    let c: Vec<char> = text.chars().collect();
    let blocks = |ch: Option<&char>| ch.is_some_and(|&x| is_digit(x) || x == '.' || x == ',');
    let mut out = Vec::with_capacity(c.len());
    let mut i = 0;
    'scan: while i < c.len() {
        if is_digit(c[i]) && !(i > 0 && blocks(c.get(i - 1))) {
            let mut j = i;
            while j < c.len() && is_digit(c[j]) {
                j += 1;
            }
            if j - i <= 3 {
                let mut k = j;
                while k + 3 < c.len()
                    && c[k] == ','
                    && c[k + 1..k + 4].iter().all(|&d| is_digit(d))
                    && !(k + 4 < c.len() && is_digit(c[k + 4]))
                {
                    k += 4;
                }
                if k + 2 < c.len() && c[k] == ',' && is_digit(c[k + 1]) && is_digit(c[k + 2]) && !blocks(c.get(k + 3)) {
                    out.extend_from_slice(&c[i..k]);
                    out.push('.');
                    out.extend_from_slice(&c[k + 1..k + 3]);
                    i = k + 3;
                    continue 'scan;
                }
            }
            out.extend_from_slice(&c[i..j]);
            i = j;
            continue;
        }
        out.push(c[i]);
        i += 1;
    }
    out.into_iter().collect()
}

const MARKS: &str = "\u{0E31}\u{0E34}\u{0E35}\u{0E36}\u{0E37}\u{0E38}\u{0E39}\u{0E3A}\u{0E47}\u{0E48}\u{0E49}\u{0E4A}\u{0E4B}\u{0E4C}\u{0E4D}\u{0E4E}";
const LEADING: &str = "\u{0E40}\u{0E41}\u{0E42}\u{0E43}\u{0E44}";

fn consonant(c: char) -> bool {
    ('\u{0E01}'..='\u{0E2E}').contains(&c)
}

pub fn is_thai(c: char) -> bool {
    ('\u{0E00}'..='\u{0E7F}').contains(&c)
}

/// Share of Thai characters that break Thai spelling (a mark with no consonant under it, a leading vowel not
/// followed by a consonant).
pub fn invalid_share(text: &str) -> f64 {
    let c: Vec<char> = text.chars().collect();
    let (mut thai, mut bad) = (0usize, 0usize);
    for (i, &ch) in c.iter().enumerate() {
        if !is_thai(ch) {
            continue;
        }
        thai += 1;
        let prev = if i > 0 { c[i - 1] } else { ' ' };
        if MARKS.contains(ch) {
            if !(consonant(prev) || (MARKS.contains(prev) && i >= 2 && consonant(c[i - 2]))) {
                bad += 1;
            }
        } else if LEADING.contains(ch) && !(i + 1 < c.len() && consonant(c[i + 1])) {
            bad += 1;
        }
    }
    if thai == 0 { 0.0 } else { bad as f64 / thai as f64 }
}

/// Latin letters inside words that also hold Thai letters (a loopless Thai face read as Latin look-alikes).
pub fn mixed(text: &str) -> usize {
    text.split_whitespace()
        .filter(|tok| tok.chars().any(|ch| ('\u{0E01}'..='\u{0E4E}').contains(&ch)))
        .map(|tok| tok.chars().filter(|ch| ch.is_ascii_alphabetic()).count())
        .sum()
}

/// The Arabic and Thai digits of a reading, in order.
pub fn digits(text: &str) -> String {
    text.chars().filter(|&c| is_digit(c)).collect()
}

/// A reading without its above/below marks (sara am as aa) and spaces.
pub fn base(text: &str) -> String {
    text.replace('\u{0E33}', "\u{0E32}")
        .chars()
        .filter(|&c| {
            !(c == '\u{0E31}'
                || ('\u{0E34}'..='\u{0E3A}').contains(&c)
                || ('\u{0E47}'..='\u{0E4E}').contains(&c)
                || c.is_whitespace())
        })
        .collect()
}

/// _ENUM: a leading list number "12." "(๓)" -> its value.
pub fn enumeration(text: &str) -> Option<u32> {
    let c: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < c.len() && c[i].is_whitespace() {
        i += 1;
    }
    if i < c.len() && c[i] == '(' {
        i += 1;
    }
    let start = i;
    while i < c.len() && i - start < 4 && is_digit(c[i]) {
        i += 1;
    }
    if i == start {
        return None;
    }
    let num: String = c[start..i]
        .iter()
        .map(|&d| if is_thai_digit(d) { char::from_digit(d as u32 - 0x0E50, 10).unwrap_or('0') } else { d })
        .collect();
    let mut k = i;
    while k < c.len() && c[k].is_whitespace() {
        k += 1;
    }
    (k < c.len() && (c[k] == '.' || c[k] == ')')).then(|| num.parse().ok()).flatten()
}

/// _start_rep: share of lines whose first 3 characters (a digit run counted as one) are one of the 2 most common.
pub fn start_rep(lines: &[&str]) -> f64 {
    let starts: Vec<String> = lines
        .iter()
        .map(|x| x.trim())
        .filter(|x| !x.is_empty())
        .map(|x| {
            let mut s = String::new();
            let mut in_run = false;
            for ch in x.chars() {
                if is_digit(ch) {
                    if !in_run {
                        s.push('D');
                    }
                    in_run = true;
                } else {
                    s.push(ch);
                    in_run = false;
                }
            }
            s.chars().take(3).collect()
        })
        .collect();
    if starts.is_empty() {
        return 0.0;
    }
    let mut counts: Vec<(String, usize)> = Vec::new();
    for s in &starts {
        match counts.iter_mut().find(|(k, _)| k == s) {
            Some((_, n)) => *n += 1,
            None => counts.push((s.clone(), 1)),
        }
    }
    let mut n: Vec<usize> = counts.into_iter().map(|(_, n)| n).collect();
    n.sort_unstable_by(|a, b| b.cmp(a));
    n.iter().take(2).sum::<usize>() as f64 / starts.len() as f64
}

/// unicodedata.combining(c) or category Mn: marks that sit on a base character.
pub fn is_mark(c: char) -> bool {
    unicode_normalization::char::canonical_combining_class(c) != 0
        || c == '\u{0E31}'
        || ('\u{0E34}'..='\u{0E3A}').contains(&c)
        || ('\u{0E47}'..='\u{0E4E}').contains(&c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_orders_marks_and_composes_sara_am() {
        assert_eq!(canonical("น\u{0E4D}\u{0E49}\u{0E32}"), "น\u{0E49}\u{0E33}");
        assert_eq!(canonical("น\u{0E49}\u{0E4D}\u{0E32}"), "น\u{0E49}\u{0E33}");
        assert_eq!(canonical("ก\u{0E48}\u{0E34}"), "ก\u{0E34}\u{0E48}");
        assert_eq!(canonical("ก\u{0E48}\u{0E48}"), "ก\u{0E48}");
        assert_eq!(canonical("\u{0E40}\u{0E40}ม"), "\u{0E41}ม");
        assert_eq!(canonical("  a \t b \r\n c  "), "a b\nc");
        assert_eq!(canonical("\u{F705}"), "\u{0E48}");
    }

    #[test]
    fn script_fixes() {
        assert_eq!(fix_scripts("W.ศ."), "พ.ศ.");
        assert_eq!(fix_scripts("wฤษภาคม"), "พฤษภาคม");
        assert_eq!(fix_scripts("Wow"), "Wow");
        assert_eq!(fix_scripts("๗o.๘๒"), "๗๐.๘๒");
        assert_eq!(fix_scripts("100"), "100");
    }

    #[test]
    fn decimal_commas() {
        assert_eq!(decimal_comma("88,226,21"), "88,226.21");
        assert_eq!(decimal_comma("280,00 บาท"), "280.00 บาท");
        assert_eq!(decimal_comma("1,250"), "1,250");
        assert_eq!(decimal_comma("1234,56"), "1234,56");
        assert_eq!(decimal_comma("1,250.75"), "1,250.75");
    }

    #[test]
    fn text_tests() {
        assert_eq!(mixed("lละพลNSะทU word"), 4);
        assert_eq!(enumeration("  ๑๔. นาย"), Some(14));
        assert_eq!(enumeration("(2) item"), Some(2));
        assert_eq!(enumeration("ปี 2569"), None);
        assert!(invalid_share("\u{0E39}\u{0E35}") > 0.9);
        assert_eq!(invalid_share("กิน"), 0.0);
        assert_eq!(base("น้ำ ผู้"), "นาผ");
    }
}
