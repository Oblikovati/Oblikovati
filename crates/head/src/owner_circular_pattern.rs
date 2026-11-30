// SPDX-License-Identifier: GPL-2.0-only
//! Edit seeds, live geometry preview, and commit for Part Pattern Circular Pattern (#3918).
#[path = "owner_circular_pattern_pick.rs"]
mod pick;
#[path = "owner_circular_pattern_seed.rs"]
mod seed;

use super::*;
use oblikovati_automation::{
    PreparedCircularPattern, build_circular_pattern_definition,
    prepare_circular_pattern_definition, replace_circular_pattern,
};
use oblikovati_gui::{
    GuiCircularPatternAction, GuiCircularPatternEditSeed, GuiCircularPatternPick,
    GuiCircularPatternPickTarget, GuiCircularPatternPreview, GuiCircularPatternPreviewState,
    GuiCircularPatternRequest,
};
use oblikovati_model::{
    feature::{FeatureId, circular_pattern::CircularPatternDefinition},
    history::DocumentSnapshot,
};
use std::collections::BTreeMap;

#[derive(Clone)]
enum CircularCommit {
    Create(Box<PreparedCircularPattern>),
    Edit(FeatureId, Box<CircularPatternDefinition>),
}

enum CircularOutcome {
    Ready(CircularCommit),
    Incomplete,
}

pub(in crate::owner) struct CircularPatternPreview {
    pub(super) request: GuiCircularPatternRequest,
    result: Result<CircularOutcome, String>,
}

#[derive(Default)]
pub(in crate::owner) struct CircularPatternOwnerState {
    pub(in crate::owner) active: bool,
    pub(in crate::owner) editing: Option<FeatureId>,
    pub(in crate::owner) pick_target: GuiCircularPatternPickTarget,
    pub(in crate::owner) pick_seq: u64,
    pub(in crate::owner) pick: Option<GuiCircularPatternPick>,
    pub(in crate::owner) preview: Option<CircularPatternPreview>,
}

