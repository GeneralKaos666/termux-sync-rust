//! Python string semantics used by the port.

use std::borrow::Cow;
use std::iter::Peekable;
use std::str::Chars;

use serde_json::Value;

/// Consume a CSI sequence after `ESC [` or the 8-bit CSI introducer. The final
/// byte is in `0x40..=0x7e`; an unterminated sequence is consumed to the end.
fn consume_csi(chars: &mut Peekable<Chars<'_>>) {
    for ch in chars.by_ref() {
        if ('\u{40}'..='\u{7e}').contains(&ch) {
            break;
        }
    }
}

/// Consume an OSC sequence after `ESC ]` or the 8-bit OSC introducer. Both BEL
/// and ST (`ESC \` or the 8-bit ST) terminate it.
fn consume_osc(chars: &mut Peekable<Chars<'_>>) {
    while let Some(ch) = chars.next() {
        if ch == '\u{07}' || ch == '\u{9c}' {
            break;
        }
        if ch == '\u{1b}' {
            if chars.peek() == Some(&'\\') {
                chars.next();
            }
            break;
        }
    }
}

/// Consume an escape sequence with intermediate bytes, for example `ESC ( B`.
fn consume_designator(chars: &mut Peekable<Chars<'_>>) {
    for ch in chars.by_ref() {
        if ('\u{30}'..='\u{7e}').contains(&ch) {
            break;
        }
    }
}

/// Consume a DCS, SOS, PM or APC string up to ST.
fn consume_string(chars: &mut Peekable<Chars<'_>>) {
    consume_osc(chars);
}

/// Remove ANSI escape sequences (CSI, OSC and two-character escapes). Plain
/// control characters are left for the callers below.
#[must_use]
pub fn strip_ansi(text: &str) -> Cow<'_, str> {
    if !text.contains('\u{1b}') && !text.contains('\u{9b}') && !text.contains('\u{9d}') {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\u{1b}' => match chars.next() {
                Some('[') => consume_csi(&mut chars),
                Some(']') => consume_osc(&mut chars),
                Some('P' | 'X' | '^' | '_') => consume_string(&mut chars),
                Some(ch) if ('\u{20}'..='\u{2f}').contains(&ch) => {
                    consume_designator(&mut chars);
                }
                Some(_) | None => {}
            },
            '\u{9b}' => consume_csi(&mut chars),
            '\u{9d}' => consume_osc(&mut chars),
            _ => out.push(ch),
        }
    }
    Cow::Owned(out)
}

/// Remove ANSI escapes and every control character except newline and tab.
#[must_use]
pub fn strip_controls(text: &str) -> Cow<'_, str> {
    let text = strip_ansi(text);
    if !text
        .chars()
        .any(|ch| ch.is_control() && !matches!(ch, '\n' | '\t'))
    {
        return text;
    }
    Cow::Owned(
        text.chars()
            .filter(|ch| !ch.is_control() || matches!(ch, '\n' | '\t'))
            .collect(),
    )
}

/// Remove ANSI escapes and every control character, for one terminal line.
#[must_use]
pub fn strip_line_controls(text: &str) -> Cow<'_, str> {
    let text = strip_ansi(text);
    if !text.chars().any(char::is_control) {
        return text;
    }
    Cow::Owned(text.chars().filter(|ch| !ch.is_control()).collect())
}

/// `str.strip()` also strips U+001C through U+001F, which Rust `trim` does not.
#[must_use]
pub fn py_strip(text: &str) -> &str {
    text.trim_matches(|c: char| c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c))
}

/// Python slicing by code point: `text[:n]`.
#[must_use]
pub fn head_chars(text: &str, n: usize) -> String {
    text.chars().take(n).collect()
}

/// Python `str.splitlines()`: splits on more separators than `lines()`, including
/// vertical tab, form feed and the Unicode line separators.
#[must_use]
pub fn py_splitlines(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0usize;
    let bytes = text.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let ch = text[i..].chars().next().unwrap_or('\0');
        let len = ch.len_utf8();
        if matches!(
            ch,
            '\n' | '\r'
                | '\u{0b}'
                | '\u{0c}'
                | '\u{1c}'
                | '\u{1d}'
                | '\u{1e}'
                | '\u{85}'
                | '\u{2028}'
                | '\u{2029}'
        ) {
            out.push(&text[start..i]);
            i += len;
            if ch == '\r' && text[i..].starts_with('\n') {
                i += 1;
            }
            start = i;
            continue;
        }
        i += len;
    }
    if start < text.len() {
        out.push(&text[start..]);
    }
    out
}

/// Python `str(value)` for JSON values.
pub fn py_str(value: &Value) -> String {
    match value {
        Value::Null => "None".to_string(),
        Value::Bool(true) => "True".to_string(),
        Value::Bool(false) => "False".to_string(),
        Value::String(text) => text.clone(),
        Value::Number(number) => number.to_string(),
        Value::Array(items) => {
            let inner: Vec<String> = items.iter().map(py_repr).collect();
            format!("[{}]", inner.join(", "))
        }
        Value::Object(map) => {
            let inner: Vec<String> = map
                .iter()
                .map(|(key, value)| format!("'{}': {}", key, py_repr(value)))
                .collect();
            format!("{{{}}}", inner.join(", "))
        }
    }
}

fn py_repr(value: &Value) -> String {
    match value {
        Value::String(text) => format!("'{}'", text.replace('\\', "\\\\").replace('\'', "\\'")),
        other => py_str(other),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strip_matches_python() {
        assert_eq!(py_strip(" \t\n x \u{1c}"), "x");
        assert_eq!(py_strip("\u{1d}name\u{1f}"), "name");
    }

    #[test]
    fn head_counts_code_points() {
        assert_eq!(head_chars("a👨‍👩‍👧b", 2), "a👨");
        assert_eq!(head_chars("e\u{301}x", 2), "e\u{301}");
    }

    #[test]
    fn splitlines_matches_python() {
        let parts = py_splitlines("a\r\nb\u{0b}c\u{2028}d\n");
        assert_eq!(parts, vec!["a", "b", "c", "d"]);
    }

    #[test]
    fn py_str_uses_python_spellings() {
        assert_eq!(py_str(&serde_json::json!(null)), "None");
        assert_eq!(py_str(&serde_json::json!(true)), "True");
        assert_eq!(py_str(&serde_json::json!(123)), "123");
    }

    #[test]
    fn strips_csi_osc_and_two_character_escapes() {
        assert_eq!(strip_ansi("\u{1b}[31mred\u{1b}[0m"), "red");
        assert_eq!(
            strip_ansi("\u{1b}]8;;https://example.com\u{7}link\u{1b}]8;;\u{7}"),
            "link"
        );
        assert_eq!(strip_ansi("\u{1b}]0;title\u{1b}\\tail"), "tail");
        assert_eq!(strip_ansi("\u{9b}32mgreen\u{9b}0m"), "green");
        assert_eq!(strip_ansi("a\u{1b}(Bb"), "ab");
    }

    #[test]
    fn line_controls_drop_ansi_and_newlines() {
        assert_eq!(strip_line_controls("\u{1b}[31ma\u{1b}[0m\nb\tc"), "abc");
        assert_eq!(strip_controls("a\nb\tc\u{7}"), "a\nb\tc");
    }
}
