// SPDX-License-Identifier: GPL-2.0-only
//! The boundary that one click selects: edges of a body, or curves of a sketch (#4432).

use crate::{DocumentFiles, Workspace, WorkspaceError};
use std::collections::BTreeSet;

/// The text before the key of an edge.
const EDGE: &str = "edge:";
/// The text before the number of a sketch.
const SKETCH: &str = "sketch:";
/// The text before the number of a curve; a profile of a sketch has none.
const CURVE: &str = "/entity/";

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

    /// Whether `item` is a sketch curve that goes through the area of a boundary, thus a boundary
    /// cannot use it.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(!ws.crosses_a_boundary("sketch:1/entity/2"), "no part is open");
    /// ```
    pub fn crosses_a_boundary(&self, item: &str) -> bool {
        let part = self.active_document().and_then(|active| active.as_part());
        part.is_some_and(|part| part.document().crosses_a_boundary(item))
    }

    fn continued_item(&mut self, item: &String) -> Result<Vec<String>, WorkspaceError> {
        if item.starts_with(EDGE) {
            return self.edge_group(std::slice::from_ref(item), "Chain", [0.0; 3]);
        }
        if !(item.starts_with(SKETCH) && item.contains(CURVE)) {
            return Ok(vec![item.clone()]);
        }
        let part = self.state.require_part(self.picked_part()?)?.document();
        Ok(part.sketch_curve_chain(item)?)
    }
}
