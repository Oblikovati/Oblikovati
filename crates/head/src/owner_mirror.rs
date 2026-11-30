// SPDX-License-Identifier: GPL-2.0-only
//! Edit seeds, plane preview, live geometry preview, and commit for Part Pattern Mirror (#3918).
#[path = "owner_mirror_pick.rs"]
mod pick;
#[path = "owner_mirror_seed.rs"]
mod seed;

use super::*;
use oblikovati_automation::{
    PreparedMirror, build_mirror_definition, prepare_mirror_definition, replace_mirror,
};
use oblikovati_gui::{
    GuiMirrorAction, GuiMirrorEditSeed, GuiMirrorPick, GuiMirrorPickTarget, GuiMirrorPreview,
    GuiMirrorPreviewState, GuiMirrorRequest,
};
use oblikovati_martensite::{EvaluationFailure, NamedSolid};
use oblikovati_model::{
    feature::{FeatureId, mirror::MirrorDefinition, part::PartFeatureEvaluation},
    history::{DocumentEditHistory, DocumentSnapshot},
    identity::DocumentGuid,
    sketch::SketchPlane,
};
use std::collections::BTreeMap;

#[derive(Clone)]
enum MirrorCommit {
    Create(Box<PreparedMirror>),
    Edit(FeatureId, Box<MirrorDefinition>),
}

enum MirrorOutcome {
    Ready(MirrorCommit),
    Incomplete,
}

pub(in crate::owner) struct MirrorPreview {
    request: GuiMirrorRequest,
    result: Result<MirrorOutcome, String>,
}

#[derive(Default)]
pub(in crate::owner) struct MirrorOwnerState {
    pub(in crate::owner) active: bool,
    pub(in crate::owner) editing: Option<FeatureId>,
    pub(in crate::owner) pick_target: GuiMirrorPickTarget,
    pub(in crate::owner) plane_preview: Option<(u64, SketchPlane)>,
    pub(in crate::owner) pick_seq: u64,
    pub(in crate::owner) pick: Option<GuiMirrorPick>,
    pub(in crate::owner) preview: Option<MirrorPreview>,
}

