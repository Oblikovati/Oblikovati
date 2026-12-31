// SPDX-License-Identifier: GPL-2.0-only
//! Why the kernel made no blend, with the names of the edges that stopped it (#4405).
//!
//! The edges go to the user as a [`Defect`] and not as a part of the text, because the view draws
//! them red and the panel marks the field that has them.
use crate::kernel::body_queries::hex_key;
use oblikovati_foundation::Defect;
use std::fmt;

/// The code of the defect of an edge that a blend cannot use.
const BLEND_EDGE_DEFECT: &str = "blend.edge";

/// A blend that the kernel did not make. `edges` is empty when no edge is the cause.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlendRefusal {
    message: String,
    edges: Vec<Vec<u8>>,
}

impl BlendRefusal {
    pub(super) fn on_edges(message: String, edges: &[Vec<u8>]) -> Self {
        Self {
            message,
            edges: edges.to_vec(),
        }
    }

    /// Name `edge` as the cause when a step for this one edge failed.
    pub(super) fn at_edge(edge: &[u8]) -> impl FnOnce(String) -> Self + '_ {
        move |message| Self::on_edges(message, &[edge.to_vec()])
    }

    /// One defect for each edge that stopped the blend. Its entity is the text that a selection
    /// field has for the edge; example: `refusal.defects()`.
    pub fn defects(&self) -> Vec<Defect> {
        let defect = |edge: &Vec<u8>| {
            let expected = "an edge that the blend of this size can follow";
            let entity = format!("edge:{}", hex_key(edge));
            Defect::new(BLEND_EDGE_DEFECT, entity, &self.message, expected)
        };
        self.edges.iter().map(defect).collect()
    }
}

impl From<String> for BlendRefusal {
    fn from(message: String) -> Self {
        Self::on_edges(message, &[])
    }
}

impl From<&str> for BlendRefusal {
    fn from(message: &str) -> Self {
        Self::from(message.to_owned())
    }
}

impl From<BlendRefusal> for String {
    fn from(refusal: BlendRefusal) -> Self {
        refusal.message
    }
}

impl fmt::Display for BlendRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

#[cfg(test)]
#[path = "refusal_tests.rs"]
mod tests;
