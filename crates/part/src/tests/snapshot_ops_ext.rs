// SPDX-License-Identifier: GPL-2.0-only
//! Additional `PartEvalSnapshot` feature authoring helpers for migrated `sketch_prism` tests.

#![allow(dead_code)]

use super::harness::{
    DocumentSketchCreation, HistoryError, RecipeReservations, TestDocumentPackage, TestHistory,
};
use super::snapshot_ops::{append_def, replace_def};
use crate::eval_source::{
    PartEvalSnapshot, PartHistoryOwner, PartSketchSolveOutcome, SketchSolveLimits,
};
use crate::feature::{
    FeatureId, boundary_patch::BoundaryPatchDefinition, combine::CombineDefinition,
    copy_object::CopyObjectDefinition, delete_face::DeleteFaceDefinition,
    direct_edit::DirectEditDefinition, extend_surface::ExtendSurfaceDefinition,
    fillet::FilletDefinition, finish::FinishDefinition, fit_mesh_face::FitMeshFaceDefinition,
    hole::HoleDefinition, mark::MarkDefinition, move_body::MoveBodyDefinition,
    part::PartFeatureDefinition, rectangular_pattern::RectangularPatternDefinition,
    replace_face::ReplaceFaceDefinition, ruled_surface::RuledSurfaceDefinition,
    sculpt::SculptDefinition, shell::ShellDefinition, simplify::SimplifyDefinition,
    slot::SlotDefinition, split::SplitDefinition, stitch::StitchDefinition,
    surface_trim::SurfaceTrimDefinition, thread::ThreadDefinition,
    work_geometry::WorkGeometryEvaluation,
};
use oblikovati_sketch::DocumentSketchId;

impl PartEvalSnapshot {
    pub(crate) fn create_document_sketch_with_datums(
        &mut self,
        req: &DocumentSketchCreation,
        ids: &mut RecipeReservations<'_>,
        _datums: &crate::feature::work_geometry::WorkGeometryEvaluation,
    ) -> Result<DocumentSketchId, HistoryError> {
        self.create_document_sketch(req, ids)
    }

    pub(crate) fn create_hole(
        &mut self,
        name: &str,
        def: HoleDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        append_def(self, ids, name, PartFeatureDefinition::Hole(Box::new(def)))
    }

    pub(crate) fn create_shell(
        &mut self,
        name: &str,
        def: ShellDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        append_def(self, ids, name, PartFeatureDefinition::Shell(Box::new(def)))
    }

    pub(crate) fn create_move_body(
        &mut self,
        name: &str,
        def: MoveBodyDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        append_def(
            self,
            ids,
            name,
            PartFeatureDefinition::MoveBody(Box::new(def)),
        )
    }

    pub(crate) fn create_combine(
        &mut self,
        name: &str,
        def: CombineDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        append_def(
            self,
            ids,
            name,
            PartFeatureDefinition::Combine(Box::new(def)),
        )
    }

    pub(crate) fn create_direct_edit(
        &mut self,
        name: &str,
        def: DirectEditDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        append_def(
            self,
            ids,
            name,
            PartFeatureDefinition::DirectEdit(Box::new(def)),
        )
    }

    pub(crate) fn edit_direct_edit(
        &mut self,
        id: FeatureId,
        def: DirectEditDefinition,
    ) -> Result<(), HistoryError> {
        replace_def(self, id, PartFeatureDefinition::DirectEdit(Box::new(def)))
    }

    pub(crate) fn create_delete_face(
        &mut self,
        name: &str,
        def: DeleteFaceDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        append_def(
            self,
            ids,
            name,
            PartFeatureDefinition::DeleteFace(Box::new(def)),
        )
    }

    pub(crate) fn create_replace_face(
        &mut self,
        name: &str,
        def: ReplaceFaceDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        append_def(
            self,
            ids,
            name,
            PartFeatureDefinition::ReplaceFace(Box::new(def)),
        )
    }

