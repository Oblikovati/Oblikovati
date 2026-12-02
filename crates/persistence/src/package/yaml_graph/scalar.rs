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
    if tag == "!!str" || tag == TAG_STR {
        return Ok(Value::String(value.to_owned()));
    }
    if tag == "!!null" || tag == TAG_NULL {
        if value.is_empty() || parse_null(value) {
            return Ok(Value::Null);
        }
        return Err(PackageCodecError(format!(
            "YAML !!null scalar {value:?}: expected null"
        )));
    }
    if tag == "!!bool" || tag == TAG_BOOL {
        return parse_bool(value).map(Value::Bool).ok_or_else(|| {
            PackageCodecError(format!("YAML !!bool scalar {value:?}: expected bool"))
        });
    }
    if tag == "!!int" || tag == TAG_INT {
        return parse_int(value).map(Value::Number).ok_or_else(|| {
            PackageCodecError(format!("YAML !!int scalar {value:?}: expected int"))
        });
    }
    if tag == "!!float" || tag == TAG_FLOAT {
        return parse_float(value).map(Value::Number).ok_or_else(|| {
            PackageCodecError(format!("YAML !!float scalar {value:?}: expected float"))
        });
    }
    if is_merge_tag(tag) {
        return Ok(Value::String(value.to_owned()));
    }
    let inner = if style == ScalarStyle::Plain {
        plain_scalar_to_value(value)
    } else {
        Value::String(value.to_owned())
    };
    Ok(Value::Tagged(Box::new(TaggedValue {
        tag: Tag::new(tag),
        value: inner,
    })))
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
    if let Some(hex) = value
        .strip_prefix("0x")
        .or_else(|| value.strip_prefix("+0x"))
    {
        return u64::from_str_radix(hex, 16).ok().map(Number::from);
    }
    if let Some(hex) = value.strip_prefix("-0x") {
        let mag = i64::from_str_radix(hex, 16).ok()?;
        return mag.checked_neg().map(Number::from);
    }
    if let Some(oct) = value
        .strip_prefix("0o")
        .or_else(|| value.strip_prefix("+0o"))
    {
        return u64::from_str_radix(oct, 8).ok().map(Number::from);
    }
    if let Some(oct) = value.strip_prefix("-0o") {
        let mag = i64::from_str_radix(oct, 8).ok()?;
        return mag.checked_neg().map(Number::from);
    }
    let digits = value.strip_prefix('+').unwrap_or(value);
    if digits.starts_with('-') {
        digits.parse::<i64>().ok().map(Number::from)
    } else if digits.bytes().all(|b| b.is_ascii_digit()) {
        if let Ok(v) = digits.parse::<u64>() {
            Some(Number::from(v))
        } else {
            digits.parse::<i64>().ok().map(Number::from)
        }
    } else {
        None
    }
}

fn parse_float(value: &str) -> Option<Number> {
    match value {
        ".inf" | "+.inf" | ".Inf" | "+.Inf" | ".INF" | "+.INF" => Some(Number::from(f64::INFINITY)),
        "-.inf" | "-.Inf" | "-.INF" => Some(Number::from(f64::NEG_INFINITY)),
        ".nan" | ".NaN" | ".NAN" => Some(Number::from(f64::NAN)),
        _ => {
            if !value.contains(['.', 'e', 'E']) {
                return None;
            }
            let trimmed = value.strip_prefix(['+', '-']).unwrap_or(value);
            if trimmed.is_empty() || trimmed == "." {
                return None;
            }
            if !trimmed
                .bytes()
                .all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'e' | b'E' | b'+' | b'-'))
            {
                return None;
            }
            value.parse::<f64>().ok().map(Number::from)
        }
    }
}

pub(super) fn parse_single_quoted(src: &str, pos: &mut usize) -> Result<String, PackageCodecError> {
    *pos += 1;
    let mut out = String::new();
    let bytes = src.as_bytes();
    while *pos < bytes.len() {
        match bytes[*pos] {
            b'\'' => {
                if bytes.get(*pos + 1) == Some(&b'\'') {
                    out.push('\'');
                    *pos += 2;
                } else {
                    *pos += 1;
                    return Ok(out);
                }
            }
            b'\n' => fold_quoted_newline(src, pos, &mut out),
            _ => out.push(next_char(src, pos)?),
        }
    }
    Err(PackageCodecError(
        "YAML input: unterminated single-quoted scalar, expected closing quote".into(),
    ))
}

pub(super) fn parse_double_quoted(src: &str, pos: &mut usize) -> Result<String, PackageCodecError> {
    *pos += 1;
    let mut out = String::new();
    let bytes = src.as_bytes();
    while *pos < bytes.len() {
        match bytes[*pos] {
            b'"' => {
                *pos += 1;
                return Ok(out);
            }
            b'\\' => {
                *pos += 1;
                parse_escape(src, pos, &mut out)?;
            }
            b'\n' => fold_quoted_newline(src, pos, &mut out),
            _ => out.push(next_char(src, pos)?),
        }
    }
    Err(PackageCodecError(
        "YAML input: unterminated double-quoted scalar, expected closing quote".into(),
    ))
}

fn fold_quoted_newline(src: &str, pos: &mut usize, out: &mut String) {
    while out.ends_with([' ', '\t']) {
        out.pop();
    }
    let bytes = src.as_bytes();
    let mut newlines = 0usize;
    while *pos < bytes.len() && bytes[*pos] == b'\n' {
        newlines += 1;
        *pos += 1;
        while *pos < bytes.len() && matches!(bytes[*pos], b' ' | b'\t') {
            *pos += 1;
        }
    }
    if newlines <= 1 {
        out.push(' ');
    } else {
        for _ in 1..newlines {
            out.push('\n');
        }
    }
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
    match esc {
        b'0' => out.push('\0'),
        b'a' => out.push('\x07'),
        b'b' => out.push('\x08'),
        b't' | b'\t' => out.push('\t'),
        b'n' => out.push('\n'),
        b'v' => out.push('\x0b'),
        b'f' => out.push('\x0c'),
        b'r' => out.push('\r'),
        b'e' => out.push('\x1b'),
        b' ' => out.push(' '),
        b'"' => out.push('"'),
        b'/' => out.push('/'),
        b'\\' => out.push('\\'),
        b'N' => out.push('\u{0085}'),
        b'_' => out.push('\u{00a0}'),
        b'L' => out.push('\u{2028}'),
        b'P' => out.push('\u{2029}'),
        b'\n' => {
            while *pos < bytes.len() && matches!(bytes[*pos], b' ' | b'\t') {
                *pos += 1;
            }
        }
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
