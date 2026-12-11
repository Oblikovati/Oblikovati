// SPDX-License-Identifier: GPL-2.0-only
//! Eligibility checks, preview, and transactional commit for Part Modify Mark (#3918).
use crate::runtime::gui_dto_bridge::FromGui;
#[path = "owner_mark_pick.rs"]
mod pick;

use oblikovati_automation::{
    MarkFeatureInputs, PreparedMark, build_mark_definition, prepare_mark_definition, replace_mark,
};
use oblikovati_gui::{
    GuiMarkAction, GuiMarkEditSeed, GuiMarkEligibility, GuiMarkFacePick, GuiMarkPreview,
    GuiMarkPreviewState, GuiMarkRequest, GuiMarkSketchPick,
};
use oblikovati_martensite::{MarkEligibility, check_mark_eligibility};
use oblikovati_model::{
    feature::{
        FeatureId,
        mark::{MarkDefinition, MarkGeometrySet, MarkMethod},
    },
    history::DocumentSnapshot,
};
use std::collections::BTreeMap;

#[derive(Clone)]
enum MarkCommit {
    Create(Box<PreparedMark>),
    Edit(FeatureId, Box<MarkDefinition>),
}

enum MarkOutcome {
    Ready(MarkCommit),
    Incomplete,
}

pub(in crate::owner) struct MarkPreview {
    pub(super) request: GuiMarkRequest,
    result: Result<MarkOutcome, String>,
}

#[derive(Default)]
pub(in crate::owner) struct MarkOwnerState {
    pub(in crate::owner) active: bool,
    pub(in crate::owner) face_pick: Option<GuiMarkFacePick>,
    pub(in crate::owner) sketch_pick: Option<GuiMarkSketchPick>,
    pub(in crate::owner) preview: Option<MarkPreview>,
    pub(in crate::owner) eligibility_cache: Option<(u64, u64, GuiMarkEligibility)>,
}

pub(in crate::owner) fn edit_seeds(
    snapshot: &DocumentSnapshot,
) -> BTreeMap<FeatureId, GuiMarkEditSeed> {
    pick::edit_seeds(snapshot)
}

