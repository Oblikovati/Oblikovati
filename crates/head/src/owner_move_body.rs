// SPDX-License-Identifier: GPL-2.0-only
//! Preview, interactive picking, 3D axis overlay, and transactional create/edit for Move Bodies (#3918).
#[path = "owner_move_body_seed.rs"]
pub(in crate::owner) mod seed;

use super::*;
use oblikovati_gui::{
    GuiMoveBodyAxisRef, GuiMoveBodyEditSeed, GuiMoveBodyPick, GuiMoveBodyPickKind,
    GuiMoveBodyPickTarget, GuiMoveBodyPreview, GuiMoveBodyPreviewState, GuiMoveBodyRequest,
};
use oblikovati_martensite::{EvaluationFailure, NamedSolid};
use oblikovati_model::{
    feature::{FeatureId, part::PartFeatureEvaluation},
    history::{DocumentEditHistory, DocumentSnapshot},
    identity::DocumentGuid,
};
use std::collections::BTreeMap;

pub(in crate::owner) struct MoveBodyPreview {
    request: GuiMoveBodyRequest,
    result: Result<(), String>,
}

#[derive(Default)]
pub(in crate::owner) struct MoveBodyOwnerState {
    pub(in crate::owner) active: bool,
    pub(in crate::owner) pick_target: GuiMoveBodyPickTarget,
    pub(in crate::owner) axis_overlay: Option<seed::MoveBodyAxisOverlay>,
    pub(in crate::owner) pick_seq: u64,
    pub(in crate::owner) pick: Option<GuiMoveBodyPick>,
    pub(in crate::owner) preview: Option<MoveBodyPreview>,
}

