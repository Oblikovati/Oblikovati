// SPDX-License-Identifier: GPL-2.0-only
//! Fillet and chamfer of the corner that two lines make.
use super::{append_primitive, definition, entity_id, relation_id};
use crate::sketch::{
    PlanarConstraint, Sketch2D, SketchCornerConstruction, SketchCornerSeed, SketchCornerSize,
    SketchEntityId, SketchError, SketchLineEnd, SketchLineEndpointReport, SketchPointInput,
    SketchPrimitiveCreation,
};
use oblikovati_foundation::RecipeIdAllocator;
use std::collections::BTreeSet;

/// One corner of two lines, and the blend that replaces it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SketchCornerEdit {
    pub lines: [SketchEntityId; 2],
    pub ends: [SketchLineEnd; 2],
    pub size: SketchCornerSize,
    pub construction: bool,
}

impl SketchCornerEdit {
    /// Trim both lines and add the blend curve. The old corner stays as a virtual point on both
    /// lines, thus the dimensions that use it stay valid.
    pub(crate) fn commit(
        &self,
        sketch: &mut Sketch2D,
        constructor: &dyn SketchCornerConstruction,
        residual_bound: f64,
        ids: &mut RecipeIdAllocator,
    ) -> Result<SketchEntityId, SketchError> {
        let mut candidate = sketch.clone();
        let corner = self.corner_points(&candidate)?;
        let seed = constructor
            .construct_corner(corner, self.size, residual_bound)
            .map_err(definition)?;
        let ends = self.detach_both_ends(&mut candidate, seed, ids)?;
        let blend = self.attach_corner_blend(&mut candidate, seed, ends, ids)?;
        *sketch = candidate;
        Ok(blend)
    }

    fn detach_both_ends(
        &self,
        candidate: &mut Sketch2D,
        seed: SketchCornerSeed,
        ids: &mut RecipeIdAllocator,
    ) -> Result<[SketchLineEndpointReport; 2], SketchError> {
        let first = self.detach_end(candidate, 0, seed, ids)?;
        let second = self.detach_end(candidate, 1, seed, ids)?;
        Ok([first, second])
    }

    fn attach_corner_blend(
        &self,
        candidate: &mut Sketch2D,
        seed: SketchCornerSeed,
        ends: [SketchLineEndpointReport; 2],
        ids: &mut RecipeIdAllocator,
    ) -> Result<SketchEntityId, SketchError> {
        let blend = append_primitive(candidate, &self.blend(seed, ends), ids)?;
        self.keep_virtual_corner(candidate, ends.map(|end| end.previous), blend, ids)?;
        if seed.arc.is_some() {
            self.add_tangencies(candidate, blend, ids)?;
        }
        Ok(blend)
    }

    fn corner_points(&self, sketch: &Sketch2D) -> Result<[[f64; 2]; 3], SketchError> {
        if self.lines[0] == self.lines[1] {
            return Err(SketchError::Definition(format!(
                "corner lines {:?}: expected two different lines",
                self.lines
            )));
        }
        let [corner, far] = line_points(sketch, self.lines[0], self.ends[0])?;
        let [other, other_far] = line_points(sketch, self.lines[1], self.ends[1])?;
        if !sketch.points_coincident(corner, other)? {
            return Err(SketchError::Definition(format!(
                "corner points {corner:?} and {other:?}: expected two lines that meet at one point"
            )));
        }
        Ok([
            sketch.point(corner)?.position,
            sketch.point(far)?.position,
            sketch.point(other_far)?.position,
        ])
    }

    fn detach_end(
        &self,
        sketch: &mut Sketch2D,
        side: usize,
        seed: SketchCornerSeed,
        ids: &mut RecipeIdAllocator,
    ) -> Result<SketchLineEndpointReport, SketchError> {
        let (line, end) = (self.lines[side], self.ends[side]);
        sketch
            .replace_line_endpoint(line, end, seed.endpoints[side], &mut || entity_id(ids))
            .map_err(definition)
    }

    fn blend(
        &self,
        seed: SketchCornerSeed,
        ends: [SketchLineEndpointReport; 2],
    ) -> SketchPrimitiveCreation {
        let endpoints = ends.map(|end| SketchPointInput::Owned(end.created));
        blend_primitive(seed.arc, endpoints, self.construction)
    }
}

fn blend_primitive(
    arc: Option<([f64; 2], bool)>,
    endpoints: [SketchPointInput; 2],
    construction: bool,
) -> SketchPrimitiveCreation {
    match arc {
        Some((center, counter_clockwise)) => SketchPrimitiveCreation::Arc {
            center: SketchPointInput::New(center),
            endpoints,
            counter_clockwise,
            construction,
        },
        None => SketchPrimitiveCreation::Line {
            endpoints,
            construction,
            centerline: false,
        },
    }
}

impl SketchCornerEdit {
    fn keep_virtual_corner(
        &self,
        sketch: &mut Sketch2D,
        corners: [SketchEntityId; 2],
        blend: SketchEntityId,
        ids: &mut RecipeIdAllocator,
    ) -> Result<(), SketchError> {
        for (point, line) in corners.into_iter().zip(self.lines) {
            let id = relation_id(ids)?;
            sketch.add_constraint(id, PlanarConstraint::PointOnLine { point, line })?;
            sketch.own_relation(blend, id)?;
        }
        if sketch.coincidence_path(corners[0], corners[1], &BTreeSet::new()) {
            return Ok(());
        }
        let id = relation_id(ids)?;
        sketch.add_constraint(id, PlanarConstraint::Coincident { points: corners })?;
        sketch.own_relation(blend, id)
    }

    fn add_tangencies(
        &self,
        sketch: &mut Sketch2D,
        arc: SketchEntityId,
        ids: &mut RecipeIdAllocator,
    ) -> Result<(), SketchError> {
        for line in self.lines {
            let id = relation_id(ids)?;
            sketch.add_line_tangent(id, line, arc)?;
            sketch.own_relation(arc, id)?;
        }
        Ok(())
    }
}

/// The point at `end` of the line, then the point at the other end.
pub(super) fn line_points(
    sketch: &Sketch2D,
    line: SketchEntityId,
    end: SketchLineEnd,
) -> Result<[SketchEntityId; 2], SketchError> {
    let [first, last] = sketch.line(line)?.endpoints;
    Ok(match end {
        SketchLineEnd::First => [first, last],
        SketchLineEnd::Last => [last, first],
    })
}
