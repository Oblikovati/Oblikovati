// SPDX-License-Identifier: GPL-2.0-only
//! Removal of relations of a 3D sketch by their identity (#4431).

use super::{SpatialSketch, SpatialSketchRecipe};
use crate::{DocumentSketches, SketchError};
use std::collections::BTreeSet;

impl DocumentSketches {
    /// Remove the relations `ids` from the edited 3D sketch, and tell how many it removed. The
    /// geometry stays where it is.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::DocumentSketches;
    /// let ids = std::collections::BTreeSet::from([7]);
    /// assert!(DocumentSketches::default().remove_spatial_relations(&ids).is_err());
    /// ```
    pub fn remove_spatial_relations(&mut self, ids: &BTreeSet<u64>) -> Result<usize, SketchError> {
        let open = self.spatial_sketches().iter().find(|it| it.editing());
        let open = open.ok_or_else(|| {
            SketchError::Definition(format!("relations {ids:?}: expected an open 3D sketch"))
        })?;
        let mut recipe = open.recipe();
        let removed = drop_relations(&mut recipe, ids);
        if removed != ids.len() {
            return Err(SketchError::Definition(format!(
                "relations {ids:?}: expected relations of the open 3D sketch, found {removed}"
            )));
        }
        let updated = SpatialSketch::from_recipe(&recipe).map_err(SketchError::Definition)?;
        self.replace_spatial(updated)?;
        Ok(removed)
    }
}

/// Each list of relations has its own row type with an `id`.
fn drop_relations(recipe: &mut SpatialSketchRecipe, ids: &BTreeSet<u64>) -> usize {
    macro_rules! drop_from {
        ($($list:ident),+) => {{
            let mut removed = 0;
            $(
                let before = recipe.$list.len();
                recipe.$list.retain(|row| !ids.contains(&row.id.0));
                removed += before - recipe.$list.len();
            )+
            removed
        }};
    }
    drop_from!(
        constraints,
        axis_constraints,
        fix_constraints,
        colinear_constraints,
        equal_constraints,
        parallel_constraints,
        perpendicular_constraints,
        tangent_constraints,
        on_face_constraints,
        smooth_constraints
    )
}

#[cfg(test)]
#[path = "spatial_sketch_remove_relations_tests.rs"]
mod tests;