pub(in crate::owner) fn edit_seeds(
    snapshot: &DocumentSnapshot,
    evaluation: Option<&PartFeatureEvaluation<NamedSolid, EvaluationFailure>>,
    history: &DocumentEditHistory,
    guid: DocumentGuid,
) -> BTreeMap<FeatureId, GuiMoveBodyEditSeed> {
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
    pub(in crate::owner) fn gui_move_body_preview(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiMoveBodyPreviewState> {
        let preview = self.create_features.move_body.preview.as_ref()?;
        (preview.request.document == document && preview.request.generation == generation).then(
            || GuiMoveBodyPreviewState {
                request: preview.request.clone(),
                result: match &preview.result {
                    Ok(()) => GuiMoveBodyPreview::Ready,
                    Err(cause) => GuiMoveBodyPreview::Failed(cause.clone()),
                },
            },
        )
    }

    pub(in crate::owner) fn gui_move_body_pick(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiMoveBodyPick> {
        self.create_features
            .move_body
            .pick
            .as_ref()
            .filter(|pick| pick.document == document && pick.generation == generation)
            .cloned()
    }

    pub(in crate::owner) fn set_move_body_pick_target(
        &mut self,
        target: GuiMoveBodyPickTarget,
    ) -> Result<bool, String> {
        self.create_features.move_body.active = true;
        self.create_features.move_body.pick_target = target;
        Ok(false)
    }

    pub(in crate::owner) fn clear_move_body_preview(&mut self) -> Result<bool, String> {
        let had_state = self.create_features.move_body.active
            | self.create_features.move_body.preview.take().is_some()
            | self.create_features.move_body.axis_overlay.take().is_some()
            | self.create_features.move_body.pick.take().is_some();
        self.create_features.move_body.active = false;
        Ok(had_state | self.clear_extrusion_preview())
    }

    pub(in crate::owner) fn handle_move_body_browser_body(
        &mut self,
        document: u64,
        hex_key: &str,
    ) -> Result<Option<bool>, String> {
        if !self.create_features.move_body.active
            || self.create_features.move_body.pick_target != GuiMoveBodyPickTarget::Bodies
        {
            return Ok(None);
        }
        self.record_move_body_pick(
            document,
            GuiMoveBodyPickKind::Body {
                key: hex_key.to_owned(),
            },
        )?;
        Ok(Some(true))
    }

    pub(in crate::owner) fn handle_move_body_browser_feature(
        &mut self,
        document: u64,
        feature: FeatureId,
    ) -> Result<Option<bool>, String> {
        if !self.create_features.move_body.active
            || self.create_features.move_body.pick_target != GuiMoveBodyPickTarget::Axis
        {
            return Ok(None);
        }
        let label = {
            let session = self
                .files
                .workspace()
                .session(document)
                .map_err(|cause| cause.to_string())?;
            let datums = self.part_scenes.current(session)?.datum_evaluation();
            if datums.axis(feature).is_err() {
                return Ok(None);
            }
            session
                .snapshot()
                .work_geometry
                .get(feature)
                .map(|item| item.name().to_owned())
                .unwrap_or_else(|_| format!("Work Axis {}", feature.0))
        };
        self.record_move_body_pick(
            document,
            GuiMoveBodyPickKind::Axis(GuiMoveBodyAxisRef::WorkAxis { id: feature, label }),
        )?;
        Ok(Some(true))
    }

    pub(in crate::owner) fn pick_move_body_geometry(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<Option<bool>, String> {
        if !self.create_features.move_body.active
            || self.create_features.move_body.pick_target != GuiMoveBodyPickTarget::Bodies
        {
            return Ok(None);
        }
        use oblikovati_session::selection::{SelectionFilter, SelectionKind};
        let allowed = SelectionFilter::only([SelectionKind::Body, SelectionKind::Face]);
        let candidates = self
            .part_scenes
            .part_candidates(&self.files, document, ray, &allowed)?;
        let picked =
            candidates.resolve_hit(&allowed, &self.ambient_selection, tolerance.unwrap_or(0.0))?;
        let Some(hit) = picked else {
            return Ok(None);
        };
        let feature = match hit.target {
            crate::part_scene::pick_candidates::PickTarget::Body(feature, _)
            | crate::part_scene::pick_candidates::PickTarget::Face(feature, _) => feature,
            _ => return Ok(None),
        };
        let hex_key = {
            let workspace = self.files.workspace();
            let session = workspace
                .session(document)
                .map_err(|cause| cause.to_string())?;
            let guid = workspace
                .identity(document)
                .map_err(|cause| cause.to_string())?
                .internal_name;
            let body = self
                .part_scenes
                .current(session)?
                .body(feature)
                .ok_or_else(|| format!("move body pick {feature:?}: expected a current body"))?;
            seed::encode_hex(body.body_reference_key(session.history(), guid)?)
        };
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .apply_browser_body_click(
                &hex_key,
                feature,
                oblikovati_session::selection::SelectionClickMode::Replace,
            );
        self.record_move_body_pick(document, GuiMoveBodyPickKind::Body { key: hex_key })?;
        Ok(Some(true))
    }

    fn record_move_body_pick(
        &mut self,
        document: u64,
        kind: GuiMoveBodyPickKind,
    ) -> Result<(), String> {
        let generation = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?
            .generation();
        self.create_features.move_body.pick_seq += 1;
        let seq = self.create_features.move_body.pick_seq;
        self.create_features.move_body.pick = Some(GuiMoveBodyPick {
            seq,
            document,
            generation,
            kind,
        });
        Ok(())
    }

    fn validate_move_body(&self, request: &GuiMoveBodyRequest) -> Result<(), String> {
        self.require_browser_document(request.document)?;
        let workspace = self.files.workspace();
        let session = workspace
            .session(request.document)
            .map_err(|cause| cause.to_string())?;
        if session.generation() != request.generation {
            return Err(format!(
                "move body generation {}: expected current generation {}",
                request.generation,
                session.generation()
            ));
        }
        let guid = workspace
            .identity(request.document)
            .map_err(|cause| cause.to_string())?
            .internal_name;
        let evaluation = self.part_scenes.current(session)?;
        let body = usize::try_from(request.input.body_index)
            .ok()
            .and_then(|index| evaluation.ordered_bodies().nth(index))
            .ok_or_else(|| {
                format!(
                    "move body index {}: expected a current body",
                    request.input.body_index
                )
            })?;
        let current = body.body_reference_key(session.history(), guid)?;
        if current != request.body_key.as_slice() {
            return Err(format!(
                "move body key {:?}: expected current key {:?}",
                request.body_key, current
            ));
        }
        Ok(())
    }

    pub(in crate::owner) fn preview_move_body(
        &mut self,
        request: &GuiMoveBodyRequest,
    ) -> Result<bool, String> {
        self.validate_move_body(request)?;
        self.create_features.move_body.active = true;
        let datums = {
            let session = self
                .files
                .workspace()
                .session(request.document)
                .map_err(|cause| cause.to_string())?;
            self.part_scenes.current(session)?.datum_evaluation()
        };
        self.create_features.move_body.axis_overlay = request
            .entries_meta
            .get(request.active_entry)
            .and_then(|overlay| seed::resolve_axis_overlay(request.document, &datums, overlay));
        let meta = seed::metadata_from_overlays(&request.entries_meta);
        let result = self.evaluate_move_body_preview(request, meta);
        let ok = result.is_ok();
        self.create_features.move_body.preview = Some(MoveBodyPreview {
            request: request.clone(),
            result,
        });
        Ok(ok)
    }

    fn evaluate_move_body_preview(
        &mut self,
        request: &GuiMoveBodyRequest,
        meta: Vec<oblikovati_model::feature::move_body::MoveBodyOperationMeta>,
    ) -> Result<(), String> {
        let session = self
            .files
            .workspace()
            .session(request.document)
            .map_err(|cause| cause.to_string())?;
        match request.feature {
            None => {
                let prepared = oblikovati_automation::prepare_move_body_with_metadata(
                    session.snapshot(),
                    request.body_key.clone(),
                    &request.input,
                    meta,
                )
                .map_err(|cause| cause.to_string())?;
                self.preview_selected_blend(request.document, |candidate, ids| {
                    prepared.create(candidate, ids)
                })?;
                Ok(())
            }
            Some(feature_id) => {
                let definition = oblikovati_automation::build_move_body_definition(
                    session.snapshot(),
                    request.body_key.clone(),
                    &request.input,
                    meta,
                )
                .map_err(|cause| cause.to_string())?;
                self.clear_extrusion_preview();
                let session = self
                    .files
                    .workspace()
                    .session(request.document)
                    .map_err(|cause| cause.to_string())?;
                let scene = session
                    .preview_projected(
                        |candidate, _| {
                            oblikovati_automation::replace_move_body(
                                candidate,
                                feature_id,
                                definition.clone(),
                            )
                        },
                        |candidate, ()| {
                            self.part_scenes
                                .preview_feature_edit(
                                    &self.files,
                                    request.document,
                                    candidate,
                                    feature_id,
                                )
                                .map_err(oblikovati_api::Error)
                        },
                    )
                    .map_err(|cause| cause.to_string())?;
                self.extrusion_preview = Some((
                    request.document,
                    request.generation,
                    scene,
                    super::super::owner_extrusion_preview::PreviewKind::Replacement,
                ));
                self.part_scenes.invalidate_presentation();
                Ok(())
            }
        }
    }

    pub(in crate::owner) fn commit_move_body(
        &mut self,
        request: &GuiMoveBodyRequest,
    ) -> Result<bool, String> {
        self.validate_move_body(request)?;
        let meta = seed::metadata_from_overlays(&request.entries_meta);
        match request.feature {
            None => {
                let prepared = {
                    let session = self
                        .files
                        .workspace()
                        .session(request.document)
                        .map_err(|cause| cause.to_string())?;
                    oblikovati_automation::prepare_move_body_with_metadata(
                        session.snapshot(),
                        request.body_key.clone(),
                        &request.input,
                        meta,
                    )
                    .map_err(|cause| cause.to_string())?
                };
                oblikovati_automation::edit_part_with_checkpoints(
                    &mut self.files,
                    &mut self.part_scenes,
                    request.document,
                    "Move Bodies",
                    |snapshot, ids| prepared.create(snapshot, ids),
                )
                .map_err(|cause| cause.to_string())?;
            }
            Some(feature_id) => {
                let definition = {
                    let session = self
                        .files
                        .workspace()
                        .session(request.document)
                        .map_err(|cause| cause.to_string())?;
                    oblikovati_automation::build_move_body_definition(
                        session.snapshot(),
                        request.body_key.clone(),
                        &request.input,
                        meta,
                    )
                    .map_err(|cause| cause.to_string())?
                };
                oblikovati_automation::edit_part_with_checkpoints(
                    &mut self.files,
                    &mut self.part_scenes,
                    request.document,
                    "Edit Move Bodies",
                    |snapshot, _| {
                        oblikovati_automation::replace_move_body(
                            snapshot,
                            feature_id,
                            definition.clone(),
                        )
                    },
                )
                .map_err(|cause| cause.to_string())?;
            }
        }
        self.create_features.move_body.preview = None;
        self.create_features.move_body.axis_overlay = None;
        self.create_features.move_body.pick = None;
        self.clear_extrusion_preview();
        Ok(true)
    }
}
