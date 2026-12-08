// SPDX-License-Identifier: GPL-2.0-only
//! Core YAML parser state, document framing, properties, and lookahead helpers.

use super::scalar::{parse_double_quoted, parse_single_quoted};
use super::{PackageCodecError, ScalarStyle, YamlGraph, YamlLimits, YamlNode};
use std::collections::BTreeMap;

pub(super) fn parse_document(
    src: &str,
    limits: YamlLimits,
) -> Result<YamlGraph, PackageCodecError> {
    let mut parser = Parser {
        src,
        pos: 0,
        limits,
        nodes: Vec::new(),
        anchors: Vec::new(),
        anchor_map: BTreeMap::new(),
    };
    parser.parse_root()
}

pub(super) struct Parser<'a> {
    pub(super) src: &'a str,
    pub(super) pos: usize,
    limits: YamlLimits,
    nodes: Vec<YamlNode>,
    anchors: Vec<usize>,
    anchor_map: BTreeMap<String, usize>,
}

#[derive(Default)]
pub(super) struct NodeProps {
    pub(super) anchor: Option<String>,
    pub(super) tag: Option<String>,
}

impl<'a> Parser<'a> {
    pub(super) fn bytes(&self) -> &'a [u8] {
        self.src.as_bytes()
    }

    pub(super) fn peek(&self) -> Option<u8> {
        self.bytes().get(self.pos).copied()
    }

    pub(super) fn alloc_node(&mut self, node: YamlNode) -> Result<usize, PackageCodecError> {
        if self.nodes.len() >= self.limits.max_nodes {
            return Err(PackageCodecError(format!(
                "YAML input: node count exceeds limit of {}",
                self.limits.max_nodes
            )));
        }
        let id = self.nodes.len();
        self.nodes.push(node);
        Ok(id)
    }

    pub(super) fn alloc_null(&mut self) -> Result<usize, PackageCodecError> {
        self.alloc_node(YamlNode::Scalar {
            value: String::new(),
            style: ScalarStyle::Plain,
            tag: None,
        })
    }

    pub(super) fn reserve_anchor(
        &mut self,
        anchor: Option<String>,
    ) -> Result<Option<usize>, PackageCodecError> {
        let Some(name) = anchor else {
            return Ok(None);
        };
        let slot = self.alloc_null()?;
        let anchor_id = self.anchors.len();
        self.anchors.push(slot);
        self.anchor_map.insert(name, anchor_id);
        Ok(Some(slot))
    }

    pub(super) fn commit_node(
        &mut self,
        reserved: Option<usize>,
        node: YamlNode,
    ) -> Result<usize, PackageCodecError> {
        if let Some(slot) = reserved {
            self.nodes[slot] = node;
            Ok(slot)
        } else {
            self.alloc_node(node)
        }
    }

    pub(super) fn check_depth(&self, depth: usize) -> Result<(), PackageCodecError> {
        if depth > self.limits.max_depth {
            return Err(PackageCodecError(format!(
                "YAML input: nesting depth exceeds limit of {}",
                self.limits.max_depth
            )));
        }
        Ok(())
    }

    pub(super) fn col_at(&self, pos: usize) -> usize {
        let before = &self.bytes()[..pos];
        match before.iter().rposition(|&b| b == b'\n') {
            Some(nl) => pos - nl - 1,
            None => pos,
        }
    }

    pub(super) fn skip_inline_ws(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t')) {
            self.pos += 1;
        }
    }

    pub(super) fn skip_comment_to_eol(&mut self) {
        if self.peek() == Some(b'#') {
            while let Some(b) = self.peek() {
                if b == b'\n' {
                    break;
                }
                self.pos += 1;
            }
        }
    }

    pub(super) fn skip_blank_and_comment_lines(&mut self) {
        loop {
            while matches!(self.peek(), Some(b' ' | b'\t')) {
                self.pos += 1;
            }
            match self.peek() {
                Some(b'#') => {
                    self.skip_comment_to_eol();
                    if self.peek() == Some(b'\n') {
                        self.pos += 1;
                    }
                }
                Some(b'\n') => self.pos += 1,
                _ => return,
            }
        }
    }

    pub(super) fn skip_flow_ws(&mut self) {
        loop {
            match self.peek() {
                Some(b' ' | b'\t' | b'\n') => self.pos += 1,
                Some(b'#') => self.skip_comment_to_eol(),
                _ => break,
            }
        }
    }

    pub(super) fn at_doc_marker(&self, marker: &[u8; 3]) -> bool {
        if self.col_at(self.pos) != 0 {
            return false;
        }
        let rest = &self.bytes()[self.pos..];
        rest.starts_with(marker) && matches!(rest.get(3), None | Some(b' ' | b'\t' | b'\n'))
    }

    pub(super) fn is_block_seq_entry(&self) -> bool {
        let rest = &self.bytes()[self.pos..];
        rest.first() == Some(&b'-') && matches!(rest.get(1), None | Some(b' ' | b'\t' | b'\n'))
    }

    pub(super) fn is_explicit_key(&self) -> bool {
        let rest = &self.bytes()[self.pos..];
        rest.first() == Some(&b'?') && matches!(rest.get(1), None | Some(b' ' | b'\t' | b'\n'))
    }

    pub(super) fn is_block_colon_at(&self, idx: usize) -> bool {
        let bytes = self.bytes();
        bytes.get(idx) == Some(&b':')
            && matches!(bytes.get(idx + 1), None | Some(b' ' | b'\t' | b'\n'))
    }

    pub(super) fn is_flow_colon_at(&self, idx: usize) -> bool {
        let bytes = self.bytes();
        bytes.get(idx) == Some(&b':')
            && matches!(
                bytes.get(idx + 1),
                None | Some(b' ' | b'\t' | b'\n' | b',' | b']' | b'}')
            )
    }

    fn parse_root(&mut self) -> Result<YamlGraph, PackageCodecError> {
        self.skip_blank_and_comment_lines();
        while self.col_at(self.pos) == 0 && self.peek() == Some(b'%') {
            while let Some(b) = self.peek() {
                self.pos += 1;
                if b == b'\n' {
                    break;
                }
            }
            self.skip_blank_and_comment_lines();
        }
        if self.at_doc_marker(b"---") {
            self.pos += 3;
            self.skip_inline_ws();
            self.skip_comment_to_eol();
            if self.peek() == Some(b'\n') {
                self.pos += 1;
            }
            self.skip_blank_and_comment_lines();
        }
        let root = if self.pos >= self.bytes().len() || self.at_doc_marker(b"...") {
            self.alloc_null()?
        } else {
            let indent = self.col_at(self.pos);
            self.parse_block_node(indent, 0, 0)?
        };
        self.skip_blank_and_comment_lines();
        if self.at_doc_marker(b"...") {
            self.pos += 3;
            self.skip_inline_ws();
            self.skip_comment_to_eol();
            if self.peek() == Some(b'\n') {
                self.pos += 1;
            }
            self.skip_blank_and_comment_lines();
        }
        if self.pos < self.bytes().len() {
            return Err(PackageCodecError(
                "YAML input: expected a single valid document without trailing content".into(),
            ));
        }
        Ok(YamlGraph {
            nodes: std::mem::take(&mut self.nodes),
            anchors: std::mem::take(&mut self.anchors),
            root,
        })
    }

    pub(super) fn parse_properties(&mut self) -> Result<NodeProps, PackageCodecError> {
        let mut props = NodeProps::default();
        loop {
            match self.peek() {
                Some(b'&') => {
                    if props.anchor.is_some() {
                        return Err(PackageCodecError(
                            "YAML input: duplicate anchor on node, expected at most one".into(),
                        ));
                    }
                    self.pos += 1;
                    props.anchor = Some(self.parse_anchor_name()?);
                    self.skip_inline_ws();
                }
                Some(b'!') => {
                    if props.tag.is_some() {
                        return Err(PackageCodecError(
                            "YAML input: duplicate tag on node, expected at most one".into(),
                        ));
                    }
                    props.tag = Some(self.parse_tag()?);
                    self.skip_inline_ws();
                }
                _ => break,
            }
        }
        Ok(props)
    }

    fn parse_anchor_name(&mut self) -> Result<String, PackageCodecError> {
        let start = self.pos;
        while let Some(b) = self.peek() {
            if matches!(b, b' ' | b'\t' | b'\n' | b',' | b'[' | b']' | b'{' | b'}') {
                break;
            }
            self.pos += 1;
        }
        if self.pos == start {
            return Err(PackageCodecError(
                "YAML input: expected non-empty anchor name".into(),
            ));
        }
        Ok(self.src[start..self.pos].to_owned())
    }

    fn parse_tag(&mut self) -> Result<String, PackageCodecError> {
        let start = self.pos;
        if self.bytes()[self.pos..].starts_with(b"!<") {
            self.pos += 2;
            let uri_start = self.pos;
            while let Some(b) = self.peek() {
                if b == b'>' {
                    let uri = self.src[uri_start..self.pos].to_owned();
                    self.pos += 1;
                    return Ok(uri);
                }
                if matches!(b, b' ' | b'\t' | b'\n') {
                    break;
                }
                self.pos += 1;
            }
            return Err(PackageCodecError(
                "YAML input: unterminated verbatim tag, expected '>'".into(),
            ));
        }
        while let Some(b) = self.peek() {
            if matches!(b, b' ' | b'\t' | b'\n' | b',' | b'[' | b']' | b'{' | b'}') {
                break;
            }
            self.pos += 1;
        }
        Ok(self.src[start..self.pos].to_owned())
    }

    pub(super) fn parse_alias(&mut self) -> Result<usize, PackageCodecError> {
        self.pos += 1;
        let name = self.parse_anchor_name()?;
        let Some(&anchor_id) = self.anchor_map.get(&name) else {
            return Err(PackageCodecError(format!(
                "YAML input: unknown or forward-referenced alias '*{name}', expected prior anchor"
            )));
        };
        self.alloc_node(YamlNode::Alias { anchor_id, name })
    }

    /// Parse an alias, flow collection, or quoted scalar if present at `self.pos`.
    pub(super) fn try_parse_structured_or_quoted(
        &mut self,
        depth: usize,
        props: NodeProps,
    ) -> Result<Result<usize, NodeProps>, PackageCodecError> {
        if self.peek() == Some(b'*') {
            if props.anchor.is_some() || props.tag.is_some() {
                return Err(PackageCodecError(
                    "YAML input: alias node cannot carry anchor or tag, expected bare alias".into(),
                ));
            }
            return Ok(Ok(self.parse_alias()?));
        }
        match self.peek() {
            Some(b'[') => Ok(Ok(self.parse_flow_sequence(depth, props)?)),
            Some(b'{') => Ok(Ok(self.parse_flow_mapping(depth, props)?)),
            Some(b'\'') => {
                let reserved = self.reserve_anchor(props.anchor)?;
                let value = parse_single_quoted(self.src, &mut self.pos)?;
                let node = YamlNode::Scalar {
                    value,
                    style: ScalarStyle::SingleQuoted,
                    tag: props.tag,
                };
                Ok(Ok(self.commit_node(reserved, node)?))
            }
            Some(b'"') => {
                let reserved = self.reserve_anchor(props.anchor)?;
                let value = parse_double_quoted(self.src, &mut self.pos)?;
                let node = YamlNode::Scalar {
                    value,
                    style: ScalarStyle::DoubleQuoted,
                    tag: props.tag,
                };
                Ok(Ok(self.commit_node(reserved, node)?))
            }
            _ => Ok(Err(props)),
        }
    }
}

pub(super) fn scan_word(bytes: &[u8], mut i: usize) -> Option<usize> {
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

pub(super) fn scan_single_quoted(bytes: &[u8], mut i: usize) -> Option<usize> {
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

pub(super) fn scan_double_quoted(bytes: &[u8], mut i: usize) -> Option<usize> {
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

pub(super) fn scan_flow_balanced(bytes: &[u8], mut i: usize) -> Option<usize> {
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
