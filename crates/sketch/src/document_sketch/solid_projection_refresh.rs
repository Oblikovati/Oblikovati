// SPDX-License-Identifier: GPL-2.0-only
//! The projections of the edges and vertices of a solid follow the solid (#4430). The caller gives
//! the current curves, because a sketch has no access to a body.

use super::{
    DocumentSketchId, DocumentSketches, PlacedSketch, SketchGeometryProjection,
    SketchProjectionSource, projection_moves::PointMoves,
};
use crate::sketch::{Sketch2D, SketchEntityId, SketchError, SketchPlane};
use std::collections::BTreeMap;

// tol:geometric — two projected places nearer than this (cm) are one place.
pub(crate) const PROJ_MIN_LEN_CM: f64 = 1.0e-5;
// tol:geometric — the ends of a closed projected curve are in this distance (cm).
pub(crate) const PROJ_COLLINEAR_TOL_CM: f64 = 1.0e-4;

/// The curves in the model, in centimeters, for each reference of `sketch.project`.
type ModelStrokes = BTreeMap<String, Vec<Vec<[f64; 3]>>>;

impl DocumentSketches {
    /// The references of all linked edges and vertices, one time each.
    ///
    /// # Example
    /// ```
    /// let sketches = oblikovati_sketch::DocumentSketches::default();
    /// assert!(sketches.solid_projection_refs().is_empty());
    /// ```
    pub fn solid_projection_refs(&self) -> Vec<String> {
        let links = self.sketches.iter().flat_map(|it| &it.geometry_projections);
        let mut refs: Vec<String> = links.filter_map(solid_ref).collect();
        refs.sort();
        refs.dedup();
        refs
    }

    /// The number of sketches with a link to a different sketch or to a solid.
    ///
    /// # Example
    /// ```
    /// let sketches = oblikovati_sketch::DocumentSketches::default();
    /// assert_eq!(sketches.count_linked_sketches(), 0);
    /// ```
    pub fn count_linked_sketches(&self) -> usize {
        let is_linked = |link: &SketchGeometryProjection| {
            let to_sketch = matches!(link.source, SketchProjectionSource::SketchEntity { .. });
            let to_outline = matches!(link.source, SketchProjectionSource::Silhouette { .. });
            to_sketch || to_outline || solid_ref(link).is_some()
        };
        let sketches = self.sketches.iter();
        sketches
            .filter(|it| it.geometry_projections.iter().any(is_linked))
            .count()
    }

    /// Move the linked projections to the current edges and vertices. A link whose edge is not in
    /// `strokes` keeps its last place. The result is the number of moved entities.
    ///
    /// # Example
    /// ```
    /// use std::collections::BTreeMap;
    /// let mut sketches = oblikovati_sketch::DocumentSketches::default();
    /// let moved = sketches.refresh_solid_projections(&BTreeMap::new(), &BTreeMap::new());
    /// assert_eq!(moved, Ok(0));
    /// ```
    pub fn refresh_solid_projections(
        &mut self,
        planes: &BTreeMap<DocumentSketchId, SketchPlane>,
        strokes: &ModelStrokes,
    ) -> Result<usize, SketchError> {
        let mut moved = 0;
        for sketch in &mut self.sketches {
            if let Some(plane) = planes.get(&sketch.id()) {
                let updates = solid_updates(sketch, *plane, strokes)?;
                moved += sketch.move_projected_points(updates)?;
            }
        }
        Ok(moved)
    }
}

fn solid_ref(link: &SketchGeometryProjection) -> Option<String> {
    match &link.source {
        SketchProjectionSource::SolidEdge { key, .. }
        | SketchProjectionSource::SolidVertex { key, .. } => String::from_utf8(key.clone()).ok(),
        _ => None,
    }
}

/// One reference, such as a face, can have more than one curve; its links have the same order.
fn solid_updates(
    sketch: &PlacedSketch,
    plane: SketchPlane,
    strokes: &ModelStrokes,
) -> Result<Vec<PointMoves>, SketchError> {
    let mut used: BTreeMap<String, usize> = BTreeMap::new();
    let mut updates = Vec::new();
    let links = sketch.geometry_projections.iter();
    for (link, source) in links.filter_map(|link| Some((link, solid_ref(link)?))) {
        let number = used.entry(source.clone()).or_default();
        let stroke = strokes.get(&source).and_then(|all| all.get(*number));
        *number += 1;
        if let Some(stroke) = stroke {
            let places = places_on_plane(plane, stroke)?;
            updates.extend(solid_update(&sketch.geometry, link, &places));
        }
    }
    Ok(updates)
}

/// `None` when the new curve has a different kind, for example a line that is now a point.
fn solid_update(
    geometry: &Sketch2D,
    link: &SketchGeometryProjection,
    places: &[[f64; 2]],
) -> Option<PointMoves> {
    let ids = defining_points(geometry, link.entity)?;
    let places = match geometry.spline(link.entity) {
        Ok(_) => fit_places(places, ids.len()),
        Err(_) if ids.len() == 2 => vec![*places.first()?, *places.last()?],
        Err(_) => places.to_vec(),
    };
    let is_curve = ids.len() == 1 || places.first() != places.last();
    (places.len() == ids.len() && is_curve).then(|| PointMoves {
        points: ids.into_iter().zip(places).collect(),
        ground: link.ground_constraint,
    })
}

fn defining_points(geometry: &Sketch2D, entity: SketchEntityId) -> Option<Vec<SketchEntityId>> {
    if geometry.point(entity).is_ok() {
        return Some(vec![entity]);
    }
    if let Ok(line) = geometry.line(entity) {
        return Some(line.endpoints.to_vec());
    }
    let spline = geometry.spline(entity).ok()?;
    Some(spline.points().to_vec())
}

/// The places of a curve of the model on the plane, without equal neighbors.
pub(crate) fn places_on_plane(
    plane: SketchPlane,
    stroke: &[[f64; 3]],
) -> Result<Vec<[f64; 2]>, SketchError> {
    let mut places: Vec<[f64; 2]> = Vec::with_capacity(stroke.len());
    for place in stroke {
        let place = plane.to_sketch(*place)?;
        let is_new = |last: &[f64; 2]| distance(*last, place) >= PROJ_MIN_LEN_CM;
        if places.last().is_none_or(is_new) {
            places.push(place);
        }
    }
    Ok(places)
}

/// At most `limit` fit points at equal steps; a closed curve does not repeat its first point.
pub(crate) fn fit_places(places: &[[f64; 2]], limit: usize) -> Vec<[f64; 2]> {
    let open = if is_closed(places) {
        &places[..places.len() - 1]
    } else {
        places
    };
    if open.len() <= limit || limit < 2 {
        return open.to_vec();
    }
    let last = open.len() - 1;
    (0..limit).map(|i| open[i * last / (limit - 1)]).collect()
}

pub(crate) fn is_closed(places: &[[f64; 2]]) -> bool {
    places.len() >= 4 && distance(places[0], places[places.len() - 1]) < PROJ_COLLINEAR_TOL_CM
}

pub(crate) fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

#[cfg(test)]
#[path = "solid_projection_refresh_tests.rs"]
mod tests;
