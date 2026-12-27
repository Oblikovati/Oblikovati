// SPDX-License-Identifier: GPL-2.0-only
use super::{SketchEntityId, SketchError, SketchPointInput, SketchPrimitiveCreation};
/// An indexed line or arc; adjacent members can share defining points.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SketchPathMember {
    Line([usize; 2]),
    Arc {
        center: usize,
        endpoints: [usize; 2],
        counter_clockwise: bool,
    },
}

impl SketchPathMember {
    /// Convert this path member into a primitive creation request referencing `points`.
    pub fn primitive(
        self,
        points: &[SketchEntityId],
        construction: bool,
        centerline: bool,
    ) -> Result<SketchPrimitiveCreation, SketchError> {
        match self {
            Self::Line(ends) => line_primitive(points, ends, construction, centerline),
            Self::Arc {
                center,
                endpoints,
                counter_clockwise,
            } => arc_primitive(points, center, endpoints, counter_clockwise, construction),
        }
    }
}

fn line_primitive(
    points: &[SketchEntityId],
    [a, b]: [usize; 2],
    construction: bool,
    centerline: bool,
) -> Result<SketchPrimitiveCreation, SketchError> {
    let pt = |i| indexed_entity(points, i).map(SketchPointInput::Owned);
    Ok(SketchPrimitiveCreation::Line {
        endpoints: [pt(a)?, pt(b)?],
        construction,
        centerline,
    })
}

fn arc_primitive(
    points: &[SketchEntityId],
    center: usize,
    [a, b]: [usize; 2],
    counter_clockwise: bool,
    construction: bool,
) -> Result<SketchPrimitiveCreation, SketchError> {
    let pt = |i| indexed_entity(points, i).map(SketchPointInput::Owned);
    Ok(SketchPrimitiveCreation::Arc {
        center: pt(center)?,
        endpoints: [pt(a)?, pt(b)?],
        counter_clockwise,
        construction,
    })
}
/// Resolve `index` in `ids`, returning a definition error when out of bounds.
pub fn indexed_entity(ids: &[SketchEntityId], index: usize) -> Result<SketchEntityId, SketchError> {
    ids.get(index).copied().ok_or_else(|| {
        SketchError::Definition(format!(
            "placement index {index}: expected an index below {}",
            ids.len()
        ))
    })
}
