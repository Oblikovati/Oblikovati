// SPDX-License-Identifier: GPL-2.0-only
//! The [`PartFeatureKind`] that a feature definition has.

use crate::{
    feature::{
        part::PartFeatureDefinition, work_axis::WorkAxisConstruction,
        work_plane::WorkPlaneExtendedDefinition, work_point::WorkPointConstruction,
    },
    features::PartFeatureKind,
};

pub(super) const fn solid_kind_from_def(def: &PartFeatureDefinition) -> Option<PartFeatureKind> {
    match sketch_solid_kind(def) {
        None => dressup_and_pattern_kind(def),
        found => found,
    }
}

const fn sketch_solid_kind(def: &PartFeatureDefinition) -> Option<PartFeatureKind> {
    use PartFeatureDefinition as D;
    match def {
        D::SketchPrism(_) => Some(PartFeatureKind::Extrude),
        D::SketchRevolve(_) => Some(PartFeatureKind::Revolve),
        D::SketchSweep(_) => Some(PartFeatureKind::Sweep),
        D::SketchLoft(_) => Some(PartFeatureKind::Loft),
        D::SketchCoil(_) => Some(PartFeatureKind::Coil),
        D::SketchEmboss(_) => Some(PartFeatureKind::Emboss),
        D::SketchRib(_) => Some(PartFeatureKind::Rib),
        D::Unwrap(_) => Some(PartFeatureKind::Unwrap),
        D::Fillet(_) => Some(PartFeatureKind::Fillet),
        D::Chamfer(_) => Some(PartFeatureKind::Chamfer),
        D::Draft(_) => Some(PartFeatureKind::Draft),
        D::Hole(_) => Some(PartFeatureKind::Hole),
        D::Shell(_) => Some(PartFeatureKind::Shell),
        D::ThickenOffset(_) => Some(PartFeatureKind::ThickenOffset),
        _ => None,
    }
}

const fn dressup_and_pattern_kind(def: &PartFeatureDefinition) -> Option<PartFeatureKind> {
    use PartFeatureDefinition as D;
    match def {
        D::Combine(_) => Some(PartFeatureKind::Combine),
        D::Split(_) => Some(PartFeatureKind::Split),
        D::DirectEdit(_) => Some(PartFeatureKind::DirectEdit),
        D::DeleteFace(_) => Some(PartFeatureKind::DeleteFace),
        D::ReplaceFace(_) => Some(PartFeatureKind::ReplaceFace),
        D::Sculpt(_) => Some(PartFeatureKind::Sculpt),
        D::MoveBody(_) => Some(PartFeatureKind::MoveBody),
        D::DeleteBody(_) => Some(PartFeatureKind::DeleteBody),
        D::RectangularPattern(_) => Some(PartFeatureKind::RectangularPattern),
        D::CircularPattern(_) => Some(PartFeatureKind::CircularPattern),
        D::Mirror(_) => Some(PartFeatureKind::Mirror),
        D::SketchDrivenPattern(_) => Some(PartFeatureKind::SketchDrivenPattern),
        _ => utility_feature_kind(def),
    }
}

const fn utility_feature_kind(def: &PartFeatureDefinition) -> Option<PartFeatureKind> {
    use PartFeatureDefinition as D;
    match def {
        D::Thread(_) => Some(PartFeatureKind::Thread),
        D::Slot(_) => Some(PartFeatureKind::Slot),
        D::Finish(_) => Some(PartFeatureKind::Finish),
        D::Mark(_) => Some(PartFeatureKind::Mark),
        D::BendPart(_) => Some(PartFeatureKind::BendPart),
        D::Ucs(_) => Some(PartFeatureKind::Ucs),
        D::IMate(_) => Some(PartFeatureKind::IMate),
        D::Simplify(_) => Some(PartFeatureKind::Simplify),
        D::RepairBodies(_) => Some(PartFeatureKind::RepairBodies),
        D::ZeroTransforms(_) => Some(PartFeatureKind::ZeroTransforms),
        D::FitMeshFace(_) => Some(PartFeatureKind::FitMeshFace),
        D::CopyObject(_) => Some(PartFeatureKind::CopyObject),
        D::DerivedPart(_) => Some(PartFeatureKind::DerivedPart),
        D::SketchDecal(_) => Some(PartFeatureKind::Decal),
        _ => None,
    }
}