pub(in crate::owner) fn edit_seeds(
    snapshot: &DocumentSnapshot,
    evaluation: Option<&PartFeatureEvaluation<NamedSolid, EvaluationFailure>>,
    history: &DocumentEditHistory,
    guid: DocumentGuid,
) -> BTreeMap<FeatureId, GuiMirrorEditSeed> {
    seed::edit_seeds(snapshot, evaluation, history, guid)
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
    pub(in crate::owner) fn gui_mirror_preview(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiMirrorPreviewState> {
        let preview = self.create_features.mirror.preview.as_ref()?;
        (preview.request.document == document && preview.request.generation == generation).then(
            || GuiMirrorPreviewState {
                request: preview.request.clone(),
                result: match &preview.result {
                    Ok(MirrorOutcome::Ready(_)) => GuiMirrorPreview::Ready,
                    Ok(MirrorOutcome::Incomplete) => GuiMirrorPreview::Incomplete,
                    Err(cause) => GuiMirrorPreview::Failed(cause.clone()),
                },
            },
        )
    }

    pub(in crate::owner) fn gui_mirror_pick(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiMirrorPick> {
        self.create_features
            .mirror
            .pick
            .as_ref()
            .filter(|pick| pick.document == document && pick.generation == generation)
            .cloned()
    }

    pub(in crate::owner) fn mirror_command(
        &mut self,
        action: GuiMirrorAction,
    ) -> Result<bool, String> {
        match action {
            GuiMirrorAction::Open => {
                self.create_features.mirror.active = true;
                self.create_features.mirror.editing = None;
                self.create_features.mirror.pick_target = GuiMirrorPickTarget::Features;
                Ok(false)
            }
            GuiMirrorAction::OpenEdit(id) => {
                self.create_features.mirror.active = true;
                self.create_features.mirror.editing = Some(id);
                Ok(false)
            }
            GuiMirrorAction::SetPickTarget(target) => {
                self.create_features.mirror.pick_target = target;
                Ok(false)
            }
            GuiMirrorAction::Clear => {
                let had_state = self.create_features.mirror.active
                    | self.create_features.mirror.preview.take().is_some()
                    | self.create_features.mirror.pick.take().is_some()
                    | self.create_features.mirror.plane_preview.take().is_some();
                self.create_features.mirror.active = false;
                self.create_features.mirror.editing = None;
                Ok(had_state | self.clear_extrusion_preview())
            }
            GuiMirrorAction::Preview(request) => {
                let request = *request;
                self.require_mirror_generation(&request)?;
                self.create_features.mirror.active = true;
                self.create_features.mirror.editing = request.feature;
                let result = self.preview_mirror(&request);
                self.create_features.mirror.preview = Some(MirrorPreview { request, result });
                Ok(true)
            }
            GuiMirrorAction::Commit(request) => {
                let request = *request;
                self.require_mirror_generation(&request)?;
                let commit = self
                    .create_features
                    .mirror
                    .preview
                    .as_ref()
                    .filter(|preview| preview.request == request)
                    .and_then(|preview| preview.result.as_ref().ok())
                    .and_then(|outcome| match outcome {
                        MirrorOutcome::Ready(commit) => Some(commit),
                        MirrorOutcome::Incomplete => None,
                    })
                    .ok_or("mirror: expected a current certified preview")?
                    .clone();
                self.commit_mirror(request.document, commit)?;
                self.create_features.mirror.preview = None;
                self.create_features.mirror.pick = None;
                self.create_features.mirror.plane_preview = None;
                self.create_features.mirror.active = false;
                self.create_features.mirror.editing = None;
                self.clear_extrusion_preview();
                Ok(true)
            }
        }
    }

    fn require_mirror_generation(&self, request: &GuiMirrorRequest) -> Result<(), String> {
        self.require_browser_document(request.document)?;
        let session = self
            .files
            .workspace()
            .session(request.document)
            .map_err(|cause| cause.to_string())?;
        if session.generation() != request.generation {
            return Err("mirror: expected the current document generation".into());
        }
        Ok(())
    }

    fn preview_mirror(&mut self, request: &GuiMirrorRequest) -> Result<MirrorOutcome, String> {
        let datums = {
            let session = self
                .files
                .workspace()
                .session(request.document)
                .map_err(|cause| cause.to_string())?;
            self.part_scenes.current(session)?.datum_evaluation()
        };
        let plane_frame = seed::mirror_plane_frame(&datums, request);
        self.create_features.mirror.plane_preview = if request.preview_hidden {
            None
        } else {
            plane_frame.map(|frame| (request.document, frame))
        };

        let snapshot = self
            .files
            .workspace()
            .session(request.document)
            .map_err(|cause| cause.to_string())?
            .snapshot();
        let Some(inputs) = seed::request_to_inputs(snapshot, &datums, request) else {
            self.clear_extrusion_preview();
            return Ok(MirrorOutcome::Incomplete);
        };
        let commit = match request.feature {
            None => {
                let prepared = prepare_mirror_definition(snapshot, &inputs)
                    .map_err(|cause| cause.to_string())?;
                MirrorCommit::Create(Box::new(prepared))
            }
            Some(id) => {
                let edited = build_mirror_definition(&inputs).map_err(|cause| cause.to_string())?;
                MirrorCommit::Edit(id, Box::new(edited))
            }
        };
        match self.evaluate_mirror_preview_scene(request, &commit) {
            Ok(scene) => {
                if request.preview_hidden {
                    self.clear_extrusion_preview();
                } else {
                    let kind = super::super::owner_extrusion_preview::PreviewKind::Replacement;
                    self.extrusion_preview =
                        Some((request.document, request.generation, scene, kind));
                    self.part_scenes.invalidate_presentation();
                }
                Ok(MirrorOutcome::Ready(commit))
            }
            Err(cause) => {
                self.clear_extrusion_preview();
                Err(cause)
            }
        }
    }

    fn evaluate_mirror_preview_scene(
        &mut self,
        request: &GuiMirrorRequest,
        commit: &MirrorCommit,
    ) -> Result<oblikovati_viewport::ViewportScene, String> {
        let session = self
            .files
            .workspace()
            .session(request.document)
            .map_err(|cause| cause.to_string())?;
        match commit {
            MirrorCommit::Create(prepared) => {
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
            MirrorCommit::Edit(id, definition) => {
                let id = *id;
                let edited = (**definition).clone();
                let projection = session
                    .preview_projected(
                        |candidate, _| replace_mirror(candidate, id, edited.clone()),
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

    fn commit_mirror(&mut self, document: u64, commit: MirrorCommit) -> Result<(), String> {
        match commit {
            MirrorCommit::Create(prepared) => {
                oblikovati_automation::edit_part_with_checkpoints(
                    &mut self.files,
                    &mut self.part_scenes,
                    document,
                    "Mirror",
                    |snapshot, ids| prepared.create(snapshot, ids),
                )
                .map_err(|cause| cause.to_string())?;
            }
            MirrorCommit::Edit(id, definition) => {
                oblikovati_automation::edit_part_with_checkpoints(
                    &mut self.files,
                    &mut self.part_scenes,
                    document,
                    "Edit Mirror",
                    |snapshot, _| replace_mirror(snapshot, id, *definition),
                )
                .map_err(|cause| cause.to_string())?;
            }
        }
        Ok(())
    }
}
