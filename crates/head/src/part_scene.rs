// SPDX-License-Identifier: GPL-2.0-only
use oblikovati_martensite::{NamedSolid, PrismMeshOptions};
use oblikovati_model::feature::{
    FeatureEvaluationStatus, FeatureHealthRecord, part::PartFeatureFailure,
};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{
    TransactionObserver, files::FileWorkspace, part_evaluation::PartEvaluationSlot,
    workspace::WorkspaceObserver,
};
use oblikovati_viewport::{PartPresentationDecline, ViewportScene};
mod assembly;
use assembly::AssemblyViewMode;
mod assembly_pick;
mod edge_pick;
pub(crate) mod extrusion;
mod face_display;
pub(crate) mod pick_candidates;
pub(crate) mod resolution_policy;
mod selection_bounds;
mod update;
pub(crate) const NEW_SOLID_PREVIEW: [f32; 4] = [20. / 255., 184. / 255., 166. / 255., 0.22];
/// Owned display state names its document and generation; kernel handles stay in result storage.
#[derive(Clone, Debug)]
pub struct HeadSceneStatus {
    pub source: Option<(u64, u64)>,
    pub cached_assembly: bool,
    pub visible_bodies: usize,
    pub health:
        Vec<FeatureHealthRecord<PartFeatureFailure<oblikovati_martensite::EvaluationFailure>>>,
    pub presentation_declines: Vec<PartPresentationDecline>,
    pub scene_errors: Vec<String>,
}
impl HeadSceneStatus {
    /// Show current solid and failure counts; example: `status.title()` for the native window.
    pub fn title(&self) -> String {
        let Some((document, generation)) = self.source else {
            return "Oblikovati".into();
        };
        if self.cached_assembly {
            return format!(
                "Oblikovati - document {document} generation {generation} - express assembly"
            );
        }
        let unavailable = self.unavailable_count();
        let title = format!(
            "Oblikovati - document {document} generation {generation} - {} solids, {unavailable} unavailable features",
            self.visible_bodies
        );
        self.scene_errors
            .first()
            .map_or(title.clone(), |error| format!("{title} - {error}"))
    }
    fn unavailable_count(&self) -> usize {
        self.health
            .iter()
            .filter(|record| {
                matches!(
                    record.status,
                    FeatureEvaluationStatus::Failed(_)
                        | FeatureEvaluationStatus::Blocked { .. }
                        | FeatureEvaluationStatus::ConditionFailed(_)
                )
            })
            .count()
            + self.presentation_declines.len()
            + self.scene_errors.len()
    }
}
/// One complete replacement, including empty scenes after close or suppression.
pub struct HeadSceneUpdate {
    pub scene: ViewportScene,
    pub status: HeadSceneStatus,
}
#[derive(Default)]
pub(crate) struct DesktopPartScenes {
    producer_digest: crate::assembly_producer::AsyncProducerDigest,
    source: Option<assembly::SceneSource>,
    scene_failure: Option<(u64, u64, String)>,
    presentation_invalidated: bool,
    occurrence_selection: Option<oblikovati_gui::GuiOccurrencePath>,
    occurrence_highlights: std::collections::BTreeMap<oblikovati_gui::GuiOccurrencePath, [f32; 4]>,
    face_selection: Option<face_display::FaceSelection>,
    face_mesh_cache: Option<face_display::FaceMeshCache>,
    #[cfg(test)]
    face_mesh_builds: usize,
    #[cfg(test)]
    checkpoint_previews: std::cell::Cell<usize>,
    #[cfg(test)]
    extrusion_prefix_previews: std::cell::Cell<usize>,
    resolution: Option<oblikovati_martensite::PrismResolutionPolicy>,
    replay: oblikovati_automation::PartReplayService,
    active_replay: Option<u64>,
}
impl DesktopPartScenes {
    #[cfg(test)]
    pub(crate) fn set_test_producer_digest(&mut self, digest: Result<String, String>) {
        self.producer_digest.set_test_result(digest);
    }

    #[cfg(test)]
    pub(crate) fn set_test_producer_loader(
        &mut self,
        loader: impl FnOnce() -> Result<String, String> + Send + 'static,
    ) {
        self.producer_digest.set_test_loader(loader);
    }

