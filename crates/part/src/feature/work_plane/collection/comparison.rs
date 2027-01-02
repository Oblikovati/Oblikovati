// SPDX-License-Identifier: GPL-2.0-only

use super::{AuthoredFeature, FeatureSequence, WorkPlaneDefinition};

impl WorkPlaneDefinition {
    /// Compare exact authored definition bits; example: `old.same_recipe(candidate)` before editing.
    pub fn same_recipe(&self, other: &Self) -> bool {
        same_modify_recipe(self, other)
            || same_surface_recipe(self, other)
            || same_body_recipe(self, other)
            || same_pattern_recipe(self, other)
            || same_sketch_recipe(self, other)
            || same_datum_recipe(self, other)
    }
}

fn same_modify_recipe(a: &WorkPlaneDefinition, b: &WorkPlaneDefinition) -> bool {
    use WorkPlaneDefinition::*;
    match (a, b) {
        (DeleteBody(x), DeleteBody(y)) => x == y,
        (Combine(x), Combine(y)) => x == y,
        (Fillet(x), Fillet(y)) => x == y,
        (Chamfer(x), Chamfer(y)) => x == y,
        (Hole(x), Hole(y)) => x.same_recipe(y),
        (ThickenOffset(x), ThickenOffset(y)) => x == y,
        (Stitch(x), Stitch(y)) => x == y,
        (Sculpt(x), Sculpt(y)) => x == y,
        (Split(x), Split(y)) => x == y,
        (ReplaceFace(x), ReplaceFace(y)) => x == y,
        (SurfaceTrim(x), SurfaceTrim(y)) => x == y,
        (IMate(x), IMate(y)) => x == y,
        (Shell(x), Shell(y)) => x == y,
        (Draft(x), Draft(y)) => x == y,
        _ => false,
    }
}

/// A kind that is absent here is never equal to itself: each change then evaluates all features
/// after the first one of that kind again (#4432).
fn same_surface_recipe(a: &WorkPlaneDefinition, b: &WorkPlaneDefinition) -> bool {
    use WorkPlaneDefinition::*;
    match (a, b) {
        (Slot(x), Slot(y)) => x == y,
        (CopyObject(x), CopyObject(y)) => x == y,
        (DirectEdit(x), DirectEdit(y)) => x == y,
        (Thread(x), Thread(y)) => x == y,
        (DeleteFace(x), DeleteFace(y)) => x == y,
        (Mark(x), Mark(y)) => x == y,
        (Finish(x), Finish(y)) => x == y,
        _ => false,
    }
}

fn same_body_recipe(a: &WorkPlaneDefinition, b: &WorkPlaneDefinition) -> bool {
    use WorkPlaneDefinition::*;
    match (a, b) {
        (RuledSurface(x), RuledSurface(y)) => x == y,
        (ExtendSurface(x), ExtendSurface(y)) => x == y,
        (BoundaryPatch(x), BoundaryPatch(y)) => x == y,
        (FitMeshFace(x), FitMeshFace(y)) => x == y,
        (BendPart(x), BendPart(y)) => x == y,
        (Freeform(x), Freeform(y)) => x == y,
        (RepairBodies(x), RepairBodies(y)) => x == y,
        (ZeroTransforms(x), ZeroTransforms(y)) => x == y,
        (Simplify(x), Simplify(y)) => x == y,
        _ => false,
    }
}

fn same_pattern_recipe(a: &WorkPlaneDefinition, b: &WorkPlaneDefinition) -> bool {
    use WorkPlaneDefinition::*;
    match (a, b) {
        (Mirror(x), Mirror(y)) => x.same_recipe(y),
        (CircularPattern(x), CircularPattern(y)) => x.same_recipe(y),
        (RectangularPattern(x), RectangularPattern(y)) => x.same_recipe(y),
        (SketchDrivenPattern(x), SketchDrivenPattern(y)) => x.same_recipe(y),
        (MoveBody(x), MoveBody(y)) => x.same_recipe(y),
        (NonParametricBase(x), NonParametricBase(y)) => x == y,
        (Surfacing(x), Surfacing(y)) => x == y,
        (Unwrap(x), Unwrap(y)) => x.same_recipe(y),
        _ => false,
    }
}

fn same_sketch_recipe(a: &WorkPlaneDefinition, b: &WorkPlaneDefinition) -> bool {
    use WorkPlaneDefinition::*;
    match (a, b) {
        (SketchLoft(x), SketchLoft(y)) => x == y,
        (SketchRevolve(x), SketchRevolve(y)) => x.same_recipe(y),
        (SketchCoil(x), SketchCoil(y)) => x.same_recipe(y),
        (SketchEmboss(x), SketchEmboss(y)) => x.same_recipe(y),
        (SketchRib(x), SketchRib(y)) => x.same_recipe(y),
        (SketchDecal(x), SketchDecal(y)) => x.same_recipe(y),
        (DerivedPart(x), DerivedPart(y)) => x.same_recipe(y),
        (ImportedModel(x), ImportedModel(y)) => x.same_recipe(y),
        (SketchSweep(x), SketchSweep(y)) => x.same_recipe(y),
        (SketchPrism(x), SketchPrism(y)) => x.same_recipe(y),
        (Fixed(x), Fixed(y)) => x.same_recipe(*y),
        (x @ Offset { .. }, y @ Offset { .. }) => same_offset(x, y),
        _ => false,
    }
}

