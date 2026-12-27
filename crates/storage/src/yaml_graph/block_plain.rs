// SPDX-License-Identifier: GPL-2.0-only
//! Block-style YAML plain scalars, block keys, and mapping lookahead scanners.

use super::parser::Parser;
use super::{PackageCodecError, ScalarStyle, YamlNode};

impl Parser<'_> {
    pub(super) fn parse_block_key(&mut self, depth: usize) -> Result<usize, PackageCodecError> {
        self.check_depth(depth)?;
        let props = self.parse_properties()?;
        let props = match self.try_parse_structured_or_quoted(depth, props)? {
            Ok(id) => return Ok(id),
            Err(props) => props,
        };
        let reserved = self.reserve_anchor(props.anchor)?;
        let value = self.read_plain_block_key();
        let node = YamlNode::Scalar {
            value,
            style: ScalarStyle::Plain,
            tag: props.tag,
        };
        self.commit_node(reserved, node)
    }

    fn read_plain_block_key(&mut self) -> String {
        let start = self.pos;
        while self.pos < self.bytes().len() {
            let b = self.bytes()[self.pos];
            if b == b'\n' || self.is_block_colon_at(self.pos) {
                break;
            }
            if b == b'#' && self.pos > start && matches!(self.bytes()[self.pos - 1], b' ' | b'\t') {
                break;
            }
            self.pos += 1;
        }
        self.src[start..self.pos]
            .trim_end_matches([' ', '\t'])
            .to_owned()
    }

    pub(super) fn parse_plain_block_scalar(&mut self, parent_indent: usize) -> String {
        let mut out = String::new();
        let mut first = true;
        loop {
            let chunk = self.read_plain_line_chunk();
            if !first && !chunk.is_empty() {
                out.push(' ');
            }
            out.push_str(chunk);
            self.skip_comment_to_eol();
            let Some((probe, blank_lines)) = self.probe_plain_continuation(parent_indent) else {
                return out;
            };
            out.extend(std::iter::repeat_n('\n', blank_lines));
            self.pos = probe;
            first = blank_lines > 0;
        }
    }

    fn read_plain_line_chunk(&mut self) -> &str {
        let line_start = self.pos;
        let mut end = self.pos;
        while end < self.bytes().len() && self.bytes()[end] != b'\n' {
            if self.bytes()[end] == b'#'
                && end > line_start
                && matches!(self.bytes()[end - 1], b' ' | b'\t')
            {
                break;
            }
            end += 1;
        }
        self.pos = end;
        self.src[line_start..end].trim_end_matches([' ', '\t'])
    }

    fn probe_plain_continuation(&mut self, parent_indent: usize) -> Option<(usize, usize)> {
        if self.peek() != Some(b'\n') {
            return None;
        }
        let mut probe = self.pos + 1;
        let mut blank_lines = 0usize;
        while probe < self.bytes().len() {
            let spaces = count_spaces_at(self.bytes(), &mut probe);
            if self.bytes().get(probe) == Some(&b'\n') {
                blank_lines += 1;
                probe += 1;
                continue;
            }
            if !self.is_plain_continuation_at(probe, spaces, parent_indent) {
                return None;
            }
            return Some((probe, blank_lines));
        }
        None
    }

    fn is_plain_continuation_at(
        &mut self,
        probe: usize,
        spaces: usize,
        parent_indent: usize,
    ) -> bool {
        if probe >= self.bytes().len()
            || self.bytes().get(probe) == Some(&b'#')
            || spaces <= parent_indent
        {
            return false;
        }
        let saved = self.pos;
        self.pos = probe;
        let starts_struct = self.starts_block_structure();
        self.pos = saved;
        !starts_struct
    }

    fn starts_block_structure(&self) -> bool {
        self.is_block_seq_entry()
            || self.at_doc_marker(b"---")
            || self.at_doc_marker(b"...")
            || self.starts_block_mapping()
    }

    pub(super) fn starts_block_mapping(&self) -> bool {
        if self.is_explicit_key() {
            return true;
        }
        if self.is_block_seq_entry() || matches!(self.peek(), Some(b'|' | b'>')) {
            return false;
        }
        let bytes = self.bytes();
        let i = self.skip_inline_props_scan(self.pos);
        if i >= bytes.len() || bytes[i] == b'\n' {
            return false;
        }
        match scan_key_token_end(bytes, i) {
            Some(end) => self.has_block_colon_after_ws(end),
            None => self.scan_plain_key_colon(i),
        }
    }

    fn has_block_colon_after_ws(&self, mut idx: usize) -> bool {
        let bytes = self.bytes();
        while idx < bytes.len() && matches!(bytes[idx], b' ' | b'\t') {
            idx += 1;
        }
        self.is_block_colon_at(idx)
    }

    fn skip_inline_props_scan(&self, mut i: usize) -> usize {
        let bytes = self.bytes();
        while i < bytes.len() && matches!(bytes[i], b'&' | b'!') {
            if bytes[i..].starts_with(b"!<") {
                i = skip_verbatim_tag_scan(bytes, i + 2);
            } else {
                i = scan_word(bytes, i).unwrap_or(bytes.len());
            }
            while i < bytes.len() && matches!(bytes[i], b' ' | b'\t') {
                i += 1;
            }
        }
        i
    }

    fn scan_plain_key_colon(&self, start: usize) -> bool {
        // A saved scan is one line of many megabytes, thus the search uses the fast text functions.
        let rest = self.src.get(start..).unwrap_or_default();
        let line = &rest[..rest.find('\n').unwrap_or(rest.len())];
        let mut colons = line.match_indices(':').map(|(place, _)| place);
        let Some(colon) = colons.find(|place| self.is_block_colon_at(start + place)) else {
            return false;
        };
        let key = &line[..colon];
        let mut hashes = key.match_indices('#').map(|(place, _)| &key[..place]);
        !hashes.any(|before| before.ends_with([' ', '\t']))
    }
}

