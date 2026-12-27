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
    let folded = src.as_bytes().get(*pos) == Some(&b'>');
    *pos += 1;
    let (chomp, explicit_indent) = parse_block_header(src, pos)?;
    let mut raw_lines = Vec::new();
    let mut detected_indent = explicit_indent.map(|d| parent_indent + d);
    while let Some(line) = read_block_line(src, pos, parent_indent, &mut detected_indent) {
        raw_lines.push(line);
    }
    Ok(assemble_block_scalar(&raw_lines, folded, chomp))
}

fn read_block_line<'a>(
    src: &'a str,
    pos: &mut usize,
    parent_indent: usize,
    detected_indent: &mut Option<usize>,
) -> Option<Option<(usize, &'a str)>> {
    let bytes = src.as_bytes();
    let line_start = (*pos < bytes.len()).then_some(*pos)?;
    let spaces = count_leading_spaces(bytes, pos);
    if *pos == bytes.len() || bytes[*pos] == b'\n' {
        consume_newline(bytes, pos);
        return Some(None);
    }
    let Some(min) = check_block_indent(spaces, parent_indent, detected_indent) else {
        *pos = line_start;
        return None;
    };
    let line = read_indented_content(src, pos, line_start + min, spaces - min);
    Some(Some(line))
}

fn check_block_indent(
    spaces: usize,
    parent_indent: usize,
    detected_indent: &mut Option<usize>,
) -> Option<usize> {
    resolve_block_indent(spaces, parent_indent, detected_indent).filter(|&min| spaces >= min)
}

fn count_leading_spaces(bytes: &[u8], pos: &mut usize) -> usize {
    let start = *pos;
    while bytes.get(*pos) == Some(&b' ') {
        *pos += 1;
    }
    *pos - start
}

fn consume_newline(bytes: &[u8], pos: &mut usize) {
    if bytes.get(*pos) == Some(&b'\n') {
        *pos += 1;
    }
}

fn resolve_block_indent(
    spaces: usize,
    parent_indent: usize,
    detected_indent: &mut Option<usize>,
) -> Option<usize> {
    if let Some(indent) = *detected_indent {
        return Some(indent);
    }
    if spaces <= parent_indent && parent_indent > 0 {
        return None;
    }
    *detected_indent = Some(spaces);
    Some(spaces)
}

fn read_indented_content<'a>(
    src: &'a str,
    pos: &mut usize,
    content_start: usize,
    extra_indent: usize,
) -> (usize, &'a str) {
    let bytes = src.as_bytes();
    while *pos < bytes.len() && bytes[*pos] != b'\n' {
        *pos += 1;
    }
    let content_end = *pos;
    consume_newline(bytes, pos);
    (extra_indent, &src[content_start..content_end])
}

fn parse_block_header(
    src: &str,
    pos: &mut usize,
) -> Result<(Chomp, Option<usize>), PackageCodecError> {
    let bytes = src.as_bytes();
    let (chomp, indent) = parse_header_indicators(bytes, pos);
    skip_header_ws_and_comment(bytes, pos);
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

fn parse_header_indicators(bytes: &[u8], pos: &mut usize) -> (Chomp, Option<usize>) {
    let mut chomp = Chomp::Clip;
    let mut indent = None;
    for _ in 0..2 {
        match bytes.get(*pos) {
            Some(b'-') => chomp = Chomp::Strip,
            Some(b'+') => chomp = Chomp::Keep,
            Some(b'1'..=b'9') => indent = Some((bytes[*pos] - b'0') as usize),
            _ => break,
        }
        *pos += 1;
    }
    (chomp, indent)
}

fn skip_header_ws_and_comment(bytes: &[u8], pos: &mut usize) {
    while *pos < bytes.len() && matches!(bytes[*pos], b' ' | b'\t') {
        *pos += 1;
    }
    if bytes.get(*pos) == Some(&b'#') {
        while *pos < bytes.len() && bytes[*pos] != b'\n' {
            *pos += 1;
        }
    }
}

struct FoldState {
    prev_normal: bool,
    pending_blanks: usize,
}

fn assemble_block_scalar(lines: &[Option<(usize, &str)>], folded: bool, chomp: Chomp) -> String {
    let Some(last_idx) = lines.iter().rposition(Option::is_some) else {
        return match chomp {
            Chomp::Keep => "\n".repeat(lines.len()),
            Chomp::Clip | Chomp::Strip => String::new(),
        };
    };
    let mut out = String::new();
    let mut fold = FoldState {
        prev_normal: false,
        pending_blanks: 0,
    };
    for (idx, line) in lines.iter().enumerate().take(last_idx + 1) {
        append_block_line(&mut out, &mut fold, folded, idx, *line);
    }
    append_chomp(&mut out, chomp, lines.len() - last_idx - 1);
    out
}

fn append_block_line(
    out: &mut String,
    fold: &mut FoldState,
    folded: bool,
    idx: usize,
    line: Option<(usize, &str)>,
) {
    match (line, folded) {
        (None, false) => out.push('\n'),
        (None, true) => fold.pending_blanks += 1,
        (Some((_, text)), false) => {
            if idx > 0 {
                out.push('\n');
            }
            out.push_str(text);
        }
        (Some((extra, text)), true) => append_folded_line(out, fold, idx, extra > 0, text),
    }
}

fn append_folded_line(
    out: &mut String,
    fold: &mut FoldState,
    idx: usize,
    more_indented: bool,
    text: &str,
) {
    if fold.pending_blanks > 0 {
        flush_folded_blanks(out, fold, more_indented);
    } else if idx > 0 {
        let sep = if fold.prev_normal && !more_indented {
            ' '
        } else {
            '\n'
        };
        out.push(sep);
    }
    out.push_str(text);
    fold.prev_normal = !more_indented;
}

fn flush_folded_blanks(out: &mut String, fold: &mut FoldState, more_indented: bool) {
    out.extend(std::iter::repeat_n('\n', fold.pending_blanks));
    if !fold.prev_normal || more_indented {
        out.push('\n');
    }
    fold.pending_blanks = 0;
}

fn append_chomp(out: &mut String, chomp: Chomp, trailing_blanks: usize) {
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
}
