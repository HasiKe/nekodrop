// SPDX-License-Identifier: GPL-2.0-only
//! GPUI 0.2.2 treats every Thai code point as a place to break a line, so a
//! line can end inside a word and the next can start with a vowel or tone mark.
//! Thai text is broken here instead, at the word boundaries of the ICU that
//! ships with Windows, before GPUI lays it out. Other text is left alone.
use super::*;
use windows_sys::Win32::Globalization::{ubrk_close, ubrk_next, ubrk_open, UBRK_LINE, U_ZERO_ERROR};

pub fn has_thai(text: &str) -> bool {
    text.chars().any(|c| matches!(c, '\u{0E00}'..='\u{0E7F}'))
}

/// Vowels and tone marks drawn above or below a consonant: they add no width.
pub fn is_mark(c: char) -> bool {
    matches!(c, '\u{0E31}' | '\u{0E34}'..='\u{0E3A}' | '\u{0E47}'..='\u{0E4E}')
}

/// Byte offsets at which a line may end, in order. Empty if ICU fails.
fn break_points(text: &str) -> Vec<usize> {
    let wide: Vec<u16> = text.encode_utf16().collect();
    let mut status = U_ZERO_ERROR;
    // SAFETY: `wide` outlives the iterator, which is closed before returning.
    let ends = unsafe {
        let iter = ubrk_open(UBRK_LINE, b"th\0".as_ptr(), wide.as_ptr(), wide.len() as i32, &mut status);
        if iter.is_null() {
            return Vec::new();
        }
        let ends: Vec<usize> = std::iter::from_fn(|| usize::try_from(ubrk_next(iter)).ok()).collect();
        ubrk_close(iter);
        ends
    };
    // ICU counts UTF-16 units; turn them into byte offsets.
    let mut chars = text.chars();
    let (mut units, mut bytes) = (0, 0);
    ends.into_iter()
        .map(|end| {
            while units < end {
                let Some(c) = chars.next() else { break };
                units += c.len_utf16();
                bytes += c.len_utf8();
            }
            bytes
        })
        .collect()
}

/// Puts a newline wherever the next word would no longer fit. A single word
/// wider than the line is left for GPUI to break.
pub fn reflow(text: &str, mut fits: impl FnMut(&str) -> bool) -> String {
    let mut out = String::with_capacity(text.len() + 16);
    for (i, paragraph) in text.split('\n').enumerate() {
        if i > 0 {
            out.push('\n');
        }
        let (mut start, mut last) = (0, 0);
        for end in break_points(paragraph) {
            if last > start && !fits(paragraph[start..end].trim_end()) {
                out.push_str(paragraph[start..last].trim_end());
                out.push('\n');
                start = last;
            }
            last = end;
        }
        out.push_str(&paragraph[start..]);
    }
    out
}

/// `text` broken for a box `width` wide, set in the interface font at `size`.
/// Measures as `module_fields::wrapped_height` does, so the two agree.
pub fn wrap(cx: &App, text: String, width: f32, size: f32) -> String {
    if !has_thai(&text) {
        return text;
    }
    let mut wrapper = cx.text_system().line_wrapper(font(ui_face()), px(size));
    reflow(&text, |line| {
        let fragments = [LineFragment::Text { text: line }];
        let fits = wrapper.wrap_line(&fragments, px(width - 4.)).next().is_none();
        fits
    })
}

#[cfg(test)]
mod tests {
    // Not `super::*`: GPUI's glob would shadow the built-in `test` attribute.
    use super::{break_points, has_thai, is_mark, reflow};

    const HINT: &str = "เมื่อปิด จะรับไฟล์จากอุปกรณ์ใกล้เคียงทันที";

    #[test]
    fn breaks_only_between_words() {
        let text = "จากอุปกรณ์";
        assert_eq!(break_points(text), ["จาก".len(), text.len()]);
    }

    #[test]
    fn no_line_starts_with_a_mark_or_overflows() {
        let width = |line: &str| line.chars().filter(|&c| !is_mark(c)).count();
        for limit in 8..30 {
            let out = reflow(HINT, |line| width(line) <= limit);
            for line in out.lines() {
                assert!(!line.starts_with(is_mark), "{limit}: {line}");
                assert!(width(line) <= limit, "{limit}: {line}");
            }
            assert_eq!(out.replace(['\n', ' '], ""), HINT.replace(' ', ""));
        }
    }

    #[test]
    fn keeps_paragraphs_and_text_that_fits() {
        assert_eq!(reflow("หนึ่ง\nสอง", |_| true), "หนึ่ง\nสอง");
        assert!(has_thai(HINT));
        assert!(!has_thai("Wi-Fi 無線 Ελληνικά"));
    }
}