fn count_spaces_at(bytes: &[u8], probe: &mut usize) -> usize {
    let start = *probe;
    while bytes.get(*probe) == Some(&b' ') {
        *probe += 1;
    }
    *probe - start
}

fn scan_key_token_end(bytes: &[u8], i: usize) -> Option<usize> {
    match bytes[i] {
        b'\'' => scan_single_quoted(bytes, i),
        b'"' => scan_double_quoted(bytes, i),
        b'*' => scan_word(bytes, i + 1),
        b'[' | b'{' => scan_flow_balanced(bytes, i),
        _ => None,
    }
}

fn skip_verbatim_tag_scan(bytes: &[u8], mut i: usize) -> usize {
    while i < bytes.len() && bytes[i] != b'>' && bytes[i] != b'\n' {
        i += 1;
    }
    if i < bytes.len() && bytes[i] == b'>' {
        i += 1;
    }
    i
}

fn scan_word(bytes: &[u8], mut i: usize) -> Option<usize> {
    while i < bytes.len()
        && !matches!(
            bytes[i],
            b' ' | b'\t' | b'\n' | b',' | b'[' | b']' | b'{' | b'}' | b':'
        )
    {
        i += 1;
    }
    Some(i)
}

fn scan_single_quoted(bytes: &[u8], mut i: usize) -> Option<usize> {
    i += 1;
    while i < bytes.len() {
        if bytes[i] == b'\'' {
            if bytes.get(i + 1) == Some(&b'\'') {
                i += 2;
            } else {
                return Some(i + 1);
            }
        } else if bytes[i] == b'\n' {
            return None;
        } else {
            i += 1;
        }
    }
    None
}

fn scan_double_quoted(bytes: &[u8], mut i: usize) -> Option<usize> {
    i += 1;
    while i < bytes.len() {
        if bytes[i] == b'\\' {
            i = (i + 2).min(bytes.len());
        } else if bytes[i] == b'"' {
            return Some(i + 1);
        } else if bytes[i] == b'\n' {
            return None;
        } else {
            i += 1;
        }
    }
    None
}

fn scan_flow_balanced(bytes: &[u8], mut i: usize) -> Option<usize> {
    let mut depth = 0usize;
    while i < bytes.len() && bytes[i] != b'\n' {
        match bytes[i] {
            b'[' | b'{' => depth += 1,
            b']' | b'}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Some(i + 1);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}
