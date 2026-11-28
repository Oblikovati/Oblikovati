// SPDX-License-Identifier: GPL-2.0-only
//! Edit seeds, live geometry preview, and commit for Part Pattern Sketch Driven Pattern (#3918).
#[path = "owner_sketch_driven_pattern_pick.rs"]
mod pick;
#[path = "owner_sketch_driven_pattern_seed.rs"]
mod seed;

use super::*;
use oblikovati_automation::{
    PreparedSketchDrivenPattern, build_sketch_driven_pattern_definition,
    prepare_sketch_driven_pattern_definition, replace_sketch_driven_pattern,
};
use oblikovati_gui::{
    GuiSketchDrivenPatternAction, GuiSketchDrivenPatternAutoPoints, GuiSketchDrivenPatternEditSeed,
    GuiSketchDrivenPatternPick, GuiSketchDrivenPatternPickTarget, GuiSketchDrivenPatternPreview,
    GuiSketchDrivenPatternPreviewState, GuiSketchDrivenPatternRequest,
};
use oblikovati_martensite::{EvaluationFailure, NamedSolid};
use oblikovati_model::{
    feature::{
        FeatureId, part::PartFeatureEvaluation,
        sketch_driven_pattern::SketchDrivenPatternDefinition,
    },
    history::{DocumentEditHistory, DocumentSnapshot},
    identity::DocumentGuid,
};
use std::collections::BTreeMap;

#[derive(Clone)]
enum PatternCommit {
    Create(Box<PreparedSketchDrivenPattern>),
    Edit(FeatureId, Box<SketchDrivenPatternDefinition>),
}

enum PatternOutcome {
    Ready(PatternCommit),
    Incomplete,
}

pub(in crate::owner) struct SketchDrivenPatternPreview {
    request: GuiSketchDrivenPatternRequest,
    result: Result<PatternOutcome, String>,
}

#[derive(Default)]
pub(in crate::owner) struct SketchDrivenPatternOwnerState {
    pub(in crate::owner) active: bool,
    pub(in crate::owner) editing: Option<FeatureId>,
    pub(in crate::owner) pick_target: GuiSketchDrivenPatternPickTarget,
    pub(in crate::owner) pick_seq: u64,
    pub(in crate::owner) pick: Option<GuiSketchDrivenPatternPick>,
    pub(in crate::owner) preview: Option<SketchDrivenPatternPreview>,
}

pub(in crate::owner) fn edit_seeds(
    snapshot: &DocumentSnapshot,
    evaluation: Option<&PartFeatureEvaluation<NamedSolid, EvaluationFailure>>,
    history: &DocumentEditHistory,
    guid: DocumentGuid,
) -> BTreeMap<FeatureId, GuiSketchDrivenPatternEditSeed> {
    seed::edit_seeds(snapshot, evaluation, history, guid)
}

