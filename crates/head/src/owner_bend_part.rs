// SPDX-License-Identifier: GPL-2.0-only
//! Edit seeds, live preview, and transactional commit for Part Modify Bend Part (#3918).
#[path = "owner_bend_part_pick.rs"]
mod pick;
#[path = "owner_bend_part_seed.rs"]
mod seed;

use oblikovati_automation::{
    PreparedBendPart, build_bend_part_definition, prepare_bend_part_definition, replace_bend_part,
};
use oblikovati_gui::{
    GuiBendPartAction, GuiBendPartEditSeed, GuiBendPartPick, GuiBendPartPickMode,
    GuiBendPartPreview, GuiBendPartPreviewState, GuiBendPartRequest,
};
use oblikovati_model::{
    feature::{FeatureId, bend_part::BendPartDefinition},
    history::DocumentSnapshot,
};
use std::collections::BTreeMap;

#[derive(Clone)]
enum BendPartCommit {
    Create(Box<PreparedBendPart>),
    Edit(FeatureId, Box<BendPartDefinition>),
}

enum BendPartOutcome {
    Ready(BendPartCommit),
    Incomplete,
}

pub(in crate::owner) struct BendPartPreview {
    request: GuiBendPartRequest,
    result: Result<BendPartOutcome, String>,
}

#[derive(Default)]
pub(in crate::owner) struct BendPartOwnerState {
    pub(in crate::owner) active: bool,
    pub(in crate::owner) editing: Option<FeatureId>,
    pub(in crate::owner) pick_mode: GuiBendPartPickMode,
    pub(in crate::owner) pick_seq: u64,
    pub(in crate::owner) pick: Option<GuiBendPartPick>,
    pub(in crate::owner) preview: Option<BendPartPreview>,
}

pub(in crate::owner) fn edit_seeds(
    snapshot: &DocumentSnapshot,
) -> BTreeMap<FeatureId, GuiBendPartEditSeed> {
    seed::edit_seeds(snapshot)
}

