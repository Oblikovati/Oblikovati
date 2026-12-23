// SPDX-License-Identifier: GPL-2.0-only

use super::{AuthoredFeature, FeatureSequence, WorkPlaneDefinition};

impl WorkPlaneDefinition {
    /// Compare exact authored definition bits; example: `old.same_recipe(candidate)` before editing.
    pub fn same_recipe(&self, other: &Self) -> bool {
        use WorkPlaneDefinition::*;
        match (self, other) {
            (DeleteBody(first), DeleteBody(second)) => first == second,
            (Combine(first), Combine(second)) => first == second,
            (Fillet(first), Fillet(second)) => first == second,
            (Chamfer(first), Chamfer(second)) => first == second,
            (Hole(first), Hole(second)) => first.same_recipe(second),
            (ThickenOffset(first), ThickenOffset(second)) => first == second,
            (Stitch(first), Stitch(second)) => first == second,
            (Sculpt(first), Sculpt(second)) => first == second,
            (Split(first), Split(second)) => first == second,
            (ReplaceFace(first), ReplaceFace(second)) => first == second,
            (SurfaceTrim(first), SurfaceTrim(second)) => first == second,
            (IMate(first), IMate(second)) => first == second,
            (Shell(first), Shell(second)) => first == second,
            (Draft(first), Draft(second)) => first == second,
            (Mirror(first), Mirror(second)) => first.same_recipe(second),
            (CircularPattern(first), CircularPattern(second)) => first.same_recipe(second),
            (RectangularPattern(first), RectangularPattern(second)) => first.same_recipe(second),
            (SketchDrivenPattern(first), SketchDrivenPattern(second)) => first.same_recipe(second),
            (MoveBody(first), MoveBody(second)) => first.same_recipe(second),
            (SketchLoft(first), SketchLoft(second)) => first == second,
            (SketchRevolve(first), SketchRevolve(second)) => first.same_recipe(second),
            (SketchCoil(first), SketchCoil(second)) => first.same_recipe(second),
            (SketchEmboss(first), SketchEmboss(second)) => first.same_recipe(second),
            (SketchRib(first), SketchRib(second)) => first.same_recipe(second),
            (SketchDecal(first), SketchDecal(second)) => first.same_recipe(second),
            (DerivedPart(first), DerivedPart(second)) => first.same_recipe(second),
            (ImportedModel(first), ImportedModel(second)) => first.same_recipe(second),
            (NonParametricBase(first), NonParametricBase(second)) => first == second,
            (Surfacing(first), Surfacing(second)) => first == second,
            (Unwrap(first), Unwrap(second)) => first.same_recipe(second),
            (SketchSweep(first), SketchSweep(second)) => first.same_recipe(second),
            (SketchPrism(first), SketchPrism(second)) => first.same_recipe(second),
            (AtAngleAboutAxis(first), AtAngleAboutAxis(second)) => {
                same_line_angle(first.clone(), second.clone())
            }
            (ThroughTwoAxes(first), ThroughTwoAxes(second)) => first == second,
            (NormalToAxis(first), NormalToAxis(second)) => first == second,
            (LineThroughPoint(first), LineThroughPoint(second)) => first == second,
            (ThroughThreePoints(first), ThroughThreePoints(second)) => first == second,
            (ParallelThroughPoint(first), ParallelThroughPoint(second)) => first == second,
            (WorkPlaneExtended(first), WorkPlaneExtended(second)) => first.same_recipe(second),
            (Axis(first), Axis(second)) => first.same_recipe(*second),
            (Point(first), Point(second)) => same_coordinates(*first, *second),
            (WorkAxis(first), WorkAxis(second)) => first == second,
            (AxisThroughPoints(first), AxisThroughPoints(second)) => first == second,
            (PointAtReference(first), PointAtReference(second)) => first == second,
            (Ucs(first), Ucs(second)) => first.same_recipe(second),
            (WorkPoint(first), WorkPoint(second)) => first.same_recipe(second),
            (Fixed(first), Fixed(second)) => first.same_recipe(*second),
            (first @ Offset { .. }, second @ Offset { .. }) => same_offset(first, second),
            _ => false,
        }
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
                .all(|(first, second)| same_feature(first, second))
    }
}

fn same_feature(
    first: &AuthoredFeature<WorkPlaneDefinition>,
    second: &AuthoredFeature<WorkPlaneDefinition>,
) -> bool {
    first.id == second.id
        && first.name == second.name
        && first.suppressed == second.suppressed
        && first.construction_datum == second.construction_datum
        && first.datum_visible == second.datum_visible
        && first.plane_normal_flipped == second.plane_normal_flipped
        && first.plane_display.same_recipe(&second.plane_display)
        && first.definition.same_recipe(&second.definition)
        && first.definition_reads == second.definition_reads
        && first.reads == second.reads
        && first.owned_scalars == second.owned_scalars
        && match (first.condition, second.condition) {
            (Some(left), Some(right)) => left.same_recipe(right),
            (None, None) => true,
            _ => false,
        }
}

impl AuthoredFeature<WorkPlaneDefinition> {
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