fn same_datum_recipe(a: &WorkPlaneDefinition, b: &WorkPlaneDefinition) -> bool {
    use WorkPlaneDefinition::*;
    match (a, b) {
        (AtAngleAboutAxis(x), AtAngleAboutAxis(y)) => same_line_angle(x.clone(), y.clone()),
        (ThroughTwoAxes(x), ThroughTwoAxes(y)) => x == y,
        (NormalToAxis(x), NormalToAxis(y)) => x == y,
        (LineThroughPoint(x), LineThroughPoint(y)) => x == y,
        (ThroughThreePoints(x), ThroughThreePoints(y)) => x == y,
        (ParallelThroughPoint(x), ParallelThroughPoint(y)) => x == y,
        (WorkPlaneExtended(x), WorkPlaneExtended(y)) => x.same_recipe(y),
        (Axis(x), Axis(y)) => x.same_recipe(*y),
        (Point(x), Point(y)) => same_coordinates(*x, *y),
        (WorkAxis(x), WorkAxis(y)) => x == y,
        (AxisThroughPoints(x), AxisThroughPoints(y)) => x == y,
        (PointAtReference(x), PointAtReference(y)) => x == y,
        (Ucs(x), Ucs(y)) => x.same_recipe(y),
        (WorkPoint(x), WorkPoint(y)) => x.same_recipe(y),
        _ => false,
    }
}

impl FeatureSequence<WorkPlaneDefinition> {
    /// Compare complete authored state without derived frames or health; example: `baseline.same_work_plane_recipe(&candidate)` for dirty checks.
    pub fn same_work_plane_recipe(&self, other: &Self) -> bool {
        if self.end_of_part != other.end_of_part {
            return false;
        }
        if std::sync::Arc::ptr_eq(&self.features, &other.features) {
            return true;
        }
        self.features.len() == other.features.len()
            && self
                .features
                .iter()
                .zip(other.features.iter())
                .all(|(first, second)| first.name == second.name && same_feature(first, second))
    }
}

fn same_feature(
    first: &AuthoredFeature<WorkPlaneDefinition>,
    second: &AuthoredFeature<WorkPlaneDefinition>,
) -> bool {
    first.id == second.id
        && first.suppressed == second.suppressed
        && first.construction_datum == second.construction_datum
        && first.datum_visible == second.datum_visible
        && first.shows_name == second.shows_name
        && first.plane_normal_flipped == second.plane_normal_flipped
        && first.plane_display.same_recipe(&second.plane_display)
        && first.definition.same_recipe(&second.definition)
        && first.definition_reads == second.definition_reads
        && first.reads == second.reads
        && first.owned_scalars == second.owned_scalars
        && same_condition(first.condition, second.condition)
}

fn same_condition(
    first: Option<crate::feature::FeatureSuppressionCondition>,
    second: Option<crate::feature::FeatureSuppressionCondition>,
) -> bool {
    match (first, second) {
        (Some(l), Some(r)) => l.same_recipe(r),
        (None, None) => true,
        _ => false,
    }
}

impl AuthoredFeature<WorkPlaneDefinition> {
    /// The name is not a part of it: `RenamedFeatures` tells which features read a name (#4405).
    pub(crate) fn same_replay_recipe(&self, other: &Self) -> bool {
        same_feature(self, other)
    }
}

fn same_coordinates(
    first: [crate::feature::work_geometry::DatumLength; 3],
    second: [crate::feature::work_geometry::DatumLength; 3],
) -> bool {
    first
        .into_iter()
        .zip(second)
        .all(|(left, right)| left.same_recipe(right))
}

fn same_offset(first: &WorkPlaneDefinition, second: &WorkPlaneDefinition) -> bool {
    match (first, second) {
        (
            WorkPlaneDefinition::Offset {
                base: first,
                distance: left,
            },
            WorkPlaneDefinition::Offset {
                base: second,
                distance: right,
            },
        ) => first == second && left.same_recipe(*right),
        _ => false,
    }
}

fn same_line_angle(
    first: crate::feature::work_geometry::WorkPlaneLineAngle,
    second: crate::feature::work_geometry::WorkPlaneLineAngle,
) -> bool {
    first.line == second.line && first.base == second.base && first.angle.same_recipe(second.angle)
}
