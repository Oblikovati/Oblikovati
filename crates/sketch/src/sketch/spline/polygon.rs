// SPDX-License-Identifier: GPL-2.0-only
//! The control vertices that go out of view with their control polygon (#4430).
use super::{SketchSpline2D, SketchSplineKind};
use crate::sketch::{Sketch2D, SketchEntityId};
use std::collections::BTreeSet;

impl Sketch2D {
    /// The vertices that only a hidden control polygon showed. The ends of an open spline are on
    /// the curve, and a vertex that another curve uses stays in view with that curve.
    /// Example: `sketch.hidden_control_vertices().contains(&vertex)`.
    pub fn hidden_control_vertices(&self) -> BTreeSet<SketchEntityId> {
        self.vertices_only_of(hides_vertices)
    }

    /// The vertices beside the curve of the control spline `spline` that no other curve uses; an
    /// entity of another kind has none. Example: `sketch.vertices_beside(spline).len()`.
    pub(crate) fn vertices_beside(&self, spline: SketchEntityId) -> BTreeSet<SketchEntityId> {
        self.vertices_only_of(|it| it.id() == spline && it.kind() == SketchSplineKind::Control)
    }

    fn vertices_only_of(
        &self,
        takes: impl Fn(&SketchSpline2D) -> bool,
    ) -> BTreeSet<SketchEntityId> {
        let splines = self.splines.iter().filter(|spline| takes(spline));
        let mut vertices: BTreeSet<_> = splines.clone().flat_map(vertices_off_curve).collect();
        if vertices.is_empty() {
            return vertices;
        }
        let owners: BTreeSet<_> = splines.map(SketchSpline2D::id).collect();
        let mut shared = BTreeSet::new();
        self.collect_curve_points(|id| !owners.contains(&id), true, &mut shared);
        vertices.retain(|vertex| !shared.contains(vertex));
        vertices
    }
}

fn hides_vertices(spline: &SketchSpline2D) -> bool {
    spline.kind() == SketchSplineKind::Control && !spline.polygon_visible()
}

fn vertices_off_curve(spline: &SketchSpline2D) -> Vec<SketchEntityId> {
    let points = spline.points();
    let ends = [points.first(), points.last()];
    let on_curve = |id: &SketchEntityId| !spline.closed() && ends.contains(&Some(id));
    points.iter().copied().filter(|id| !on_curve(id)).collect()
}

#[cfg(test)]
#[path = "polygon_tests.rs"]
mod tests;
