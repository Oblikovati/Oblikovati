// SPDX-License-Identifier: GPL-2.0-only
//! The edits that the menu of a linked curve of a 3D sketch offers: Break Link and Close Spline
//! (#4430).

use super::{SpatialSketch, SpatialSketchCurveOnFace, SpatialSketchRecipe};
use crate::{DocumentSketches, SketchError, sketch::SketchEntityId};

/// A ring with fewer points has no area.
const LEAST_RING: usize = 3;

impl DocumentSketches {
    /// Free the curve `id` of the edited 3D sketch from its source. The curve stays.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::DocumentSketches;
    /// let mut sketches = DocumentSketches::default();
    /// assert!(sketches.break_spatial_link(7).is_err(), "no 3D sketch is open");
    /// ```
    pub fn break_spatial_link(&mut self, id: u64) -> Result<(), SketchError> {
        self.change_linked_curve(id, break_link)
    }

    /// Make a ring of the open curve `id` on a face, or an open curve of a ring.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::DocumentSketches;
    /// let mut sketches = DocumentSketches::default();
    /// assert!(sketches.switch_spatial_ring(7).is_err(), "no 3D sketch is open");
    /// ```
    pub fn switch_spatial_ring(&mut self, id: u64) -> Result<(), SketchError> {
        self.change_linked_curve(id, switch_closed)
    }

    fn change_linked_curve(
        &mut self,
        id: u64,
        change: fn(&mut SpatialSketchRecipe, SketchEntityId) -> Result<(), String>,
    ) -> Result<(), SketchError> {
        self.change_open_spatial(&format!("curve {id}"), |recipe| {
            change(recipe, SketchEntityId(id))
        })
    }

    /// Change the recipe of the edited 3D sketch. `what` tells in the refusal what the caller
    /// wanted to change.
    pub(super) fn change_open_spatial(
        &mut self,
        what: &str,
        change: impl FnOnce(&mut SpatialSketchRecipe) -> Result<(), String>,
    ) -> Result<(), SketchError> {
        let open = self.spatial_sketches().iter().find(|it| it.editing());
        let open = open.ok_or_else(|| {
            SketchError::Definition(format!("{what}: expected an open 3D sketch"))
        })?;
        let mut recipe = open.recipe();
        change(&mut recipe).map_err(SketchError::Definition)?;
        let updated = SpatialSketch::from_recipe(&recipe).map_err(SketchError::Definition)?;
        self.replace_spatial(updated).map(|_| ())
    }
}

/// The curves of a projection from a 2D sketch have one common link, which goes away.
fn break_link(recipe: &mut SpatialSketchRecipe, id: SketchEntityId) -> Result<(), String> {
    let links = recipe.projected_from_2d.len();
    recipe.projected_from_2d.retain(|link| link.id != id);
    if recipe.projected_from_2d.len() < links {
        return Ok(());
    }
    break_curve_link(recipe, id)
}

fn break_curve_link(recipe: &mut SpatialSketchRecipe, id: SketchEntityId) -> Result<(), String> {
    let included = recipe.included_curves.iter_mut();
    let included = included.filter(|it| it.id == id);
    let on_faces = recipe.curves_on_face.iter_mut().filter(|it| it.id == id);
    let mut links = included
        .map(|it| &mut it.link_broken)
        .chain(on_faces.map(|it| &mut it.link_broken));
    match links.next() {
        Some(broken) if !*broken => {
            *broken = true;
            Ok(())
        }
        Some(_) => Err(format!("Break Link: curve {} has no link", id.0)),
        None => Err(format!(
            "Break Link: expected an included curve or a curve on a face, got entity {}",
            id.0
        )),
    }
}

fn switch_closed(recipe: &mut SpatialSketchRecipe, id: SketchEntityId) -> Result<(), String> {
    let curve = recipe.curves_on_face.iter_mut().find(|it| it.id == id);
    let curve = curve.ok_or_else(|| {
        format!(
            "Close Spline: expected a curve on a face, got entity {}",
            id.0
        )
    })?;
    require_ring(curve)?;
    curve.closed = !curve.closed;
    Ok(())
}

fn require_ring(curve: &SpatialSketchCurveOnFace) -> Result<(), String> {
    let count = curve.fit_points.len();
    if count < LEAST_RING {
        return Err(format!(
            "Close Spline: expected {LEAST_RING} points or more, got {count}"
        ));
    }
    // The saved path goes from the first to the last point, and the ring needs one more span.
    if !curve.path.is_empty() {
        return Err("Close Spline: expected a curve on a flat face, got a curved one".into());
    }
    Ok(())
}

#[cfg(test)]
#[path = "spatial_sketch_curve_menu_tests.rs"]
mod tests;
