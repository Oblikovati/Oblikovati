// SPDX-License-Identifier: GPL-2.0-only
//! Helper conversions extracted from work_plane/recipe.rs to keep file lengths concise.
use super::{
    WorkPlaneDefinition, WorkPlaneDefinitionRecipe, WorkPlaneDistance, WorkPlaneError,
    WorkPlaneReference,
};
use crate::sketch::{SketchPlane, SketchPlaneOptions, SketchPlaneRecipe};

pub(super) fn restore_line_axis(
    recipe: crate::feature::work_axis::WorkAxisLineRecipe,
) -> Result<WorkPlaneDefinition, WorkPlaneError> {
    crate::feature::work_axis::WorkAxisLine::from_recipe(recipe)
        .map(WorkPlaneDefinition::Axis)
        .map_err(WorkPlaneError::Axis)
}

pub(super) fn fixed_frame_recipe(plane: SketchPlane) -> WorkPlaneDefinitionRecipe {
    WorkPlaneDefinitionRecipe::Fixed {
        frame: plane.recipe(),
        options: plane.options(),
    }
}

pub(super) fn restore_frame(
    frame: SketchPlaneRecipe,
    options: SketchPlaneOptions,
) -> Result<WorkPlaneDefinition, WorkPlaneError> {
    SketchPlane::from_recipe(frame, options)
        .map(WorkPlaneDefinition::Fixed)
        .map_err(WorkPlaneError::Frame)
}

pub(super) fn restore_line_angle(
    source: crate::feature::work_geometry::WorkPlaneLineAngle,
) -> Result<WorkPlaneDefinition, WorkPlaneError> {
    source.angle.validate_source()?;
    Ok(WorkPlaneDefinition::AtAngleAboutAxis(source))
}

pub(super) fn restore_prism_inputs(
    recipe: crate::feature::sketch_prism::SketchPrismRecipe,
) -> Result<WorkPlaneDefinition, WorkPlaneError> {
    crate::feature::sketch_prism::SketchPrismDefinition::from_recipe(&recipe)
        .map(|definition| WorkPlaneDefinition::SketchPrism(Box::new(definition)))
        .map_err(WorkPlaneError::Prism)
}

pub(super) fn offset_source_recipe(
    base: WorkPlaneReference,
    distance: WorkPlaneDistance,
) -> WorkPlaneDefinitionRecipe {
    WorkPlaneDefinitionRecipe::Offset { base, distance }
}

pub(super) fn solid_edit_source_recipe(
    def: &WorkPlaneDefinition,
) -> Option<WorkPlaneDefinitionRecipe> {
    use WorkPlaneDefinition as Def;
    use WorkPlaneDefinitionRecipe as Src;
    Some(match def {
        Def::DeleteBody(d) => Src::DeleteBody(d.key().to_vec()),
        Def::Chamfer(d) => Src::Chamfer(d.recipe()),
        Def::Fillet(d) => Src::Fillet(d.recipe()),
        Def::Hole(d) => Src::Hole(d.recipe()),
        Def::Slot(d) => Src::Slot(d.recipe()),
        Def::Combine(d) => Src::Combine(d.recipe()),
        Def::CopyObject(d) => Src::CopyObject(d.recipe()),
        Def::DirectEdit(d) => Src::DirectEdit(d.recipe()),
        Def::Draft(d) => Src::Draft(d.recipe()),
        Def::Thread(d) => Src::Thread(d.recipe()),
        Def::DeleteFace(d) => Src::DeleteFace(d.recipe()),
        _ => return None,
    })
}

pub(super) fn surface_body_source_recipe(
    def: &WorkPlaneDefinition,
) -> Option<WorkPlaneDefinitionRecipe> {
    use WorkPlaneDefinition as Def;
    use WorkPlaneDefinitionRecipe as Src;
    Some(match def {
        Def::ReplaceFace(d) => Src::ReplaceFace(d.recipe()),
        Def::ThickenOffset(d) => Src::ThickenOffset(d.recipe()),
        Def::Shell(d) => Src::Shell(d.recipe()),
        Def::Stitch(d) => Src::Stitch(d.recipe()),
        Def::Sculpt(d) => Src::Sculpt(d.recipe()),
        Def::Split(d) => Src::Split(d.recipe()),
        Def::SurfaceTrim(d) => Src::SurfaceTrim(d.recipe()),
        Def::Mark(d) => Src::Mark(d.recipe()),
        Def::Finish(d) => Src::Finish(d.recipe()),
        Def::IMate(d) => Src::IMate(d.recipe()),
        Def::RuledSurface(d) => Src::RuledSurface(d.recipe()),
        _ => return None,
    })
}