impl_desktop_owner! {
    pub(in crate::owner) fn gui_bend_part_preview(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiBendPartPreviewState> {
        let preview = self.create_features.bend_part.preview.as_ref()?;
        (preview.request.document == document && preview.request.generation == generation).then(
            || GuiBendPartPreviewState {
                request: preview.request.clone(),
                result: match &preview.result {
                    Ok(BendPartOutcome::Ready(_)) => GuiBendPartPreview::Ready,
                    Ok(BendPartOutcome::Incomplete) => GuiBendPartPreview::Incomplete,
                    Err(cause) => GuiBendPartPreview::Failed(cause.clone()),
                },
            },
        )
    }

    pub(in crate::owner) fn gui_bend_part_pick(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiBendPartPick> {
        self.create_features
            .bend_part
            .pick
            .as_ref()
            .filter(|pick| pick.document == document && pick.generation == generation)
            .cloned()
    }

    pub(in crate::owner) fn bend_part_command(
        &mut self,
        action: GuiBendPartAction,
    ) -> Result<bool, String> {
        match action {
            GuiBendPartAction::Open => {
                self.create_features.bend_part.active = true;
                self.create_features.bend_part.editing = None;
                self.create_features.bend_part.pick_mode = GuiBendPartPickMode::BendLine;
                Ok(false)
            }
            GuiBendPartAction::OpenEdit(id) => {
                self.create_features.bend_part.active = true;
                self.create_features.bend_part.editing = Some(id);
                self.create_features.bend_part.pick_mode = GuiBendPartPickMode::BendLine;
                Ok(false)
            }
            GuiBendPartAction::SetPickMode(mode) => {
                self.create_features.bend_part.pick_mode = mode;
                Ok(false)
            }
            GuiBendPartAction::Clear => {
                let had_state = self.create_features.bend_part.active
                    | self.create_features.bend_part.preview.take().is_some()
                    | self.create_features.bend_part.pick.take().is_some();
                self.create_features.bend_part.active = false;
                self.create_features.bend_part.editing = None;
                Ok(had_state | self.clear_extrusion_preview())
            }
            GuiBendPartAction::Preview(request) => {
                let request = *request;
                self.require_bend_part_generation(&request)?;
                self.create_features.bend_part.active = true;
                self.create_features.bend_part.editing = request.feature;
                let result = self.preview_bend_part(&request);
                self.create_features.bend_part.preview = Some(BendPartPreview { request, result });
                Ok(true)
            }
            GuiBendPartAction::Commit(request) => {
                let request = *request;
                self.require_bend_part_generation(&request)?;
                let commit = self
                    .create_features
                    .bend_part
                    .preview
                    .as_ref()
                    .filter(|preview| preview.request == request)
                    .and_then(|preview| preview.result.as_ref().ok())
                    .and_then(|outcome| match outcome {
                        BendPartOutcome::Ready(commit) => Some(commit),
                        BendPartOutcome::Incomplete => None,
                    })
                    .ok_or("bend part: expected a current certified preview")?
                    .clone();
                self.commit_bend_part(request.document, commit)?;
                self.create_features.bend_part.preview = None;
                self.create_features.bend_part.pick = None;
                self.create_features.bend_part.active = false;
                self.create_features.bend_part.editing = None;
                self.clear_extrusion_preview();
                Ok(true)
            }
        }
    }

    fn require_bend_part_generation(&self, request: &GuiBendPartRequest) -> Result<(), String> {
        self.require_document_generation(request.document, request.generation, "bend part")
    }

    fn preview_bend_part(
        &mut self,
        request: &GuiBendPartRequest,
    ) -> Result<BendPartOutcome, String> {
        let Some(inputs) = seed::request_to_inputs(request) else {
            self.clear_extrusion_preview();
            return Ok(BendPartOutcome::Incomplete);
        };
        let commit = match request.feature {
            None => {
                let snapshot = self.workspace_snapshot(request.document)?;
                let prepared = prepare_bend_part_definition(snapshot, &inputs)
                    .map_err(|cause| cause.to_string())?;
                BendPartCommit::Create(Box::new(prepared))
            }
            Some(id) => {
                let edited =
                    build_bend_part_definition(&inputs).map_err(|cause| cause.to_string())?;
                BendPartCommit::Edit(id, Box::new(edited))
            }
        };
        let scene = self.evaluate_bend_part_preview_scene(request, &commit);
        self.apply_replacement_preview(request.document, request.generation, request.preview_hidden, scene)?;
        Ok(BendPartOutcome::Ready(commit))
    }

    fn evaluate_bend_part_preview_scene(
        &mut self,
        request: &GuiBendPartRequest,
        commit: &BendPartCommit,
    ) -> Result<oblikovati_viewport::ViewportScene, String> {
        match commit {
            BendPartCommit::Create(prepared) => {
                let cloned = (**prepared).clone();
                self.preview_create_feature_scene(request.document, |candidate, ids| cloned.create(candidate, ids))
            }
            BendPartCommit::Edit(id, definition) => {
                let id = *id;
                let edited = (**definition).clone();
                self.preview_edit_feature_scene(request.document, id, |candidate, _| replace_bend_part(candidate, id, edited.clone()))
            }
        }
    }

    fn commit_bend_part(&mut self, document: u64, commit: BendPartCommit) -> Result<(), String> {
        match commit {
            BendPartCommit::Create(prepared) => {
                self.commit_part_feature_edit(document, "Bend Part", |snapshot, ids| prepared.create(snapshot, ids))?;
            }
            BendPartCommit::Edit(id, definition) => {
                self.commit_part_feature_edit(document, "Edit Bend Part", |snapshot, _| replace_bend_part(snapshot, id, *definition))?;
            }
        }
        Ok(())
    }
}
