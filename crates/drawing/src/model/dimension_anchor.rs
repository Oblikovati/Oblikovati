// SPDX-License-Identifier: GPL-2.0-only
//! The place on a model edge that an end of a dimension follows (#4399).
use serde::{Deserialize, Serialize};

/// A place on an edge that stays when the edge gets another size.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DrawingEdgeSpot {
    Start,
    End,
    /// The centre of a circle or an arc.
    Center,
    /// A part of the length of a straight edge, from 0 at its start to 1 at its end.
    Along(f64),
}

/// The edge of the model, by its reference key, and the place on it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DrawingEdgeAnchor {
    pub edge_key: String,
    pub spot: DrawingEdgeSpot,
}
