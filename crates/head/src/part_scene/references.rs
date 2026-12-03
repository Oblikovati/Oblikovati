// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_automation::{PartTopologyAccess, PartUpdateAccess, TopologyEntityKind};
use oblikovati_model::{feature::FeatureId, identity::ReferenceEnvelope};
impl DesktopPartScenes {
    /// Resolve a selected face to its current identity before it becomes a datum parent.
    pub(crate) fn selected_face_reference<
        O: TransactionObserver,
        W: WorkspaceObserver,
        F: DocumentFiles,
    >(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        document: u64,
        feature: FeatureId,
        face: &[u8],
    ) -> Result<String, String> {
        let key = self.selected_face_key(files, document, feature, face)?;
        Ok(super::bodies::body_reference_text(&key))
    }
    fn selected_face_key<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        document: u64,
        feature: FeatureId,
        face: &[u8],
    ) -> Result<Vec<u8>, String> {
        self.ensure_current(files, document)?;
        let workspace = files.workspace();
        let session = workspace
            .session(document)
            .map_err(|error| error.to_string())?;
        let guid = workspace
            .identity(document)
            .map_err(|error| error.to_string())?
            .internal_name;
        self.current(session)?
            .inspect_body_reference(feature, face, |body| {
                body.face_topology(session.history(), guid, face)
            })?;
        Ok(face.to_vec())
    }
    pub(crate) fn sketch_support_face<
        O: TransactionObserver,
        W: WorkspaceObserver,
        F: DocumentFiles,
    >(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        document: u64,
        line: [[f64; 3]; 2],
    ) -> Result<Option<oblikovati_model::feature::work_plane::WorkPlaneFaceReference>, String> {
        self.ensure_current(files, document)?;
        let Some((feature, face)) = self.face_on_line(files, document, line)? else {
            return Ok(None);
        };
        let key = self.selected_face_key(files, document, feature, &face)?;
        oblikovati_model::feature::work_plane::WorkPlaneFaceReference::new(key).map(Some)
    }

    pub(crate) fn sketch_placement_for_face<
        O: TransactionObserver,
        W: WorkspaceObserver,
        F: DocumentFiles,
    >(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        document: u64,
        face: oblikovati_model::feature::work_plane::WorkPlaneFaceReference,
        seam_angle: f64,
    ) -> Result<oblikovati_model::document_sketch::SketchPlacement, String> {
        let wrapped = oblikovati_model::document_sketch::WrappedCylinderPlacement::new(
            face.clone(),
            seam_angle,
        )
        .map_err(|cause| cause.to_string())?;
        if self
            .wrapped_cylinder_support(files, document, &wrapped)?
            .is_some()
        {
            return Ok(
                oblikovati_model::document_sketch::SketchPlacement::WrappedCylinder(wrapped),
            );
        }
        Ok(oblikovati_model::document_sketch::SketchPlacement::Face(
            face,
        ))
    }

    pub(crate) fn wrapped_cylinder_support<
        O: TransactionObserver,
        W: WorkspaceObserver,
        F: DocumentFiles,
    >(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        document: u64,
        wrapped: &oblikovati_model::document_sketch::WrappedCylinderPlacement,
    ) -> Result<Option<oblikovati_martensite::WrappedCylinderSupportInfo>, String> {
        self.ensure_current(files, document)?;
        self.wrapped_cylinder_support_cached(files, document, wrapped)
    }

    pub(crate) fn wrapped_cylinder_support_cached<
        O: TransactionObserver,
        W: WorkspaceObserver,
        F: DocumentFiles,
    >(
        &self,
        files: &FileWorkspace<O, W, F>,
        document: u64,
        wrapped: &oblikovati_model::document_sketch::WrappedCylinderPlacement,
    ) -> Result<Option<oblikovati_martensite::WrappedCylinderSupportInfo>, String> {
        let workspace = files.workspace();
        let session = workspace
            .session(document)
            .map_err(|error| error.to_string())?;
        let guid = workspace
            .identity(document)
            .map_err(|error| error.to_string())?
            .internal_name;
        let policy = self
            .resolution
            .unwrap_or_else(crate::part_scene::resolution_policy::desktop_policy);
        self.current(session)?.inspect_body_reference(
            wrapped.face().source(),
            wrapped.face().key(),
            |body| {
                oblikovati_martensite::inspect_named_cylinder_face_with_policy(
                    body,
                    session.history(),
                    guid,
                    wrapped.face().key(),
                    wrapped.seam_angle(),
                    policy,
                )
            },
        )
    }

    pub(crate) fn preview_wrapped_cylinder_extrusion<
        O: TransactionObserver,
        W: WorkspaceObserver,
        F: DocumentFiles,
    >(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        document: u64,
        input: oblikovati_model::feature::sketch_prism::ResolvedWrappedCylinderPrism<'_>,
        policy: oblikovati_martensite::PrismResolutionPolicy,
    ) -> Result<oblikovati_martensite::PrismPresentation, String> {
        self.ensure_current(files, document)?;
        let workspace = files.workspace();
        let session = workspace
            .session(document)
            .map_err(|error| error.to_string())?;
        let guid = workspace
            .identity(document)
            .map_err(|error| error.to_string())?
            .internal_name;
        self.current(session)?.inspect_body_reference(
            input.support.face().source(),
            input.support.face().key(),
            |body| {
                oblikovati_martensite::preview_wrapped_cylinder_extrusion(
                    body,
                    session.history(),
                    guid,
                    oblikovati_model::feature::sketch_prism::ResolvedWrappedCylinderPrism {
                        sketch: input.sketch,
                        verification: input.verification,
                        support: input.support,
                        selection: input.selection,
                        additional_outputs: input.additional_outputs,
                        depth: input.depth,
                        kind: input.kind,
                    },
                    policy,
                    crate::part_scene::DISPLAY_MESH,
                    || false,
                )
                .map_err(|cause| cause.to_string())
            },
        )
    }
}
impl<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles> PartUpdateAccess<O, W, F>
    for DesktopPartScenes
{
    fn adopt_checkpoints(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        document: u64,
        candidate: oblikovati_automation::CertifiedCheckpointCandidate,
        transition: &oblikovati_model::history::EvaluationTransition,
    ) -> Result<(), String> {
        self.replay
            .adopt_checkpoints(files, document, candidate, transition)?;
        self.active_replay = Some(document);
        self.invalidate_presentation();
        Ok(())
    }
    fn cached_checkpoint_prefix(
        &self,
        files: &FileWorkspace<O, W, F>,
        document: u64,
    ) -> Result<Option<oblikovati_automation::CertifiedCheckpointPrefix>, String> {
        self.replay.cached_checkpoint_prefix(files, document)
    }
    fn adopt_candidate(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        document: u64,
        candidate: oblikovati_automation::CertifiedPartCandidate,
        transition: &oblikovati_model::history::EvaluationTransition,
    ) -> Result<(), String> {
        self.replay
            .adopt_candidate(files, document, candidate, transition)?;
        self.active_replay = Some(document);
        self.invalidate_presentation();
        Ok(())
    }
    fn resolution_policy(&self) -> Option<oblikovati_martensite::PrismResolutionPolicy> {
        self.resolution
    }
    fn ensure_part(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        document: u64,
    ) -> Result<(), String> {
        self.ensure_current(files, document)
    }
    fn current_part<'a>(
        &'a self,
        files: &'a FileWorkspace<O, W, F>,
        document: u64,
    ) -> Result<
        &'a oblikovati_model::feature::part::PartFeatureEvaluation<
            oblikovati_martensite::NamedSolid,
            oblikovati_martensite::EvaluationFailure,
        >,
        String,
    > {
        self.replay.current_part(files, document)
    }
    fn candidate_prefix(
        &self,
        files: &FileWorkspace<O, W, F>,
        document: u64,
    ) -> Result<oblikovati_automation::CertifiedPartPrefix, String> {
        self.replay.candidate_prefix(files, document)
    }
    fn blend_body(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        document: u64,
        edges: &[Vec<u8>],
    ) -> Result<Vec<u8>, String> {
        self.replay.blend_body(files, document, edges)
    }
    fn update_part(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        document: u64,
    ) -> Result<Vec<oblikovati_api::wire::FeatureError>, String> {
        self.recompute_for_api(files, document)
    }
    fn part_requires_update(
        &mut self,
        files: &FileWorkspace<O, W, F>,
        document: u64,
    ) -> Result<bool, String> {
        self.requires_update_for_api(files, document)
    }
    fn resolve_planar_face(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        document: u64,
        face: &oblikovati_model::feature::work_plane::WorkPlaneFaceReference,
    ) -> Result<oblikovati_model::sketch::SketchPlane, String> {
        self.ensure_current(files, document)?;
        let session = files
            .workspace()
            .session(document)
            .map_err(|error| error.to_string())?;
        oblikovati_automation::resolve_slot_face(files, document, self.active_slot(session)?, face)
    }
    fn datum_evaluation(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        document: u64,
    ) -> Result<oblikovati_model::feature::work_geometry::WorkGeometryEvaluation, String> {
        self.ensure_current(files, document)?;
        let session = files
            .workspace()
            .session(document)
            .map_err(|error| error.to_string())?;
        Ok(self.current(session)?.datum_evaluation())
    }
    fn preview_datums(
        &mut self,
        files: &FileWorkspace<O, W, F>,
        document: u64,
        candidate: &oblikovati_model::history::DocumentSnapshot,
    ) -> Result<oblikovati_model::feature::work_geometry::WorkGeometryEvaluation, String> {
        oblikovati_automation::preview_part_datums(files, document, candidate, self.resolution)
    }
    fn current_part_datums(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        document: u64,
    ) -> Result<oblikovati_session::part_evaluation::CurrentPartDatums, String> {
        self.ensure_current(files, document)?;
        let session = files
            .workspace()
            .session(document)
            .map_err(|error| error.to_string())?;
        self.active_slot(session)?
            .current_datums(session)
            .map_err(|error| error.to_string())
    }
    fn current_part_datums_for_face(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        document: u64,
        face: &oblikovati_model::feature::work_plane::WorkPlaneFaceReference,
    ) -> Result<oblikovati_session::part_evaluation::CurrentPartDatums, String> {
        self.ensure_current(files, document)?;
        let session = files
            .workspace()
            .session(document)
            .map_err(|error| error.to_string())?;
        oblikovati_automation::slot_datums_for_face(
            files,
            document,
            self.active_slot(session)?,
            face,
        )
    }
}
impl<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles> PartTopologyAccess<O, W, F>
    for DesktopPartScenes
{
    fn assembly_view_producer(&mut self) -> Result<String, String> {
        self.assembly_producer_digest()
    }
    fn assembly_view(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        document: u64,
    ) -> Result<
        (
            Vec<oblikovati_persistence::package::SavedAssemblyTriangle>,
            f64,
            f64,
        ),
        String,
    > {
        let update =
            self.evaluate_assembly_for_view(files, document, AssemblyViewMode::Persisted)?;
        if update.status.unavailable_count() != 0 {
            return Err(format!(
                "assembly {document}: expected complete presentation: {:?}",
                update.status
            ));
        }
        let triangles = update
            .scene
            .triangles
            .into_iter()
            .map(
                |triangle| oblikovati_persistence::package::SavedAssemblyTriangle {
                    face_index: triangle.face_index,
                    positions: triangle.positions,
                    color: triangle.color,
                },
            )
            .collect();
        Ok((
            triangles,
            DISPLAY_MESH.chord_error,
            DISPLAY_MESH.angular_error,
        ))
    }
    fn list_bodies(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        document: u64,
    ) -> Result<Vec<oblikovati_api::wire::BodyInfo>, String> {
        self.ensure_current(files, document)?;
        self.body_infos(files, document)
    }
    fn reference_keys(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        document: u64,
    ) -> Result<oblikovati_api::wire::ReferenceKeysResult, String> {
        self.ensure_current(files, document)?;
        self.topology_keys(files, document)
    }
    fn physical_properties(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        document: u64,
        index: Option<i64>,
        density: f64,
    ) -> Result<oblikovati_api::wire::MassPropertiesResult, String> {
        self.ensure_current(files, document)?;
        self.body_physical_properties(files, document, index, density)
    }
    fn face_area(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        document: u64,
        index: i64,
        key: &[u8],
    ) -> Result<f64, String> {
        self.measure_selected_body(files, document, index, |body, history, guid| {
            body.face_area(history, guid, key)
        })
    }
    fn edge_length(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        document: u64,
        index: i64,
        key: &[u8],
    ) -> Result<f64, String> {
        self.measure_selected_body(files, document, index, |body, history, guid| {
            body.edge_length(history, guid, key)
        })
    }
    fn model_health(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        document: u64,
    ) -> Result<oblikovati_api::wire::ModelHealthResult, String> {
        self.ensure_current(files, document)?;
        self.current_model_health(files, document)
    }
    fn verify(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        document: u64,
        key: &[u8],
        kind: TopologyEntityKind,
    ) -> Result<(), String> {
        let envelope = ReferenceEnvelope::decode(key).map_err(|cause| cause.to_string())?;
        self.ensure_current(files, document)?;
        let (session, guid, evaluation) = self.evaluated_document(files, document)?;
        let feature = FeatureId(envelope.context);
        evaluation.inspect_body_reference(feature, key, |body| match kind {
            TopologyEntityKind::Body => body
                .topology_summary(session.history(), guid, key)
                .map(|_| ()),
            TopologyEntityKind::Face => body.face_area(session.history(), guid, key).map(|_| ()),
        })
    }
}

impl DesktopPartScenes {
    fn measure_selected_body<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        document: u64,
        index: i64,
        measure: impl FnOnce(
            &NamedSolid,
            &oblikovati_model::history::DocumentEditHistory,
            oblikovati_model::identity::DocumentGuid,
        ) -> Result<f64, String>,
    ) -> Result<f64, String> {
        self.ensure_current(files, document)?;
        let (session, guid, evaluation) = self.evaluated_document(files, document)?;
        let bodies: Vec<_> = evaluation.ordered_bodies().collect();
        let body = super::physical::selected_body(&bodies, index)?;
        measure(body, session.history(), guid)
    }
}
