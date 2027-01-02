// SPDX-License-Identifier: GPL-2.0-only
//! The curves of `sketch.projectSilhouette` follow the model (#4405). The caller gives the current
//! outline, because a sketch has no access to a body.

use super::{
    DocumentSketchId, DocumentSketches, PlacedSketch, SketchProjectionSource,
    projected_shape::ProjectedShape, projection_moves::ReserveEntity,
};
use crate::sketch::{Sketch2D, SketchEntityId, SketchError};
use oblikovati_foundation::PlanarCurve;

impl PlacedSketch {
    /// The requests of the silhouettes in this sketch, one time each, in the order of the commands.
    ///
    /// # Example
    /// ```
    /// let sketches = oblikovati_sketch::DocumentSketches::default();
    /// assert!(sketches.sketches().iter().all(|it| it.silhouette_requests().is_empty()));
    /// ```
    pub fn silhouette_requests(&self) -> Vec<String> {
        let mut requests: Vec<String> = Vec::new();
        for (_, request, ..) in self.silhouette_links() {
            if !requests.iter().any(|known| known == request) {
                requests.push(request.to_owned());
            }
        }
        requests
    }

    /// The record, the request, the position in the outline, and the number of its curves. A curve
    /// that the user deleted is absent.
    fn silhouette_links(&self) -> impl Iterator<Item = (usize, &str, usize, usize)> {
        let records = self.geometry_projections.iter().enumerate();
        records.filter_map(|(record, link)| {
            let SketchProjectionSource::Silhouette {
                request,
                index,
                count,
            } = &link.source
            else {
                return None;
            };
            self.geometry.entity_kind(link.entity).ok()?;
            Some((record, request.as_str(), *index as usize, *count as usize))
        })
    }
}

impl DocumentSketches {
    /// Move the curves of one silhouette to the current outline. The result is the number of moved
    /// curves. An outline with a different number or a different type of curves is an error, because
    /// the relations of the user are on the old curves.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{DocumentSketchId, DocumentSketches, SketchEntityId};
    /// let mut sketches = DocumentSketches::default();
    /// let mut reserve = || Ok(SketchEntityId(1));
    /// let moved = sketches.follow_silhouette(DocumentSketchId(1), "{}", &[], &mut reserve);
    /// assert!(moved.is_err(), "the sketch is absent");
    /// ```
    pub fn follow_silhouette(
        &mut self,
        id: DocumentSketchId,
        request: &str,
        outline: &[PlanarCurve],
        reserve: ReserveEntity<'_>,
    ) -> Result<usize, SketchError> {
        let index = self.index(id)?;
        let sketch = &mut self.sketches[index];
        let mut moved = 0;
        for (record, shape) in sketch.shapes_of_outline(request, outline)? {
            moved += usize::from(sketch.move_projection(record, shape, reserve)?);
        }
        Ok(moved)
    }
}

impl PlacedSketch {
    /// The new shape of each curve of one silhouette, with the place of its record.
    fn shapes_of_outline(
        &self,
        request: &str,
        outline: &[PlanarCurve],
    ) -> Result<Vec<(usize, ProjectedShape)>, SketchError> {
        let links = self.silhouette_links().filter(|link| link.1 == request);
        let shapes = links.map(|(record, _, at, count)| {
            let curve = outline.get(at).filter(|_| outline.len() == count);
            let curve = curve.ok_or_else(|| {
                changed_outline(format!("{} curves, expected {count}", outline.len()))
            })?;
            Ok((record, self.shape_for(record, curve)?))
        });
        shapes.collect()
    }

    fn shape_for(&self, record: usize, curve: &PlanarCurve) -> Result<ProjectedShape, SketchError> {
        let shape = ProjectedShape::of_outline(curve);
        let entity = self.geometry_projections[record].entity;
        if !has_kind_of(&self.geometry, entity, &shape) {
            let now = format!("no curve like entity {}", entity.0);
            return Err(changed_outline(now));
        }
        Ok(shape)
    }
}

fn changed_outline(now: String) -> SketchError {
    SketchError::Definition(format!(
        "the silhouette has now {now}; delete its curves and project the silhouette again"
    ))
}

/// A circle and an ellipse change into each other, and each other curve keeps its type.
fn has_kind_of(geometry: &Sketch2D, entity: SketchEntityId, shape: &ProjectedShape) -> bool {
    match shape {
        ProjectedShape::Point(_) => geometry.point(entity).is_ok(),
        ProjectedShape::Line(_) => geometry.line(entity).is_ok(),
        ProjectedShape::Arc(..) => geometry.arc(entity).is_ok(),
        ProjectedShape::Spline(_) => geometry.spline(entity).is_ok(),
        ProjectedShape::Circle { .. } | ProjectedShape::Ellipse(..) => {
            geometry.circle(entity).is_ok() || geometry.ellipse(entity).is_ok()
        }
    }
}

#[cfg(test)]
#[path = "silhouette_links_tests.rs"]
mod tests;