    pub(crate) fn create_boundary_patch(
        &mut self,
        name: &str,
        def: BoundaryPatchDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        append_def(
            self,
            ids,
            name,
            PartFeatureDefinition::BoundaryPatch(Box::new(def)),
        )
    }

    pub(crate) fn edit_boundary_patch(
        &mut self,
        id: FeatureId,
        def: BoundaryPatchDefinition,
    ) -> Result<(), HistoryError> {
        replace_def(
            self,
            id,
            PartFeatureDefinition::BoundaryPatch(Box::new(def)),
        )
    }

    pub(crate) fn create_extend_surface(
        &mut self,
        name: &str,
        def: ExtendSurfaceDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        append_def(
            self,
            ids,
            name,
            PartFeatureDefinition::ExtendSurface(Box::new(def)),
        )
    }

    pub(crate) fn edit_extend_surface(
        &mut self,
        id: FeatureId,
        def: ExtendSurfaceDefinition,
    ) -> Result<(), HistoryError> {
        replace_def(
            self,
            id,
            PartFeatureDefinition::ExtendSurface(Box::new(def)),
        )
    }

    pub(crate) fn create_surface_trim(
        &mut self,
        name: &str,
        def: SurfaceTrimDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        append_def(
            self,
            ids,
            name,
            PartFeatureDefinition::SurfaceTrim(Box::new(def)),
        )
    }

    pub(crate) fn edit_surface_trim(
        &mut self,
        id: FeatureId,
        def: SurfaceTrimDefinition,
    ) -> Result<(), HistoryError> {
        replace_def(self, id, PartFeatureDefinition::SurfaceTrim(Box::new(def)))
    }

    pub(crate) fn create_stitch(
        &mut self,
        name: &str,
        def: StitchDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        append_def(
            self,
            ids,
            name,
            PartFeatureDefinition::Stitch(Box::new(def)),
        )
    }

    pub(crate) fn create_sculpt(
        &mut self,
        name: &str,
        def: SculptDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        let consumed: Vec<FeatureId> = def.surface_sources().to_vec();
        let id = append_def(
            self,
            ids,
            name,
            PartFeatureDefinition::Sculpt(Box::new(def)),
        )?;
        for source in consumed {
            let _ = self.work_geometry.set_datum_visible(source, false);
        }
        Ok(id)
    }

    pub(crate) fn create_ruled_surface(
        &mut self,
        name: &str,
        def: RuledSurfaceDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        append_def(
            self,
            ids,
            name,
            PartFeatureDefinition::RuledSurface(Box::new(def)),
        )
    }

    pub(crate) fn create_split(
        &mut self,
        name: &str,
        def: SplitDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        append_def(self, ids, name, PartFeatureDefinition::Split(Box::new(def)))
    }

    pub(crate) fn edit_split(
        &mut self,
        id: FeatureId,
        def: SplitDefinition,
    ) -> Result<(), HistoryError> {
        replace_def(self, id, PartFeatureDefinition::Split(Box::new(def)))
    }

    pub(crate) fn create_slot(
        &mut self,
        name: &str,
        def: SlotDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        append_def(self, ids, name, PartFeatureDefinition::Slot(Box::new(def)))
    }

    pub(crate) fn create_thread(
        &mut self,
        name: &str,
        def: ThreadDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        append_def(
            self,
            ids,
            name,
            PartFeatureDefinition::Thread(Box::new(def)),
        )
    }

    pub(crate) fn edit_thread(
        &mut self,
        id: FeatureId,
        def: ThreadDefinition,
    ) -> Result<(), HistoryError> {
        replace_def(self, id, PartFeatureDefinition::Thread(Box::new(def)))
    }

    pub(crate) fn create_mark(
        &mut self,
        name: &str,
        def: MarkDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        append_def(self, ids, name, PartFeatureDefinition::Mark(Box::new(def)))
    }

    pub(crate) fn edit_mark(
        &mut self,
        id: FeatureId,
        def: MarkDefinition,
    ) -> Result<(), HistoryError> {
        replace_def(self, id, PartFeatureDefinition::Mark(Box::new(def)))
    }

