// SPDX-License-Identifier: GPL-2.0-only
//! Quoted scalar lexing and YAML 1.1/1.2 scalar typing.

use super::{PackageCodecError, ScalarStyle, YamlNode};
use serde_yaml_ng::value::{Tag, TaggedValue};
use serde_yaml_ng::{Number, Value};

const TAG_STR: &str = "tag:yaml.org,2002:str";
const TAG_NULL: &str = "tag:yaml.org,2002:null";
const TAG_BOOL: &str = "tag:yaml.org,2002:bool";
const TAG_INT: &str = "tag:yaml.org,2002:int";
const TAG_FLOAT: &str = "tag:yaml.org,2002:float";
const TAG_MERGE: &str = "tag:yaml.org,2002:merge";

pub(super) fn is_merge_tag(tag: &str) -> bool {
    tag == "!!merge" || tag == TAG_MERGE
}

pub(super) fn is_map_tag(tag: &str) -> bool {
    tag == "!!map" || tag == "tag:yaml.org,2002:map"
}

pub(super) fn is_seq_tag(tag: &str) -> bool {
    tag == "!!seq" || tag == "tag:yaml.org,2002:seq"
}

pub(super) fn is_merge_key_scalar(node: &YamlNode) -> Result<bool, PackageCodecError> {
    let YamlNode::Scalar { value, style, tag } = node else {
        return Ok(false);
    };
    match tag.as_deref() {
        Some(t) if is_merge_tag(t) => {
            if value == "<<" {
                Ok(true)
            } else {
                Err(PackageCodecError(format!(
                    "YAML !!merge key {value:?}: expected '<<'"
                )))
            }
        }
        Some(_) => Ok(false),
        None => Ok(*style == ScalarStyle::Plain && value == "<<"),
    }
}

pub(super) fn scalar_to_value(
    value: &str,
    style: ScalarStyle,
    tag: Option<&str>,
) -> Result<Value, PackageCodecError> {
    if let Some(tag) = tag {
        return tagged_scalar_to_value(value, style, tag);
    }
    if style != ScalarStyle::Plain {
        return Ok(Value::String(value.to_owned()));
    }
    Ok(plain_scalar_to_value(value))
}

fn tagged_scalar_to_value(
    value: &str,
    style: ScalarStyle,
    tag: &str,
) -> Result<Value, PackageCodecError> {
    match tag {
        "!!str" | TAG_STR => Ok(Value::String(value.to_owned())),
        "!!null" | TAG_NULL => tagged_null(value),
        "!!bool" | TAG_BOOL => tagged_bool(value),
        "!!int" | TAG_INT => tagged_int(value),
        "!!float" | TAG_FLOAT => tagged_float(value),
        _ if is_merge_tag(tag) => Ok(Value::String(value.to_owned())),
        _ => Ok(wrap_custom_scalar_tag(value, style, tag)),
    }
}

fn tagged_bool(value: &str) -> Result<Value, PackageCodecError> {
    parse_tagged(parse_bool(value).map(Value::Bool), "!!bool", "bool", value)
}

fn tagged_int(value: &str) -> Result<Value, PackageCodecError> {
    parse_tagged(parse_int(value).map(Value::Number), "!!int", "int", value)
}

fn tagged_float(value: &str) -> Result<Value, PackageCodecError> {
    parse_tagged(
        parse_float(value).map(Value::Number),
        "!!float",
        "float",
        value,
    )
}

fn tagged_null(value: &str) -> Result<Value, PackageCodecError> {
    if value.is_empty() || parse_null(value) {
        return Ok(Value::Null);
    }
    Err(PackageCodecError(format!(
        "YAML !!null scalar {value:?}: expected null"
    )))
}

fn parse_tagged(
    parsed: Option<Value>,
    tag: &str,
    expected: &str,
    value: &str,
) -> Result<Value, PackageCodecError> {
    parsed.ok_or_else(|| {
        PackageCodecError(format!("YAML {tag} scalar {value:?}: expected {expected}"))
    })
}

fn wrap_custom_scalar_tag(value: &str, style: ScalarStyle, tag: &str) -> Value {
    let inner = if style == ScalarStyle::Plain {
        plain_scalar_to_value(value)
    } else {
        Value::String(value.to_owned())
    };
    Value::Tagged(Box::new(TaggedValue {
        tag: Tag::new(tag),
        value: inner,
    }))
}

