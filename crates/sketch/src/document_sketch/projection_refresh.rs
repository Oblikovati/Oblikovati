// SPDX-License-Identifier: GPL-2.0-only
//! Associative re-projection of 2D sketch-to-sketch `SketchGeometryProjection` entities (#4430).

use super::{
    DocumentSketchId, DocumentSketches, PlacedSketch, SketchGeometryProjection,
    SketchProjectionSource,
    projected_shape::{ProjectedShape, SketchToPlane},
    projection_moves::ReserveEntity,
};
use crate::sketch::{SketchError, SketchPlane};
use std::collections::BTreeMap;

type SketchPlanes = BTreeMap<DocumentSketchId, SketchPlane>;

impl DocumentSketches {
    /// Re-project all associative `SketchProjectionSource::SketchEntity` records across all
    /// sketches whose source sketch geometry changed (e.g. after a parameter edit).
    ///
    /// `reserve` gives the identities of the points that a spline gets when its source has more
    /// points than before. Returns the number of projected entities that changed.
    ///
    /// # Examples
    /// ```
    /// use oblikovati_foundation::RecipeIdAllocator;
    /// use oblikovati_sketch::{DocumentSketches, SketchEntityId};
    /// use std::collections::BTreeMap;
    /// let (mut sketches, mut ids) = (DocumentSketches::default(), RecipeIdAllocator::default());
    /// let mut reserve = || ids.allocate().map(SketchEntityId);
    /// let changed = sketches.refresh_sketch_entity_projections(&BTreeMap::new(), &mut reserve);
    /// assert_eq!(changed, Ok(0));
    /// ```
    pub fn refresh_sketch_entity_projections(
        &mut self,
        planes: &SketchPlanes,
        reserve: ReserveEntity<'_>,
    ) -> Result<usize, SketchError> {
        let mut changed = 0;
        for index in 0..self.sketches.len() {
            for (record, shape) in self.source_shapes(index, planes)? {
                let moved = self.sketches[index].move_projection(record, shape, reserve)?;
                changed += usize::from(moved);
            }
        }
        Ok(changed)
    }

    /// The current shape of each projected entity of one sketch, with the place of its record.
    fn source_shapes(
        &self,
        index: usize,
        planes: &SketchPlanes,
    ) -> Result<Vec<(usize, ProjectedShape)>, SketchError> {
        let placed = &self.sketches[index];
        let links = placed.geometry_projections.iter().enumerate();
        let links: Vec<_> = links.filter(|(_, it)| is_of_sketch_entity(it)).collect();
        let target = (!links.is_empty()).then(|| current_plane_of(placed, planes));
        let Some(target) = target.flatten() else {
            return Ok(Vec::new());
        };
        let shapes = links.into_iter().map(|(record, link)| {
            let shape = self.source_shape((placed.id(), target), link, planes)?;
            Ok(shape.map(|shape| (record, shape)))
        });
        shapes.filter_map(Result::transpose).collect()
    }

    /// `None` when the source is gone; the projection then keeps its last place.
    fn source_shape(
        &self,
        (owner, target): (DocumentSketchId, SketchPlane),
        link: &SketchGeometryProjection,
        planes: &SketchPlanes,
    ) -> Result<Option<ProjectedShape>, SketchError> {
        let SketchProjectionSource::SketchEntity { sketch, entity } = link.source else {
            return Ok(None);
        };
        let source = self.get(sketch).ok().filter(|_| sketch != owner);
        let plane = source.and_then(|source| current_plane_of(source, planes));
        let (Some(source), Some(plane)) = (source, plane) else {
            return Ok(None);
        };
        SketchToPlane::new(source.geometry(), plane, target).shape(entity)
    }
}

fn is_of_sketch_entity(link: &SketchGeometryProjection) -> bool {
    matches!(link.source, SketchProjectionSource::SketchEntity { .. })
}

fn current_plane_of(placed: &PlacedSketch, planes: &SketchPlanes) -> Option<SketchPlane> {
    let plane = planes.get(&placed.id()).copied();
    plane.or_else(|| placed.plane(None).ok())
}