pub(super) fn model_feature_source_recipe(
    def: &WorkPlaneDefinition,
) -> Option<WorkPlaneDefinitionRecipe> {
    use WorkPlaneDefinition as Def;
    use WorkPlaneDefinitionRecipe as Src;
    Some(match def {
        Def::Ucs(d) => Src::Ucs(d.recipe()),
        Def::ExtendSurface(d) => Src::ExtendSurface(d.recipe()),
        Def::BoundaryPatch(d) => Src::BoundaryPatch(d.recipe()),
        Def::FitMeshFace(d) => Src::FitMeshFace(d.recipe()),
        Def::BendPart(d) => Src::BendPart(d.recipe()),
        Def::Freeform(d) => Src::Freeform(d.recipe()),
        Def::NonParametricBase(d) => Src::NonParametricBase(d.recipe()),
        Def::Surfacing(d) => Src::Surfacing(Box::new(d.recipe())),
        Def::RepairBodies(d) => Src::RepairBodies(d.recipe()),
        Def::ZeroTransforms(d) => Src::ZeroTransforms(d.recipe()),
        Def::Simplify(d) => Src::Simplify(d.recipe()),
        _ => return None,
    })
}

pub(super) fn pattern_sketch_source_recipe(
    def: &WorkPlaneDefinition,
) -> Option<WorkPlaneDefinitionRecipe> {
    use WorkPlaneDefinition as Def;
    use WorkPlaneDefinitionRecipe as Src;
    Some(match def {
        Def::Mirror(d) => Src::Mirror(d.recipe().clone()),
        Def::CircularPattern(d) => Src::CircularPattern(d.recipe().clone()),
        Def::RectangularPattern(d) => Src::RectangularPattern(d.recipe().clone()),
        Def::SketchDrivenPattern(d) => Src::SketchDrivenPattern(d.recipe().clone()),
        Def::SketchLoft(d) => Src::SketchLoft(d.recipe().clone()),
        Def::SketchRevolve(d) => Src::SketchRevolve(d.recipe()),
        Def::SketchCoil(d) => Src::SketchCoil(d.recipe()),
        Def::SketchEmboss(d) => Src::SketchEmboss(d.recipe()),
        Def::SketchRib(d) => Src::SketchRib(d.recipe()),
        Def::SketchDecal(d) => Src::SketchDecal(d.recipe()),
        _ => return None,
    })
}

pub(super) fn sketch_import_source_recipe(
    def: &WorkPlaneDefinition,
) -> Option<WorkPlaneDefinitionRecipe> {
    use WorkPlaneDefinition as Def;
    use WorkPlaneDefinitionRecipe as Src;
    Some(match def {
        Def::MoveBody(d) => Src::MoveBody(d.recipe()),
        Def::DerivedPart(d) => Src::DerivedPart(d.recipe()),
        Def::ImportedModel(d) => Src::ImportedModel(d.recipe()),
        Def::Unwrap(d) => Src::Unwrap(d.recipe()),
        Def::SketchSweep(d) => Src::SketchSweep(d.recipe().clone()),
        Def::SketchPrism(d) => Src::SketchPrism(d.recipe()),
        Def::WorkPlaneExtended(d) => Src::WorkPlaneExtended(Box::new(d.recipe())),
        Def::WorkPoint(d) => Src::WorkPoint(d.recipe()),
        Def::Axis(d) => Src::Axis(d.recipe()),
        Def::WorkAxis(d) => Src::WorkAxis(d.clone()),
        Def::AxisThroughPoints(p) => Src::AxisThroughPoints(*p),
        _ => return None,
    })
}

pub(super) fn datum_source_recipe(def: &WorkPlaneDefinition) -> Option<WorkPlaneDefinitionRecipe> {
    use WorkPlaneDefinition as Def;
    use WorkPlaneDefinitionRecipe as Src;
    Some(match def {
        Def::AtAngleAboutAxis(s) => Src::AtAngleAboutAxis(s.clone()),
        Def::ThroughTwoAxes(a) => Src::ThroughTwoAxes(*a),
        Def::NormalToAxis(s) => Src::NormalToAxis(*s),
        Def::LineThroughPoint(s) => Src::LineThroughPoint(*s),
        Def::ThroughThreePoints(p) => Src::ThroughThreePoints(*p),
        Def::ParallelThroughPoint(s) => Src::ParallelThroughPoint(s.clone()),
        Def::Point(c) => Src::Point(*c),
        Def::PointAtReference(r) => Src::PointAtReference(*r),
        _ => return None,
    })
}
