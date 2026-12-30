// SPDX-License-Identifier: GPL-2.0-only
//! The boundary that one click selects: edges of a body, or curves of a sketch (#4432).

use crate::{DocumentFiles, Workspace, WorkspaceError};
use oblikovati_sketch::{DocumentSketchId, SketchEntityId};
use std::collections::BTreeSet;

/// The text before the key of an edge.
const EDGE: &str = "edge:";

impl<F: DocumentFiles> Workspace<F> {
    /// Add to each edge and to each sketch curve of `items` the ones that continue it. An edge has
    /// the text `edge:<key>`, and a curve has `sketch:<id>/entity/<id>`; each other item stays.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let profile = ["sketch:1/profile/0".to_owned()];
    /// assert_eq!(ws.boundary_chain(&profile).unwrap(), profile);
    /// assert!(ws.boundary_chain(&["edge:00".into()]).is_err(), "no part is open");
    /// ```
    pub fn boundary_chain(&mut self, items: &[String]) -> Result<Vec<String>, WorkspaceError> {
        let (mut seen, mut chain) = (BTreeSet::new(), Vec::new());
        for item in items {
            // The chain of an item is also the chain of each item in it.
            if seen.contains(item) {
                continue;
            }
            let own = self.continued_item(item)?;
            chain.extend(own.into_iter().filter(|item| seen.insert(item.clone())));
        }
        Ok(chain)
    }

    fn continued_item(&mut self, item: &String) -> Result<Vec<String>, WorkspaceError> {
        if item.starts_with(EDGE) {
            return self.edge_group(std::slice::from_ref(item), "Chain", [0.0; 3]);
        }
        match sketch_curve(item) {
            Some((sketch, curve)) => self.continued_curve(sketch, curve),
            None => Ok(vec![item.clone()]),
        }
    }

    fn continued_curve(
        &self,
        sketch: DocumentSketchId,
        curve: SketchEntityId,
    ) -> Result<Vec<String>, WorkspaceError> {
        let part = self.state.require_part(self.picked_part()?)?.document();
        let placed = part.sketches().get(sketch);
        let placed = placed.map_err(crate::workspace_sketch_commit::sketch_error)?;
        let curves = placed.geometry().connected_curves(curve).into_iter();
        Ok(curves.map(|curve| curve_item(sketch, curve)).collect())
    }
}

/// The sketch and the curve of `sketch:2/entity/5`.
fn sketch_curve(item: &str) -> Option<(DocumentSketchId, SketchEntityId)> {
    let (sketch, curve) = item.strip_prefix("sketch:")?.split_once("/entity/")?;
    Some((
        DocumentSketchId(sketch.parse().ok()?),
        SketchEntityId(curve.parse().ok()?),
    ))
}

fn curve_item(sketch: DocumentSketchId, curve: SketchEntityId) -> String {
    format!("sketch:{}/entity/{}", sketch.0, curve.0)
}

#[cfg(test)]
#[path = "workspace_boundary_chain_tests.rs"]
mod tests;
