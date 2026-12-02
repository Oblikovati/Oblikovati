// SPDX-License-Identifier: GPL-2.0-only
//! Edit seeds, planar face picking, live red cut-volume preview, and commit for Part Modify Slot.
#[path = "owner_slot_seed.rs"]
mod seed;

use oblikovati_automation::{
    PreparedSlot, build_slot_definition, prepare_slot_definition, replace_slot,
};
use oblikovati_gui::{
    GuiHoleTermination, GuiSlotAction, GuiSlotEditSeed, GuiSlotPick, GuiSlotPreview,
    GuiSlotPreviewState, GuiSlotRequest,
};
use oblikovati_model::{
    feature::{FeatureId, slot::SlotDefinition},
    history::DocumentSnapshot,
};
use std::collections::BTreeMap;

const CUT_PREVIEW_RED: [f32; 4] = [0.88, 0.20, 0.18, 1.0];

#[derive(Clone)]
enum SlotCommit {
    Create(Box<PreparedSlot>),
    Edit(FeatureId, Box<SlotDefinition>),
}

enum SlotOutcome {
    Ready(SlotCommit),
    Incomplete,
    UnchangedCut(String),
}

pub(in crate::owner) struct SlotPreview {
    request: GuiSlotRequest,
    result: Result<SlotOutcome, String>,
}

#[derive(Default)]
pub(in crate::owner) struct SlotOwnerState {
    pub(in crate::owner) active: bool,
    pub(in crate::owner) pick: Option<GuiSlotPick>,
    pub(in crate::owner) preview: Option<SlotPreview>,
}

pub(in crate::owner) fn edit_seeds(
    snapshot: &DocumentSnapshot,
) -> BTreeMap<FeatureId, GuiSlotEditSeed> {
    seed::edit_seeds(snapshot)
}

