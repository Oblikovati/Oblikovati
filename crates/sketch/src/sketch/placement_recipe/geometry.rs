// SPDX-License-Identifier: GPL-2.0-only
use super::super::{
    SketchEntityId, SketchError, SketchPathMember, SketchPointInput, SketchPrimitiveCreation,
    path_member::indexed_entity,
};
/// Indexed placement geometry; a closed circle has no artificial path endpoints.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SketchPlacementGeometry {
    Point(usize),
    Path(SketchPathMember),
    Ellipse {
        center: usize,
        major_axis: [f64; 2],
        radii: [f64; 2],
    },
    Circle {
        center: usize,
        radius: f64,
    },
}
pub enum PlacementPrimitive {
    Point(SketchEntityId),
    Curve(SketchPrimitiveCreation),
}
impl SketchPlacementGeometry {
    /// Resolve this placement geometry entry into a point or curve primitive creation request.
    pub fn primitive(
        self,
        points: &[SketchEntityId],
        construction: bool,
        centerline: bool,
    ) -> Result<PlacementPrimitive, SketchError> {
        if centerline && !matches!(self, Self::Path(SketchPathMember::Line(_))) {
            return Err(SketchError::Definition(format!(
                "placement geometry {self:?}, centerline {centerline}: expected a line for an axis role"
            )));
        }
        let primitive = match self {
            Self::Point(index) => {
                if construction {
                    return Err(SketchError::Definition(format!(
                        "placement point {index}, construction {construction}: expected false because points have no curve role"
                    )));
                }
                return Ok(PlacementPrimitive::Point(indexed_entity(points, index)?));
            }
            Self::Ellipse {
                center,
                major_axis,
                radii,
            } => Ok(SketchPrimitiveCreation::Ellipse {
                center: SketchPointInput::Owned(indexed_entity(points, center)?),
                major_axis,
                radii,
                construction,
            }),
            Self::Path(path) => path.primitive(points, construction, centerline),
            Self::Circle { center, radius } => Ok(SketchPrimitiveCreation::Circle {
                center: SketchPointInput::Owned(indexed_entity(points, center)?),
                radius,
                construction,
            }),
        }?;
        Ok(PlacementPrimitive::Curve(primitive))
    }
}

pub(super) fn chain_members(count: usize, closed: bool) -> Vec<super::SketchPlacementMember> {
    super::super::chain_layout::line_chain_indices(count, closed)
        .map(|endpoints| super::SketchPlacementMember {
            centerline: false,
            geometry: SketchPlacementGeometry::Path(SketchPathMember::Line(endpoints)),
            construction: false,
        })
        .collect()
}
