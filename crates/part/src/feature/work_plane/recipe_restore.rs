// SPDX-License-Identifier: GPL-2.0-only
//! Restore persisted `WorkPlaneDefinitionRecipe` variants into validated `WorkPlaneDefinition`s.

use super::{
    WorkPlaneDefinition, WorkPlaneDefinitionRecipe, WorkPlaneDistance, WorkPlaneError,
    WorkPlaneReference,
    recipe_helpers::{restore_frame, restore_line_angle, restore_line_axis, restore_prism_inputs},
};

use crate::feature::{
    boundary_patch::BoundaryPatchDefinition as Bp, chamfer::ChamferDefinition as Ch,
    circular_pattern::CircularPatternDefinition as Circ, combine::CombineDefinition as Cmb,
    delete_face::DeleteFaceDefinition as Df, derived_part::DerivedPartDefinition as Der,
    direct_edit::DirectEditDefinition as De, draft::DraftDefinition as Dr,
    fillet::FilletDefinition as Fil, finish::FinishDefinition as Fin, hole::HoleDefinition as H,
    imported_model::ImportedModelDefinition as Imp, mark::MarkDefinition as Mk,
    mirror::MirrorDefinition as Mir, move_body::MoveBodyDefinition as Mov,
    non_parametric_base::NonParametricBaseDefinition as Npb, part::DeleteBodyDefinition as Db,
    rectangular_pattern::RectangularPatternDefinition as Rect,
    replace_face::ReplaceFaceDefinition as Rf, ruled_surface::RuledSurfaceDefinition as Rs,
    sculpt::SculptDefinition as Sc, shell::ShellDefinition as Sh,
    sketch_coil::SketchCoilDefinition as Coil, sketch_decal::SketchDecalDefinition as Dec,
    sketch_driven_pattern::SketchDrivenPatternDefinition as Sdp,
    sketch_emboss::SketchEmbossDefinition as Emb, sketch_loft::SketchLoftDefinition as Loft,
    sketch_revolve::SketchRevolveDefinition as Rev, sketch_rib::SketchRibDefinition as Rib,
    sketch_sweep::SketchSweepDefinition as Swp, slot::SlotDefinition as Sl,
    split::SplitDefinition as Sp, stitch::StitchDefinition as St,
    surface_trim::SurfaceTrimDefinition as Strim,
    surfacing_feature::SurfacingFeatureDefinition as Sf,
    thicken_offset::ThickenOffsetDefinition as To, thread::ThreadDefinition as Th,
    ucs::UcsDefinition as Ucs, unwrap::UnwrapDefinition as Unw,
};

enum RestoreStep {
    Done(Result<WorkPlaneDefinition, WorkPlaneError>),
    Next(Box<WorkPlaneDefinitionRecipe>),
}

impl RestoreStep {
    fn or_else(self, f: fn(WorkPlaneDefinitionRecipe) -> Self) -> Self {
        match self {
            Self::Done(res) => Self::Done(res),
            Self::Next(def) => f(*def),
        }
    }

    fn unwrap_or_else(
        self,
        f: fn(WorkPlaneDefinitionRecipe) -> Result<WorkPlaneDefinition, WorkPlaneError>,
    ) -> Result<WorkPlaneDefinition, WorkPlaneError> {
        match self {
            Self::Done(res) => res,
            Self::Next(def) => f(*def),
        }
    }
}

fn box_body<T>(
    res: Result<T, String>,
    wrap: fn(Box<T>) -> WorkPlaneDefinition,
) -> Result<WorkPlaneDefinition, WorkPlaneError> {
    res.map(|d| wrap(Box::new(d)))
        .map_err(WorkPlaneError::BodyReference)
}

pub(super) fn restore_definition(
    def: WorkPlaneDefinitionRecipe,
) -> Result<WorkPlaneDefinition, WorkPlaneError> {
    try_restore_pattern_and_hole(def)
        .or_else(try_restore_modify_a)
        .or_else(try_restore_modify_b)
        .or_else(try_restore_surface_a)
        .or_else(try_restore_surface_b)
        .or_else(try_restore_sketch_a)
        .or_else(try_restore_sketch_b)
        .or_else(try_restore_datum_a)
        .unwrap_or_else(restore_datum_b)
}

