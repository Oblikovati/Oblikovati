// SPDX-License-Identifier: GPL-2.0-only
//! Explicit units for scalar editor text, preserving the authored expression structure.
use super::token::{Token, TokenKind, tokenize};
use oblikovati_foundation::{Dimension, UnitsOfMeasure};

pub(super) fn scalar_display(
    source: &str,
    units: &UnitsOfMeasure,
    bare_unit: &str,
    promote_first: bool,
) -> String {
    let Ok(tokens) = tokenize(source) else {
        return source.into();
    };
    format_tokens(&tokens, units, bare_unit, promote_first)
}

fn format_tokens(
    tokens: &[Token<'_>],
    units: &UnitsOfMeasure,
    bare_unit: &str,
    promote_first: bool,
) -> String {
    let (mut parts, mut index, mut promoted) = (Vec::new(), 0, false);
    while tokens[index].kind != TokenKind::End {
        let (part, step) = if tokens[index].kind != TokenKind::Number {
            (tokens[index].text.to_owned(), 1)
        } else {
            let tail = &tokens[index..];
            format_numeric_token(tail, units, bare_unit, promote_first, &mut promoted)
        };
        parts.push(part);
        index += step;
    }
    parts.join(" ")
}

fn format_numeric_token(
    tokens: &[Token<'_>],
    units: &UnitsOfMeasure,
    bare_unit: &str,
    promote_first: bool,
    promoted: &mut bool,
) -> (String, usize) {
    let (literal, consumed, explicit) = numeric_literal(tokens, units);
    if explicit {
        return (literal, consumed);
    }
    let suffix = if promote_first && !*promoted {
        *promoted = true;
        bare_unit
    } else {
        "ul"
    };
    (format!("{literal} {suffix}"), consumed)
}

fn numeric_literal(tokens: &[Token<'_>], units: &UnitsOfMeasure) -> (String, usize, bool) {
    let number = tokens[0].text;
    let next = tokens[1];
    if next.kind != TokenKind::Name {
        return (number.into(), 1, false);
    }
    let (suffix, consumed) = unit_suffix(tokens);
    if units
        .parse(&format!("{number} {suffix}"), Dimension::Unitless)
        .is_err()
    {
        return (number.into(), 1, false);
    }
    (format!("{number} {suffix}"), consumed, true)
}

fn unit_suffix(tokens: &[Token<'_>]) -> (String, usize) {
    let next = tokens[1];
    let power = tokens.len() >= 4
        && tokens[2].kind == TokenKind::Caret
        && tokens[3].kind == TokenKind::Number
        && next.position + next.text.len() == tokens[2].position
        && tokens[2].position + 1 == tokens[3].position;
    if power {
        (format!("{}^{}", next.text, tokens[3].text), 4)
    } else {
        (next.text.into(), 2)
    }
}
