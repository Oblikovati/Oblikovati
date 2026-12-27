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
        if let Self::Point(index) = self {
            return resolve_point_primitive(points, index, construction);
        }
        self.curve_primitive(points, construction, centerline)
            .map(PlacementPrimitive::Curve)
    }

    fn curve_primitive(
        self,
        points: &[SketchEntityId],
        construction: bool,
        centerline: bool,
    ) -> Result<SketchPrimitiveCreation, SketchError> {
        match self {
            Self::Ellipse {
                center,
                major_axis,
                radii,
            } => ellipse_primitive(points, center, major_axis, radii, construction),
            Self::Path(path) => path.primitive(points, construction, centerline),
            Self::Circle { center, radius } => {
                circle_primitive(points, center, radius, construction)
            }
            Self::Point(_) => unreachable!("points handled in primitive"),
        }
    }
}

fn circle_primitive(
    points: &[SketchEntityId],
    center: usize,
    radius: f64,
    construction: bool,
) -> Result<SketchPrimitiveCreation, SketchError> {
    let center = SketchPointInput::Owned(indexed_entity(points, center)?);
    Ok(SketchPrimitiveCreation::Circle {
        center,
        radius,
        construction,
    })
}

fn ellipse_primitive(
    points: &[SketchEntityId],
    center: usize,
    major_axis: [f64; 2],
    radii: [f64; 2],
    construction: bool,
) -> Result<SketchPrimitiveCreation, SketchError> {
    let center = SketchPointInput::Owned(indexed_entity(points, center)?);
    Ok(SketchPrimitiveCreation::Ellipse {
        center,
        major_axis,
        radii,
        construction,
    })
}

fn resolve_point_primitive(
    points: &[SketchEntityId],
    index: usize,
    construction: bool,
) -> Result<PlacementPrimitive, SketchError> {
    if construction {
        return Err(SketchError::Definition(format!(
            "placement point {index}, construction {construction}: expected false because points have no curve role"
        )));
    }
    Ok(PlacementPrimitive::Point(indexed_entity(points, index)?))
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
