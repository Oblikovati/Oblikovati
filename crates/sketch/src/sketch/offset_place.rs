// SPDX-License-Identifier: GPL-2.0-only
//! The offset of a chain as new geometry of its sketch (#4430).

use super::{
    LineRelation, PlanarConstraint, Sketch2D, SketchConstraintId, SketchEllipse2D, SketchEntityId,
    SketchError,
    offset_chain::{ChainCurve, ChainShape, OffsetChain, OffsetShape},
};
use std::collections::BTreeMap;

/// The next free identity of the document.
type NewId<'a> = &'a mut dyn FnMut() -> Result<SketchEntityId, SketchError>;

impl OffsetChain {
    /// Add the curves at `offset` from the chain to `sketch`, positive on the left side; returns
    /// one curve for each curve of the chain. The curves are ordinary geometry. With
    /// `associated`, lines stay parallel at one distance and round curves keep the center of their source. The
    /// sketch stays unchanged when no such curves exist.
    pub(crate) fn place(
        &self,
        sketch: &mut Sketch2D,
        (offset, associated): (f64, bool),
        new_id: NewId<'_>,
    ) -> Result<Vec<SketchEntityId>, SketchError> {
        let shapes = self.shapes_at(offset)?;
        let mut placement = Placement::new(sketch.clone(), associated, new_id);
        let mut made = Vec::with_capacity(shapes.len());
        for ((curve, shape), corners) in self.curves.iter().zip(shapes).zip(self.corner_numbers()) {
            made.push(placement.add_beside(curve, shape, corners)?);
        }
        *sketch = placement.sketch;
        Ok(made)
    }
}

struct Placement<'a> {
    sketch: Sketch2D,
    /// The new point at each corner.
    corners: BTreeMap<usize, SketchEntityId>,
    associated: bool,
    /// The first source line and its offset; the dimension of the distance is between them.
    first_lines: Option<[SketchEntityId; 2]>,
    new_id: NewId<'a>,
}

impl<'a> Placement<'a> {
    fn new(sketch: Sketch2D, associated: bool, new_id: NewId<'a>) -> Self {
        Self {
            sketch,
            corners: BTreeMap::new(),
            associated,
            first_lines: None,
            new_id,
        }
    }

    fn add_beside(
        &mut self,
        source: &ChainCurve,
        shape: OffsetShape,
        corners: [usize; 2],
    ) -> Result<SketchEntityId, SketchError> {
        let id = self.add(&source.shape, shape, corners)?;
        if self.associated && matches!(source.shape, ChainShape::Line(_)) {
            self.keep_parallel([source.id, id])?;
            self.keep_distance([source.id, id])?;
        }
        Ok(id)
    }

    fn add(
        &mut self,
        source: &ChainShape,
        shape: OffsetShape,
        corners: [usize; 2],
    ) -> Result<SketchEntityId, SketchError> {
        let center = self.center_of(source)?;
        let ends = self.ends_of(&shape, corners)?;
        let id = (self.new_id)()?;
        match (ends, center) {
            (Some(ends), None) => self.sketch.add_line(id, ends)?,
            (Some(ends), Some(center)) => {
                let ccw = matches!(source, ChainShape::Arc { ccw: true, .. });
                self.sketch.add_arc(id, center, ends, ccw)?;
            }
            (None, center) => self.add_closed(id, center, (source, shape))?,
        }
        Ok(id)
    }

    fn add_closed(
        &mut self,
        id: SketchEntityId,
        center: Option<SketchEntityId>,
        (source, shape): (&ChainShape, OffsetShape),
    ) -> Result<(), SketchError> {
        match (shape, center, source) {
            (OffsetShape::Circle(radius), Some(at), _) => self.sketch.add_circle(id, at, radius),
            (OffsetShape::Ellipse(radii), Some(at), ChainShape::Ellipse(old, _)) => {
                let ellipse = SketchEllipse2D::new(id, at, old.major_axis(), radii)?;
                self.sketch.add_ellipse(ellipse)
            }
            (shape, ..) => Err(wrong_kind(&shape, source)),
        }
    }

    /// The points at the two ends of an open curve.
    fn ends_of(
        &mut self,
        shape: &OffsetShape,
        corners: [usize; 2],
    ) -> Result<Option<[SketchEntityId; 2]>, SketchError> {
        let (OffsetShape::Line(ends) | OffsetShape::Arc(ends)) = shape else {
            return Ok(None);
        };
        let start = self.corner(corners[0], ends[0])?;
        Ok(Some([start, self.corner(corners[1], ends[1])?]))
    }

    /// The center of a round source, or a new point at its position.
    fn center_of(&mut self, source: &ChainShape) -> Result<Option<SketchEntityId>, SketchError> {
        let (center, at) = match source {
            ChainShape::Line(_) => return Ok(None),
            ChainShape::Circle { center, at, .. } | ChainShape::Arc { center, at, .. } => {
                (*center, *at)
            }
            ChainShape::Ellipse(ellipse, at) => (ellipse.center(), *at),
        };
        if self.associated {
            return Ok(Some(center));
        }
        self.point(at).map(Some)
    }

    fn corner(&mut self, number: usize, at: [f64; 2]) -> Result<SketchEntityId, SketchError> {
        if let Some(point) = self.corners.get(&number) {
            return Ok(*point);
        }
        let point = self.point(at)?;
        self.corners.insert(number, point);
        Ok(point)
    }

    fn point(&mut self, at: [f64; 2]) -> Result<SketchEntityId, SketchError> {
        let id = (self.new_id)()?;
        self.sketch.add_defining_point(id, at)?;
        Ok(id)
    }

    fn keep_parallel(&mut self, lines: [SketchEntityId; 2]) -> Result<(), SketchError> {
        let id = SketchConstraintId((self.new_id)()?.0);
        let relation = LineRelation::Parallel;
        let relation = PlanarConstraint::Lines { lines, relation };
        self.sketch.add_constraint(id, relation)
    }

    /// Each line after the first one keeps the distance of the first one.
    fn keep_distance(&mut self, lines: [SketchEntityId; 2]) -> Result<(), SketchError> {
        let Some(first) = self.first_lines else {
            self.first_lines = Some(lines);
            return Ok(());
        };
        let relation = self.sketch.equal_offset_relation(first, lines)?;
        let id = SketchConstraintId((self.new_id)()?.0);
        self.sketch.add_constraint(id, relation)
    }
}

fn wrong_kind(shape: &OffsetShape, source: &ChainShape) -> SketchError {
    SketchError::Definition(format!(
        "offset curve {shape:?}: expected the kind of its source {source:?}"
    ))
}
