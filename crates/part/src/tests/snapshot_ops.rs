// SPDX-License-Identifier: GPL-2.0-only
//! Snapshot authoring helpers for migrated Part bounded-context tests (`crates/part/src/tests/`).

#![allow(dead_code)]

use super::harness::{DocumentSketchCreation, HistoryError, RecipeReservations};
use crate::eval_source::{PartEvalSnapshot, PartSketchSolveOutcome, SketchSolveLimits};
use crate::feature::{
    AuthoredFeature, FeatureId, chamfer::ChamferDefinition,
    circular_pattern::CircularPatternDefinition, derived_part::DerivedPartDefinition,
    draft::DraftDefinition, fillet::FilletDefinition, freeform::FreeformDefinition,
    imate::IMateDefinition, imported_model::ImportedModelDefinition, mirror::MirrorDefinition,
    part::PartFeatureDefinition, repair_bodies::RepairBodiesDefinition,
    sketch_coil::SketchCoilDefinition, sketch_decal::SketchDecalDefinition,
    sketch_driven_pattern::SketchDrivenPatternDefinition, sketch_emboss::SketchEmbossDefinition,
    sketch_loft::SketchLoftDefinition, sketch_prism::SketchPrismDefinition,
    sketch_revolve::SketchRevolveDefinition, sketch_rib::SketchRibDefinition,
    sketch_sweep::SketchSweepDefinition, surfacing_feature::SurfacingFeatureDefinition,
    thicken_offset::ThickenOffsetDefinition, unwrap::UnwrapDefinition,
};
use oblikovati_sketch::{DocumentSketchId, Sketch2D, SketchPlacement};

/// Marker trait retained so migrated test imports stay concise.
pub(crate) trait TestSnapshotExt {}
impl TestSnapshotExt for PartEvalSnapshot {}

fn hide_sketch(snap: &mut PartEvalSnapshot, sketch: DocumentSketchId) {
    let _ = snap
        .sketches
        .set_visible(sketch, false)
        .or_else(|_| snap.sketches.set_spatial_visible(sketch, false));
}

pub(super) fn append_def(
    snap: &mut PartEvalSnapshot,
    ids: &mut RecipeReservations<'_>,
    name: &str,
    def: PartFeatureDefinition,
) -> Result<FeatureId, HistoryError> {
    let id = ids.allocate_feature()?;
    let reads = def.reads();
    snap.work_geometry
        .append(AuthoredFeature::new(id, name, def, reads))
        .map_err(|e| HistoryError::Message(e.to_string()))?;
    snap.refresh_prism_reads()?;
    Ok(id)
}

pub(super) fn replace_def(
    snap: &mut PartEvalSnapshot,
    id: FeatureId,
    def: PartFeatureDefinition,
) -> Result<(), HistoryError> {
    let reads = def.reads();
    snap.work_geometry
        .replace(id, def, reads)
        .map_err(|e| HistoryError::Message(e.to_string()))?;
    snap.refresh_prism_reads()?;
    Ok(())
}

impl PartEvalSnapshot {
    pub(crate) fn part_eval_snapshot(&self) -> PartEvalSnapshot {
        self.clone()
    }

    pub(crate) fn solve_document_sketches(
        &self,
        options: SketchSolveLimits,
        cancelled: impl FnMut() -> bool,
    ) -> PartSketchSolveOutcome {
        let datums = self
            .work_geometry
            .evaluate_work_geometry(&self.parameters)
            .expect("evaluate datums");
        self.solve_pending_document_sketches_with_datums(options, cancelled, &datums)
    }

