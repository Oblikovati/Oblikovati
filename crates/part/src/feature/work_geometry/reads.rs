// SPDX-License-Identifier: GPL-2.0-only
use super::{DatumLength, WorkGeometryDefinition, WorkPointReference};
use crate::feature::work_plane::WorkPlaneReference;
use crate::feature::{FeatureReadFootprint, FeatureReadKey};

impl WorkGeometryDefinition {
    /// Attribute every authored datum input; example: `definition.reads()` before program insertion.
    pub fn reads(&self) -> FeatureReadFootprint {
        if let Some(fp) = self
            .body_feature_reads_a()
            .or_else(|| self.body_feature_reads_b())
            .or_else(|| self.placement_reads())
        {
            return fp;
        }
        if let Some(fp) = self.sketch_feature_reads() {
            return fp;
        }
        self.datum_reads()
    }

    fn body_feature_reads_a(&self) -> Option<FeatureReadFootprint> {
        Some(match self {
            Self::DeleteBody(d) => d.reads(),
            Self::Chamfer(d) => d.reads(),
            Self::Fillet(d) => d.reads(),
            Self::Hole(d) => d.reads(),
            Self::Slot(d) => d.reads(),
            Self::Combine(d) => d.reads(),
            Self::CopyObject(d) => d.reads(),
            Self::DirectEdit(d) => d.reads(),
            Self::Draft(d) => d.reads(),
            Self::Thread(d) => d.reads(),
            Self::DeleteFace(d) => d.reads(),
            Self::ReplaceFace(d) => d.reads(),
            Self::ThickenOffset(d) => d.reads(),
            Self::Stitch(d) => d.reads(),
            Self::Sculpt(d) => d.reads(),
            _ => return None,
        })
    }

    fn body_feature_reads_b(&self) -> Option<FeatureReadFootprint> {
        Some(match self {
            Self::Split(d) => d.reads(),
            Self::SurfaceTrim(d) => d.reads(),
            Self::Finish(d) => d.reads(),
            Self::IMate(d) => d.reads(),
            Self::ExtendSurface(d) => d.reads(),
            Self::BoundaryPatch(d) => d.reads(),
            Self::RuledSurface(d) => d.reads(),
            Self::FitMeshFace(d) => d.reads(),
            Self::BendPart(d) => d.reads(),
            Self::Freeform(d) => d.reads(),
            Self::NonParametricBase(d) => d.reads(),
            Self::Surfacing(d) => d.reads(),
            Self::RepairBodies(d) => d.reads(),
            Self::Simplify(d) => d.reads(),
            Self::Shell(d) => d.reads(),
            _ => return None,
        })
    }

    fn placement_reads(&self) -> Option<FeatureReadFootprint> {
        match self {
            Self::MoveBody(d) => Some(d.reads()),
            Self::ZeroTransforms(d) => Some(d.reads()),
            _ => None,
        }
    }

    fn sketch_feature_reads(&self) -> Option<FeatureReadFootprint> {
        Some(match self {
            Self::Mirror(d) => d.reads(),
            Self::CircularPattern(d) => d.reads(),
            Self::RectangularPattern(d) => d.reads(),
            Self::SketchDrivenPattern(d) => d.reads(),
            Self::SketchLoft(d) => d.source_reads(),
            Self::SketchRevolve(d) => d.source_reads(),
            Self::SketchCoil(d) => d.source_reads(),
            Self::SketchEmboss(d) => d.source_reads(),
            Self::SketchRib(d) => d.source_reads(),
            Self::SketchDecal(d) => d.source_reads(),
            Self::DerivedPart(d) => d.source_reads(),
            Self::ImportedModel(d) => d.source_reads(),
            Self::Unwrap(d) => d.source_reads(),
            Self::SketchSweep(d) => d.source_reads(),
            _ => return None,
        })
    }

    fn datum_reads(&self) -> FeatureReadFootprint {
        let keys = match self {
            Self::SketchPrism(d) => d.source_reads().keys().iter().copied().collect(),
            Self::Offset { base, distance } => offset_keys(base.clone(), *distance),
            Self::ParallelThroughPoint(s) => parallel_keys(s.clone()),
            Self::LineThroughPoint(s) | Self::NormalToAxis(s) => line_point_keys(*s),
            Self::AtAngleAboutAxis(s) => line_angle_keys(s.clone()),
            Self::ThroughTwoAxes(axes) => axes.iter().copied().filter_map(axis_key).collect(),
            Self::ThroughThreePoints(pts) => pts.iter().copied().filter_map(point_key).collect(),
            Self::WorkPlaneExtended(d) => return d.reads(),
            Self::PointAtReference(r) => point_key(*r).into_iter().collect(),
            Self::Point(coords) => coordinate_keys(coords),
            Self::WorkPoint(d) => return d.reads(),
            Self::WorkAxis(d) => return d.reads(),
            Self::AxisThroughPoints(pts) => point_pair_keys(*pts),
            Self::Ucs(d) => return d.reads(),
            _ => Vec::new(),
        };
        FeatureReadFootprint::new(keys, false)
    }
}
fn length_key(length: DatumLength) -> Option<FeatureReadKey> {
    length.parameter().map(FeatureReadKey::Parameter)
}
fn point_key(reference: WorkPointReference) -> Option<FeatureReadKey> {
    match reference {
        WorkPointReference::Origin => None,
        WorkPointReference::Feature(id) => Some(FeatureReadKey::Feature(id)),
    }
}
pub(crate) fn plane_key(base: &WorkPlaneReference) -> Option<FeatureReadKey> {
    match base {
        WorkPlaneReference::Origin(_) => None,
        WorkPlaneReference::Feature(id) => Some(FeatureReadKey::Feature(*id)),
        WorkPlaneReference::Face(reference) | WorkPlaneReference::GoPrismFace(reference) => {
            Some(FeatureReadKey::Feature(reference.source()))
        }
    }
}
fn offset_keys(base: WorkPlaneReference, distance: DatumLength) -> Vec<FeatureReadKey> {
    plane_key(&base)
        .into_iter()
        .chain(length_key(distance))
        .collect()
}
fn parallel_keys(source: super::WorkPlaneThroughPoint) -> Vec<FeatureReadKey> {
    plane_key(&source.base)
        .into_iter()
        .chain(point_key(source.point))
        .collect()
}

fn line_point_keys(source: super::WorkPlaneLinePoint) -> Vec<FeatureReadKey> {
    axis_key(source.line)
        .into_iter()
        .chain(point_key(source.point))
        .collect()
}
fn axis_key(reference: crate::feature::work_axis::WorkAxisReference) -> Option<FeatureReadKey> {
    match reference {
        crate::feature::work_axis::WorkAxisReference::Feature(id) => {
            Some(FeatureReadKey::Feature(id))
        }
        _ => None,
    }
}

fn line_angle_keys(source: super::WorkPlaneLineAngle) -> Vec<FeatureReadKey> {
    axis_key(source.line)
        .into_iter()
        .chain(plane_key(&source.base))
        .chain(source.angle.parameter_id().map(FeatureReadKey::Parameter))
        .collect()
}

pub(crate) fn coordinate_keys(coordinates: &[DatumLength; 3]) -> Vec<FeatureReadKey> {
    coordinates.iter().copied().filter_map(length_key).collect()
}
fn point_pair_keys(points: super::WorkAxisPoints) -> Vec<FeatureReadKey> {
    [points.first, points.second]
        .into_iter()
        .filter_map(point_key)
        .collect()
}
