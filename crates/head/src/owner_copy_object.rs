// SPDX-License-Identifier: GPL-2.0-only
//! Edit seeds, body picking, live preview, and commit for Part Modify Copy Object (#3918).
#[path = "owner_copy_object_seed.rs"]
mod seed;

use super::*;
use oblikovati_automation::{
    PreparedCopyObject, build_copy_object_definition, prepare_copy_object_definition,
    replace_copy_object,
};
use oblikovati_gui::{
    GuiCopyObjectAction, GuiCopyObjectEditSeed, GuiCopyObjectPick, GuiCopyObjectPickMode,
    GuiCopyObjectPreview, GuiCopyObjectPreviewState, GuiCopyObjectRequest,
};
use oblikovati_model::{
    feature::{
        FeatureId,
        copy_object::{CopyObjectDefinition, CopyObjectMethod},
    },
    history::DocumentSnapshot,
};
use std::collections::BTreeMap;

#[derive(Clone)]
enum CopyObjectCommit {
    Create(Box<PreparedCopyObject>),
    Edit(FeatureId, Box<CopyObjectDefinition>),
}

enum CopyObjectOutcome {
    Ready(CopyObjectCommit),
    Incomplete,
}

pub(in crate::owner) struct CopyObjectPreview {
    request: GuiCopyObjectRequest,
    result: Result<CopyObjectOutcome, String>,
}

#[derive(Default)]
pub(in crate::owner) struct CopyObjectOwnerState {
    pub(in crate::owner) active: bool,
    pub(in crate::owner) pick_mode: GuiCopyObjectPickMode,
    pub(in crate::owner) pick_seq: u64,
    pub(in crate::owner) pick: Option<GuiCopyObjectPick>,
    pub(in crate::owner) preview: Option<CopyObjectPreview>,
}