    #[cfg(test)]
    pub(crate) fn has_assembly_producer_digest(&self) -> bool {
        self.producer_digest.is_started()
    }

    pub(crate) fn assembly_producer_mut(
        &mut self,
    ) -> &mut crate::assembly_producer::AsyncProducerDigest {
        &mut self.producer_digest
    }

    pub(crate) fn assembly_producer_digest(&mut self) -> Result<String, String> {
        self.producer_digest.blocking_get()
    }

    pub(crate) fn sketch_continuity_resolver<
        O: TransactionObserver,
        W: WorkspaceObserver,
        F: DocumentFiles,
    >(
        &self,
        files: &FileWorkspace<O, W, F>,
        document: u64,
    ) -> Result<oblikovati_automation::PartSketchContinuity, String> {
        let workspace = files.workspace();
        let guid = workspace
            .identity(document)
            .map_err(|error| error.to_string())?
            .internal_name;
        let options = workspace
            .session(document)
            .map_err(|error| error.to_string())?
            .sketch_solve_options();
        Ok(oblikovati_automation::PartSketchContinuity::new(
            guid,
            self.resolution,
            options,
        ))
    }
    pub(crate) fn use_certified_resolution(
        &mut self,
        resolution: oblikovati_martensite::PrismResolutionPolicy,
    ) -> Result<(), String> {
        self.clear();
        self.replay = oblikovati_automation::PartReplayService::with_policy(resolution)?;
        self.resolution = Some(resolution);
        Ok(())
    }
    pub(crate) fn edge_pick_available(&self) -> bool {
        self.certified_part_feature_available()
    }
    pub(crate) fn certified_part_feature_available(&self) -> bool {
        self.resolution.is_some()
    }
    pub fn refresh<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
    ) -> Result<Option<HeadSceneUpdate>, String> {
        let source = match assembly::active_scene_source(files) {
            Ok(source) => source,
            Err(error) => return self.failed_assembly_scene(files, error),
        };
        if source == self.source && self.scene_failure.is_none() && !self.presentation_invalidated {
            return Ok(None);
        }
        let update = match &source {
            Some(source) if source.is_assembly => {
                match self.evaluate_assembly(files, source.document) {
                    Ok(scene) => scene,
                    Err(error) => return self.failed_assembly_scene(files, error),
                }
            }
            Some(source) => self.evaluate(files, source.document)?,
            None => self.empty(),
        };
        self.source = source;
        self.scene_failure = None;
        self.presentation_invalidated = false;
        Ok(Some(update))
    }
    fn evaluate<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        document: u64,
    ) -> Result<HeadSceneUpdate, String> {
        self.ensure_current(files, document)?;
        self.present_current(files, document, AssemblyViewMode::Live)
    }
    pub(crate) fn ensure_current<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &mut FileWorkspace<O, W, F>,
        document: u64,
    ) -> Result<(), String> {
        use oblikovati_automation::PartUpdateAccess;
        let session = files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        if self
            .replay
            .slot(files, document)
            .is_none_or(|slot| slot.current(session).is_err())
        {
            self.replay.update_part(files, document)?;
        }
        self.active_replay = Some(document);
        Ok(())
    }
    fn active_slot<'a, O: TransactionObserver>(
        &self,
        session: &'a oblikovati_session::DocumentSession<O>,
    ) -> Result<&'a PartEvaluationSlot<NamedSolid, oblikovati_martensite::EvaluationFailure>, String>
    {
        let document = self
            .active_replay
            .ok_or("part replay: expected an active document")?;
        if document != session.document_id() {
            return Err(format!(
                "document {}: expected active document {document}",
                session.document_id()
            ));
        }
        session
            .owned_part_slot(self.resolution)
            .ok_or_else(|| format!("document {document} part replay: expected a retained result"))
    }
    /// Borrow only this session's current published bodies; example: `scenes.current(session)?`.
    pub(crate) fn current<'a, O: TransactionObserver>(
        &'a self,
        session: &'a oblikovati_session::DocumentSession<O>,
    ) -> Result<
        &'a oblikovati_model::feature::part::PartFeatureEvaluation<
            NamedSolid,
            oblikovati_martensite::EvaluationFailure,
        >,
        String,
    > {
        self.active_slot(session)?
            .current(session)
            .map_err(|cause| cause.to_string())
    }
    fn present_current<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &mut self,
        files: &FileWorkspace<O, W, F>,
        document: u64,
        mode: AssemblyViewMode,
    ) -> Result<HeadSceneUpdate, String> {
        let session = files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let guid = files
            .workspace()
            .identity(document)
            .map_err(|cause| cause.to_string())?
            .internal_name;
        let active = files.workspace().active_document() == Some(document);
        self.prepare_face_mesh_cache(session, document, guid, mode, active)?;
        let evaluated = self.current(session)?;
        let style = |body: &NamedSolid| {
            let key =
                bodies::body_reference_text(body.body_reference_key(session.history(), guid)?);
            if mode == AssemblyViewMode::Live && !session.body_visible(&key) {
                return Ok(None);
            }
            if mode == AssemblyViewMode::Live
                && session
                    .selected_browser_bodies()
                    .iter()
                    .any(|body| body.key == key)
            {
                return Ok(Some(CHOSEN_BODY_COLOR));
            }
            Ok(Some(body_color(files, session.snapshot(), &key)?))
        };
        if mode == AssemblyViewMode::Live
            && let Some(cache) = self.face_mesh_cache.as_ref()
            && cache.source == (document, session.generation())
        {
            let empty = (document, session.generation(), Vec::new(), [0; 3]);
            let selection = self
                .face_selection
                .as_ref()
                .filter(|item| (item.0, item.1) == cache.source)
                .unwrap_or(&empty);
            return face_display::selected_face_scene(evaluated, cache, selection, style);
        }
        render_part_scene(evaluated, (document, session.generation()), style)
    }
    pub(crate) fn empty(&mut self) -> HeadSceneUpdate {
        self.active_replay = None;
        self.face_mesh_cache = None;
        HeadSceneUpdate {
            scene: ViewportScene {
                background: [0., 0., 1.],
                triangles: Vec::new(),
            },
            status: HeadSceneStatus {
                source: None,
                cached_assembly: false,
                visible_bodies: 0,
                health: Vec::new(),
                presentation_declines: Vec::new(),
                scene_errors: Vec::new(),
            },
        }
    }
    /// The outline of a feature's solid, face by face, or of one of its faces; empty for a
    /// feature with no body. Example: `scenes.feature_edges(session, feature, None)?`.
    pub(crate) fn feature_edges<O: TransactionObserver>(
        &self,
        session: &oblikovati_session::DocumentSession<O>,
        document: oblikovati_model::identity::DocumentGuid,
        feature: oblikovati_model::feature::FeatureId,
        only: Option<&[u8]>,
    ) -> Result<Vec<[[f64; 3]; 2]>, String> {
        let evaluation = self.current(session)?;
        if let Some(key) = only {
            return evaluation.inspect_body_reference(feature, key, |body| {
                body.face_outlines(session.history(), document, Some(key), DISPLAY_MESH)
            });
        }
        let mut outline = Vec::new();
        for body in evaluation.bodies_for_feature(feature) {
            outline.extend(body.face_outlines(session.history(), document, None, DISPLAY_MESH)?);
        }
        Ok(outline)
    }
    /// The nearest face on a line of sight, over every solid of the part.
    /// Example: `scenes.face_on_line(files, document, window.view_line(pixel)?)?`.
    pub(crate) fn face_on_line<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
        &self,
        files: &FileWorkspace<O, W, F>,
        document: u64,
        line: [[f64; 3]; 2],
    ) -> Result<Option<(oblikovati_model::feature::FeatureId, Vec<u8>)>, String> {
        let filter = oblikovati_session::selection::SelectionFilter::only([
            oblikovati_session::selection::SelectionKind::Face,
        ]);
        let candidates = self.part_candidates(files, document, line, &filter)?;
        let ambient = oblikovati_session::selection::AmbientSelectionFilter::default();
        match candidates.resolve(&filter, &ambient, 0.)? {
            Some(pick_candidates::PickTarget::Face(feature, role)) => Ok(Some((feature, role))),
            None => Ok(None),
            Some(other) => Err(format!("part hit {other:?}: expected a face")),
        }
    }
    pub(crate) fn part_candidates<
        O: TransactionObserver,
        W: WorkspaceObserver,
        F: DocumentFiles,
    >(
        &self,
        files: &FileWorkspace<O, W, F>,
        document: u64,
        line: [[f64; 3]; 2],
        allowed: &oblikovati_session::selection::SelectionFilter,
    ) -> Result<pick_candidates::PickCandidates, String> {
        let session = files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let guid = files
            .workspace()
            .identity(document)
            .map_err(|cause| cause.to_string())?
            .internal_name;
        let evaluated = self.current(session)?;
        let mut candidates =
            pick_candidates::PickCandidates::new(pick_candidates::PickCoverage::NearestFacePerBody);
        for (feature, body) in evaluated.ordered_body_outputs() {
            let key =
                bodies::body_reference_text(body.body_reference_key(session.history(), guid)?);
            if !session.body_visible(&key) {
                continue;
            }
            let faces = body.face_hits_on_line(session.history(), guid, line)?;
            candidates.push_body_face_hits(feature, key, faces, allowed)?;
        }
        Ok(candidates)
    }

    pub(crate) fn invalidate_presentation(&mut self) {
        self.presentation_invalidated = true;
    }
    pub(crate) fn set_occurrence_selection(
        &mut self,
        selected: Option<oblikovati_gui::GuiOccurrencePath>,
    ) {
        if self.occurrence_selection != selected {
            self.occurrence_selection = selected;
            self.invalidate_presentation();
        }
    }
    pub(crate) fn set_occurrence_highlights(
        &mut self,
        highlights: std::collections::BTreeMap<oblikovati_gui::GuiOccurrencePath, [f32; 4]>,
    ) {
        if self.occurrence_highlights != highlights {
            self.occurrence_highlights = highlights;
            self.invalidate_presentation();
        }
    }
    pub fn clear(&mut self) {
        self.active_replay = None;
        self.source = None;
        self.scene_failure = None;
        self.face_selection = None;
        self.face_mesh_cache = None;
    }
}

