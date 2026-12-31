// SPDX-License-Identifier: GPL-2.0-only
//! Format and display toggles on [`SpatialSketch`] curves: construction format and CV spline
//! polygon visibility (#4431).

use super::{
    SketchEntityId, SpatialSketch, SpatialSketchRecipe, edit_helpers::SpatialSketchExtended,
};
use std::collections::BTreeSet;

impl SpatialSketchExtended {
    fn construction_flags(&self) -> impl Iterator<Item = (SketchEntityId, bool)> + '_ {
        let circles = self.circles.iter().map(|e| (e.id, e.construction));
        let equations = self.equation_curves.iter().map(|e| (e.id, e.construction));
        let on_faces = self.curves_on_face.iter().map(|e| (e.id, e.construction));
        let included = self.included_curves.iter().map(|e| (e.id, e.construction));
        let crossings = self.intersection_curves.iter();
        let crossings = crossings.map(|e| (e.id, e.construction));
        let outlines = self.silhouette_curves.iter();
        let outlines = outlines.map(|e| (e.id, e.construction));
        let derived = circles.chain(equations).chain(on_faces).chain(included);
        derived.chain(crossings).chain(outlines)
    }
}

impl SpatialSketch {
    /// Return whether `id` is currently marked as construction geometry, or `None` if not found.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentSketchId;
    /// use oblikovati_sketch::{Sketch3D, SketchEntityId};
    /// let sketch = Sketch3D::new(DocumentSketchId(1), None, vec![], vec![]).unwrap();
    /// assert_eq!(sketch.is_entity_construction(SketchEntityId(1)), None);
    /// ```
    pub fn is_entity_construction(&self, id: SketchEntityId) -> Option<bool> {
        let mut flags = self.construction_flags();
        flags.find(|(curve, _)| *curve == id).map(|(_, flag)| flag)
    }

    pub(crate) fn construction_curves(&self) -> BTreeSet<SketchEntityId> {
        let flags = self.construction_flags();
        flags.filter(|(_, flag)| *flag).map(|(id, _)| id).collect()
    }

    /// Each curve that can be construction geometry, and whether it is.
    fn construction_flags(&self) -> impl Iterator<Item = (SketchEntityId, bool)> + '_ {
        let lines = self.lines.iter().map(|e| (e.id, e.construction));
        let arcs = self.arcs.iter().map(|e| (e.id, e.construction));
        let splines = self.splines.iter().map(|e| (e.id, e.construction));
        let helices = self.helices.iter().map(|e| (e.id, e.construction));
        let drawn = lines.chain(arcs).chain(splines).chain(helices);
        drawn.chain(self.extended.construction_flags())
    }

    /// Return a new [`SpatialSketch`] with the construction flag toggled on each curve in `ids`.
    ///
    /// Returns `None` when none of `ids` matches a curve that supports construction format.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentSketchId;
    /// use oblikovati_sketch::{Sketch3D, SketchEntityId};
    /// let sketch = Sketch3D::new(DocumentSketchId(1), None, vec![], vec![]).unwrap();
    /// assert!(sketch.toggle_construction(&[SketchEntityId(1)]).is_none());
    /// ```
    pub fn toggle_construction(&self, ids: &[SketchEntityId]) -> Option<Self> {
        let mut recipe = self.recipe();
        let changed = toggle_primary(&mut recipe, ids) | toggle_extended(&mut recipe, ids);
        changed.then(|| Self::from_recipe(&recipe).ok()).flatten()
    }

    /// Return a new [`SpatialSketch`] with control-polygon visibility toggled for the spline
    /// identified by `entity_id` (either the spline ID or one of its control vertices).
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentSketchId;
    /// use oblikovati_sketch::{Sketch3D, SketchEntityId};
    /// let sketch = Sketch3D::new(DocumentSketchId(1), None, vec![], vec![]).unwrap();
    /// assert!(sketch.toggle_spline_polygon_visibility(SketchEntityId(1)).is_none());
    /// ```
    pub fn toggle_spline_polygon_visibility(&self, entity_id: SketchEntityId) -> Option<Self> {
        let mut recipe = self.recipe();
        let spline = recipe
            .splines
            .iter_mut()
            .find(|s| s.id == entity_id || s.control_vertices.contains(&entity_id))?;
        spline.polygon_visible = !spline.polygon_visible;
        Self::from_recipe(&recipe).ok()
    }
}

fn flip_slice<T>(
    items: &mut [T],
    ids: &[SketchEntityId],
    get: fn(&mut T) -> (SketchEntityId, &mut bool),
) -> bool {
    let mut changed = false;
    for item in items {
        let (id, flag) = get(item);
        if ids.contains(&id) {
            *flag = !*flag;
            changed = true;
        }
    }
    changed
}

fn toggle_primary(r: &mut SpatialSketchRecipe, ids: &[SketchEntityId]) -> bool {
    flip_slice(&mut r.lines, ids, |e| (e.id, &mut e.construction))
        | flip_slice(&mut r.arcs, ids, |e| (e.id, &mut e.construction))
        | flip_slice(&mut r.splines, ids, |e| (e.id, &mut e.construction))
        | flip_slice(&mut r.helices, ids, |e| (e.id, &mut e.construction))
        | flip_slice(&mut r.circles, ids, |e| (e.id, &mut e.construction))
}

fn toggle_extended(r: &mut SpatialSketchRecipe, ids: &[SketchEntityId]) -> bool {
    flip_slice(&mut r.equation_curves, ids, |e| (e.id, &mut e.construction))
        | flip_slice(&mut r.curves_on_face, ids, |e| (e.id, &mut e.construction))
        | flip_slice(&mut r.included_curves, ids, |e| (e.id, &mut e.construction))
        | flip_slice(&mut r.intersection_curves, ids, |e| {
            (e.id, &mut e.construction)
        })
        | flip_slice(&mut r.silhouette_curves, ids, |e| {
            (e.id, &mut e.construction)
        })
}
