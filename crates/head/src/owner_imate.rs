// SPDX-License-Identifier: GPL-2.0-only
//! Viewport face picking, certified preview, and commits for Part Author iMate (#3918).
use super::*;
#[path = "owner_imate_seed.rs"]
mod seed;
use oblikovati_automation::{
    IMateFeatureInputs, PreparedIMate, build_imate_definition, prepare_imate_definition,
    replace_imate,
};
use oblikovati_gui::{
    GuiIMateAction, GuiIMatePick, GuiIMatePreview, GuiIMatePreviewState, GuiIMateRequest,
};
use oblikovati_model::feature::{FeatureId, imate::IMateDefinition};
pub(in crate::owner) use seed::edit_seeds;

#[derive(Clone)]
enum IMateCommit {
    Create {
        prepared: Box<PreparedIMate>,
        suppressed: bool,
    },
    Edit {
        id: FeatureId,
        definition: Box<IMateDefinition>,
        name: Option<String>,
        suppressed: bool,
    },
}

enum IMateOutcome {
    Ready(IMateCommit),
    Incomplete,
}

pub(in crate::owner) struct IMatePreview {
    request: GuiIMateRequest,
    result: Result<IMateOutcome, String>,
}

#[derive(Default)]
pub(in crate::owner) struct IMateOwnerState {
    pub(in crate::owner) active: bool,
    pick_seq: u64,
    pub(in crate::owner) pick: Option<GuiIMatePick>,
    pub(in crate::owner) preview: Option<IMatePreview>,
    pub(in crate::owner) preview_faces: Vec<(FeatureId, Vec<u8>)>,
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
    pub(in crate::owner) fn gui_imate_preview(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiIMatePreviewState> {
        let preview = self.create_features.imate.preview.as_ref()?;
        (preview.request.document == document && preview.request.generation == generation).then(
            || GuiIMatePreviewState {
                request: preview.request.clone(),
                result: match &preview.result {
                    Ok(IMateOutcome::Ready(_)) => GuiIMatePreview::Ready,
                    Ok(IMateOutcome::Incomplete) => GuiIMatePreview::Incomplete,
                    Err(cause) => GuiIMatePreview::Failed(cause.clone()),
                },
            },
        )
    }

    pub(in crate::owner) fn gui_imate_pick(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiIMatePick> {
        self.create_features
            .imate
            .pick
            .as_ref()
            .filter(|pick| pick.document == document && pick.generation == generation)
            .cloned()
    }

    pub(in crate::owner) fn pick_imate_geometry(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<Option<bool>, String> {
        if !self.create_features.imate.active {
            return Ok(None);
        }
        let generation = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?
            .generation();
        let allowed = oblikovati_session::selection::SelectionFilter::only([
            oblikovati_session::selection::SelectionKind::Face,
        ]);
        let candidates = self
            .part_scenes
            .part_candidates(&self.files, document, ray, &allowed)?;
        let Ok(Some(picked)) =
            candidates.resolve_hit(&allowed, &self.ambient_selection, tolerance.unwrap_or(0.0))
        else {
            return Ok(None);
        };
        let crate::part_scene::pick_candidates::PickTarget::Face(_, key) = picked.target else {
            return Ok(None);
        };
        let (_, body) = self.resolve_imate_face_owner(document, &key)?;
        let state = &mut self.create_features.imate;
        state.pick_seq = state.pick_seq.saturating_add(1);
        state.pick = Some(GuiIMatePick {
            document,
            generation,
            sequence: state.pick_seq,
            body,
            entity: key,
        });
        self.part_scenes.invalidate_presentation();
        Ok(Some(true))
    }

    pub(in crate::owner) fn imate_command(
        &mut self,
        action: GuiIMateAction,
    ) -> Result<bool, String> {
        match action {
            GuiIMateAction::Open | GuiIMateAction::OpenEdit(_) => {
                self.create_features.imate.active = true;
                self.create_features.imate.preview_faces.clear();
                self.part_scenes.invalidate_presentation();
                Ok(false)
            }
            GuiIMateAction::Clear => {
                let state = &mut self.create_features.imate;
                let had_state = state.active
                    | state.preview.take().is_some()
                    | state.pick.take().is_some()
                    | !state.preview_faces.is_empty();
                state.active = false;
                state.preview_faces.clear();
                if had_state {
                    self.part_scenes.invalidate_presentation();
                }
                Ok(had_state | self.clear_extrusion_preview())
            }
            GuiIMateAction::Preview(request) => {
                let request = *request;
                self.require_imate_generation(&request)?;
                self.create_features.imate.active = true;
                self.sync_imate_preview_highlight(&request)?;
                let result = self.preview_imate(&request);
                self.create_features.imate.preview = Some(IMatePreview { request, result });
                Ok(true)
            }
            GuiIMateAction::Commit(request) => {
                let request = *request;
                self.require_imate_generation(&request)?;
                let commit = self
                    .create_features
                    .imate
                    .preview
                    .as_ref()
                    .filter(|preview| preview.request == request)
                    .and_then(|preview| preview.result.as_ref().ok())
                    .and_then(|outcome| match outcome {
                        IMateOutcome::Ready(commit) => Some(commit),
                        IMateOutcome::Incomplete => None,
                    })
                    .ok_or("iMate: expected a current certified preview")?
                    .clone();
                self.commit_imate(request.document, commit)?;
                let state = &mut self.create_features.imate;
                state.preview = None;
                state.pick = None;
                state.preview_faces.clear();
                state.active = false;
                self.model_face = None;
                self.face_appearance_picks.clear();
                self.clear_extrusion_preview();
                self.part_scenes.invalidate_presentation();
                Ok(true)
            }
        }
    }

    fn require_imate_generation(&self, request: &GuiIMateRequest) -> Result<(), String> {
        self.require_browser_document(request.document)?;
        let session = self
            .files
            .workspace()
            .session(request.document)
            .map_err(|cause| cause.to_string())?;
        if session.generation() != request.generation {
            return Err("iMate: expected the current document generation".into());
        }
        Ok(())
    }

    fn sync_imate_preview_highlight(&mut self, request: &GuiIMateRequest) -> Result<(), String> {
        let mut next_faces = Vec::new();
        if let Some(entity) = &request.entity
            && let Ok((feature, _)) = self.resolve_imate_face_owner(request.document, entity)
        {
            next_faces.push((feature, entity.clone()));
        }
        let state = &mut self.create_features.imate;
        if state.preview_faces != next_faces {
            state.preview_faces = next_faces;
            self.part_scenes.invalidate_presentation();
        }
        Ok(())
    }

    fn preview_imate(&mut self, request: &GuiIMateRequest) -> Result<IMateOutcome, String> {
        self.clear_extrusion_preview();
        let Some(entity) = &request.entity else {
            return Ok(IMateOutcome::Incomplete);
        };
        let (_, resolved_body) = self.resolve_imate_face_owner(request.document, entity)?;
        let body = request.body.clone().unwrap_or(resolved_body);
        let custom_name = {
            let trimmed = request.name.trim();
            (!trimmed.is_empty()).then(|| trimmed.to_owned())
        };
        let inputs = IMateFeatureInputs {
            body,
            entity: entity.clone(),
            category: request.category,
            assembly_type: request.assembly_type,
            motion_type: request.motion_type,
            solution: request.solution,
            offset: request.offset.clone(),
            angle: request.angle.clone(),
            ratio: request.ratio.clone(),
            max_limit_enabled: request.max_limit_enabled,
            max_limit: request.max_limit.clone(),
            min_limit_enabled: request.min_limit_enabled,
            min_limit: request.min_limit.clone(),
            matching_list: request.matching_list.clone(),
            name: custom_name.clone(),
        };
        let commit = match request.feature {
            None => {
                let snapshot = self
                    .files
                    .workspace()
                    .session(request.document)
                    .map_err(|cause| cause.to_string())?
                    .snapshot();
                let prepared = prepare_imate_definition(snapshot, &inputs)
                    .map_err(|cause| cause.to_string())?;
                IMateCommit::Create {
                    prepared: Box::new(prepared),
                    suppressed: request.suppressed,
                }
            }
            Some(id) => {
                let edited = build_imate_definition(&inputs).map_err(|cause| cause.to_string())?;
                IMateCommit::Edit {
                    id,
                    definition: Box::new(edited),
                    name: custom_name,
                    suppressed: request.suppressed,
                }
            }
        };
        self.validate_imate_candidate(request.document, &commit)?;
        Ok(IMateOutcome::Ready(commit))
    }

    fn validate_imate_candidate(&self, document: u64, commit: &IMateCommit) -> Result<(), String> {
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        match commit {
            IMateCommit::Create {
                prepared,
                suppressed,
            } => {
                let cloned = (**prepared).clone();
                let sup = *suppressed;
                let projection = session
                    .preview_projected(
                        |candidate, ids| -> Result<FeatureId, oblikovati_api::Error> {
                            let id = cloned.create(candidate, ids)?;
                            if sup {
                                candidate
                                    .work_geometry
                                    .set_suppressed(id, true)
                                    .map_err(|cause| oblikovati_api::Error(cause.to_string()))?;
                            }
                            Ok(id)
                        },
                        |candidate, id| {
                            Ok(self.part_scenes.project_feature_edit(
                                &self.files,
                                document,
                                candidate,
                                id,
                            ))
                        },
                    )
                    .map_err(|cause| cause.to_string())?;
                projection.map(|_| ()).map_err(|cause| cause.to_string())
            }
            IMateCommit::Edit {
                id,
                definition,
                name,
                suppressed,
            } => {
                let id = *id;
                let edited = (**definition).clone();
                let rename = name.clone();
                let sup = *suppressed;
                let projection = session
                    .preview_projected(
                        |candidate, _| -> Result<(), oblikovati_api::Error> {
                            replace_imate(candidate, id, edited.clone())?;
                            if let Some(new_name) = &rename {
                                candidate
                                    .work_geometry
                                    .rename(id, new_name)
                                    .map_err(|cause| oblikovati_api::Error(cause.to_string()))?;
                            }
                            candidate
                                .work_geometry
                                .set_suppressed(id, sup)
                                .map_err(|cause| oblikovati_api::Error(cause.to_string()))?;
                            Ok(())
                        },
                        |candidate, ()| {
                            Ok(self.part_scenes.project_feature_edit(
                                &self.files,
                                document,
                                candidate,
                                id,
                            ))
                        },
                    )
                    .map_err(|cause| cause.to_string())?;
                projection.map(|_| ()).map_err(|cause| cause.to_string())
            }
        }
    }

    fn resolve_imate_face_owner(
        &self,
        document: u64,
        face: &[u8],
    ) -> Result<(FeatureId, Vec<u8>), String> {
        let workspace = self.files.workspace();
        let session = workspace
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let guid = workspace
            .identity(document)
            .map_err(|cause| cause.to_string())?
            .internal_name;
        let evaluation = self.part_scenes.current(session)?;
        for (feature, body) in evaluation.ordered_body_outputs() {
            let Ok(keys) = body.face_reference_keys(session.history(), guid) else {
                continue;
            };
            if keys.iter().any(|k| k.as_slice() == face) {
                return Ok((
                    feature,
                    body.body_reference_key(session.history(), guid)?.to_vec(),
                ));
            }
        }
        Err("iMate: expected a current body face".into())
    }

    fn commit_imate(&mut self, document: u64, commit: IMateCommit) -> Result<(), String> {
        match commit {
            IMateCommit::Create {
                prepared,
                suppressed,
            } => {
                oblikovati_automation::edit_part_with_checkpoints(
                    &mut self.files,
                    &mut self.part_scenes,
                    document,
                    "Create iMate",
                    |snapshot, ids| {
                        let id = prepared.create(snapshot, ids)?;
                        if suppressed {
                            snapshot
                                .work_geometry
                                .set_suppressed(id, true)
                                .map_err(|cause| oblikovati_api::Error(cause.to_string()))?;
                        }
                        Ok(id)
                    },
                )
                .map_err(|cause| cause.to_string())?;
            }
            IMateCommit::Edit {
                id,
                definition,
                name,
                suppressed,
            } => {
                oblikovati_automation::edit_part_with_checkpoints(
                    &mut self.files,
                    &mut self.part_scenes,
                    document,
                    "Edit iMate",
                    |snapshot, _| {
                        replace_imate(snapshot, id, *definition)?;
                        if let Some(new_name) = &name {
                            snapshot
                                .work_geometry
                                .rename(id, new_name)
                                .map_err(|cause| oblikovati_api::Error(cause.to_string()))?;
                        }
                        snapshot
                            .work_geometry
                            .set_suppressed(id, suppressed)
                            .map_err(|cause| oblikovati_api::Error(cause.to_string()))?;
                        Ok(())
                    },
                )
                .map_err(|cause| cause.to_string())?;
            }
        }
        Ok(())
    }
}
