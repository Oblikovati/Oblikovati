// SPDX-License-Identifier: GPL-2.0-only
//! Block-style YAML sequence, mapping, and node parsing.

use super::block_scalar::parse_block_scalar;
use super::parser::{NodeProps, Parser};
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
        self.skip_inline_ws_and_comment();
        if self.peek() == Some(b'\n') {
            return self.parse_next_line_block_node(parent_indent, depth, props);
        }
        self.parse_block_node_with_props(indent, parent_indent, depth, props)
    }

    fn parse_next_line_block_node(
        &mut self,
        parent_indent: usize,
        depth: usize,
        props: NodeProps,
    ) -> Result<usize, PackageCodecError> {
        self.pos += 1;
        self.skip_blank_and_comment_lines();
        if let Some(next_col) = self.indented_child_col(parent_indent, true) {
            return self.parse_block_node_with_props(next_col, parent_indent, depth, props);
        }
        let reserved = self.reserve_anchor(props.anchor)?;
        let node = YamlNode::Scalar {
            value: String::new(),
            style: ScalarStyle::Plain,
            tag: props.tag,
        };
        self.commit_node(reserved, node)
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
            return self.parse_block_scalar_node(parent_indent, props);
        }
        self.parse_block_collection_or_plain(indent, parent_indent, depth, props)
    }

    fn parse_block_collection_or_plain(
        &mut self,
        indent: usize,
        parent_indent: usize,
        depth: usize,
        props: NodeProps,
    ) -> Result<usize, PackageCodecError> {
        if self.starts_block_mapping() {
            return self.parse_block_mapping(indent, depth, props);
        }
        if self.is_block_seq_entry() {
            return self.parse_block_sequence(indent, depth, props);
        }
        self.parse_plain_block_scalar_node(parent_indent, props)
    }

    fn parse_block_scalar_node(
        &mut self,
        parent_indent: usize,
        props: NodeProps,
    ) -> Result<usize, PackageCodecError> {
        let reserved = self.reserve_anchor(props.anchor)?;
        let value = parse_block_scalar(self.src, &mut self.pos, parent_indent)?;
        let node = YamlNode::Scalar {
            value,
            style: ScalarStyle::Block,
            tag: props.tag,
        };
        self.commit_node(reserved, node)
    }

    fn parse_plain_block_scalar_node(
        &mut self,
        parent_indent: usize,
        props: NodeProps,
    ) -> Result<usize, PackageCodecError> {
        let reserved = self.reserve_anchor(props.anchor)?;
        let value = self.parse_plain_block_scalar(parent_indent);
        let node = YamlNode::Scalar {
            value,
            style: ScalarStyle::Plain,
            tag: props.tag,
        };
        self.commit_node(reserved, node)
    }

    fn parse_block_sequence(
        &mut self,
        indent: usize,
        depth: usize,
        props: NodeProps,
    ) -> Result<usize, PackageCodecError> {
        let reserved = self.reserve_anchor(props.anchor)?;
        let mut items = Vec::new();
        while self.advance_to_block_line(indent, "block sequence", "'-'")? {
            if !self.is_block_seq_entry() {
                break;
            }
            items.push(self.parse_block_seq_item(indent, depth)?);
        }
        let node = YamlNode::Sequence {
            items,
            tag: props.tag,
        };
        self.commit_node(reserved, node)
    }

    fn parse_block_seq_item(
        &mut self,
        indent: usize,
        depth: usize,
    ) -> Result<usize, PackageCodecError> {
        self.pos += 1;
        self.skip_inline_ws();
        self.skip_comment_to_eol();
        if !matches!(self.peek(), None | Some(b'\n')) {
            let item_col = self.col_at(self.pos);
            return self.parse_block_node(item_col, indent, depth + 1);
        }
        self.consume_optional_newline();
        self.skip_blank_and_comment_lines();
        if let Some(next_col) = self.indented_child_col(indent, false) {
            self.parse_block_node(next_col, indent, depth + 1)
        } else {
            self.alloc_null()
        }
    }

    fn parse_block_mapping(
        &mut self,
        indent: usize,
        depth: usize,
        props: NodeProps,
    ) -> Result<usize, PackageCodecError> {
        let reserved = self.reserve_anchor(props.anchor)?;
        let mut entries = Vec::new();
        while self.advance_to_block_line(indent, "block mapping", "key")? {
            let Some(entry) = self.parse_block_mapping_entry(indent, depth)? else {
                break;
            };
            entries.push(entry);
        }
        let node = YamlNode::Mapping {
            entries,
            tag: props.tag,
        };
        self.commit_node(reserved, node)
    }

    fn parse_block_mapping_entry(
        &mut self,
        indent: usize,
        depth: usize,
    ) -> Result<Option<(usize, usize)>, PackageCodecError> {
        if self.is_explicit_key() {
            return self.parse_explicit_block_entry(indent, depth).map(Some);
        }
        if !self.starts_block_mapping() {
            return Ok(None);
        }
        let key = self.parse_block_key(depth + 1)?;
        self.consume_mapping_colon()?;
        let value = self.parse_block_mapping_value(indent, depth + 1)?;
        Ok(Some((key, value)))
    }

    fn consume_mapping_colon(&mut self) -> Result<(), PackageCodecError> {
        self.skip_inline_ws();
        if !self.is_block_colon_at(self.pos) {
            return Err(PackageCodecError(
                "YAML input: expected ':' after mapping key".into(),
            ));
        }
        self.pos += 1;
        Ok(())
    }

    fn parse_explicit_block_entry(
        &mut self,
        indent: usize,
        depth: usize,
    ) -> Result<(usize, usize), PackageCodecError> {
        let key = self.parse_explicit_block_key(indent, depth)?;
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

    fn parse_explicit_block_key(
        &mut self,
        indent: usize,
        depth: usize,
    ) -> Result<usize, PackageCodecError> {
        self.pos += 1;
        self.skip_inline_ws_and_comment();
        if !matches!(self.peek(), None | Some(b'\n')) {
            let key_col = self.col_at(self.pos);
            return self.parse_block_node(key_col, indent, depth + 1);
        }
        self.consume_optional_newline();
        self.skip_blank_and_comment_lines();
        if self.pos < self.bytes().len() && self.col_at(self.pos) > indent {
            let next_col = self.col_at(self.pos);
            return self.parse_block_node(next_col, indent, depth + 1);
        }
        self.alloc_null()
    }

    fn parse_block_mapping_value(
        &mut self,
        key_indent: usize,
        depth: usize,
    ) -> Result<usize, PackageCodecError> {
        self.skip_inline_ws();
        self.skip_comment_to_eol();
        if !matches!(self.peek(), None | Some(b'\n')) {
            let val_col = self.col_at(self.pos);
            return self.parse_block_node(val_col, key_indent, depth);
        }
        self.consume_optional_newline();
        self.skip_blank_and_comment_lines();
        if let Some(next_col) = self.indented_child_col(key_indent, true) {
            return self.parse_block_node(next_col, key_indent, depth);
        }
        self.alloc_null()
    }

    fn advance_to_block_line(
        &mut self,
        indent: usize,
        kind: &str,
        expected: &str,
    ) -> Result<bool, PackageCodecError> {
        self.skip_blank_and_comment_lines();
        if self.at_doc_end() || self.col_at(self.pos) < indent {
            return Ok(false);
        }
        if self.col_at(self.pos) > indent {
            return Err(PackageCodecError(format!(
                "YAML input: unexpected indentation in {kind}, expected aligned {expected}"
            )));
        }
        Ok(true)
    }

    fn skip_inline_ws_and_comment(&mut self) {
        self.skip_inline_ws();
        self.skip_comment_to_eol();
    }

    fn indented_child_col(&self, parent_indent: usize, allow_same_seq: bool) -> Option<usize> {
        if self.at_doc_end() {
            return None;
        }
        let next_col = self.col_at(self.pos);
        let allowed = next_col > parent_indent
            || (allow_same_seq && next_col == parent_indent && self.is_block_seq_entry());
        allowed.then_some(next_col)
    }

    fn at_doc_end(&self) -> bool {
        self.pos >= self.bytes().len() || self.at_doc_marker(b"...") || self.at_doc_marker(b"---")
    }

    fn consume_optional_newline(&mut self) {
        if self.peek() == Some(b'\n') {
            self.pos += 1;
        }
    }
}