pub(in crate::owner) fn edit_seeds(
    snapshot: &DocumentSnapshot,
) -> BTreeMap<FeatureId, GuiCircularPatternEditSeed> {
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
    pub(in crate::owner) fn gui_circular_pattern_preview(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiCircularPatternPreviewState> {
        let preview = self.create_features.circular_pattern.preview.as_ref()?;
        (preview.request.document == document && preview.request.generation == generation).then(
            || GuiCircularPatternPreviewState {
                request: preview.request.clone(),
                result: match &preview.result {
                    Ok(CircularOutcome::Ready(_)) => GuiCircularPatternPreview::Ready,
                    Ok(CircularOutcome::Incomplete) => GuiCircularPatternPreview::Incomplete,
                    Err(cause) => GuiCircularPatternPreview::Failed(cause.clone()),
                },
            },
        )
    }

    pub(in crate::owner) fn gui_circular_pattern_pick(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiCircularPatternPick> {
        self.create_features
            .circular_pattern
            .pick
            .as_ref()
            .filter(|pick| pick.document == document && pick.generation == generation)
            .cloned()
    }

    pub(in crate::owner) fn circular_pattern_command(
        &mut self,
        action: GuiCircularPatternAction,
    ) -> Result<bool, String> {
        match action {
            GuiCircularPatternAction::Open => {
                self.create_features.circular_pattern.active = true;
                self.create_features.circular_pattern.editing = None;
                self.create_features.circular_pattern.pick_target =
                    GuiCircularPatternPickTarget::Features;
                Ok(false)
            }
            GuiCircularPatternAction::OpenEdit(id) => {
                self.create_features.circular_pattern.active = true;
                self.create_features.circular_pattern.editing = Some(id);
                Ok(false)
            }
            GuiCircularPatternAction::SetPickTarget(target) => {
                self.create_features.circular_pattern.pick_target = target;
                Ok(false)
            }
            GuiCircularPatternAction::PickOriginAxis(axis) => {
                self.pick_circular_pattern_origin_axis(axis)
            }
            GuiCircularPatternAction::PickOriginCenter => {
                self.pick_circular_pattern_origin_center()
            }
            GuiCircularPatternAction::Clear => {
                let had_state = self.create_features.circular_pattern.active
                    | self
                        .create_features
                        .circular_pattern
                        .preview
                        .take()
                        .is_some()
                    | self.create_features.circular_pattern.pick.take().is_some();
                self.create_features.circular_pattern.active = false;
                self.create_features.circular_pattern.editing = None;
                Ok(had_state | self.clear_extrusion_preview())
            }
            GuiCircularPatternAction::Preview(request) => {
                let request = *request;
                self.require_circular_generation(&request)?;
                self.create_features.circular_pattern.active = true;
                self.create_features.circular_pattern.editing = request.feature;
                let result = self.preview_circular_pattern(&request);
                self.create_features.circular_pattern.preview =
                    Some(CircularPatternPreview { request, result });
                Ok(true)
            }
            GuiCircularPatternAction::Commit(request) => {
                let request = *request;
                self.require_circular_generation(&request)?;
                let commit = self
                    .create_features
                    .circular_pattern
                    .preview
                    .as_ref()
                    .filter(|preview| preview.request == request)
                    .and_then(|preview| preview.result.as_ref().ok())
                    .and_then(|outcome| match outcome {
                        CircularOutcome::Ready(commit) => Some(commit),
                        CircularOutcome::Incomplete => None,
                    })
                    .ok_or("circular pattern: expected a current certified preview")?
                    .clone();
                self.commit_circular_pattern(request.document, commit)?;
                self.create_features.circular_pattern.preview = None;
                self.create_features.circular_pattern.pick = None;
                self.create_features.circular_pattern.active = false;
                self.create_features.circular_pattern.editing = None;
                self.clear_extrusion_preview();
                Ok(true)
            }
        }
    }

    fn require_circular_generation(
        &self,
        request: &GuiCircularPatternRequest,
    ) -> Result<(), String> {
        self.require_browser_document(request.document)?;
        let session = self
            .files
            .workspace()
            .session(request.document)
            .map_err(|cause| cause.to_string())?;
        if session.generation() != request.generation {
            return Err("circular pattern: expected the current document generation".into());
        }
        Ok(())
    }

    fn preview_circular_pattern(
        &mut self,
        request: &GuiCircularPatternRequest,
    ) -> Result<CircularOutcome, String> {
        let datums = {
            let session = self
                .files
                .workspace()
                .session(request.document)
                .map_err(|cause| cause.to_string())?;
            self.part_scenes.current(session)?.datum_evaluation()
        };
        let snapshot = self
            .files
            .workspace()
            .session(request.document)
            .map_err(|cause| cause.to_string())?
            .snapshot();
        let Some(inputs) = seed::request_to_inputs(&datums, request) else {
            self.clear_extrusion_preview();
            return Ok(CircularOutcome::Incomplete);
        };
        let commit = match request.feature {
            None => {
                let prepared = prepare_circular_pattern_definition(snapshot, &inputs)
                    .map_err(|cause| cause.to_string())?;
                CircularCommit::Create(Box::new(prepared))
            }
            Some(id) => {
                let edited = build_circular_pattern_definition(&inputs)
                    .map_err(|cause| cause.to_string())?;
                CircularCommit::Edit(id, Box::new(edited))
            }
        };
        match self.evaluate_circular_preview_scene(request, &commit) {
            Ok(scene) => {
                if request.preview_hidden {
                    self.clear_extrusion_preview();
                } else {
                    let kind = super::super::owner_extrusion_preview::PreviewKind::Replacement;
                    self.extrusion_preview =
                        Some((request.document, request.generation, scene, kind));
                    self.part_scenes.invalidate_presentation();
                }
                Ok(CircularOutcome::Ready(commit))
            }
            Err(cause) => {
                self.clear_extrusion_preview();
                Err(cause)
            }
        }
    }

    fn evaluate_circular_preview_scene(
        &mut self,
        request: &GuiCircularPatternRequest,
        commit: &CircularCommit,
    ) -> Result<oblikovati_viewport::ViewportScene, String> {
        let session = self
            .files
            .workspace()
            .session(request.document)
            .map_err(|cause| cause.to_string())?;
        match commit {
            CircularCommit::Create(prepared) => {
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
            CircularCommit::Edit(id, definition) => {
                let id = *id;
                let edited = (**definition).clone();
                let projection = session
                    .preview_projected(
                        |candidate, _| replace_circular_pattern(candidate, id, edited.clone()),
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

    fn commit_circular_pattern(
        &mut self,
        document: u64,
        commit: CircularCommit,
    ) -> Result<(), String> {
        match commit {
            CircularCommit::Create(prepared) => {
                oblikovati_automation::edit_part_with_checkpoints(
                    &mut self.files,
                    &mut self.part_scenes,
                    document,
                    "Circular Pattern",
                    |snapshot, ids| prepared.create(snapshot, ids),
                )
                .map_err(|cause| cause.to_string())?;
            }
            CircularCommit::Edit(id, definition) => {
                oblikovati_automation::edit_part_with_checkpoints(
                    &mut self.files,
                    &mut self.part_scenes,
                    document,
                    "Edit Circular Pattern",
                    |snapshot, _| replace_circular_pattern(snapshot, id, *definition),
                )
                .map_err(|cause| cause.to_string())?;
            }
        }
        Ok(())
    }
}
