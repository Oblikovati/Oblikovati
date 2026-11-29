// SPDX-License-Identifier: GPL-2.0-only
//! Solid body picking, live B-rep envelope/exclusion preview, and commit for Part Simplify (#3918).
#[path = "owner_assembly_simplify.rs"]
mod assembly;
#[path = "owner_assembly_simplify_geometry.rs"]
mod assembly_geometry;
#[path = "owner_simplify_seed.rs"]
mod seed;

use super::*;
use oblikovati_automation::{
    PartUpdateAccess, PreparedSimplify, build_simplify_definition, prepare_simplify_definition,
    replace_simplify,
};
use oblikovati_gui::{
    GuiSimplifyAction, GuiSimplifyBodySummary, GuiSimplifyEditSeed, GuiSimplifyPick,
    GuiSimplifyPickMode, GuiSimplifyPreview, GuiSimplifyPreviewState, GuiSimplifyRequest,
};
use oblikovati_model::{
    feature::{FeatureId, simplify::SimplifyDefinition},
    history::DocumentSnapshot,
};
use std::collections::BTreeMap;

#[derive(Clone)]
enum SimplifyCommit {
    Create(Box<PreparedSimplify>),
    Edit(FeatureId, Box<SimplifyDefinition>),
    Assembly,
}

pub(in crate::owner) struct SimplifyPreview {
    request: GuiSimplifyRequest,
    summary: GuiSimplifyBodySummary,
    result: Result<SimplifyCommit, String>,
}

impl SimplifyPreview {
    pub(super) fn for_assembly(
        request: GuiSimplifyRequest,
        summary: GuiSimplifyBodySummary,
    ) -> Self {
        Self {
            request,
            summary,
            result: Ok(SimplifyCommit::Assembly),
        }
    }
}

#[derive(Default)]
pub(in crate::owner) struct SimplifyOwnerState {
    pub(in crate::owner) active: bool,
    pub(in crate::owner) pick_mode: GuiSimplifyPickMode,
    pub(in crate::owner) pick_seq: u64,
    pub(in crate::owner) pick: Option<GuiSimplifyPick>,
    pub(in crate::owner) preview: Option<SimplifyPreview>,
    pub(in crate::owner) assembly: assembly::AssemblySimplifyOwnerState,
}