fn plain_scalar_to_value(value: &str) -> Value {
    if parse_null(value) {
        return Value::Null;
    }
    if let Some(b) = parse_bool(value) {
        return Value::Bool(b);
    }
    if let Some(n) = parse_int(value) {
        return Value::Number(n);
    }
    if let Some(n) = parse_float(value) {
        return Value::Number(n);
    }
    Value::String(value.to_owned())
}

fn parse_null(value: &str) -> bool {
    matches!(value, "" | "~" | "null" | "Null" | "NULL")
}

fn parse_bool(value: &str) -> Option<bool> {
    match value {
        "true" | "True" | "TRUE" => Some(true),
        "false" | "False" | "FALSE" => Some(false),
        _ => None,
    }
}

fn parse_int(value: &str) -> Option<Number> {
    if value.is_empty() {
        return None;
    }
    if let Some(num) = parse_radix_int(value, "0x", 16) {
        return Some(num);
    }
    if let Some(num) = parse_radix_int(value, "0o", 8) {
        return Some(num);
    }
    parse_decimal_int(value)
}

fn parse_radix_int(value: &str, prefix: &str, radix: u32) -> Option<Number> {
    let body = value.strip_prefix('+').unwrap_or(value);
    if let Some(digits) = body.strip_prefix(prefix) {
        return u64::from_str_radix(digits, radix).ok().map(Number::from);
    }
    let neg_body = value.strip_prefix('-')?;
    let digits = neg_body.strip_prefix(prefix)?;
    i64::from_str_radix(digits, radix)
        .ok()?
        .checked_neg()
        .map(Number::from)
}

fn parse_decimal_int(value: &str) -> Option<Number> {
    let digits = value.strip_prefix('+').unwrap_or(value);
    if digits.starts_with('-') {
        return digits.parse::<i64>().ok().map(Number::from);
    }
    if !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits
        .parse::<u64>()
        .map(Number::from)
        .ok()
        .or_else(|| digits.parse::<i64>().ok().map(Number::from))
}

fn parse_float(value: &str) -> Option<Number> {
    match value {
        ".inf" | "+.inf" | ".Inf" | "+.Inf" | ".INF" | "+.INF" => Some(Number::from(f64::INFINITY)),
        "-.inf" | "-.Inf" | "-.INF" => Some(Number::from(f64::NEG_INFINITY)),
        ".nan" | ".NaN" | ".NAN" => Some(Number::from(f64::NAN)),
        _ => parse_finite_float(value),
    }
}

fn parse_finite_float(value: &str) -> Option<Number> {
    if !value.contains(['.', 'e', 'E']) {
        return None;
    }
    let trimmed = value.strip_prefix(['+', '-']).unwrap_or(value);
    let valid_chars = trimmed
        .bytes()
        .all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'e' | b'E' | b'+' | b'-'));
    if trimmed.is_empty() || trimmed == "." || !valid_chars {
        return None;
    }
    value.parse::<f64>().ok().map(Number::from)
}

pub(super) fn parse_single_quoted(src: &str, pos: &mut usize) -> Result<String, PackageCodecError> {
    *pos += 1;
    let mut out = String::new();
    while *pos < src.len() {
        if step_single_quoted(src, pos, &mut out)? {
            return Ok(out);
        }
    }
    Err(PackageCodecError(
        "YAML input: unterminated single-quoted scalar, expected closing quote".into(),
    ))
}

fn step_single_quoted(
    src: &str,
    pos: &mut usize,
    out: &mut String,
) -> Result<bool, PackageCodecError> {
    let bytes = src.as_bytes();
    match bytes[*pos] {
        b'\'' if bytes.get(*pos + 1) == Some(&b'\'') => {
            out.push('\'');
            *pos += 2;
        }
        b'\'' => {
            *pos += 1;
            return Ok(true);
        }
        b'\n' => fold_quoted_newline(src, pos, out),
        _ => out.push(next_char(src, pos)?),
    }
    Ok(false)
}

pub(super) fn parse_double_quoted(src: &str, pos: &mut usize) -> Result<String, PackageCodecError> {
    *pos += 1;
    let mut out = String::new();
    while *pos < src.len() {
        if step_double_quoted(src, pos, &mut out)? {
            return Ok(out);
        }
    }
    Err(PackageCodecError(
        "YAML input: unterminated double-quoted scalar, expected closing quote".into(),
    ))
}

