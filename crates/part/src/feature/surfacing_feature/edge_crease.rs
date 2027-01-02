// SPDX-License-Identifier: GPL-2.0-only
//! The sharp edges of a subdivision cage in a surfacing recipe.
use serde::{Deserialize, Serialize};

/// JSON-safe undirected edge crease entry for a first-class `SubdSurface` recipe.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SubdEdgeCrease {
    pub v0: usize,
    pub v1: usize,
    pub sharpness: f64,
}
