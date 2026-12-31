// SPDX-License-Identifier: GPL-2.0-only
//! The change of a 3D spline between fit points and control vertices (#4430).

use super::{
    SketchEntityId, SpatialSketch, SpatialSketchRecipe, SpatialSplineKind, delete_entities,
};
use std::collections::BTreeSet;

impl SpatialSketch {
    /// A copy of the sketch in which the spline `id` goes through its points (`interpolates`) or
    /// has them as control vertices; `None` when the sketch has no such spline or it is so already.
    /// As in a 2D sketch, the points of the spline stay where they are, and a spline with control
    /// vertices has no tangent handles.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentSketchId;
    /// use oblikovati_sketch::{Sketch3D, SketchEntityId};
    /// let sketch = Sketch3D::new(DocumentSketchId(1), None, vec![], vec![]).unwrap();
    /// assert!(sketch.with_converted_spline(SketchEntityId(1), false).is_none());
    /// ```
    pub fn with_converted_spline(&self, id: SketchEntityId, interpolates: bool) -> Option<Self> {
        let kind = match interpolates {
            true => SpatialSplineKind::Interpolation,
            false => SpatialSplineKind::ControlVertex,
        };
        let mut recipe = self.recipe();
        let mut splines = recipe.splines.iter_mut();
        let spline = splines.find(|it| it.id == id && it.kind != kind)?;
        spline.kind = kind;
        if !interpolates {
            spline.polygon_visible = true;
            drop_handles(&mut recipe, id);
        }
        Self::from_recipe(&recipe).ok()
    }
}

/// A relation of a handle names the handle or its spline as a line.
fn drop_handles(recipe: &mut SpatialSketchRecipe, spline: SketchEntityId) {
    let handles = recipe.spline_handles.iter();
    let handles = handles.filter(|it| it.spline == spline);
    let gone: BTreeSet<SketchEntityId> = handles.map(|it| it.id).collect();
    recipe.spline_handles.retain(|it| it.spline != spline);
    recipe.axis_constraints.retain(|it| it.line != spline);
    delete_entities::drop_entities(recipe, &gone);
}

#[cfg(test)]
#[path = "spatial_sketch_spline_convert_tests.rs"]
mod tests;
