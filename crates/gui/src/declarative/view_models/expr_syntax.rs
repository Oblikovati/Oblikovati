// SPDX-License-Identifier: GPL-2.0-only
//! Lightweight recursive-descent expression syntax check for live inline dimension feedback (#4308).

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tok {
    Number,
    Ident,
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    LParen,
    RParen,
    Comma,
}

/// Report whether `source` is syntactically well-formed arithmetic/parameter/unit text.
///
/// Example: `assert!(expression_syntax_valid("2 mm * 6"));`
pub fn expression_syntax_valid(source: &str) -> bool {
    let Some(tokens) = tokenize(source) else {
        return false;
    };
    if tokens.is_empty() {
        return false;
    }
    let mut cursor = 0;
    parse_expr(&tokens, &mut cursor) && cursor == tokens.len()
}

fn tokenize(source: &str) -> Option<Vec<Tok>> {
    let bytes = source.as_bytes();
    let (mut i, mut out) = (0, Vec::new());
    while i < bytes.len() {
        if bytes[i].is_ascii_whitespace() {
            i += 1;
        } else {
            let (tok, next) = scan_token(bytes, i)?;
            out.push(tok);
            i = next;
        }
    }
    Some(out)
}

fn scan_token(bytes: &[u8], i: usize) -> Option<(Tok, usize)> {
    let b = bytes[i];
    if b.is_ascii_digit() || (b == b'.' && bytes.get(i + 1).is_some_and(u8::is_ascii_digit)) {
        Some((Tok::Number, scan_number(bytes, i)?))
    } else if b.is_ascii_alphabetic() || matches!(b, b'_' | b'"' | b'\'') {
        Some((Tok::Ident, scan_ident_or_unit(bytes, i)))
    } else {
        Some((scan_punct(b)?, i + 1))
    }
}

fn scan_number(bytes: &[u8], mut i: usize) -> Option<usize> {
    let mut seen_dot = false;
    while i < bytes.len() {
        match bytes[i] {
            b'0'..=b'9' => i += 1,
            b'.' if !seen_dot => {
                seen_dot = true;
                i += 1;
            }
            _ => break,
        }
    }
    if matches!(bytes.get(i), Some(b'e' | b'E')) {
        scan_exponent(bytes, i + 1)
    } else {
        Some(i)
    }
}

fn scan_exponent(bytes: &[u8], mut i: usize) -> Option<usize> {
    if matches!(bytes.get(i), Some(b'+' | b'-')) {
        i += 1;
    }
    let start = i;
    while bytes.get(i).is_some_and(u8::is_ascii_digit) {
        i += 1;
    }
    (i > start).then_some(i)
}

fn scan_ident_or_unit(bytes: &[u8], mut i: usize) -> usize {
    if matches!(bytes[i], b'"' | b'\'') {
        return i + 1;
    }
    while bytes
        .get(i)
        .is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_')
    {
        i += 1;
    }
    i
}

fn scan_punct(b: u8) -> Option<Tok> {
    match b {
        b'+' => Some(Tok::Plus),
        b'-' => Some(Tok::Minus),
        b'*' => Some(Tok::Star),
        b'/' => Some(Tok::Slash),
        b'^' => Some(Tok::Caret),
        b'(' => Some(Tok::LParen),
        b')' => Some(Tok::RParen),
        b',' => Some(Tok::Comma),
        _ => None,
    }
}

fn parse_expr(tokens: &[Tok], i: &mut usize) -> bool {
    if !parse_term(tokens, i) {
        return false;
    }
    while matches!(tokens.get(*i), Some(Tok::Plus | Tok::Minus)) {
        *i += 1;
        if !parse_term(tokens, i) {
            return false;
        }
    }
    true
}

fn parse_term(tokens: &[Tok], i: &mut usize) -> bool {
    if !parse_power(tokens, i) {
        return false;
    }
    while matches!(tokens.get(*i), Some(Tok::Star | Tok::Slash)) {
        *i += 1;
        if !parse_power(tokens, i) {
            return false;
        }
    }
    true
}

fn parse_power(tokens: &[Tok], i: &mut usize) -> bool {
    if !parse_unary(tokens, i) {
        return false;
    }
    if tokens.get(*i) == Some(&Tok::Caret) {
        *i += 1;
        return parse_power(tokens, i);
    }
    true
}

fn parse_unary(tokens: &[Tok], i: &mut usize) -> bool {
    while matches!(tokens.get(*i), Some(Tok::Plus | Tok::Minus)) {
        *i += 1;
    }
    parse_primary(tokens, i)
}

fn parse_primary(tokens: &[Tok], i: &mut usize) -> bool {
    match tokens.get(*i) {
        Some(Tok::Number) => {
            *i += 1;
            skip_optional_unit(tokens, i);
            true
        }
        Some(Tok::Ident) => {
            *i += 1;
            tokens.get(*i) != Some(&Tok::LParen) || parse_call_args(tokens, i)
        }
        Some(Tok::LParen) => parse_grouped(tokens, i),
        _ => false,
    }
}

fn parse_grouped(tokens: &[Tok], i: &mut usize) -> bool {
    *i += 1;
    if !parse_expr(tokens, i) || tokens.get(*i) != Some(&Tok::RParen) {
        return false;
    }
    *i += 1;
    skip_optional_unit(tokens, i);
    true
}

fn skip_optional_unit(tokens: &[Tok], i: &mut usize) {
    if tokens.get(*i) == Some(&Tok::Ident) {
        *i += 1;
    }
}

fn parse_call_args(tokens: &[Tok], i: &mut usize) -> bool {
    *i += 1;
    if !parse_expr(tokens, i) {
        return false;
    }
    while tokens.get(*i) == Some(&Tok::Comma) {
        *i += 1;
        if !parse_expr(tokens, i) {
            return false;
        }
    }
    if tokens.get(*i) != Some(&Tok::RParen) {
        return false;
    }
    *i += 1;
    true
}