/// How finely a body is meshed for display, in working units and radians.
pub(crate) const DISPLAY_MESH: PrismMeshOptions = oblikovati_drawing::DISPLAY_MESH;
/// A body whose browser row is chosen: scene colours are linear, so this draws as the accent
/// the browser's rows use.
const CHOSEN_BODY_COLOR: [f32; 4] = [0.05, 0.32, 1., 1.];
/// Resolve the body's effective appearance through the document, project, and catalog.
fn body_color<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    snapshot: &oblikovati_model::history::DocumentSnapshot,
    key: &str,
) -> Result<[f32; 4], String> {
    use oblikovati_model::assets::{AssignmentReference, ProjectAssetLibrary};
    let reference = AssignmentReference::new(key, vec![])?;
    let empty_project = ProjectAssetLibrary::default();
    let project = files
        .active_project()
        .map_or(&empty_project, |project| &project.assets);
    resolved_body_color(
        &snapshot.assets,
        project,
        files.builtin_catalog()?,
        &reference,
    )
}
fn resolved_body_color(
    assets: &oblikovati_model::assets::DocumentAssets,
    project: &oblikovati_model::assets::ProjectAssetLibrary,
    catalog: &oblikovati_model::assets::BuiltinAssetCatalog,
    reference: &oblikovati_model::assets::AssignmentReference,
) -> Result<[f32; 4], String> {
    use oblikovati_api::contract::Appearance;
    use oblikovati_model::assets::ScopedAssets;
    let appearances = ScopedAssets {
        document: assets.appearances(),
        project: project.appearances(),
        builtin: catalog.appearances(),
    };
    let materials = ScopedAssets {
        document: assets.materials(),
        project: project.materials(),
        builtin: catalog.materials(),
    };
    let color = assets
        .assignments
        .resolve_appearance(&appearances, &materials, reference, None)?
        .base()
        .color;
    Ok([color.r, color.g, color.b, 1.])
}
#[cfg(all(test, target_os = "linux"))]
pub(crate) use face_display::THREAD_OVERLAY_COLOR;
pub(crate) use face_display::render_part_scene;

mod preview_edit;
pub(crate) use preview_edit::FeatureEditPreviewError;
mod references;

mod bodies;
pub(crate) use bodies::BodyRow;

mod measure;
mod physical;

mod topology;

#[cfg(test)]
#[path = "../tests/part_scene_certified.rs"]
mod certified_tests;

#[cfg(test)]
#[path = "../tests/part_scene_assembly.rs"]
mod assembly_tests;

mod health;
