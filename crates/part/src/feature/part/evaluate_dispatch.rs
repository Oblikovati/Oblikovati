// SPDX-License-Identifier: GPL-2.0-only
//! Categorized feature dispatch for ordered part replay.
use super::{PartFeatureDefinition, PartFeatureEvaluation, PartFeatureFailure};
use crate::{
    feature::{AuthoredFeature, FeatureId},
    history::DocumentSnapshot,
    kernel::{EvaluationFailure, NamedSolid, PartKernelEvaluator},
};

type EvalFail = PartFeatureFailure<EvaluationFailure>;
type EvalRes = Result<(), EvalFail>;
type EvalCtx<'a, 'b> = (&'a DocumentSnapshot, &'a mut PartKernelEvaluator<'b>);

impl PartFeatureEvaluation<NamedSolid, EvaluationFailure> {
    pub(super) fn dispatch_feature_entry(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        feature: &AuthoredFeature<PartFeatureDefinition>,
    ) -> EvalRes {
        let (id, def) = (feature.id(), feature.definition());
        if let Some(res) = self.try_eval_sketch((snapshot, backend), feature) {
            return res;
        }
        if let Some(res) = self.try_eval_modify((snapshot, backend), id, def) {
            return res;
        }
        if let Some(res) = self.try_eval_surface((snapshot, backend), id, def) {
            return res;
        }
        self.eval_pattern_or_datum((snapshot, backend), id, def)
    }

    fn try_eval_sketch(
        &mut self,
        (s, b): EvalCtx<'_, '_>,
        f: &AuthoredFeature<PartFeatureDefinition>,
    ) -> Option<EvalRes> {
        use PartFeatureDefinition as D;
        let id = f.id();
        Some(match f.definition() {
            D::SketchPrism(d) => self.evaluate_prism(s, b, f, d),
            D::SketchLoft(d) => self.evaluate_loft(s, b, id, d),
            D::SketchRevolve(d) => self.evaluate_revolve(s, b, id, d),
            D::SketchCoil(d) => self.evaluate_coil(s, b, id, d),
            D::SketchEmboss(d) => self.evaluate_emboss(s, b, id, d),
            D::SketchRib(d) => self.evaluate_rib(s, b, id, d),
            D::SketchDecal(d) => self.evaluate_decal(s, b, id, d),
            D::SketchSweep(d) => self.evaluate_sweep(s, b, id, d),
            _ => return self.try_eval_import(b, id, f.definition()),
        })
    }

    fn try_eval_import(
        &mut self,
        b: &mut PartKernelEvaluator<'_>,
        id: FeatureId,
        def: &PartFeatureDefinition,
    ) -> Option<EvalRes> {
        use PartFeatureDefinition as D;
        Some(match def {
            D::DerivedPart(d) => self.evaluate_derived_part(b, id, d),
            D::ImportedModel(d) => self.evaluate_imported_model(b, id, d),
            D::Unwrap(d) => self.evaluate_unwrap(b, id, d),
            D::NonParametricBase(d) => self.evaluate_non_parametric_base(b, id, d),
            _ => return None,
        })
    }

    fn try_eval_modify(
        &mut self,
        (s, b): EvalCtx<'_, '_>,
        id: FeatureId,
        def: &PartFeatureDefinition,
    ) -> Option<EvalRes> {
        use PartFeatureDefinition as D;
        Some(match def {
            D::DeleteBody(d) => self.delete_body(b, id, d),
            D::MoveBody(d) => self.evaluate_move_body(s, b, id, d),
            D::Combine(d) => self.evaluate_combine(b, id, d),
            D::CopyObject(d) => self.evaluate_copy_object(b, id, d),
            D::DeleteFace(d) => self.evaluate_delete_face(b, id, d),
            D::ReplaceFace(d) => self.evaluate_replace_face(b, id, d),
            D::DirectEdit(d) => self.evaluate_direct_edit(b, id, d),
            D::Split(d) => self.evaluate_split(s, b, id, d),
            _ => return self.try_eval_dressup((s, b), id, def),
        })
    }

    fn try_eval_dressup(
        &mut self,
        (s, b): EvalCtx<'_, '_>,
        id: FeatureId,
        def: &PartFeatureDefinition,
    ) -> Option<EvalRes> {
        use PartFeatureDefinition as D;
        Some(match def {
            D::Fillet(d) => self.evaluate_fillet(s, b, id, d),
            D::Chamfer(d) => self.evaluate_chamfer(s, b, id, d),
            D::Hole(d) => self.evaluate_hole(s, b, id, d),
            D::Slot(d) => self.evaluate_slot(s, b, id, d),
            D::Draft(d) => self.evaluate_draft(s, b, id, d),
            D::Thread(d) => self.evaluate_thread(s, b, id, d),
            D::Shell(d) => self.evaluate_shell(s, b, id, d),
            D::Mark(d) => self.evaluate_mark(s, b, id, d),
            _ => return self.try_eval_misc_modify((s, b), id, def),
        })
    }

    fn try_eval_misc_modify(
        &mut self,
        (s, b): EvalCtx<'_, '_>,
        id: FeatureId,
        def: &PartFeatureDefinition,
    ) -> Option<EvalRes> {
        use PartFeatureDefinition as D;
        Some(match def {
            D::BendPart(d) => self.evaluate_bend_part(s, b, id, d),
            D::Simplify(d) => self.evaluate_simplify(b, id, d),
            D::Finish(d) => self.evaluate_finish(b, id, d),
            D::IMate(d) => self.evaluate_imate(b, id, d),
            D::RepairBodies(d) => self.evaluate_repair_bodies(b, id, d),
            D::ZeroTransforms(d) => self.evaluate_zero_transforms(b, d),
            _ => return None,
        })
    }

    fn try_eval_surface(
        &mut self,
        (s, b): EvalCtx<'_, '_>,
        id: FeatureId,
        def: &PartFeatureDefinition,
    ) -> Option<EvalRes> {
        use PartFeatureDefinition as D;
        Some(match def {
            D::ThickenOffset(d) => self.evaluate_thicken_offset(b, id, d),
            D::Stitch(d) => self.evaluate_stitch(b, id, d),
            D::Sculpt(d) => self.evaluate_sculpt(b, id, d),
            D::SurfaceTrim(d) => self.evaluate_surface_trim(b, id, d),
            D::ExtendSurface(d) => self.evaluate_extend_surface(b, id, d),
            D::BoundaryPatch(d) => self.evaluate_boundary_patch(s, b, id, d),
            D::RuledSurface(d) => self.evaluate_ruled_surface(b, id, d),
            D::FitMeshFace(d) => self.evaluate_fit_mesh_face(b, id, d),
            _ => return self.try_eval_freeform_or_surfacing((s, b), id, def),
        })
    }

    fn try_eval_freeform_or_surfacing(
        &mut self,
        (s, b): EvalCtx<'_, '_>,
        id: FeatureId,
        def: &PartFeatureDefinition,
    ) -> Option<EvalRes> {
        match def {
            PartFeatureDefinition::Freeform(d) => Some(self.evaluate_freeform(s, b, id, d)),
            PartFeatureDefinition::Surfacing(d) => {
                Some(self.evaluate_surfacing_feature(s, b, id, d))
            }
            _ => None,
        }
    }

    fn eval_pattern_or_datum(
        &mut self,
        (s, b): EvalCtx<'_, '_>,
        id: FeatureId,
        def: &PartFeatureDefinition,
    ) -> EvalRes {
        use PartFeatureDefinition as D;
        match def {
            D::Mirror(d) => self.evaluate_mirror(s, b, id, d),
            D::CircularPattern(d) => self.evaluate_circular_pattern(s, b, id, d),
            D::SketchDrivenPattern(d) => self.evaluate_sketch_driven_pattern(s, b, id, d),
            d @ D::RectangularPattern(_) => self.evaluate_extrusion_pattern(s, b, id, d),
            D::WorkPlaneExtended(d) => self.evaluate_work_plane_extended(s, b, id, d),
            D::WorkAxis(d) => self.evaluate_work_axis(s, b, id, d),
            D::WorkPoint(d) => self.evaluate_work_point(s, b, id, d),
            D::Ucs(d) => self.evaluate_ucs(s, b, id, d),
            _ => self.evaluate_datum_entry(s, b, id),
        }
    }
}