    pub(crate) fn create_document_sketch(
        &mut self,
        req: &DocumentSketchCreation,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<DocumentSketchId, HistoryError> {
        let id = ids.allocate_sketch()?;
        let geom = Sketch2D::default();
        match &req.placement {
            SketchPlacement::Fixed(plane) => self.sketches.add(id, &req.name, *plane, geom),
            SketchPlacement::Face(face) => {
                self.sketches.add_on_face(id, &req.name, face.clone(), geom)
            }
            SketchPlacement::WorkPlane(wp) => {
                self.sketches.add_on_work_plane(id, &req.name, *wp, geom)
            }
            SketchPlacement::OriginPlane(origin) => self
                .sketches
                .add_on_origin_plane(id, &req.name, *origin, geom),
            SketchPlacement::WrappedCylinder(wrapped) => {
                self.sketches
                    .add_on_wrapped_cylinder(id, &req.name, wrapped.clone(), geom)
            }
        }
        .map_err(|e| HistoryError::Message(e.to_string()))?;
        Ok(id)
    }

    pub(crate) fn create_sketch_prism(
        &mut self,
        name: &str,
        def: SketchPrismDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        let src = def.sketch();
        let id = append_def(
            self,
            ids,
            name,
            PartFeatureDefinition::SketchPrism(Box::new(def)),
        )?;
        hide_sketch(self, src);
        Ok(id)
    }

    pub(crate) fn create_sketch_revolve(
        &mut self,
        name: &str,
        def: SketchRevolveDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        let src = def.sketch();
        let id = append_def(
            self,
            ids,
            name,
            PartFeatureDefinition::SketchRevolve(Box::new(def)),
        )?;
        hide_sketch(self, src);
        Ok(id)
    }

    pub(crate) fn create_sketch_sweep(
        &mut self,
        name: &str,
        def: SketchSweepDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        let sources = [def.recipe().profile_sketch, def.recipe().path_sketch];
        let id = append_def(
            self,
            ids,
            name,
            PartFeatureDefinition::SketchSweep(Box::new(def)),
        )?;
        for sk in sources {
            hide_sketch(self, sk);
        }
        Ok(id)
    }

    pub(crate) fn create_sketch_loft(
        &mut self,
        name: &str,
        def: SketchLoftDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        append_def(
            self,
            ids,
            name,
            PartFeatureDefinition::SketchLoft(Box::new(def)),
        )
    }

    pub(crate) fn create_sketch_rib(
        &mut self,
        name: &str,
        def: SketchRibDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        append_def(
            self,
            ids,
            name,
            PartFeatureDefinition::SketchRib(Box::new(def)),
        )
    }

    pub(crate) fn create_sketch_coil(
        &mut self,
        name: &str,
        def: SketchCoilDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        append_def(
            self,
            ids,
            name,
            PartFeatureDefinition::SketchCoil(Box::new(def)),
        )
    }

    pub(crate) fn create_sketch_emboss(
        &mut self,
        name: &str,
        def: SketchEmbossDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        append_def(
            self,
            ids,
            name,
            PartFeatureDefinition::SketchEmboss(Box::new(def)),
        )
    }

    pub(crate) fn create_sketch_decal(
        &mut self,
        name: &str,
        def: SketchDecalDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        append_def(
            self,
            ids,
            name,
            PartFeatureDefinition::SketchDecal(Box::new(def)),
        )
    }

    pub(crate) fn create_fillet(
        &mut self,
        name: &str,
        def: FilletDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        append_def(
            self,
            ids,
            name,
            PartFeatureDefinition::Fillet(Box::new(def)),
        )
    }

    pub(crate) fn create_chamfer(
        &mut self,
        name: &str,
        def: ChamferDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        append_def(
            self,
            ids,
            name,
            PartFeatureDefinition::Chamfer(Box::new(def)),
        )
    }

    pub(crate) fn create_draft(
        &mut self,
        name: &str,
        def: DraftDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        append_def(self, ids, name, PartFeatureDefinition::Draft(Box::new(def)))
    }

    pub(crate) fn create_freeform(
        &mut self,
        name: &str,
        def: FreeformDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        append_def(
            self,
            ids,
            name,
            PartFeatureDefinition::Freeform(Box::new(def)),
        )
    }

    pub(crate) fn edit_freeform(
        &mut self,
        id: FeatureId,
        def: FreeformDefinition,
    ) -> Result<(), HistoryError> {
        replace_def(self, id, PartFeatureDefinition::Freeform(Box::new(def)))
    }

    pub(crate) fn create_imate(
        &mut self,
        name: &str,
        def: IMateDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        append_def(self, ids, name, PartFeatureDefinition::IMate(Box::new(def)))
    }

    pub(crate) fn edit_imate(
        &mut self,
        id: FeatureId,
        def: IMateDefinition,
    ) -> Result<(), HistoryError> {
        replace_def(self, id, PartFeatureDefinition::IMate(Box::new(def)))
    }

    pub(crate) fn create_imported_model(
        &mut self,
        name: &str,
        def: ImportedModelDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        append_def(
            self,
            ids,
            name,
            PartFeatureDefinition::ImportedModel(Box::new(def)),
        )
    }

    pub(crate) fn create_derived_part(
        &mut self,
        name: &str,
        def: DerivedPartDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        append_def(
            self,
            ids,
            name,
            PartFeatureDefinition::DerivedPart(Box::new(def)),
        )
    }

    pub(crate) fn create_mirrored_features(
        &mut self,
        name: &str,
        def: MirrorDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        append_def(
            self,
            ids,
            name,
            PartFeatureDefinition::Mirror(Box::new(def)),
        )
    }

    pub(crate) fn replace_mirror(
        &mut self,
        id: FeatureId,
        def: MirrorDefinition,
    ) -> Result<(), HistoryError> {
        replace_def(self, id, PartFeatureDefinition::Mirror(Box::new(def)))
    }

    pub(crate) fn create_circular_feature_pattern(
        &mut self,
        name: &str,
        def: CircularPatternDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        append_def(
            self,
            ids,
            name,
            PartFeatureDefinition::CircularPattern(Box::new(def)),
        )
    }

    pub(crate) fn replace_circular_pattern(
        &mut self,
        id: FeatureId,
        def: CircularPatternDefinition,
    ) -> Result<(), HistoryError> {
        replace_def(
            self,
            id,
            PartFeatureDefinition::CircularPattern(Box::new(def)),
        )
    }

    pub(crate) fn create_sketch_driven_pattern(
        &mut self,
        name: &str,
        def: SketchDrivenPatternDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        append_def(
            self,
            ids,
            name,
            PartFeatureDefinition::SketchDrivenPattern(Box::new(def)),
        )
    }

    pub(crate) fn replace_sketch_driven_pattern(
        &mut self,
        id: FeatureId,
        def: SketchDrivenPatternDefinition,
    ) -> Result<(), HistoryError> {
        replace_def(
            self,
            id,
            PartFeatureDefinition::SketchDrivenPattern(Box::new(def)),
        )
    }

    pub(crate) fn create_repair_bodies(
        &mut self,
        name: &str,
        def: RepairBodiesDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        append_def(
            self,
            ids,
            name,
            PartFeatureDefinition::RepairBodies(Box::new(def)),
        )
    }

    pub(crate) fn replace_repair_bodies(
        &mut self,
        id: FeatureId,
        def: RepairBodiesDefinition,
    ) -> Result<(), HistoryError> {
        replace_def(self, id, PartFeatureDefinition::RepairBodies(Box::new(def)))
    }

    pub(crate) fn create_surfacing_feature(
        &mut self,
        name: &str,
        def: SurfacingFeatureDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        append_def(
            self,
            ids,
            name,
            PartFeatureDefinition::Surfacing(Box::new(def)),
        )
    }

    pub(crate) fn create_thicken_offset(
        &mut self,
        name: &str,
        def: ThickenOffsetDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        append_def(
            self,
            ids,
            name,
            PartFeatureDefinition::ThickenOffset(Box::new(def)),
        )
    }

    pub(crate) fn create_unwrap(
        &mut self,
        name: &str,
        def: UnwrapDefinition,
        ids: &mut RecipeReservations<'_>,
    ) -> Result<FeatureId, HistoryError> {
        append_def(
            self,
            ids,
            name,
            PartFeatureDefinition::Unwrap(Box::new(def)),
        )
    }
}