impl_desktop_owner! {
    pub(in crate::owner) fn part_mark_eligibility(&mut self, document: u64) -> GuiMarkEligibility {
        let workspace = self.files.workspace();
        let Ok(session) = workspace.session(document) else {
            return GuiMarkEligibility::NoVolume;
        };
        let generation = session.generation();
        if let Some((cached_doc, cached_gen, cached)) = self.create_features.mark.eligibility_cache
            && cached_doc == document
            && cached_gen == generation
        {
            return cached;
        }
        let Ok(identity) = workspace.identity(document) else {
            return GuiMarkEligibility::NoVolume;
        };
        let Ok(evaluation) = self.part_scenes.current(session) else {
            return GuiMarkEligibility::NoVolume;
        };
        let result = match check_mark_eligibility(
            session.history(),
            identity.internal_name,
            evaluation.ordered_bodies(),
        ) {
            MarkEligibility::Eligible => GuiMarkEligibility::Eligible,
            MarkEligibility::MultipleSolidBodies { .. } => GuiMarkEligibility::MultipleSolidBodies,
            MarkEligibility::NoVolume => GuiMarkEligibility::NoVolume,
        };
        self.create_features.mark.eligibility_cache = Some((document, generation, result));
        result
    }

    pub(in crate::owner) fn gui_mark_preview(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiMarkPreviewState> {
        let preview = self.create_features.mark.preview.as_ref()?;
        (preview.request.document == document && preview.request.generation == generation).then(
            || GuiMarkPreviewState {
                request: preview.request.clone(),
                result: match &preview.result {
                    Ok(MarkOutcome::Ready(_)) => GuiMarkPreview::Ready,
                    Ok(MarkOutcome::Incomplete) => GuiMarkPreview::Incomplete,
                    Err(cause) => GuiMarkPreview::Failed(cause.clone()),
                },
            },
        )
    }

    pub(in crate::owner) fn gui_mark_face_pick(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiMarkFacePick> {
        self.create_features
            .mark
            .face_pick
            .as_ref()
            .filter(|pick| pick.document == document && pick.generation == generation)
            .cloned()
    }

    pub(in crate::owner) fn gui_mark_sketch_pick(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiMarkSketchPick> {
        self.create_features
            .mark
            .sketch_pick
            .as_ref()
            .filter(|pick| pick.document == document && pick.generation == generation)
            .cloned()
    }

    pub(in crate::owner) fn mark_command(&mut self, action: GuiMarkAction) -> Result<bool, String> {
        match action {
            GuiMarkAction::Open | GuiMarkAction::OpenEdit(_) => {
                self.create_features.mark.active = true;
                Ok(false)
            }
            GuiMarkAction::Clear => {
                let had_state = self.create_features.mark.active
                    | self.create_features.mark.preview.take().is_some()
                    | self.create_features.mark.face_pick.take().is_some()
                    | self.create_features.mark.sketch_pick.take().is_some();
                self.create_features.mark.active = false;
                Ok(had_state | self.clear_extrusion_preview())
            }
            GuiMarkAction::ExpandFaceChain {
                document,
                generation,
                seed_face,
                automatic_face_chain,
            } => {
                let pick = self.resolve_mark_face_pick(
                    document,
                    generation,
                    seed_face,
                    automatic_face_chain,
                )?;
                self.create_features.mark.face_pick = Some(pick);
                Ok(true)
            }
            GuiMarkAction::Preview(request) => {
                let request = *request;
                self.require_mark_generation(&request)?;
                self.create_features.mark.active = true;
                let result = self.preview_mark(&request);
                self.create_features.mark.preview = Some(MarkPreview { request, result });
                Ok(true)
            }
            GuiMarkAction::Commit(request) => {
                let request = *request;
                self.require_mark_generation(&request)?;
                let commit = self
                    .create_features
                    .mark
                    .preview
                    .as_ref()
                    .filter(|preview| preview.request == request)
                    .and_then(|preview| preview.result.as_ref().ok())
                    .and_then(|outcome| match outcome {
                        MarkOutcome::Ready(commit) => Some(commit),
                        MarkOutcome::Incomplete => None,
                    })
                    .ok_or("mark: expected a current certified preview")?
                    .clone();
                self.commit_mark(request.document, commit)?;
                self.create_features.mark.preview = None;
                self.create_features.mark.face_pick = None;
                self.create_features.mark.sketch_pick = None;
                self.create_features.mark.active = false;
                self.model_face = None;
                self.face_appearance_picks.clear();
                self.clear_extrusion_preview();
                Ok(true)
            }
        }
    }

    fn require_mark_generation(&self, request: &GuiMarkRequest) -> Result<(), String> {
        self.require_document_generation(request.document, request.generation, "mark")
    }

    fn preview_mark(&mut self, request: &GuiMarkRequest) -> Result<MarkOutcome, String> {
        let geometry_sets: Vec<MarkGeometrySet> = request
            .geometry_sets
            .iter()
            .filter_map(|set| {
                let sketch = set.sketch?;
                (!set.curves.is_empty()).then(|| MarkGeometrySet {
                    sketch,
                    curves: set.curves.clone(),
                    mark_type: set.mark_type.from_gui(),
                })
            })
            .collect();
        if geometry_sets.is_empty() {
            self.clear_extrusion_preview();
            return Ok(MarkOutcome::Incomplete);
        }
        if request.method.from_gui() == MarkMethod::WrapToFace && request.faces.is_empty() {
            self.clear_extrusion_preview();
            return Ok(MarkOutcome::Incomplete);
        }
        let body = match request.body.clone() {
            Some(body) => body,
            None => self.sole_mark_body_key(request.document)?,
        };
        let inputs = MarkFeatureInputs {
            body,
            geometry_sets,
            method: request.method.from_gui(),
            faces: request.faces.clone(),
            automatic_face_chain: request.automatic_face_chain,
            direction: request.direction.from_gui(),
        };
        let commit = match request.feature {
            None => {
                let snapshot = self.workspace_snapshot(request.document)?;
                let prepared = prepare_mark_definition(snapshot, &inputs)
                    .map_err(|cause| cause.to_string())?;
                MarkCommit::Create(Box::new(prepared))
            }
            Some(id) => {
                let edited = build_mark_definition(&inputs).map_err(|cause| cause.to_string())?;
                MarkCommit::Edit(id, Box::new(edited))
            }
        };
        let scene = self.evaluate_mark_preview_scene(request, &commit);
        self.apply_replacement_preview(request.document, request.generation, request.preview_hidden, scene)?;
        Ok(MarkOutcome::Ready(commit))
    }

    fn sole_mark_body_key(&self, document: u64) -> Result<Vec<u8>, String> {
        let (session, guid) = self.workspace_session_and_guid(document)?;
        let evaluation = self.part_scenes.current(session)?;
        let solids: Vec<_> = evaluation
            .ordered_bodies()
            .filter(|body| !body.is_surface())
            .collect();
        match solids.as_slice() {
            [] => Err("Mark failed. The selected component has no volume.".into()),
            [only] => Ok(only.body_reference_key(session.history(), guid)?.to_vec()),
            _ => Err("Mark is not supported when multiple solid bodies exist.".into()),
        }
    }

    fn evaluate_mark_preview_scene(
        &mut self,
        request: &GuiMarkRequest,
        commit: &MarkCommit,
    ) -> Result<oblikovati_viewport::ViewportScene, String> {
        match commit {
            MarkCommit::Create(prepared) => {
                let cloned = (**prepared).clone();
                self.preview_create_feature_scene(request.document, |candidate, ids| cloned.create(candidate, ids))
            }
            MarkCommit::Edit(id, definition) => {
                let id = *id;
                let edited = (**definition).clone();
                self.preview_edit_feature_scene(request.document, id, |candidate, _| replace_mark(candidate, id, edited.clone()))
            }
        }
    }

    fn commit_mark(&mut self, document: u64, commit: MarkCommit) -> Result<(), String> {
        match commit {
            MarkCommit::Create(prepared) => {
                self.commit_part_feature_edit(document, "Mark", |snapshot, ids| prepared.create(snapshot, ids))?;
            }
            MarkCommit::Edit(id, definition) => {
                self.commit_part_feature_edit(document, "Edit Mark", |snapshot, _| replace_mark(snapshot, id, *definition))?;
            }
        }
        Ok(())
    }
}