    pub(crate) fn create_finish(
        &mut self,
        name: &str,
        def: FinishDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        append_def(
            self,
            ids,
            name,
            PartFeatureDefinition::Finish(Box::new(def)),
        )
    }

    pub(crate) fn create_copy_object(
        &mut self,
        name: &str,
        def: CopyObjectDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        append_def(
            self,
            ids,
            name,
            PartFeatureDefinition::CopyObject(Box::new(def)),
        )
    }

    pub(crate) fn create_fit_mesh_face(
        &mut self,
        name: &str,
        def: FitMeshFaceDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        append_def(
            self,
            ids,
            name,
            PartFeatureDefinition::FitMeshFace(Box::new(def)),
        )
    }

    pub(crate) fn create_simplify(
        &mut self,
        name: &str,
        def: SimplifyDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        append_def(
            self,
            ids,
            name,
            PartFeatureDefinition::Simplify(Box::new(def)),
        )
    }

    pub(crate) fn create_rectangular_feature_pattern(
        &mut self,
        name: &str,
        def: RectangularPatternDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        append_def(
            self,
            ids,
            name,
            PartFeatureDefinition::RectangularPattern(Box::new(def)),
        )
    }

    pub(crate) fn solve_pending_document_sketches(
        &self,
        options: SketchSolveLimits,
        cancelled: impl FnMut() -> bool,
    ) -> PartSketchSolveOutcome {
        self.solve_document_sketches(options, cancelled)
    }

    pub(crate) fn set_feature_suppressed(
        &mut self,
        id: FeatureId,
        suppressed: bool,
    ) -> Result<(), HistoryError> {
        self.work_geometry
            .set_suppressed(id, suppressed)
            .map(|_| ())
            .map_err(|e| HistoryError::Message(e.to_string()))
    }

    pub(crate) fn document_sketch_health_with_datums(
        &self,
        id: DocumentSketchId,
        datums: &WorkGeometryEvaluation,
    ) -> Result<String, oblikovati_sketch::SketchError> {
        let placed = self.sketches.get(id)?;
        let projections =
            crate::sketch_projection::project_placed_points_with_datums(placed, datums);
        Ok(format!(
            "{:?}",
            placed.health_with_projection_inputs(&self.parameters, &projections)
        ))
    }
}

impl PartHistoryOwner for TestHistory {
    fn current_part_snapshot(&self) -> PartEvalSnapshot {
        self.snapshot().clone()
    }
}

impl TestHistory {
    pub(crate) fn evaluation_snapshot(&self) -> &Self {
        self
    }

    pub(crate) fn create_fillet(
        &mut self,
        token: &u64,
        name: &str,
        def: FilletDefinition,
    ) -> Result<FeatureId, HistoryError> {
        self.edit(token, |snap, ids| snap.create_fillet(name, def, ids))
    }

    pub(crate) fn create_hole(
        &mut self,
        token: &u64,
        name: &str,
        def: HoleDefinition,
    ) -> Result<FeatureId, HistoryError> {
        self.edit(token, |snap, ids| snap.create_hole(name, def, ids))
    }

    pub(crate) fn create_move_body(
        &mut self,
        token: &u64,
        name: &str,
        def: MoveBodyDefinition,
    ) -> Result<FeatureId, HistoryError> {
        self.edit(token, |snap, ids| snap.create_move_body(name, def, ids))
    }

    pub(crate) fn create_shell(
        &mut self,
        token: &u64,
        name: &str,
        def: ShellDefinition,
    ) -> Result<FeatureId, HistoryError> {
        self.edit(token, |snap, ids| snap.create_shell(name, def, ids))
    }
}

impl TestDocumentPackage {
    pub(crate) fn prepare_legacy_part_candidate(
        &self,
        resolver: &dyn crate::codec::sections::LegacyProfileResolver,
    ) -> Result<crate::codec::sections::LegacyPartCandidate, oblikovati_storage::PackageCodecError>
    {
        self.inner().prepare_legacy_part_candidate(resolver)
    }
}