pub(in crate::owner) fn edit_seeds(
    snapshot: &DocumentSnapshot,
) -> BTreeMap<FeatureId, GuiSimplifyEditSeed> {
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
    pub(in crate::owner) fn gui_simplify_preview(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiSimplifyPreviewState> {
        let preview = self.create_features.simplify.preview.as_ref()?;
        (preview.request.document == document && preview.request.generation == generation).then(
            || GuiSimplifyPreviewState {
                request: preview.request.clone(),
                summary: preview.summary.clone(),
                result: match &preview.result {
                    Ok(_) => GuiSimplifyPreview::Ready,
                    Err(cause) => GuiSimplifyPreview::Failed(cause.clone()),
                },
            },
        )
    }

    pub(in crate::owner) fn gui_simplify_pick(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiSimplifyPick> {
        self.create_features
            .simplify
            .pick
            .as_ref()
            .filter(|pick| pick.document == document && pick.generation == generation)
            .cloned()
    }

    pub(in crate::owner) fn pick_simplify_geometry(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<Option<bool>, String> {
        if !self.create_features.simplify.active {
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
        self.create_features.simplify.pick_seq =
            self.create_features.simplify.pick_seq.saturating_add(1);
        self.create_features.simplify.pick = Some(GuiSimplifyPick {
            document,
            generation,
            sequence: self.create_features.simplify.pick_seq,
            body,
        });
        Ok(Some(true))
    }

    pub(in crate::owner) fn simplify_command(
        &mut self,
        action: GuiSimplifyAction,
    ) -> Result<bool, String> {
        match action {
            GuiSimplifyAction::Open | GuiSimplifyAction::OpenEdit(_) => {
                self.create_features.simplify.active = true;
                self.create_features.simplify.pick_mode = GuiSimplifyPickMode::Bodies;
                Ok(false)
            }
            GuiSimplifyAction::SetPickMode(mode) => {
                self.create_features.simplify.pick_mode = mode;
                Ok(false)
            }
            GuiSimplifyAction::Clear => {
                let had_state = self.create_features.simplify.active
                    | self.create_features.simplify.preview.take().is_some()
                    | self.create_features.simplify.pick.take().is_some();
                self.create_features.simplify.active = false;
                Ok(had_state | self.clear_extrusion_preview())
            }
            GuiSimplifyAction::Preview(request) => {
                let request = *request;
                self.require_simplify_generation(&request)?;
                self.create_features.simplify.active = true;
                let summary =
                    self.compute_simplify_body_summary(request.document, request.feature)?;
                let result = self.preview_simplify(&request);
                self.create_features.simplify.preview = Some(SimplifyPreview {
                    request,
                    summary,
                    result,
                });
                Ok(true)
            }
            GuiSimplifyAction::AssemblyOpen
            | GuiSimplifyAction::AssemblySetPickMode(_)
            | GuiSimplifyAction::AssemblyPreview(_)
            | GuiSimplifyAction::AssemblyCommit(_)
            | GuiSimplifyAction::AssemblyCancel(_) => self.assembly_simplify_command(action),
            GuiSimplifyAction::Commit(request) => {
                let request = *request;
                self.require_simplify_generation(&request)?;
                let commit = self
                    .create_features
                    .simplify
                    .preview
                    .as_ref()
                    .filter(|preview| preview.request == request)
                    .and_then(|preview| preview.result.as_ref().ok())
                    .ok_or("simplify: expected a current certified preview")?
                    .clone();
                self.commit_simplify(request.document, commit)?;
                self.create_features.simplify.preview = None;
                self.create_features.simplify.pick = None;
                self.create_features.simplify.active = false;
                self.clear_extrusion_preview();
                Ok(true)
            }
        }
    }

    fn require_simplify_generation(&self, request: &GuiSimplifyRequest) -> Result<(), String> {
        self.require_browser_document(request.document)?;
        let session = self
            .files
            .workspace()
            .session(request.document)
            .map_err(|cause| cause.to_string())?;
        if session.generation() != request.generation {
            return Err("simplify: expected the current document generation".into());
        }
        Ok(())
    }

    fn compute_simplify_body_summary(
        &self,
        document: u64,
        editing: Option<FeatureId>,
    ) -> Result<GuiSimplifyBodySummary, String> {
        let workspace = self.files.workspace();
        let session = workspace
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let guid = workspace
            .identity(document)
            .map_err(|cause| cause.to_string())?
            .internal_name;
        if let Some(feature_id) = editing {
            let mut candidate = session.snapshot().clone();
            let _ = candidate.work_geometry.set_suppressed(feature_id, true);
            let policy = PartUpdateAccess::<O, W, F>::resolution_policy(&self.part_scenes);
            let preview = workspace
                .preview_owned_part(document, policy, &candidate)
                .map_err(|cause| cause.to_string())?;
            return collect_body_summary(&preview.evaluation, session.history(), guid);
        }
        let evaluated = self.part_scenes.current(session)?;
        collect_body_summary(evaluated, session.history(), guid)
    }

    fn preview_simplify(&mut self, request: &GuiSimplifyRequest) -> Result<SimplifyCommit, String> {
        let inputs = seed::request_to_inputs(request);
        let commit = match request.feature {
            None => {
                let snapshot = self
                    .files
                    .workspace()
                    .session(request.document)
                    .map_err(|cause| cause.to_string())?
                    .snapshot();
                let prepared = prepare_simplify_definition(snapshot, &inputs)
                    .map_err(|cause| cause.to_string())?;
                SimplifyCommit::Create(Box::new(prepared))
            }
            Some(id) => {
                let edited =
                    build_simplify_definition(&inputs).map_err(|cause| cause.to_string())?;
                SimplifyCommit::Edit(id, Box::new(edited))
            }
        };
        match self.evaluate_simplify_preview_scene(request, &commit) {
            Ok(scene) => {
                if request.preview_hidden {
                    self.clear_extrusion_preview();
                } else {
                    self.extrusion_preview = Some((
                        request.document,
                        request.generation,
                        scene,
                        super::super::owner_extrusion_preview::PreviewKind::Replacement,
                    ));
                    self.part_scenes.invalidate_presentation();
                }
                Ok(commit)
            }
            Err(cause) => {
                self.clear_extrusion_preview();
                Err(cause)
            }
        }
    }

    fn evaluate_simplify_preview_scene(
        &mut self,
        request: &GuiSimplifyRequest,
        commit: &SimplifyCommit,
    ) -> Result<oblikovati_viewport::ViewportScene, String> {
        let session = self
            .files
            .workspace()
            .session(request.document)
            .map_err(|cause| cause.to_string())?;
        match commit {
            SimplifyCommit::Create(prepared) => {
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
            SimplifyCommit::Edit(id, definition) => {
                let id = *id;
                let edited = (**definition).clone();
                let projection = session
                    .preview_projected(
                        |candidate, _| replace_simplify(candidate, id, edited.clone()),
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
            SimplifyCommit::Assembly => {
                Err("simplify: assembly preview uses assembly pipeline".into())
            }
        }
    }

    fn commit_simplify(&mut self, document: u64, commit: SimplifyCommit) -> Result<(), String> {
        match commit {
            SimplifyCommit::Create(prepared) => {
                oblikovati_automation::edit_part_with_checkpoints(
                    &mut self.files,
                    &mut self.part_scenes,
                    document,
                    "Simplify",
                    |snapshot, ids| prepared.create(snapshot, ids),
                )
                .map_err(|cause| cause.to_string())?;
            }
            SimplifyCommit::Edit(id, definition) => {
                oblikovati_automation::edit_part_with_checkpoints(
                    &mut self.files,
                    &mut self.part_scenes,
                    document,
                    "Edit Simplify",
                    |snapshot, _| replace_simplify(snapshot, id, *definition),
                )
                .map_err(|cause| cause.to_string())?;
            }
            SimplifyCommit::Assembly => {}
        }
        Ok(())
    }
}

fn collect_body_summary(
    evaluated: &oblikovati_model::feature::part::PartFeatureEvaluation<
        oblikovati_martensite::NamedSolid,
        oblikovati_martensite::EvaluationFailure,
    >,
    history: &oblikovati_model::history::DocumentEditHistory,
    guid: oblikovati_model::identity::DocumentGuid,
) -> Result<GuiSimplifyBodySummary, String> {
    let mut bodies = Vec::new();
    for body in evaluated.ordered_bodies() {
        if body.is_surface() {
            continue;
        }
        let key = body.body_reference_key(history, guid)?.to_vec();
        let diag = body.bounding_diagonal(history, guid)?;
        bodies.push((key, diag));
    }
    Ok(GuiSimplifyBodySummary {
        bodies,
        assembly: None,
    })
}