fn try_restore_pattern_and_hole(def: WorkPlaneDefinitionRecipe) -> RestoreStep {
    use WorkPlaneDefinition as D;
    use WorkPlaneDefinitionRecipe as R;
    RestoreStep::Done(match def {
        R::Mirror(r) => box_body(Mir::new(r), D::Mirror),
        R::CircularPattern(r) => box_body(Circ::new(r), D::CircularPattern),
        R::RectangularPattern(r) => box_body(Rect::new(r), D::RectangularPattern),
        R::SketchDrivenPattern(r) => box_body(Sdp::new(r), D::SketchDrivenPattern),
        R::Shell(r) => box_body(Sh::from_recipe(&r), D::Shell),
        R::MoveBody(r) => box_body(Mov::from_recipe(r), D::MoveBody),
        other => return RestoreStep::Next(Box::new(other)),
    })
}

fn try_restore_modify_a(def: WorkPlaneDefinitionRecipe) -> RestoreStep {
    use WorkPlaneDefinition as D;
    use WorkPlaneDefinitionRecipe as R;
    RestoreStep::Done(match def {
        R::Hole(r) => box_body(H::from_recipe(r), D::Hole),
        R::Slot(r) => box_body(Sl::from_recipe(r), D::Slot),
        R::Combine(r) => box_body(Cmb::from_recipe(r), D::Combine),
        R::DirectEdit(r) => box_body(De::from_recipe(r), D::DirectEdit),
        R::Draft(r) => box_body(Dr::from_recipe(r), D::Draft),
        R::Thread(r) => box_body(Th::from_recipe(r), D::Thread),
        other => return RestoreStep::Next(Box::new(other)),
    })
}

fn try_restore_modify_b(def: WorkPlaneDefinitionRecipe) -> RestoreStep {
    use WorkPlaneDefinition as D;
    use WorkPlaneDefinitionRecipe as R;
    RestoreStep::Done(match def {
        R::DeleteFace(r) => box_body(Df::from_recipe(r), D::DeleteFace),
        R::ReplaceFace(r) => box_body(Rf::from_recipe(r), D::ReplaceFace),
        R::ThickenOffset(r) => box_body(To::from_recipe(r), D::ThickenOffset),
        R::Stitch(r) => box_body(St::from_recipe(r), D::Stitch),
        R::Sculpt(r) => box_body(Sc::from_recipe(r), D::Sculpt),
        R::Split(r) => box_body(Sp::from_recipe(r), D::Split),
        R::Mark(r) => box_body(Mk::from_recipe(r), D::Mark),
        R::Finish(r) => box_body(Fin::from_recipe(r), D::Finish),
        other => return RestoreStep::Next(Box::new(other)),
    })
}

fn try_restore_surface_a(def: WorkPlaneDefinitionRecipe) -> RestoreStep {
    use WorkPlaneDefinition as D;
    use WorkPlaneDefinitionRecipe as R;
    RestoreStep::Done(match def {
        R::SurfaceTrim(r) => box_body(Strim::from_recipe(r), D::SurfaceTrim),
        R::IMate(r) => crate::feature::imate::restore_definition(r),
        R::RuledSurface(r) => box_body(Rs::from_recipe(r), D::RuledSurface),
        R::Ucs(r) => box_body(Ucs::from_recipe(r), D::Ucs),
        R::ExtendSurface(r) => crate::feature::extend_surface::restore_definition(r),
        R::FitMeshFace(r) => crate::feature::fit_mesh_face::restore_definition(r),
        R::CopyObject(r) => crate::feature::copy_object::restore_definition(r),
        R::BendPart(r) => crate::feature::bend_part::restore_definition(r),
        R::Freeform(r) => crate::feature::freeform::restore_definition(r),
        other => return RestoreStep::Next(Box::new(other)),
    })
}

fn try_restore_surface_b(def: WorkPlaneDefinitionRecipe) -> RestoreStep {
    use WorkPlaneDefinition as D;
    use WorkPlaneDefinitionRecipe as R;
    RestoreStep::Done(match def {
        R::NonParametricBase(r) => box_body(Npb::from_recipe(&r), D::NonParametricBase),
        R::Surfacing(r) => box_body(Sf::from_recipe(&r), D::Surfacing),
        R::Simplify(r) => crate::feature::simplify::restore_definition(r),
        R::BoundaryPatch(r) => box_body(Bp::from_recipe(r), D::BoundaryPatch),
        R::RepairBodies(r) => crate::feature::repair_bodies::restore_definition(r),
        R::ZeroTransforms(r) => crate::feature::zero_transforms::restore_definition(r),
        R::Chamfer(r) => box_body(Ch::from_recipe(&r), D::Chamfer),
        R::Fillet(r) => box_body(Fil::from_recipe(&r), D::Fillet),
        R::DeleteBody(k) => Db::new(k)
            .map(D::DeleteBody)
            .map_err(WorkPlaneError::BodyReference),
        other => return RestoreStep::Next(Box::new(other)),
    })
}