impl_desktop_owner! {
    pub(in crate::owner) fn gui_slot_preview(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiSlotPreviewState> {
        let preview = self.create_features.slot.preview.as_ref()?;
        (preview.request.document == document && preview.request.generation == generation).then(
            || GuiSlotPreviewState {
                request: preview.request.clone(),
                result: match &preview.result {
                    Ok(SlotOutcome::Ready(_)) => GuiSlotPreview::Ready,
                    Ok(SlotOutcome::Incomplete) => GuiSlotPreview::Incomplete,
                    Ok(SlotOutcome::UnchangedCut(cause)) => {
                        GuiSlotPreview::UnchangedCut(cause.clone())
                    }
                    Err(cause) => GuiSlotPreview::Failed(cause.clone()),
                },
            },
        )
    }

    pub(in crate::owner) fn gui_slot_pick(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiSlotPick> {
        self.create_features
            .slot
            .pick
            .as_ref()
            .filter(|pick| pick.document == document && pick.generation == generation)
            .cloned()
    }

    pub(in crate::owner) fn pick_slot_geometry(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<Option<bool>, String> {
        if !self.create_features.slot.active {
            return Ok(None);
        }
        let editing = self
            .create_features
            .slot
            .preview
            .as_ref()
            .and_then(|preview| preview.request.feature)
            .is_some();
        if editing {
            return Ok(None);
        }
        let generation = self.workspace_session(document)?
            .generation();
        let Some(key) = self.pick_part_face_hex(document, ray, tolerance)? else { return Ok(None); };
        let body = self.resolve_slot_body_for_face(document, &key)?;
        self.create_features.slot.pick = Some(GuiSlotPick {
            document,
            generation,
            body,
            face: key,
            position: None,
        });
        Ok(Some(true))
    }

    pub(in crate::owner) fn slot_command(&mut self, action: GuiSlotAction) -> Result<bool, String> {
        match action {
            GuiSlotAction::Open | GuiSlotAction::OpenEdit(_) => {
                self.create_features.slot.active = true;
                Ok(false)
            }
            GuiSlotAction::Clear => {
                let had_state = self.create_features.slot.active
                    | self.create_features.slot.preview.take().is_some()
                    | self.create_features.slot.pick.take().is_some();
                self.create_features.slot.active = false;
                Ok(had_state | self.clear_extrusion_preview())
            }
            GuiSlotAction::Preview(request) => {
                let request = *request;
                self.require_slot_generation(&request)?;
                self.create_features.slot.active = true;
                let result = self.preview_slot(&request);
                self.create_features.slot.preview = Some(SlotPreview { request, result });
                Ok(true)
            }
            GuiSlotAction::Commit(request) => {
                let request = *request;
                self.require_slot_generation(&request)?;
                let commit = self
                    .create_features
                    .slot
                    .preview
                    .as_ref()
                    .filter(|preview| preview.request == request)
                    .and_then(|preview| preview.result.as_ref().ok())
                    .and_then(|outcome| match outcome {
                        SlotOutcome::Ready(commit) => Some(commit),
                        SlotOutcome::Incomplete | SlotOutcome::UnchangedCut(_) => None,
                    })
                    .ok_or("slot: expected a current certified preview")?
                    .clone();
                self.commit_slot(request.document, commit)?;
                self.create_features.slot.preview = None;
                self.create_features.slot.pick = None;
                self.create_features.slot.active = false;
                self.model_face = None;
                self.face_appearance_picks.clear();
                self.clear_extrusion_preview();
                Ok(true)
            }
        }
    }

    fn require_slot_generation(&self, request: &GuiSlotRequest) -> Result<(), String> {
        self.require_document_generation(request.document, request.generation, "slot")
    }

    fn preview_slot(&mut self, request: &GuiSlotRequest) -> Result<SlotOutcome, String> {
        let Some(face) = request.face.clone() else {
            self.clear_extrusion_preview();
            return Ok(SlotOutcome::Incomplete);
        };
        if request.termination == GuiHoleTermination::ToSurface
            && request.termination_surface.is_none()
        {
            self.clear_extrusion_preview();
            return Ok(SlotOutcome::Incomplete);
        }
        let body = match request.body.clone() {
            Some(body) => body,
            None => self.resolve_slot_body_for_face(request.document, &face)?,
        };
        let inputs = seed::request_to_inputs(request, body.clone(), face.clone())?;
        let (definition, commit) = match request.feature {
            None => {
                let snapshot = self.workspace_snapshot(request.document)?;
                let prepared = prepare_slot_definition(snapshot, &inputs)
                    .map_err(|cause| cause.to_string())?;
                let def = prepared.definition().clone();
                (def, SlotCommit::Create(Box::new(prepared)))
            }
            Some(id) => {
                let snapshot = self.workspace_snapshot(request.document)?;
                let edited =
                    build_slot_definition(snapshot, &inputs).map_err(|cause| cause.to_string())?;
                (edited.clone(), SlotCommit::Edit(id, Box::new(edited)))
            }
        };
        let red_triangles = self
            .build_red_slot_tool_triangles(request.document, &body, &face, &definition)
            .unwrap_or_default();
        if request.preview_hidden {
            self.clear_extrusion_preview();
            return Ok(SlotOutcome::Ready(commit));
        }
        let eval_result = self.evaluate_slot_preview_scene(request, &commit);
        match self.apply_cut_preview_result(
            request.document,
            request.generation,
            request.direction_flipped,
            red_triangles,
            eval_result,
        )? {
            None => Ok(SlotOutcome::Ready(commit)),
            Some(cause) => Ok(SlotOutcome::UnchangedCut(cause)),
        }
    }

    fn evaluate_slot_preview_scene(
        &mut self,
        request: &GuiSlotRequest,
        commit: &SlotCommit,
    ) -> Result<oblikovati_viewport::ViewportScene, String> {
        match commit {
            SlotCommit::Create(prepared) => {
                let cloned = (**prepared).clone();
                self.preview_create_feature_scene(request.document, |candidate, ids| cloned.create(candidate, ids))
            }
            SlotCommit::Edit(id, definition) => {
                let id = *id;
                let edited = (**definition).clone();
                self.preview_edit_feature_scene(request.document, id, |candidate, _| replace_slot(candidate, id, edited.clone()))
            }
        }
    }

    fn build_red_slot_tool_triangles(
        &self,
        document: u64,
        body_key: &[u8],
        face_key: &[u8],
        definition: &SlotDefinition,
    ) -> Result<Vec<oblikovati_viewport::ViewportTriangle>, String> {
        let session = self.workspace_session(document)?;
        let mut resolved = definition
            .resolve(&session.snapshot().parameters)
            .map_err(|cause| cause.to_string())?;
        self.body_cut_preview_triangles(
            document,
            body_key,
            CUT_PREVIEW_RED,
            "slot preview: source body not found",
            |evaluation, body, history, guid| {
                resolved.termination_work_plane = Self::resolve_termination_work_plane(
                    evaluation,
                    resolved.termination_surface.as_ref(),
                )?;
                body.slot_preview_triangles(
                    history,
                    guid,
                    face_key,
                    &resolved,
                    crate::part_scene::DISPLAY_MESH,
                )
            },
        )
    }

    fn resolve_slot_body_for_face(&self, document: u64, face: &[u8]) -> Result<Vec<u8>, String> {
        self.resolve_face_body_key(document, face, "slot: expected a current solid face")
    }

    fn commit_slot(&mut self, document: u64, commit: SlotCommit) -> Result<(), String> {
        match commit {
            SlotCommit::Create(prepared) => {
                self.commit_part_feature_edit(document, "Slot", |snapshot, ids| prepared.create(snapshot, ids))?;
            }
            SlotCommit::Edit(id, definition) => {
                self.commit_part_feature_edit(document, "Edit Slot", |snapshot, _| replace_slot(snapshot, id, *definition))?;
            }
        }
        Ok(())
    }
}
