//! A tiny syntax highlighter for the generated code. The output is always simple
//! (calls, numbers, a few keywords), so a full parser would be overkill.

use std::ops::Range;

use gpui::{FontWeight, HighlightStyle, Hsla, rgb};

use crate::theme::{CORAL_500, IRIS_200, SLATE_400};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Rust,
    Css,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Keyword,
    Function,
    Type,
    Number,
    Property,
    Punctuation,
}

fn style(kind: Kind) -> HighlightStyle {
    let color = |hex: u32| -> Option<Hsla> { Some(rgb(hex).into()) };
    match kind {
        Kind::Keyword => HighlightStyle {
            color: color(0xa5abff),
            ..Default::default()
        },
        Kind::Function => HighlightStyle {
            color: color(IRIS_200),
            font_weight: Some(FontWeight::MEDIUM),
            ..Default::default()
        },
        Kind::Type => HighlightStyle {
            color: color(0xfbb4b2),
            ..Default::default()
        },
        Kind::Number => HighlightStyle {
            color: color(CORAL_500),
            ..Default::default()
        },
        Kind::Property => HighlightStyle {
            color: color(0xa5abff),
            ..Default::default()
        },
        Kind::Punctuation => HighlightStyle {
            color: color(SLATE_400),
            ..Default::default()
        },
    }
}

const RUST_KEYWORDS: &[&str] = &["use", "let", "fn", "mut", "vec"];
const CSS_KEYWORDS: &[&str] = &["inset", "in", "oklab", "none"];

fn classify(line: &str, lang: Lang) -> Vec<(Range<usize>, Kind)> {
    let bytes = line.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i] as char;
        let start = i;
        // CSS names may contain '-', e.g. `linear-gradient` or `box-shadow`.
        let is_word =
            |c: char| c.is_ascii_alphanumeric() || c == '_' || (lang == Lang::Css && c == '-');
        if c.is_ascii_digit() || (c == '-' && bytes.get(i + 1).is_some_and(|b| b.is_ascii_digit()))
        {
            i += 1;
            while i < bytes.len()
                && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'.' || bytes[i] == b'%')
            {
                i += 1;
            }
            out.push((start..i, Kind::Number));
        } else if c.is_ascii_alphabetic() || c == '_' {
            while i < bytes.len() && is_word(bytes[i] as char) {
                i += 1;
            }
            let word = &line[start..i];
            let next = bytes.get(i).copied();
            let kind = match lang {
                Lang::Rust if RUST_KEYWORDS.contains(&word) => Some(Kind::Keyword),
                Lang::Rust if word.starts_with(|c: char| c.is_ascii_uppercase()) => {
                    Some(Kind::Type)
                }
                Lang::Rust if next == Some(b'(') => Some(Kind::Function),
                Lang::Css if next == Some(b':') => Some(Kind::Property),
                Lang::Css if next == Some(b'(') => Some(Kind::Function),
                Lang::Css if CSS_KEYWORDS.contains(&word) => Some(Kind::Keyword),
                _ => None,
            };
            if let Some(kind) = kind {
                out.push((start..i, kind));
            }
        } else if "(){}[];:,.!/#".contains(c) {
            i += 1;
            out.push((start..i, Kind::Punctuation));
        } else {
            i += 1;
        }
    }
    out
}

/// Colored ranges for one line of generated code.
pub fn highlight(line: &str, lang: Lang) -> Vec<(Range<usize>, HighlightStyle)> {
    classify(line, lang)
        .into_iter()
        .map(|(range, kind)| (range, style(kind)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(line: &str, lang: Lang) -> Vec<(&str, Kind)> {
        classify(line, lang)
            .into_iter()
            .map(|(r, k)| (&line[r], k))
            .filter(|(_, k)| *k != Kind::Punctuation)
            .collect()
    }

    #[test]
    fn rust_line() {
        assert_eq!(
            kinds(
                "BoxShadow::new(px(0.), px(-4.), hsla(0.5, 1., 0.5, 1.))",
                Lang::Rust
            ),
            vec![
                ("BoxShadow", Kind::Type),
                ("new", Kind::Function),
                ("px", Kind::Function),
                ("0.", Kind::Number),
                ("px", Kind::Function),
                ("-4.", Kind::Number),
                ("hsla", Kind::Function),
                ("0.5", Kind::Number),
                ("1.", Kind::Number),
                ("0.5", Kind::Number),
                ("1.", Kind::Number),
            ]
        );
        assert_eq!(kinds("use gpui", Lang::Rust), vec![("use", Kind::Keyword)]);
    }

    #[test]
    fn css_line() {
        assert_eq!(
            kinds(
                "box-shadow: inset 0px -2px hsl(0deg 0% 0% / 0.1);",
                Lang::Css
            ),
            vec![
                ("box-shadow", Kind::Property),
                ("inset", Kind::Keyword),
                ("0px", Kind::Number),
                ("-2px", Kind::Number),
                ("hsl", Kind::Function),
                ("0deg", Kind::Number),
                ("0%", Kind::Number),
                ("0%", Kind::Number),
                ("0.1", Kind::Number),
            ]
        );
    }
}
