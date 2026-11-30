// SPDX-License-Identifier: GPL-2.0-only
//! Edit seeds, live Warm-Amber preview, and commit for Part Surface Fit Mesh Face (#3918).
#[path = "owner_fit_mesh_face_pick.rs"]
mod pick;
#[path = "owner_fit_mesh_face_seed.rs"]
mod seed;

use super::*;
use oblikovati_automation::{
    PreparedFitMeshFace, build_fit_mesh_face_definition, prepare_fit_mesh_face_definition,
    replace_fit_mesh_face,
};
use oblikovati_gui::{
    GuiFitMeshFaceAction, GuiFitMeshFaceEditSeed, GuiFitMeshFacePick, GuiFitMeshFacePreview,
    GuiFitMeshFacePreviewState, GuiFitMeshFaceRequest,
};
use oblikovati_model::{
    feature::{FeatureId, fit_mesh_face::FitMeshFaceDefinition},
    history::DocumentSnapshot,
};
use std::collections::BTreeMap;

#[derive(Clone)]
enum FitMeshFaceCommit {
    Create(Box<PreparedFitMeshFace>),
    Edit(FeatureId, Box<FitMeshFaceDefinition>),
}

enum FitMeshFaceOutcome {
    Ready(FitMeshFaceCommit),
    Incomplete,
}

pub(in crate::owner) struct FitMeshFacePreview {
    request: GuiFitMeshFaceRequest,
    result: Result<FitMeshFaceOutcome, String>,
}

pub(in crate::owner) struct FitMeshFaceOwnerState {
    pub(in crate::owner) active: bool,
    pub(in crate::owner) selecting_facets: bool,
    pub(in crate::owner) brush_size: u32,
    pub(in crate::owner) tolerance_cm: f64,
    pub(in crate::owner) pick_seq: u64,
    pub(in crate::owner) pick: Option<GuiFitMeshFacePick>,
    pub(in crate::owner) preview: Option<FitMeshFacePreview>,
}

impl Default for FitMeshFaceOwnerState {
    fn default() -> Self {
        Self {
            active: false,
            selecting_facets: true,
            brush_size: 6,
            tolerance_cm: 0.0001,
            pick_seq: 0,
            pick: None,
            preview: None,
        }
    }
}