fn step_double_quoted(
    src: &str,
    pos: &mut usize,
    out: &mut String,
) -> Result<bool, PackageCodecError> {
    match src.as_bytes()[*pos] {
        b'"' => {
            *pos += 1;
            return Ok(true);
        }
        b'\\' => {
            *pos += 1;
            parse_escape(src, pos, out)?;
        }
        b'\n' => fold_quoted_newline(src, pos, out),
        _ => out.push(next_char(src, pos)?),
    }
    Ok(false)
}

fn fold_quoted_newline(src: &str, pos: &mut usize, out: &mut String) {
    while out.ends_with([' ', '\t']) {
        out.pop();
    }
    let newlines = consume_quoted_line_breaks(src.as_bytes(), pos);
    if newlines <= 1 {
        out.push(' ');
    } else {
        for _ in 1..newlines {
            out.push('\n');
        }
    }
}

fn consume_quoted_line_breaks(bytes: &[u8], pos: &mut usize) -> usize {
    let mut newlines = 0usize;
    while *pos < bytes.len() && bytes[*pos] == b'\n' {
        newlines += 1;
        *pos += 1;
        while *pos < bytes.len() && matches!(bytes[*pos], b' ' | b'\t') {
            *pos += 1;
        }
    }
    newlines
}

fn parse_escape(src: &str, pos: &mut usize, out: &mut String) -> Result<(), PackageCodecError> {
    let bytes = src.as_bytes();
    let Some(&esc) = bytes.get(*pos) else {
        return Err(PackageCodecError(
            "YAML input: trailing backslash in double-quoted scalar, expected escape character"
                .into(),
        ));
    };
    *pos += 1;
    if let Some(ch) = simple_escape_char(esc) {
        out.push(ch);
        return Ok(());
    }
    parse_special_escape(src, pos, esc, out)
}

const SIMPLE_ESCAPES: &[(u8, char)] = &[
    (b'0', '\0'),
    (b'a', '\x07'),
    (b'b', '\x08'),
    (b't', '\t'),
    (b'\t', '\t'),
    (b'n', '\n'),
    (b'v', '\x0b'),
    (b'f', '\x0c'),
    (b'r', '\r'),
    (b'e', '\x1b'),
    (b' ', ' '),
    (b'"', '"'),
    (b'/', '/'),
    (b'\\', '\\'),
    (b'N', '\u{0085}'),
    (b'_', '\u{00a0}'),
    (b'L', '\u{2028}'),
    (b'P', '\u{2029}'),
];

fn simple_escape_char(esc: u8) -> Option<char> {
    SIMPLE_ESCAPES
        .iter()
        .find_map(|&(byte, ch)| (byte == esc).then_some(ch))
}

fn parse_special_escape(
    src: &str,
    pos: &mut usize,
    esc: u8,
    out: &mut String,
) -> Result<(), PackageCodecError> {
    match esc {
        b'\n' => skip_inline_spaces(src.as_bytes(), pos),
        b'x' => out.push(parse_hex_escape(src, pos, 2)?),
        b'u' => out.push(parse_hex_escape(src, pos, 4)?),
        b'U' => out.push(parse_hex_escape(src, pos, 8)?),
        _ => {
            return Err(PackageCodecError(format!(
                "YAML input: unsupported escape sequence \\{}, expected valid YAML escape",
                esc as char
            )));
        }
    }
    Ok(())
}

fn skip_inline_spaces(bytes: &[u8], pos: &mut usize) {
    while *pos < bytes.len() && matches!(bytes[*pos], b' ' | b'\t') {
        *pos += 1;
    }
}

fn parse_hex_escape(src: &str, pos: &mut usize, digits: usize) -> Result<char, PackageCodecError> {
    let end = pos.saturating_add(digits);
    let hex = src.get(*pos..end).ok_or_else(|| {
        PackageCodecError("YAML input: truncated unicode escape, expected hex digits".into())
    })?;
    let code = u32::from_str_radix(hex, 16)
        .map_err(|_| PackageCodecError(format!("YAML input: invalid hex escape {hex:?}")))?;
    let ch = char::from_u32(code).ok_or_else(|| {
        PackageCodecError(format!("YAML input: invalid unicode scalar U+{code:X}"))
    })?;
    *pos = end;
    Ok(ch)
}

fn next_char(src: &str, pos: &mut usize) -> Result<char, PackageCodecError> {
    let ch = src[*pos..]
        .chars()
        .next()
        .ok_or_else(|| PackageCodecError("YAML input: unexpected end of input".into()))?;
    *pos += ch.len_utf8();
    Ok(ch)
}
