// SPDX-License-Identifier: GPL-2.0-only
//! Format and display toggles on [`SpatialSketch`] curves: construction format and CV spline
//! polygon visibility (#4431).

use super::{SketchEntityId, SpatialSketch, SpatialSketchRecipe};

impl SpatialSketch {
    /// Return whether `id` is currently marked as construction geometry, or `None` if not found.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentSketchId;
    /// use oblikovati_sketch::{SketchEntityId, SpatialSketch};
    /// let sketch = SpatialSketch::new(DocumentSketchId(1));
    /// assert_eq!(sketch.is_entity_construction(SketchEntityId(1)), None);
    /// ```
    pub fn is_entity_construction(&self, id: SketchEntityId) -> Option<bool> {
        let recipe = self.to_recipe();
        find_construction_flag(&recipe, id)
    }

    /// Return a new [`SpatialSketch`] with the construction flag toggled on each curve in `ids`.
    ///
    /// Returns `None` when none of `ids` matches a curve that supports construction format.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentSketchId;
    /// use oblikovati_sketch::{SketchEntityId, SpatialSketch};
    /// let sketch = SpatialSketch::new(DocumentSketchId(1));
    /// assert!(sketch.toggle_construction(&[SketchEntityId(1)]).is_none());
    /// ```
    pub fn toggle_construction(&self, ids: &[SketchEntityId]) -> Option<Self> {
        let mut recipe = self.to_recipe();
        let mut changed = toggle_primary_construction(&mut recipe, ids);
        changed |= toggle_extended_construction(&mut recipe, ids);
        changed
            .then(|| Self::from_recipe(&recipe).ok())
            .flatten()
    }

    /// Return a new [`SpatialSketch`] with control-polygon visibility toggled for the spline
    /// identified by `entity_id` (either the spline ID or one of its control vertices).
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentSketchId;
    /// use oblikovati_sketch::{SketchEntityId, SpatialSketch};
    /// let sketch = SpatialSketch::new(DocumentSketchId(1));
    /// assert!(sketch.toggle_spline_polygon_visibility(SketchEntityId(1)).is_none());
    /// ```
    pub fn toggle_spline_polygon_visibility(&self, entity_id: SketchEntityId) -> Option<Self> {
        let mut recipe = self.to_recipe();
        let spline = recipe
            .splines
            .iter_mut()
            .find(|s| s.id == entity_id || s.control_vertices.contains(&entity_id))?;
        spline.polygon_visible = !spline.polygon_visible;
        Self::from_recipe(&recipe).ok()
    }
}

fn find_construction_flag(recipe: &SpatialSketchRecipe, id: SketchEntityId) -> Option<bool> {
    find_primary_construction(recipe, id).or_else(|| find_extended_construction(recipe, id))
}

fn find_primary_construction(recipe: &SpatialSketchRecipe, id: SketchEntityId) -> Option<bool> {
    recipe
        .lines
        .iter()
        .find(|e| e.id == id)
        .map(|e| e.construction)
        .or_else(|| recipe.arcs.iter().find(|e| e.id == id).map(|e| e.construction))
        .or_else(|| recipe.splines.iter().find(|e| e.id == id).map(|e| e.construction))
        .or_else(|| recipe.helices.iter().find(|e| e.id == id).map(|e| e.construction))
        .or_else(|| recipe.circles.iter().find(|e| e.id == id).map(|e| e.construction))
}

fn find_extended_construction(recipe: &SpatialSketchRecipe, id: SketchEntityId) -> Option<bool> {
    recipe
        .equation_curves
        .iter()
        .find(|e| e.id == id)
        .map(|e| e.construction)
        .or_else(|| recipe.curves_on_face.iter().find(|e| e.id == id).map(|e| e.construction))
        .or_else(|| recipe.included_curves.iter().find(|e| e.id == id).map(|e| e.construction))
        .or_else(|| recipe.intersection_curves.iter().find(|e| e.id == id).map(|e| e.construction))
        .or_else(|| recipe.projected_from_2d.iter().find(|e| e.id == id).map(|e| e.construction))
        .or_else(|| recipe.silhouette_curves.iter().find(|e| e.id == id).map(|e| e.construction))
}

fn toggle_primary_construction(recipe: &mut SpatialSketchRecipe, ids: &[SketchEntityId]) -> bool {
    let mut changed = false;
    for e in &mut recipe.lines {
        changed |= flip_if(ids, e.id, &mut e.construction);
    }
    for e in &mut recipe.arcs {
        changed |= flip_if(ids, e.id, &mut e.construction);
    }
    for e in &mut recipe.splines {
        changed |= flip_if(ids, e.id, &mut e.construction);
    }
    for e in &mut recipe.helices {
        changed |= flip_if(ids, e.id, &mut e.construction);
    }
    for e in &mut recipe.circles {
        changed |= flip_if(ids, e.id, &mut e.construction);
    }
    changed
}

fn toggle_extended_construction(recipe: &mut SpatialSketchRecipe, ids: &[SketchEntityId]) -> bool {
    let mut changed = false;
    for e in &mut recipe.equation_curves {
        changed |= flip_if(ids, e.id, &mut e.construction);
    }
    for e in &mut recipe.curves_on_face {
        changed |= flip_if(ids, e.id, &mut e.construction);
    }
    for e in &mut recipe.included_curves {
        changed |= flip_if(ids, e.id, &mut e.construction);
    }
    for e in &mut recipe.intersection_curves {
        changed |= flip_if(ids, e.id, &mut e.construction);
    }
    for e in &mut recipe.projected_from_2d {
        changed |= flip_if(ids, e.id, &mut e.construction);
    }
    for e in &mut recipe.silhouette_curves {
        changed |= flip_if(ids, e.id, &mut e.construction);
    }
    changed
}

fn flip_if(ids: &[SketchEntityId], id: SketchEntityId, flag: &mut bool) -> bool {
    if ids.contains(&id) {
        *flag = !*flag;
        true
    } else {
        false
    }
}
