// SPDX-License-Identifier: GPL-2.0-only
//! Flow-style YAML sequence (`[...]`), mapping (`{...}`), and scalar parsing.

use super::parser::{NodeProps, Parser};
use super::{PackageCodecError, ScalarStyle, YamlNode};

impl Parser<'_> {
    pub(super) fn parse_flow_sequence(
        &mut self,
        depth: usize,
        props: NodeProps,
    ) -> Result<usize, PackageCodecError> {
        self.check_depth(depth)?;
        self.pos += 1;
        let reserved = self.reserve_anchor(props.anchor)?;
        let mut items = Vec::new();
        loop {
            self.skip_flow_ws();
            if self.peek() == Some(b']') {
                self.pos += 1;
                break;
            }
            if self.pos >= self.bytes().len() {
                return Err(PackageCodecError(
                    "YAML input: unterminated flow sequence, expected ']'".into(),
                ));
            }
            items.push(self.parse_flow_item(depth + 1, false)?);
            self.skip_flow_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    break;
                }
                _ => {
                    return Err(PackageCodecError(
                        "YAML input: expected ',' or ']' in flow sequence".into(),
                    ));
                }
            }
        }
        self.commit_node(
            reserved,
            YamlNode::Sequence {
                items,
                tag: props.tag,
            },
        )
    }

    pub(super) fn parse_flow_mapping(
        &mut self,
        depth: usize,
        props: NodeProps,
    ) -> Result<usize, PackageCodecError> {
        self.check_depth(depth)?;
        self.pos += 1;
        let reserved = self.reserve_anchor(props.anchor)?;
        let mut entries = Vec::new();
        loop {
            self.skip_flow_ws();
            if self.peek() == Some(b'}') {
                self.pos += 1;
                break;
            }
            if self.pos >= self.bytes().len() {
                return Err(PackageCodecError(
                    "YAML input: unterminated flow mapping, expected '}'".into(),
                ));
            }
            if self.peek() == Some(b'?')
                && matches!(self.bytes().get(self.pos + 1), Some(b' ' | b'\t' | b'\n'))
            {
                self.pos += 1;
                self.skip_flow_ws();
            }
            let key = self.parse_flow_item(depth + 1, true)?;
            self.skip_flow_ws();
            let value = if self.peek() == Some(b':') {
                self.pos += 1;
                self.skip_flow_ws();
                if matches!(self.peek(), Some(b',' | b'}')) {
                    self.alloc_null()?
                } else {
                    self.parse_flow_item(depth + 1, false)?
                }
            } else {
                self.alloc_null()?
            };
            entries.push((key, value));
            self.skip_flow_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    break;
                }
                _ => {
                    return Err(PackageCodecError(
                        "YAML input: expected ',' or '}' in flow mapping".into(),
                    ));
                }
            }
        }
        self.commit_node(
            reserved,
            YamlNode::Mapping {
                entries,
                tag: props.tag,
            },
        )
    }

    fn parse_flow_item(&mut self, depth: usize, is_key: bool) -> Result<usize, PackageCodecError> {
        self.check_depth(depth)?;
        self.skip_flow_ws();
        let props = self.parse_properties()?;
        self.skip_flow_ws();
        let props = match self.try_parse_structured_or_quoted(depth, props)? {
            Ok(id) => return Ok(id),
            Err(props) => props,
        };
        let reserved = self.reserve_anchor(props.anchor)?;
        let value = self.parse_plain_flow_scalar(is_key);
        self.commit_node(
            reserved,
            YamlNode::Scalar {
                value,
                style: ScalarStyle::Plain,
                tag: props.tag,
            },
        )
    }

    fn parse_plain_flow_scalar(&mut self, is_key: bool) -> String {
        let start = self.pos;
        while let Some(b) = self.peek() {
            if matches!(b, b',' | b']' | b'}' | b'\n') {
                break;
            }
            if is_key && self.is_flow_colon_at(self.pos) {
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
}
