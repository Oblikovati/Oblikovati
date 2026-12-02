// SPDX-License-Identifier: GPL-2.0-only
//! YAML block scalar (`|` and `>`) parsing, chomping, and folding.

use super::PackageCodecError;

#[derive(Clone, Copy)]
enum Chomp {
    Clip,
    Strip,
    Keep,
}

pub(super) fn parse_block_scalar(
    src: &str,
    pos: &mut usize,
    parent_indent: usize,
) -> Result<String, PackageCodecError> {
    let bytes = src.as_bytes();
    let folded = bytes.get(*pos) == Some(&b'>');
    *pos += 1;
    let (chomp, explicit_indent) = parse_block_header(src, pos)?;
    let mut raw_lines: Vec<Option<(usize, &str)>> = Vec::new();
    let mut detected_indent: Option<usize> = explicit_indent.map(|d| parent_indent + d);

    while *pos < bytes.len() {
        let line_start = *pos;
        let mut spaces = 0usize;
        while bytes.get(*pos) == Some(&b' ') {
            spaces += 1;
            *pos += 1;
        }
        if *pos == bytes.len() || bytes[*pos] == b'\n' {
            if bytes.get(*pos) == Some(&b'\n') {
                *pos += 1;
            }
            raw_lines.push(None);
            continue;
        }
        let min_indent = match detected_indent {
            Some(indent) => indent,
            None => {
                if spaces <= parent_indent && parent_indent > 0 {
                    *pos = line_start;
                    break;
                }
                detected_indent = Some(spaces);
                spaces
            }
        };
        if spaces < min_indent {
            *pos = line_start;
            break;
        }
        let content_start = line_start + min_indent;
        while *pos < bytes.len() && bytes[*pos] != b'\n' {
            *pos += 1;
        }
        let content_end = *pos;
        if bytes.get(*pos) == Some(&b'\n') {
            *pos += 1;
        }
        raw_lines.push(Some((
            spaces - min_indent,
            &src[content_start..content_end],
        )));
    }
    Ok(assemble_block_scalar(&raw_lines, folded, chomp))
}

fn parse_block_header(
    src: &str,
    pos: &mut usize,
) -> Result<(Chomp, Option<usize>), PackageCodecError> {
    let bytes = src.as_bytes();
    let mut chomp = Chomp::Clip;
    let mut indent = None;
    for _ in 0..2 {
        match bytes.get(*pos) {
            Some(b'-') => {
                chomp = Chomp::Strip;
                *pos += 1;
            }
            Some(b'+') => {
                chomp = Chomp::Keep;
                *pos += 1;
            }
            Some(b'1'..=b'9') => {
                indent = Some((bytes[*pos] - b'0') as usize);
                *pos += 1;
            }
            _ => break,
        }
    }
    while *pos < bytes.len() && matches!(bytes[*pos], b' ' | b'\t') {
        *pos += 1;
    }
    if bytes.get(*pos) == Some(&b'#') {
        while *pos < bytes.len() && bytes[*pos] != b'\n' {
            *pos += 1;
        }
    }
    if *pos < bytes.len() {
        if bytes[*pos] != b'\n' {
            return Err(PackageCodecError(
                "YAML input: unexpected characters in block scalar header, expected newline".into(),
            ));
        }
        *pos += 1;
    }
    Ok((chomp, indent))
}

fn assemble_block_scalar(lines: &[Option<(usize, &str)>], folded: bool, chomp: Chomp) -> String {
    let last_content = lines.iter().rposition(Option::is_some);
    let Some(last_idx) = last_content else {
        return match chomp {
            Chomp::Keep => "\n".repeat(lines.len()),
            Chomp::Clip | Chomp::Strip => String::new(),
        };
    };
    let mut out = String::new();
    let mut prev_normal = false;
    let mut pending_blanks = 0usize;
    for (idx, line) in lines.iter().enumerate().take(last_idx + 1) {
        match line {
            None => {
                if !folded {
                    out.push('\n');
                } else {
                    pending_blanks += 1;
                }
            }
            Some((extra_indent, text)) => {
                if !folded {
                    if idx > 0 {
                        out.push('\n');
                    }
                    out.push_str(text);
                } else {
                    let is_more_indented = *extra_indent > 0;
                    if pending_blanks > 0 {
                        for _ in 0..pending_blanks {
                            out.push('\n');
                        }
                        if !prev_normal || is_more_indented {
                            out.push('\n');
                        }
                        pending_blanks = 0;
                    } else if idx > 0 {
                        if prev_normal && !is_more_indented {
                            out.push(' ');
                        } else {
                            out.push('\n');
                        }
                    }
                    out.push_str(text);
                    prev_normal = !is_more_indented;
                }
            }
        }
    }
    let trailing_blanks = lines.len() - last_idx - 1;
    match chomp {
        Chomp::Strip => {}
        Chomp::Clip => out.push('\n'),
        Chomp::Keep => {
            out.push('\n');
            for _ in 0..trailing_blanks {
                out.push('\n');
            }
        }
    }
    out
}
