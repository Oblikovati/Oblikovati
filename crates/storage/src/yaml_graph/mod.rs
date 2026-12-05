// SPDX-License-Identifier: GPL-2.0-only
//! Syntax-aware, bounded YAML graph parser and merge-key (`<<`) resolver.
//!
//! Preserves scalar quoting style, explicit tags, anchor identities, and alias
//! edges in a single parse pass before resolving merges into a `Mapping`.

mod block;
mod block_scalar;
mod flow;
mod parser;
mod resolve;
mod scalar;

use super::{Mapping, PackageCodecError};

/// Resource limits enforced during parsing, alias expansion, and merge resolution.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct YamlLimits {
    pub max_input_bytes: usize,
    pub max_depth: usize,
    pub max_nodes: usize,
    pub max_alias_expansions: usize,
    pub max_resolved_nodes: usize,
}

impl Default for YamlLimits {
    fn default() -> Self {
        Self {
            max_input_bytes: 64 * 1024 * 1024,
            max_depth: 64,
            max_nodes: 5_000_000,
            max_alias_expansions: 4_096,
            max_resolved_nodes: 5_000_000,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum ScalarStyle {
    Plain,
    SingleQuoted,
    DoubleQuoted,
    Block,
}

#[derive(Clone, Debug)]
pub(super) enum YamlNode {
    Scalar {
        value: String,
        style: ScalarStyle,
        tag: Option<String>,
    },
    Sequence {
        items: Vec<usize>,
        tag: Option<String>,
    },
    Mapping {
        entries: Vec<(usize, usize)>,
        tag: Option<String>,
    },
    Alias {
        anchor_id: usize,
        name: String,
    },
}

#[derive(Debug)]
pub(super) struct YamlGraph {
    pub nodes: Vec<YamlNode>,
    pub anchors: Vec<usize>,
    pub root: usize,
}

/// Parse one YAML document into a merge-resolved root mapping with default limits.
pub(crate) fn parse_package_root(encoded: &[u8]) -> Result<Mapping, PackageCodecError> {
    parse_package_root_with_limits(encoded, YamlLimits::default())
}

/// Parse one YAML document into a merge-resolved root mapping with explicit limits.
pub(crate) fn parse_package_root_with_limits(
    encoded: &[u8],
    limits: YamlLimits,
) -> Result<Mapping, PackageCodecError> {
    if encoded.len() > limits.max_input_bytes {
        return Err(PackageCodecError(format!(
            "YAML input: size {} bytes exceeds limit of {} bytes",
            encoded.len(),
            limits.max_input_bytes
        )));
    }
    let text = std::str::from_utf8(encoded)
        .map_err(|error| PackageCodecError(format!("YAML input: invalid UTF-8: {error}")))?;
    let stripped = text.strip_prefix('\u{feff}').unwrap_or(text);
    let normalized = if stripped.contains('\r') {
        std::borrow::Cow::Owned(stripped.replace("\r\n", "\n").replace('\r', "\n"))
    } else {
        std::borrow::Cow::Borrowed(stripped)
    };
    let graph = parser::parse_document(&normalized, limits)?;
    resolve::resolve_root(&graph, limits)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_input_byte_node_depth_and_expansion_limits() {
        let tiny_bytes = YamlLimits {
            max_input_bytes: 16,
            ..YamlLimits::default()
        };
        let err =
            parse_package_root_with_limits(b"schemaVersion: 2\ndocumentType: 1\n", tiny_bytes)
                .unwrap_err();
        assert!(err.to_string().contains("exceeds limit"));

        let tiny_nodes = YamlLimits {
            max_nodes: 3,
            ..YamlLimits::default()
        };
        let err = parse_package_root_with_limits(
            b"schemaVersion: 2\ndocumentType: 1\nmodel: {a: 1, b: 2}\n",
            tiny_nodes,
        )
        .unwrap_err();
        assert!(err.to_string().contains("node count"));

        let tiny_depth = YamlLimits {
            max_depth: 3,
            ..YamlLimits::default()
        };
        let err = parse_package_root_with_limits(
            b"schemaVersion: 2\nmodel: {a: {b: {c: {d: 1}}}}\n",
            tiny_depth,
        )
        .unwrap_err();
        assert!(err.to_string().contains("depth"));

        let tiny_aliases = YamlLimits {
            max_alias_expansions: 2,
            ..YamlLimits::default()
        };
        let err = parse_package_root_with_limits(
            b"schemaVersion: 2\nmodel: {a: &x {k: 1}, b: *x, c: *x, d: *x}\n",
            tiny_aliases,
        )
        .unwrap_err();
        assert!(err.to_string().contains("alias expansion"));

        let tiny_resolved = YamlLimits {
            max_resolved_nodes: 10,
            ..YamlLimits::default()
        };
        let err = parse_package_root_with_limits(
            b"schemaVersion: 2\nmodel: {a: &x [1, 2, 3, 4], b: *x, c: *x}\n",
            tiny_resolved,
        )
        .unwrap_err();
        assert!(err.to_string().contains("expanded node count"));
    }
}