pub(super) fn datum_kind_from_def(def: &PartFeatureDefinition) -> Option<PartFeatureKind> {
    use PartFeatureDefinition as D;
    match def {
        D::Fixed(_) | D::Offset { .. } => Some(PartFeatureKind::WorkPlaneOffset),
        D::ParallelThroughPoint(_) => Some(PartFeatureKind::WorkPlaneParallelThroughPoint),
        D::ThroughThreePoints(_) => Some(PartFeatureKind::WorkPlaneThroughThreePoints),
        D::LineThroughPoint(_) => Some(PartFeatureKind::WorkPlaneLineThroughPoint),
        D::NormalToAxis(_) => Some(PartFeatureKind::WorkPlaneNormalToAxis),
        D::AtAngleAboutAxis(_) => Some(PartFeatureKind::WorkPlaneAtAngleAboutAxis),
        D::ThroughTwoAxes(_) => Some(PartFeatureKind::WorkPlaneThroughTwoAxes),
        D::Axis(_) => Some(PartFeatureKind::WorkAxisLine),
        D::AxisThroughPoints(_) => Some(PartFeatureKind::WorkAxisThroughPoints),
        D::Point(_) => Some(PartFeatureKind::WorkPointCoordinates),
        D::PointAtReference(_) => Some(PartFeatureKind::WorkPointAtReference),
        D::WorkAxis(axis) => linked_axis_kind(axis),
        D::WorkPoint(point) => linked_point_kind(point.construction()),
        D::WorkPlaneExtended(plane) => linked_plane_kind(plane),
        _ => None,
    }
}

/// An item of a coordinate system has no panel: the coordinate system itself moves it.
fn linked_axis_kind(axis: &WorkAxisConstruction) -> Option<PartFeatureKind> {
    match axis {
        WorkAxisConstruction::OfUcs { .. } => None,
        WorkAxisConstruction::Located { .. } => Some(PartFeatureKind::WorkAxisLine),
        WorkAxisConstruction::TwoPoints(_) => Some(PartFeatureKind::WorkAxisThroughPoints),
        _ => Some(PartFeatureKind::WorkAxisFromGeometry),
    }
}

fn linked_point_kind(point: &WorkPointConstruction) -> Option<PartFeatureKind> {
    use WorkPointConstruction as P;
    match point {
        P::OnVertex(_)
        | P::LoopCenter(_)
        | P::MidpointOfEdge(_)
        | P::FaceCenter(_)
        | P::Centroid(_)
        | P::OnCloud(_) => Some(PartFeatureKind::WorkPointAtReference),
        P::TwoLines { .. }
        | P::PlaneAndLine { .. }
        | P::ThreePlanes(_)
        | P::CurveAndEntity { .. } => Some(PartFeatureKind::WorkPointIntersection),
        // The parameters of an attached point have no field in a panel.
        P::Grounded(_) | P::OfUcs(_) | P::Attached(_) => None,
    }
}

fn linked_plane_kind(plane: &WorkPlaneExtendedDefinition) -> Option<PartFeatureKind> {
    use WorkPlaneExtendedDefinition as P;
    match plane {
        P::MidplaneTwoPlanes { .. } | P::MidplaneOfTorus { .. } => {
            Some(PartFeatureKind::WorkPlaneMidplane)
        }
        P::OfUcs { .. } | P::Placed(_) => None,
        P::ThreePoints { .. } => Some(PartFeatureKind::WorkPlaneThroughThreePoints),
        P::ParallelThroughPoint { .. } => Some(PartFeatureKind::WorkPlaneParallelThroughPoint),
        P::LineAndPoint { .. } => Some(PartFeatureKind::WorkPlaneLineThroughPoint),
        P::AngleToPlaneAroundEdge { .. } => Some(PartFeatureKind::WorkPlaneAtAngleAboutAxis),
        P::TangentThroughEdge { .. }
        | P::TangentThroughPoint { .. }
        | P::TangentParallelToPlane { .. } => Some(PartFeatureKind::WorkPlaneTangent),
        P::TwoCoplanarEdges { .. } => Some(PartFeatureKind::WorkPlaneTwoEdges),
        P::NormalToEdgeAtPoint { .. }
        | P::NormalToAxisThroughPoint { .. }
        | P::NormalToCurveAtPoint { .. } => Some(PartFeatureKind::WorkPlaneNormalToEdge),
    }
}
