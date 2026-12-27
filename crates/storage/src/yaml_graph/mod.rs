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

use crate::raw_package::PackageCodecError;
use serde_yaml_ng::Mapping;

/// The app saves a part with about 1000 bodies in more than 64 MiB. The web build has 1 GiB of
/// memory for all copies of the file, thus its limit is lower.
const MAX_INPUT_BYTES: usize = if cfg!(target_arch = "wasm32") {
    64
} else {
    256
} * 1024
    * 1024;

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
            max_input_bytes: MAX_INPUT_BYTES,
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
pub fn parse_package_root(encoded: &[u8]) -> Result<Mapping, PackageCodecError> {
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
mod tests;