fn try_restore_sketch_a(def: WorkPlaneDefinitionRecipe) -> RestoreStep {
    use WorkPlaneDefinition as D;
    use WorkPlaneDefinitionRecipe as R;
    RestoreStep::Done(match def {
        R::SketchLoft(r) => box_body(Loft::from_recipe(r), D::SketchLoft),
        R::SketchRevolve(r) => box_body(
            Rev::from_recipe(&r).map_err(|c| c.to_string()),
            D::SketchRevolve,
        ),
        R::SketchCoil(r) => box_body(Coil::from_recipe(&r), D::SketchCoil),
        R::SketchEmboss(r) => box_body(Emb::from_recipe(&r), D::SketchEmboss),
        R::SketchRib(r) => box_body(Rib::from_recipe(&r), D::SketchRib),
        R::SketchDecal(r) => box_body(Dec::from_recipe(&r), D::SketchDecal),
        other => return RestoreStep::Next(Box::new(other)),
    })
}

fn try_restore_sketch_b(def: WorkPlaneDefinitionRecipe) -> RestoreStep {
    use WorkPlaneDefinition as D;
    use WorkPlaneDefinitionRecipe as R;
    RestoreStep::Done(match def {
        R::DerivedPart(r) => box_body(Der::from_recipe(&r), D::DerivedPart),
        R::ImportedModel(r) => box_body(Imp::from_recipe(&r), D::ImportedModel),
        R::Unwrap(r) => box_body(Unw::from_recipe(&r), D::Unwrap),
        R::SketchSweep(r) => Swp::from_recipe(r)
            .map(|d| D::SketchSweep(Box::new(d)))
            .map_err(|c| WorkPlaneError::Sweep(Box::new(c))),
        R::SketchPrism(r) => restore_prism_inputs(r),
        other => return RestoreStep::Next(Box::new(other)),
    })
}

fn try_restore_datum_a(def: WorkPlaneDefinitionRecipe) -> RestoreStep {
    use WorkPlaneDefinition as D;
    use WorkPlaneDefinitionRecipe as R;
    RestoreStep::Done(match def {
        R::AtAngleAboutAxis(s) => restore_line_angle(s),
        R::ThroughTwoAxes(axes) => Ok(D::ThroughTwoAxes(axes)),
        R::NormalToAxis(s) => Ok(D::NormalToAxis(s)),
        R::LineThroughPoint(s) => Ok(D::LineThroughPoint(s)),
        R::ThroughThreePoints(pts) => Ok(D::ThroughThreePoints(pts)),
        R::ParallelThroughPoint(s) => Ok(D::ParallelThroughPoint(s)),
        R::WorkPlaneExtended(r) => {
            super::super::extended::WorkPlaneExtendedDefinition::from_recipe(*r)
                .map(|d| D::WorkPlaneExtended(Box::new(d)))
        }
        other => return RestoreStep::Next(Box::new(other)),
    })
}

fn restore_datum_b(def: WorkPlaneDefinitionRecipe) -> Result<WorkPlaneDefinition, WorkPlaneError> {
    use WorkPlaneDefinition as D;
    use WorkPlaneDefinitionRecipe as R;
    match def {
        R::Axis(axis) => restore_line_axis(axis),
        R::Fixed { frame, options } => restore_frame(frame, options),
        R::Offset { base, distance } => validate_offset(base, distance),
        R::Point(coords) => restore_point(coords),
        R::PointAtReference(r) => Ok(D::PointAtReference(r)),
        R::WorkPoint(r) => crate::feature::work_point::WorkPointDefinition::from_recipe(r)
            .map(|d| D::WorkPoint(Box::new(d))),
        R::WorkAxis(axis) => Ok(D::WorkAxis(axis)),
        R::AxisThroughPoints(pts) => Ok(D::AxisThroughPoints(pts)),
        _ => unreachable!(),
    }
}

fn validate_offset(
    base: WorkPlaneReference,
    distance: WorkPlaneDistance,
) -> Result<WorkPlaneDefinition, WorkPlaneError> {
    distance
        .validate_source()
        .map_err(super::super::plane_length_error)?;
    Ok(WorkPlaneDefinition::Offset { base, distance })
}

fn restore_point(
    coordinates: [crate::feature::work_geometry::DatumLength; 3],
) -> Result<WorkPlaneDefinition, WorkPlaneError> {
    crate::feature::work_geometry::validate_position(coordinates)?;
    Ok(WorkPlaneDefinition::Point(coordinates))
}