pub(in crate::owner) fn edit_seeds(
    snapshot: &DocumentSnapshot,
) -> BTreeMap<FeatureId, GuiCopyObjectEditSeed> {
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
    pub(in crate::owner) fn gui_copy_object_preview(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiCopyObjectPreviewState> {
        let preview = self.create_features.copy_object.preview.as_ref()?;
        (preview.request.document == document && preview.request.generation == generation).then(
            || GuiCopyObjectPreviewState {
                request: preview.request.clone(),
                result: match &preview.result {
                    Ok(CopyObjectOutcome::Ready(_)) => GuiCopyObjectPreview::Ready,
                    Ok(CopyObjectOutcome::Incomplete) => GuiCopyObjectPreview::Incomplete,
                    Err(cause) => GuiCopyObjectPreview::Failed(cause.clone()),
                },
            },
        )
    }

    pub(in crate::owner) fn gui_copy_object_pick(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiCopyObjectPick> {
        self.create_features
            .copy_object
            .pick
            .as_ref()
            .filter(|pick| pick.document == document && pick.generation == generation)
            .cloned()
    }

    pub(in crate::owner) fn pick_copy_object_geometry(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<Option<bool>, String> {
        if !self.create_features.copy_object.active {
            return Ok(None);
        }
        let generation = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?
            .generation();
        let allowed = oblikovati_session::selection::SelectionFilter::only([
            oblikovati_session::selection::SelectionKind::Body,
        ]);
        let candidates = self
            .part_scenes
            .part_candidates(&self.files, document, ray, &allowed)?;
        let Ok(Some(picked)) =
            candidates.resolve_hit(&allowed, &self.ambient_selection, tolerance.unwrap_or(0.0))
        else {
            return Ok(None);
        };
        let crate::part_scene::pick_candidates::PickTarget::Body(_, hex_key) = picked.target else {
            return Ok(None);
        };
        let body = seed::decode_hex_key(&hex_key)?;
        self.create_features.copy_object.pick_seq =
            self.create_features.copy_object.pick_seq.saturating_add(1);
        self.create_features.copy_object.pick = Some(GuiCopyObjectPick {
            document,
            generation,
            sequence: self.create_features.copy_object.pick_seq,
            body,
        });
        Ok(Some(true))
    }

    pub(in crate::owner) fn copy_object_command(
        &mut self,
        action: GuiCopyObjectAction,
    ) -> Result<bool, String> {
        match action {
            GuiCopyObjectAction::Open | GuiCopyObjectAction::OpenRedefine(_) => {
                self.create_features.copy_object.active = true;
                self.create_features.copy_object.pick_mode = GuiCopyObjectPickMode::Bodies;
                Ok(false)
            }
            GuiCopyObjectAction::SetPickMode(mode) => {
                self.create_features.copy_object.pick_mode = mode;
                Ok(false)
            }
            GuiCopyObjectAction::Clear => {
                let had_state = self.create_features.copy_object.active
                    | self.create_features.copy_object.preview.take().is_some()
                    | self.create_features.copy_object.pick.take().is_some();
                self.create_features.copy_object.active = false;
                Ok(had_state | self.clear_extrusion_preview())
            }
            GuiCopyObjectAction::Preview(request) => {
                let request = *request;
                self.require_copy_object_generation(&request)?;
                self.create_features.copy_object.active = true;
                let result = self.preview_copy_object(&request);
                self.create_features.copy_object.preview =
                    Some(CopyObjectPreview { request, result });
                Ok(true)
            }
            GuiCopyObjectAction::Commit(request) => {
                let request = *request;
                self.require_copy_object_generation(&request)?;
                let commit = self
                    .create_features
                    .copy_object
                    .preview
                    .as_ref()
                    .filter(|preview| preview.request == request)
                    .and_then(|preview| preview.result.as_ref().ok())
                    .and_then(|outcome| match outcome {
                        CopyObjectOutcome::Ready(commit) => Some(commit),
                        CopyObjectOutcome::Incomplete => None,
                    })
                    .ok_or("copy object: expected a current certified preview")?
                    .clone();
                self.commit_copy_object(request.document, commit)?;
                self.create_features.copy_object.preview = None;
                self.create_features.copy_object.pick = None;
                self.create_features.copy_object.active = false;
                self.clear_extrusion_preview();
                Ok(true)
            }
        }
    }

    fn require_copy_object_generation(&self, request: &GuiCopyObjectRequest) -> Result<(), String> {
        self.require_browser_document(request.document)?;
        let session = self
            .files
            .workspace()
            .session(request.document)
            .map_err(|cause| cause.to_string())?;
        if session.generation() != request.generation {
            return Err("copy object: expected the current document generation".into());
        }
        Ok(())
    }

    fn preview_copy_object(
        &mut self,
        request: &GuiCopyObjectRequest,
    ) -> Result<CopyObjectOutcome, String> {
        if request.source_bodies.is_empty()
            || (request.method == CopyObjectMethod::JoinExisting
                && request.existing_target.is_none())
        {
            self.clear_extrusion_preview();
            return Ok(CopyObjectOutcome::Incomplete);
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
                let prepared = prepare_copy_object_definition(snapshot, &inputs)
                    .map_err(|cause| cause.to_string())?;
                CopyObjectCommit::Create(Box::new(prepared))
            }
            Some(id) => {
                let edited =
                    build_copy_object_definition(&inputs).map_err(|cause| cause.to_string())?;
                CopyObjectCommit::Edit(id, Box::new(edited))
            }
        };
        let scene = self.evaluate_copy_object_preview_scene(request, &commit)?;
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
        Ok(CopyObjectOutcome::Ready(commit))
    }

    fn evaluate_copy_object_preview_scene(
        &mut self,
        request: &GuiCopyObjectRequest,
        commit: &CopyObjectCommit,
    ) -> Result<oblikovati_viewport::ViewportScene, String> {
        let session = self
            .files
            .workspace()
            .session(request.document)
            .map_err(|cause| cause.to_string())?;
        match commit {
            CopyObjectCommit::Create(prepared) => {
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
            CopyObjectCommit::Edit(id, definition) => {
                let id = *id;
                let edited = (**definition).clone();
                let projection = session
                    .preview_projected(
                        |candidate, _| replace_copy_object(candidate, id, edited.clone()),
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

    fn commit_copy_object(
        &mut self,
        document: u64,
        commit: CopyObjectCommit,
    ) -> Result<(), String> {
        match commit {
            CopyObjectCommit::Create(prepared) => {
                oblikovati_automation::edit_part_with_checkpoints(
                    &mut self.files,
                    &mut self.part_scenes,
                    document,
                    "Copy Object",
                    |snapshot, ids| prepared.create(snapshot, ids),
                )
                .map_err(|cause| cause.to_string())?;
            }
            CopyObjectCommit::Edit(id, definition) => {
                oblikovati_automation::edit_part_with_checkpoints(
                    &mut self.files,
                    &mut self.part_scenes,
                    document,
                    "Redefine Copy Object",
                    |snapshot, _| replace_copy_object(snapshot, id, *definition),
                )
                .map_err(|cause| cause.to_string())?;
            }
        }
        Ok(())
    }

    #[cfg(all(test, target_os = "linux"))]
    pub(crate) fn create_zero_offset_surfaces_for_first_body(
        &mut self,
        document: u64,
    ) -> Result<(), String> {
        use oblikovati_model::feature::thicken_offset::{
            ThickenApproximationTolerance, ThickenApproximationType, ThickenBoolean,
            ThickenDirection, ThickenOutputMode,
        };
        let (body_key, face_keys) = {
            let workspace = self.files.workspace();
            let session = workspace
                .session(document)
                .map_err(|cause| cause.to_string())?;
            let guid = workspace
                .identity(document)
                .map_err(|cause| cause.to_string())?
                .internal_name;
            let eval = self.part_scenes.current(session)?;
            let block = eval
                .ordered_bodies()
                .next()
                .ok_or("expected first solid body")?;
            let body_key = block.body_reference_key(session.history(), guid)?.to_vec();
            let face_keys = block.face_reference_keys(session.history(), guid)?;
            (body_key, face_keys)
        };
        for face_key in face_keys {
            let inputs = oblikovati_automation::ThickenOffsetInputs {
                target_body: body_key.clone(),
                faces: vec![face_key],
                output: ThickenOutputMode::Surface,
                distance: 0.0,
                direction: ThickenDirection::Positive,
                boolean: ThickenBoolean::NewSolid,
                automatic_face_chain: false,
                automatic_blending: false,
                allow_approximation: false,
                approximation_type: ThickenApproximationType::Mean,
                approximation_tolerance: ThickenApproximationTolerance::Optimized,
                approximation_percent: None,
            };
            let prepared = {
                let session = self
                    .files
                    .workspace()
                    .session(document)
                    .map_err(|cause| cause.to_string())?;
                oblikovati_automation::prepare_thicken_offset_definition(
                    session.snapshot(),
                    &inputs,
                )
                .map_err(|cause| cause.to_string())?
            };
            oblikovati_automation::edit_part_with_checkpoints(
                &mut self.files,
                &mut self.part_scenes,
                document,
                "Offset Surface",
                |snapshot, ids| prepared.create(snapshot, ids),
            )
            .map_err(|cause| cause.to_string())?;
        }
        Ok(())
    }
}
