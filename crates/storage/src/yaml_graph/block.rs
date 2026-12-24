// SPDX-License-Identifier: GPL-2.0-only
//! Block-style YAML sequence, mapping, and plain scalar parsing.

use super::block_scalar::parse_block_scalar;
use super::parser::{
    NodeProps, Parser, scan_double_quoted, scan_flow_balanced, scan_single_quoted, scan_word,
};
use super::{PackageCodecError, ScalarStyle, YamlNode};

impl Parser<'_> {
    pub(super) fn parse_block_node(
        &mut self,
        indent: usize,
        parent_indent: usize,
        depth: usize,
    ) -> Result<usize, PackageCodecError> {
        self.check_depth(depth)?;
        if self.starts_block_mapping() {
            return self.parse_block_mapping(indent, depth, NodeProps::default());
        }
        if self.is_block_seq_entry() {
            return self.parse_block_sequence(indent, depth, NodeProps::default());
        }
        let props = self.parse_properties()?;
        self.skip_inline_ws();
        self.skip_comment_to_eol();
        if self.peek() == Some(b'\n') {
            self.pos += 1;
            self.skip_blank_and_comment_lines();
            if self.pos < self.bytes().len()
                && !self.at_doc_marker(b"...")
                && !self.at_doc_marker(b"---")
            {
                let next_col = self.col_at(self.pos);
                if next_col > parent_indent
                    || (next_col == parent_indent && self.is_block_seq_entry())
                {
                    return self.parse_block_node_with_props(next_col, parent_indent, depth, props);
                }
            }
            let reserved = self.reserve_anchor(props.anchor)?;
            return self.commit_node(
                reserved,
                YamlNode::Scalar {
                    value: String::new(),
                    style: ScalarStyle::Plain,
                    tag: props.tag,
                },
            );
        }
        self.parse_block_node_with_props(indent, parent_indent, depth, props)
    }

    fn parse_block_node_with_props(
        &mut self,
        indent: usize,
        parent_indent: usize,
        depth: usize,
        props: NodeProps,
    ) -> Result<usize, PackageCodecError> {
        self.check_depth(depth)?;
        let props = match self.try_parse_structured_or_quoted(depth, props)? {
            Ok(id) => return Ok(id),
            Err(props) => props,
        };
        if matches!(self.peek(), Some(b'|' | b'>')) {
            let reserved = self.reserve_anchor(props.anchor)?;
            let value = parse_block_scalar(self.src, &mut self.pos, parent_indent)?;
            return self.commit_node(
                reserved,
                YamlNode::Scalar {
                    value,
                    style: ScalarStyle::Block,
                    tag: props.tag,
                },
            );
        }
        if self.starts_block_mapping() {
            return self.parse_block_mapping(indent, depth, props);
        }
        if self.is_block_seq_entry() {
            return self.parse_block_sequence(indent, depth, props);
        }
        let reserved = self.reserve_anchor(props.anchor)?;
        let value = self.parse_plain_block_scalar(parent_indent);
        self.commit_node(
            reserved,
            YamlNode::Scalar {
                value,
                style: ScalarStyle::Plain,
                tag: props.tag,
            },
        )
    }

    fn parse_block_sequence(
        &mut self,
        indent: usize,
        depth: usize,
        props: NodeProps,
    ) -> Result<usize, PackageCodecError> {
        let reserved = self.reserve_anchor(props.anchor)?;
        let mut items = Vec::new();
        loop {
            self.skip_blank_and_comment_lines();
            if self.pos >= self.bytes().len()
                || self.at_doc_marker(b"...")
                || self.at_doc_marker(b"---")
            {
                break;
            }
            let col = self.col_at(self.pos);
            if col < indent {
                break;
            }
            if col > indent {
                return Err(PackageCodecError(
                    "YAML input: unexpected indentation in block sequence, expected aligned '-'"
                        .into(),
                ));
            }
            if !self.is_block_seq_entry() {
                break;
            }
            self.pos += 1;
            self.skip_inline_ws();
            self.skip_comment_to_eol();
            let item = if matches!(self.peek(), None | Some(b'\n')) {
                if self.peek() == Some(b'\n') {
                    self.pos += 1;
                }
                self.skip_blank_and_comment_lines();
                if self.pos < self.bytes().len()
                    && !self.at_doc_marker(b"...")
                    && !self.at_doc_marker(b"---")
                    && self.col_at(self.pos) > indent
                {
                    let next_col = self.col_at(self.pos);
                    self.parse_block_node(next_col, indent, depth + 1)?
                } else {
                    self.alloc_null()?
                }
            } else {
                let item_col = self.col_at(self.pos);
                self.parse_block_node(item_col, indent, depth + 1)?
            };
            items.push(item);
        }
        self.commit_node(
            reserved,
            YamlNode::Sequence {
                items,
                tag: props.tag,
            },
        )
    }

    fn parse_block_mapping(
        &mut self,
        indent: usize,
        depth: usize,
        props: NodeProps,
    ) -> Result<usize, PackageCodecError> {
        let reserved = self.reserve_anchor(props.anchor)?;
        let mut entries = Vec::new();
        loop {
            self.skip_blank_and_comment_lines();
            if self.pos >= self.bytes().len()
                || self.at_doc_marker(b"...")
                || self.at_doc_marker(b"---")
            {
                break;
            }
            let col = self.col_at(self.pos);
            if col < indent {
                break;
            }
            if col > indent {
                return Err(PackageCodecError(
                    "YAML input: unexpected indentation in block mapping, expected aligned key"
                        .into(),
                ));
            }
            if self.is_explicit_key() {
                entries.push(self.parse_explicit_block_entry(indent, depth)?);
                continue;
            }
            if !self.starts_block_mapping() {
                break;
            }
            let key = self.parse_block_key(depth + 1)?;
            self.skip_inline_ws();
            if !self.is_block_colon_at(self.pos) {
                return Err(PackageCodecError(
                    "YAML input: expected ':' after mapping key".into(),
                ));
            }
            self.pos += 1;
            let value = self.parse_block_mapping_value(indent, depth + 1)?;
            entries.push((key, value));
        }
        self.commit_node(
            reserved,
            YamlNode::Mapping {
                entries,
                tag: props.tag,
            },
        )
    }

    fn parse_explicit_block_entry(
        &mut self,
        indent: usize,
        depth: usize,
    ) -> Result<(usize, usize), PackageCodecError> {
        self.pos += 1;
        self.skip_inline_ws();
        self.skip_comment_to_eol();
        let key = if matches!(self.peek(), None | Some(b'\n')) {
            if self.peek() == Some(b'\n') {
                self.pos += 1;
            }
            self.skip_blank_and_comment_lines();
            if self.pos < self.bytes().len() && self.col_at(self.pos) > indent {
                let next_col = self.col_at(self.pos);
                self.parse_block_node(next_col, indent, depth + 1)?
            } else {
                self.alloc_null()?
            }
        } else {
            let key_col = self.col_at(self.pos);
            self.parse_block_node(key_col, indent, depth + 1)?
        };
        self.skip_blank_and_comment_lines();
        let value = if self.pos < self.bytes().len()
            && self.col_at(self.pos) == indent
            && self.is_block_colon_at(self.pos)
        {
            self.pos += 1;
            self.parse_block_mapping_value(indent, depth + 1)?
        } else {
            self.alloc_null()?
        };
        Ok((key, value))
    }

    fn parse_block_mapping_value(
        &mut self,
        key_indent: usize,
        depth: usize,
    ) -> Result<usize, PackageCodecError> {
        self.skip_inline_ws();
        self.skip_comment_to_eol();
        if matches!(self.peek(), None | Some(b'\n')) {
            if self.peek() == Some(b'\n') {
                self.pos += 1;
            }
            self.skip_blank_and_comment_lines();
            if self.pos < self.bytes().len()
                && !self.at_doc_marker(b"...")
                && !self.at_doc_marker(b"---")
            {
                let next_col = self.col_at(self.pos);
                if next_col > key_indent || (next_col == key_indent && self.is_block_seq_entry()) {
                    return self.parse_block_node(next_col, key_indent, depth);
                }
            }
            return self.alloc_null();
        }
        let val_col = self.col_at(self.pos);
        self.parse_block_node(val_col, key_indent, depth)
    }

    fn parse_block_key(&mut self, depth: usize) -> Result<usize, PackageCodecError> {
        self.check_depth(depth)?;
        let props = self.parse_properties()?;
        let props = match self.try_parse_structured_or_quoted(depth, props)? {
            Ok(id) => return Ok(id),
            Err(props) => props,
        };
        let reserved = self.reserve_anchor(props.anchor)?;
        let start = self.pos;
        while self.pos < self.bytes().len() {
            if self.bytes()[self.pos] == b'\n' || self.is_block_colon_at(self.pos) {
                break;
            }
            if self.bytes()[self.pos] == b'#'
                && self.pos > start
                && matches!(self.bytes()[self.pos - 1], b' ' | b'\t')
            {
                break;
            }
            self.pos += 1;
        }
        let value = self.src[start..self.pos]
            .trim_end_matches([' ', '\t'])
            .to_owned();
        self.commit_node(
            reserved,
            YamlNode::Scalar {
                value,
                style: ScalarStyle::Plain,
                tag: props.tag,
            },
        )
    }

    fn parse_plain_block_scalar(&mut self, parent_indent: usize) -> String {
        let mut out = String::new();
        let mut first = true;
        loop {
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
            let chunk = self.src[line_start..end].trim_end_matches([' ', '\t']);
            if !first && !chunk.is_empty() {
                out.push(' ');
            }
            out.push_str(chunk);
            self.pos = end;
            self.skip_comment_to_eol();
            if self.peek() != Some(b'\n') {
                break;
            }
            let mut probe = self.pos + 1;
            let mut blank_lines = 0usize;
            while probe < self.bytes().len() {
                let mut spaces = 0usize;
                while self.bytes().get(probe) == Some(&b' ') {
                    spaces += 1;
                    probe += 1;
                }
                if self.bytes().get(probe) == Some(&b'\n') {
                    blank_lines += 1;
                    probe += 1;
                    continue;
                }
                if self.bytes().get(probe) == Some(&b'#') || probe >= self.bytes().len() {
                    return out;
                }
                if spaces <= parent_indent {
                    return out;
                }
                let saved = self.pos;
                self.pos = probe;
                let starts_struct = self.is_block_seq_entry()
                    || self.at_doc_marker(b"---")
                    || self.at_doc_marker(b"...")
                    || self.starts_block_mapping();
                self.pos = saved;
                if starts_struct {
                    return out;
                }
                for _ in 0..blank_lines {
                    out.push('\n');
                }
                self.pos = probe;
                first = blank_lines > 0;
                break;
            }
            if probe >= self.bytes().len() {
                break;
            }
        }
        out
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
        let next = match bytes[i] {
            b'\'' => scan_single_quoted(bytes, i),
            b'"' => scan_double_quoted(bytes, i),
            b'*' => scan_word(bytes, i + 1),
            b'[' | b'{' => scan_flow_balanced(bytes, i),
            _ => return self.scan_plain_key_colon(i),
        };
        let Some(mut idx) = next else {
            return false;
        };
        while idx < bytes.len() && matches!(bytes[idx], b' ' | b'\t') {
            idx += 1;
        }
        self.is_block_colon_at(idx)
    }

    fn skip_inline_props_scan(&self, mut i: usize) -> usize {
        let bytes = self.bytes();
        while i < bytes.len() && matches!(bytes[i], b'&' | b'!') {
            if bytes[i..].starts_with(b"!<") {
                i += 2;
                while i < bytes.len() && bytes[i] != b'>' && bytes[i] != b'\n' {
                    i += 1;
                }
                if i < bytes.len() && bytes[i] == b'>' {
                    i += 1;
                }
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