pub(in crate::owner) fn auto_point_sketch(
    snapshot: &DocumentSnapshot,
) -> Option<GuiSketchDrivenPatternAutoPoints> {
    seed::auto_point_sketch(snapshot)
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
    pub(in crate::owner) fn gui_sketch_driven_pattern_preview(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiSketchDrivenPatternPreviewState> {
        let preview = self
            .create_features
            .sketch_driven_pattern
            .preview
            .as_ref()?;
        (preview.request.document == document && preview.request.generation == generation).then(
            || GuiSketchDrivenPatternPreviewState {
                request: preview.request.clone(),
                result: match &preview.result {
                    Ok(PatternOutcome::Ready(_)) => GuiSketchDrivenPatternPreview::Ready,
                    Ok(PatternOutcome::Incomplete) => GuiSketchDrivenPatternPreview::Incomplete,
                    Err(cause) => GuiSketchDrivenPatternPreview::Failed(cause.clone()),
                },
            },
        )
    }

    pub(in crate::owner) fn gui_sketch_driven_pattern_pick(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiSketchDrivenPatternPick> {
        self.create_features
            .sketch_driven_pattern
            .pick
            .as_ref()
            .filter(|pick| pick.document == document && pick.generation == generation)
            .cloned()
    }

    pub(in crate::owner) fn sketch_driven_pattern_command(
        &mut self,
        action: GuiSketchDrivenPatternAction,
    ) -> Result<bool, String> {
        match action {
            GuiSketchDrivenPatternAction::Open => {
                self.create_features.sketch_driven_pattern.active = true;
                self.create_features.sketch_driven_pattern.editing = None;
                self.create_features.sketch_driven_pattern.pick_target =
                    GuiSketchDrivenPatternPickTarget::Features;
                Ok(false)
            }
            GuiSketchDrivenPatternAction::OpenEdit(id) => {
                self.create_features.sketch_driven_pattern.active = true;
                self.create_features.sketch_driven_pattern.editing = Some(id);
                Ok(false)
            }
            GuiSketchDrivenPatternAction::SetPickTarget(target) => {
                self.create_features.sketch_driven_pattern.pick_target = target;
                Ok(false)
            }
            GuiSketchDrivenPatternAction::Clear => {
                let had_state = self.create_features.sketch_driven_pattern.active
                    | self
                        .create_features
                        .sketch_driven_pattern
                        .preview
                        .take()
                        .is_some()
                    | self
                        .create_features
                        .sketch_driven_pattern
                        .pick
                        .take()
                        .is_some();
                self.create_features.sketch_driven_pattern.active = false;
                self.create_features.sketch_driven_pattern.editing = None;
                Ok(had_state | self.clear_extrusion_preview())
            }
            GuiSketchDrivenPatternAction::Preview(request) => {
                let request = *request;
                self.require_sdp_generation(&request)?;
                self.create_features.sketch_driven_pattern.active = true;
                self.create_features.sketch_driven_pattern.editing = request.feature;
                let result = self.preview_sketch_driven_pattern(&request);
                self.create_features.sketch_driven_pattern.preview =
                    Some(SketchDrivenPatternPreview { request, result });
                Ok(true)
            }
            GuiSketchDrivenPatternAction::Commit(request) => {
                let request = *request;
                self.require_sdp_generation(&request)?;
                let commit = self
                    .create_features
                    .sketch_driven_pattern
                    .preview
                    .as_ref()
                    .filter(|preview| preview.request == request)
                    .and_then(|preview| preview.result.as_ref().ok())
                    .and_then(|outcome| match outcome {
                        PatternOutcome::Ready(commit) => Some(commit),
                        PatternOutcome::Incomplete => None,
                    })
                    .ok_or("sketch driven pattern: expected a current certified preview")?
                    .clone();
                self.commit_sketch_driven_pattern(request.document, commit)?;
                self.create_features.sketch_driven_pattern.preview = None;
                self.create_features.sketch_driven_pattern.pick = None;
                self.create_features.sketch_driven_pattern.active = false;
                self.create_features.sketch_driven_pattern.editing = None;
                self.clear_extrusion_preview();
                Ok(true)
            }
        }
    }

    fn require_sdp_generation(
        &self,
        request: &GuiSketchDrivenPatternRequest,
    ) -> Result<(), String> {
        self.require_browser_document(request.document)?;
        let session = self
            .files
            .workspace()
            .session(request.document)
            .map_err(|cause| cause.to_string())?;
        if session.generation() != request.generation {
            return Err("sketch driven pattern: expected the current document generation".into());
        }
        Ok(())
    }

    fn preview_sketch_driven_pattern(
        &mut self,
        request: &GuiSketchDrivenPatternRequest,
    ) -> Result<PatternOutcome, String> {
        let snapshot = self
            .files
            .workspace()
            .session(request.document)
            .map_err(|cause| cause.to_string())?
            .snapshot();
        let Some(inputs) = seed::request_to_inputs(request) else {
            self.clear_extrusion_preview();
            return Ok(PatternOutcome::Incomplete);
        };
        let commit = match request.feature {
            None => {
                let prepared = prepare_sketch_driven_pattern_definition(snapshot, &inputs)
                    .map_err(|cause| cause.to_string())?;
                PatternCommit::Create(Box::new(prepared))
            }
            Some(id) => {
                let edited = build_sketch_driven_pattern_definition(&inputs)
                    .map_err(|cause| cause.to_string())?;
                PatternCommit::Edit(id, Box::new(edited))
            }
        };
        match self.evaluate_sdp_preview_scene(request, &commit) {
            Ok(scene) => {
                if request.preview_hidden {
                    self.clear_extrusion_preview();
                } else {
                    let kind = super::super::owner_extrusion_preview::PreviewKind::Replacement;
                    self.extrusion_preview =
                        Some((request.document, request.generation, scene, kind));
                    self.part_scenes.invalidate_presentation();
                }
                Ok(PatternOutcome::Ready(commit))
            }
            Err(cause) => {
                self.clear_extrusion_preview();
                Err(cause)
            }
        }
    }

    fn evaluate_sdp_preview_scene(
        &mut self,
        request: &GuiSketchDrivenPatternRequest,
        commit: &PatternCommit,
    ) -> Result<oblikovati_viewport::ViewportScene, String> {
        let session = self
            .files
            .workspace()
            .session(request.document)
            .map_err(|cause| cause.to_string())?;
        match commit {
            PatternCommit::Create(prepared) => {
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
            PatternCommit::Edit(id, definition) => {
                let id = *id;
                let edited = (**definition).clone();
                let projection = session
                    .preview_projected(
                        |candidate, _| replace_sketch_driven_pattern(candidate, id, edited.clone()),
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

    fn commit_sketch_driven_pattern(
        &mut self,
        document: u64,
        commit: PatternCommit,
    ) -> Result<(), String> {
        match commit {
            PatternCommit::Create(prepared) => {
                oblikovati_automation::edit_part_with_checkpoints(
                    &mut self.files,
                    &mut self.part_scenes,
                    document,
                    "Sketch Driven Pattern",
                    |snapshot, ids| prepared.create(snapshot, ids),
                )
                .map_err(|cause| cause.to_string())?;
            }
            PatternCommit::Edit(id, definition) => {
                oblikovati_automation::edit_part_with_checkpoints(
                    &mut self.files,
                    &mut self.part_scenes,
                    document,
                    "Edit Sketch Driven Pattern",
                    |snapshot, _| replace_sketch_driven_pattern(snapshot, id, *definition),
                )
                .map_err(|cause| cause.to_string())?;
            }
        }
        Ok(())
    }
}
