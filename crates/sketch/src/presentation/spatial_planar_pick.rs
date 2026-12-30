// SPDX-License-Identifier: GPL-2.0-only
//! Which points and curves of the visible 2D sketches are at the cursor (#4430).

use crate::{
    document_sketch::{DocumentSketchId, DocumentSketches, PlacedSketch, SketchPlacement},
    kernel::planar_curve::{PlanarPickOptionsV1, sketch::SketchPickQuery},
    sketch::{Sketch2D, SketchPlane},
};

/// tol:angular - the view line must not be parallel to the plane of a sketch.
const MIN_SIGHT_COSINE: f64 = 1.0e-9;

/// Finds the plane of a sketch on a face or on a work plane, which only the model knows.
type PlaneOf<'a> = &'a dyn Fn(&PlacedSketch) -> Option<SketchPlane>;

impl DocumentSketches {
    /// All curves of the visible 2D sketches that a click on the view line `line` can select, each
    /// with its sketch, the name of the sketch, and the answer of `near`. `near` gives the
    /// distance of a position from the line when a click there selects it. `planes` finds the
    /// plane of a sketch on a face or on a work plane.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::DocumentSketches;
    /// let sketches = DocumentSketches::default();
    /// let line = [[0.0, 0.0, 9.0], [0.0, 0.0, -1.0]];
    /// assert!(sketches.visible_planar_curves_at(line, &|_| None, |_| Some(0.0)).is_empty());
    /// ```
    pub fn visible_planar_curves_at(
        &self,
        line: [[f64; 3]; 2],
        planes: PlaneOf<'_>,
        near: impl Fn([f64; 3]) -> Option<f64>,
    ) -> Vec<(DocumentSketchId, String, u64, f64)> {
        let mut found = Vec::new();
        for (placed, plane) in self.planar_places(planes) {
            let hits = curves_near(placed.geometry(), plane, line, &near);
            let name = placed.name();
            found.extend(hits.map(|(id, distance)| (placed.id(), name.to_owned(), id, distance)));
        }
        found
    }

    /// The nearest point of each visible 2D sketch within `near`, with its position. The newest one
    /// of the points at one place comes first, because the oldest one is the origin of the sketch.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::DocumentSketches;
    /// let sketches = DocumentSketches::default();
    /// assert!(sketches.visible_planar_points_at(&|_| None, |_| Some(0.0)).is_empty());
    /// ```
    pub fn visible_planar_points_at(
        &self,
        planes: PlaneOf<'_>,
        near: impl Fn([f64; 3]) -> Option<f64>,
    ) -> Vec<(DocumentSketchId, String, u64, [f64; 3])> {
        let places = self.planar_places(planes);
        let hits = places.filter_map(|(placed, plane)| {
            let (id, at) = nearest_point(placed.geometry(), plane, &near)?;
            Some((placed.id(), placed.name().to_owned(), id, at))
        });
        hits.collect()
    }

    fn planar_places<'a>(
        &'a self,
        planes: PlaneOf<'a>,
    ) -> impl Iterator<Item = (&'a PlacedSketch, SketchPlane)> {
        let shown = self.sketches().iter().filter(|placed| placed.visible());
        shown.filter_map(move |placed| Some((placed, plane_of(placed, planes)?)))
    }
}

fn plane_of(placed: &PlacedSketch, planes: PlaneOf<'_>) -> Option<SketchPlane> {
    match placed.placement() {
        SketchPlacement::Fixed(plane) => Some(plane),
        SketchPlacement::OriginPlane(origin) => Some(SketchPlane::from_origin(origin)),
        SketchPlacement::WorkPlane(_) | SketchPlacement::Face(_) => planes(placed),
        SketchPlacement::WrappedCylinder(_) => None,
    }
}

/// A curve that the kernel cannot measure has no click, and the other ones keep theirs.
fn curves_near(
    sketch: &Sketch2D,
    plane: SketchPlane,
    line: [[f64; 3]; 2],
    near: impl Fn([f64; 3]) -> Option<f64>,
) -> impl Iterator<Item = (u64, f64)> {
    let query = plane_position(plane, line)
        .and_then(|at| SketchPickQuery::new(sketch, at, PlanarPickOptionsV1::default()).ok());
    let entities = sketch.entity_ids().iter();
    entities.filter_map(move |id| {
        let found = query.as_ref()?.candidate(*id).ok()?;
        found.curve.as_ref()?;
        let at = plane.to_model(found.position).ok()?;
        Some((id.0, near(at)?))
    })
}

/// Where the view line meets the plane, in the coordinates of the sketch.
fn plane_position(plane: SketchPlane, [origin, direction]: [[f64; 3]; 2]) -> Option<[f64; 2]> {
    let frame = plane.recipe();
    let [x, y] = [frame.x_axis, frame.y_axis];
    let normal = plane.normal();
    let slope = crate::vec3::dot(normal, direction);
    if slope.abs() < MIN_SIGHT_COSINE {
        return None;
    }
    let side = |from: [f64; 3]| [0, 1, 2].map(|i| from[i] - frame.origin[i]);
    let reach = -crate::vec3::dot(normal, side(origin)) / slope;
    let at = side([0, 1, 2].map(|i| origin[i] + direction[i] * reach));
    Some([crate::vec3::dot(at, x), crate::vec3::dot(at, y)])
}

fn nearest_point(
    sketch: &Sketch2D,
    plane: SketchPlane,
    near: &impl Fn([f64; 3]) -> Option<f64>,
) -> Option<(u64, [f64; 3])> {
    let hidden = sketch.hidden_control_vertices();
    let points = sketch.points().iter().filter(|it| !hidden.contains(&it.id));
    let hits = points.filter_map(|point| {
        let at = plane.to_model(point.position).ok()?;
        Some((near(at)?, point.id.0, at))
    });
    let first = hits.min_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)));
    first.map(|(_, id, at)| (id, at))
}
