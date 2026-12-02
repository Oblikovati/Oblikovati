// SPDX-License-Identifier: GPL-2.0-only
//! Edit seeds, live geometry preview, and commit for Part Pattern Circular Pattern (#3918).
#[path = "owner_circular_pattern_pick.rs"]
mod pick;
#[path = "owner_circular_pattern_seed.rs"]
mod seed;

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

impl_desktop_owner! {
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
        self.require_document_generation(request.document, request.generation, "circular pattern")
    }

    fn preview_circular_pattern(
        &mut self,
        request: &GuiCircularPatternRequest,
    ) -> Result<CircularOutcome, String> {
        let datums = {
            let session = self.workspace_session(request.document)?;
            self.part_scenes.current(session)?.datum_evaluation()
        };
        let snapshot = self.workspace_snapshot(request.document)?;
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
                self.apply_optional_preview_scene(
                    request.document,
                    request.generation,
                    request.preview_hidden,
                    super::super::owner_extrusion_preview::PreviewKind::Replacement,
                    scene,
                );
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
        match commit {
            CircularCommit::Create(prepared) => {
                let cloned = (**prepared).clone();
                self.preview_create_feature_scene(request.document, |candidate, ids| cloned.create(candidate, ids))
            }
            CircularCommit::Edit(id, definition) => {
                let id = *id;
                let edited = (**definition).clone();
                self.preview_edit_feature_scene(request.document, id, |candidate, _| replace_circular_pattern(candidate, id, edited.clone()))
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
                self.commit_part_feature_edit(document, "Circular Pattern", |snapshot, ids| prepared.create(snapshot, ids))?;
            }
            CircularCommit::Edit(id, definition) => {
                self.commit_part_feature_edit(document, "Edit Circular Pattern", |snapshot, _| replace_circular_pattern(snapshot, id, *definition))?;
            }
        }
        Ok(())
    }
}