pub(in crate::owner) fn edit_seeds(
    snapshot: &DocumentSnapshot,
) -> BTreeMap<FeatureId, GuiFitMeshFaceEditSeed> {
    seed::edit_seeds(snapshot)
}

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner) fn part_has_mesh_bodies(&self, document: u64) -> bool {
        self.files
            .workspace()
            .session(document)
            .ok()
            .is_some_and(|session| seed::has_active_mesh_body(session.snapshot()))
    }

    pub(in crate::owner) fn gui_fit_mesh_face_preview(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiFitMeshFacePreviewState> {
        let preview = self.create_features.fit_mesh_face.preview.as_ref()?;
        (preview.request.document == document && preview.request.generation == generation).then(
            || GuiFitMeshFacePreviewState {
                request: preview.request.clone(),
                result: match &preview.result {
                    Ok(FitMeshFaceOutcome::Ready(_)) => GuiFitMeshFacePreview::Ready,
                    Ok(FitMeshFaceOutcome::Incomplete) => GuiFitMeshFacePreview::Incomplete,
                    Err(cause) => GuiFitMeshFacePreview::Failed(cause.clone()),
                },
            },
        )
    }

    pub(in crate::owner) fn gui_fit_mesh_face_pick(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiFitMeshFacePick> {
        self.create_features
            .fit_mesh_face
            .pick
            .as_ref()
            .filter(|pick| pick.document == document && pick.generation == generation)
            .cloned()
    }

    pub(in crate::owner) fn fit_mesh_face_command(
        &mut self,
        action: GuiFitMeshFaceAction,
    ) -> Result<bool, String> {
        match action {
            GuiFitMeshFaceAction::Open
            | GuiFitMeshFaceAction::OpenEdit(_)
            | GuiFitMeshFaceAction::OpenRepeat => {
                self.create_features.fit_mesh_face.active = true;
                self.create_features.fit_mesh_face.selecting_facets = true;
                Ok(false)
            }
            GuiFitMeshFaceAction::OpenRedefine(_) => {
                self.create_features.fit_mesh_face.active = false;
                Ok(false)
            }
            GuiFitMeshFaceAction::SetBrushSize(size) => {
                self.create_features.fit_mesh_face.brush_size = size.max(1);
                Ok(false)
            }
            GuiFitMeshFaceAction::SetTolerance(tol_cm) => {
                if tol_cm.is_finite() && tol_cm > 0.0 {
                    self.create_features.fit_mesh_face.tolerance_cm = tol_cm;
                }
                Ok(false)
            }
            GuiFitMeshFaceAction::SetSelectingFacets(enabled) => {
                self.create_features.fit_mesh_face.selecting_facets = enabled;
                Ok(false)
            }
            GuiFitMeshFaceAction::Clear => {
                let had_state = self.create_features.fit_mesh_face.active
                    | self.create_features.fit_mesh_face.preview.take().is_some()
                    | self.create_features.fit_mesh_face.pick.take().is_some();
                self.create_features.fit_mesh_face.active = false;
                self.model_face = None;
                Ok(had_state | self.clear_extrusion_preview())
            }
            GuiFitMeshFaceAction::Preview(request) => {
                let request = *request;
                self.require_fit_mesh_face_generation(&request)?;
                self.create_features.fit_mesh_face.active = true;
                self.create_features.fit_mesh_face.brush_size = request.brush_size;
                self.create_features.fit_mesh_face.tolerance_cm = request.tolerance_cm;
                let result = self.preview_fit_mesh_face(&request);
                self.create_features.fit_mesh_face.preview =
                    Some(FitMeshFacePreview { request, result });
                Ok(true)
            }
            GuiFitMeshFaceAction::Commit(request) => {
                let request = *request;
                self.require_fit_mesh_face_generation(&request)?;
                let commit = self
                    .create_features
                    .fit_mesh_face
                    .preview
                    .as_ref()
                    .filter(|preview| preview.request == request)
                    .and_then(|preview| preview.result.as_ref().ok())
                    .and_then(|outcome| match outcome {
                        FitMeshFaceOutcome::Ready(commit) => Some(commit),
                        FitMeshFaceOutcome::Incomplete => None,
                    })
                    .ok_or("fit mesh face: expected a current certified preview")?
                    .clone();
                self.commit_fit_mesh_face(request.document, commit)?;
                self.create_features.fit_mesh_face.preview = None;
                self.create_features.fit_mesh_face.pick = None;
                self.create_features.fit_mesh_face.active = false;
                self.model_face = None;
                self.clear_extrusion_preview();
                Ok(true)
            }
        }
    }

    fn require_fit_mesh_face_generation(
        &self,
        request: &GuiFitMeshFaceRequest,
    ) -> Result<(), String> {
        self.require_browser_document(request.document)?;
        let session = self
            .files
            .workspace()
            .session(request.document)
            .map_err(|cause| cause.to_string())?;
        if session.generation() != request.generation {
            return Err("fit mesh face: expected the current document generation".into());
        }
        Ok(())
    }

    fn preview_fit_mesh_face(
        &mut self,
        request: &GuiFitMeshFaceRequest,
    ) -> Result<FitMeshFaceOutcome, String> {
        if request.facets.is_empty() {
            self.clear_extrusion_preview();
            return Ok(FitMeshFaceOutcome::Incomplete);
        }
        let inputs = seed::request_to_inputs(request);
        let commit = match request.feature {
            None => {
                let snapshot = self
                    .files
                    .workspace()
                    .session(request.document)
                    .map_err(|cause| cause.to_string())?
                    .snapshot();
                let prepared = prepare_fit_mesh_face_definition(snapshot, &inputs)
                    .map_err(|cause| cause.to_string())?;
                FitMeshFaceCommit::Create(Box::new(prepared))
            }
            Some(id) => {
                let edited =
                    build_fit_mesh_face_definition(&inputs).map_err(|cause| cause.to_string())?;
                FitMeshFaceCommit::Edit(id, Box::new(edited))
            }
        };
        let scene = self.evaluate_fit_mesh_face_preview_scene(request, &commit)?;
        if request.preview_hidden {
            self.clear_extrusion_preview();
        } else {
            self.extrusion_preview = Some((
                request.document,
                request.generation,
                scene,
                super::super::owner_extrusion_preview::PreviewKind::Additive,
            ));
            self.part_scenes.invalidate_presentation();
        }
        Ok(FitMeshFaceOutcome::Ready(commit))
    }

    fn evaluate_fit_mesh_face_preview_scene(
        &mut self,
        request: &GuiFitMeshFaceRequest,
        commit: &FitMeshFaceCommit,
    ) -> Result<oblikovati_viewport::ViewportScene, String> {
        let session = self
            .files
            .workspace()
            .session(request.document)
            .map_err(|cause| cause.to_string())?;
        match commit {
            FitMeshFaceCommit::Create(prepared) => {
                let cloned = (**prepared).clone();
                let projection = session
                    .preview_projected(
                        |candidate, ids| cloned.create(candidate, ids),
                        |candidate, id| {
                            Ok(self.part_scenes.project_feature_edit(
                                &self.files,
                                request.document,
                                candidate,
                                id,
                            ))
                        },
                    )
                    .map_err(|cause| cause.to_string())?;
                projection.map_err(|cause| cause.to_string())
            }
            FitMeshFaceCommit::Edit(id, definition) => {
                let id = *id;
                let edited = (**definition).clone();
                let projection = session
                    .preview_projected(
                        |candidate, _| replace_fit_mesh_face(candidate, id, edited.clone()),
                        |candidate, ()| {
                            Ok(self.part_scenes.project_feature_edit(
                                &self.files,
                                request.document,
                                candidate,
                                id,
                            ))
                        },
                    )
                    .map_err(|cause| cause.to_string())?;
                projection.map_err(|cause| cause.to_string())
            }
        }
    }

    fn commit_fit_mesh_face(
        &mut self,
        document: u64,
        commit: FitMeshFaceCommit,
    ) -> Result<(), String> {
        match commit {
            FitMeshFaceCommit::Create(prepared) => {
                oblikovati_automation::edit_part_with_checkpoints(
                    &mut self.files,
                    &mut self.part_scenes,
                    document,
                    "Fit Mesh Face",
                    |snapshot, ids| prepared.create(snapshot, ids),
                )
                .map_err(|cause| cause.to_string())?;
            }
            FitMeshFaceCommit::Edit(id, definition) => {
                oblikovati_automation::edit_part_with_checkpoints(
                    &mut self.files,
                    &mut self.part_scenes,
                    document,
                    "Edit Fit Mesh Face",
                    |snapshot, _| replace_fit_mesh_face(snapshot, id, *definition),
                )
                .map_err(|cause| cause.to_string())?;
            }
        }
        Ok(())
    }
}
