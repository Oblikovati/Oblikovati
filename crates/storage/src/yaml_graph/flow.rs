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
        let items = self.parse_flow_sequence_items(depth)?;
        let node = YamlNode::Sequence {
            items,
            tag: props.tag,
        };
        self.commit_node(reserved, node)
    }

    fn parse_flow_sequence_items(&mut self, depth: usize) -> Result<Vec<usize>, PackageCodecError> {
        let mut items = Vec::new();
        while !self.consume_flow_end(b']', "flow sequence")? {
            items.push(self.parse_flow_item(depth + 1, false)?);
            if self.consume_flow_separator(b']', "flow sequence")? {
                break;
            }
        }
        Ok(items)
    }

    pub(super) fn parse_flow_mapping(
        &mut self,
        depth: usize,
        props: NodeProps,
    ) -> Result<usize, PackageCodecError> {
        self.check_depth(depth)?;
        self.pos += 1;
        let reserved = self.reserve_anchor(props.anchor)?;
        let entries = self.parse_flow_mapping_entries(depth)?;
        let node = YamlNode::Mapping {
            entries,
            tag: props.tag,
        };
        self.commit_node(reserved, node)
    }

    fn parse_flow_mapping_entries(
        &mut self,
        depth: usize,
    ) -> Result<Vec<(usize, usize)>, PackageCodecError> {
        let mut entries = Vec::new();
        while !self.consume_flow_end(b'}', "flow mapping")? {
            entries.push(self.parse_flow_mapping_entry(depth)?);
            if self.consume_flow_separator(b'}', "flow mapping")? {
                break;
            }
        }
        Ok(entries)
    }

    fn parse_flow_mapping_entry(
        &mut self,
        depth: usize,
    ) -> Result<(usize, usize), PackageCodecError> {
        if self.peek() == Some(b'?')
            && matches!(self.bytes().get(self.pos + 1), Some(b' ' | b'\t' | b'\n'))
        {
            self.pos += 1;
            self.skip_flow_ws();
        }
        let key = self.parse_flow_item(depth + 1, true)?;
        self.skip_flow_ws();
        let value = self.parse_flow_mapping_value(depth)?;
        Ok((key, value))
    }

    fn parse_flow_mapping_value(&mut self, depth: usize) -> Result<usize, PackageCodecError> {
        if self.peek() != Some(b':') {
            return self.alloc_null();
        }
        self.pos += 1;
        self.skip_flow_ws();
        if matches!(self.peek(), Some(b',' | b'}')) {
            self.alloc_null()
        } else {
            self.parse_flow_item(depth + 1, false)
        }
    }

    fn consume_flow_end(&mut self, closing: u8, kind: &str) -> Result<bool, PackageCodecError> {
        self.skip_flow_ws();
        if self.peek() == Some(closing) {
            self.pos += 1;
            return Ok(true);
        }
        if self.pos >= self.bytes().len() {
            let ch = closing as char;
            return Err(PackageCodecError(format!(
                "YAML input: unterminated {kind}, expected '{ch}'"
            )));
        }
        Ok(false)
    }

    fn consume_flow_separator(
        &mut self,
        closing: u8,
        kind: &str,
    ) -> Result<bool, PackageCodecError> {
        self.skip_flow_ws();
        if self.peek() == Some(b',') {
            self.pos += 1;
            return Ok(false);
        }
        if self.peek() == Some(closing) {
            self.pos += 1;
            return Ok(true);
        }
        let ch = closing as char;
        Err(PackageCodecError(format!(
            "YAML input: expected ',' or '{ch}' in {kind}"
        )))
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
