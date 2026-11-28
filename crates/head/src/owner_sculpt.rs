// SPDX-License-Identifier: GPL-2.0-only
//! Edit seeds, red section-curve preview, solid highlight, and commit for Sculpt (#3918).
#[path = "owner_sculpt_pick.rs"]
mod pick;

use super::*;
use oblikovati_automation::{
    PartUpdateAccess, PreparedSculpt, SculptFeatureInputs, build_sculpt_definition,
    prepare_sculpt_definition, replace_sculpt,
};
use oblikovati_gui::{
    GuiSculptAction, GuiSculptEditSeed, GuiSculptPick, GuiSculptPickMode, GuiSculptPreview,
    GuiSculptPreviewState, GuiSculptRequest,
};
use oblikovati_martensite::{BodyPresentationSource, NamedSolid, preview_sculpt_curves};
use oblikovati_model::{
    feature::{FeatureId, part::PartFeatureDefinition, sculpt::SculptDefinition},
    history::DocumentSnapshot,
};
use oblikovati_viewport::{ViewportScene, ViewportTriangle};
use std::collections::BTreeMap;

/// Vivid red color rendered along Sculpt intersection preview curves.
pub(crate) const SCULPT_PREVIEW_CURVE_COLOR: [f32; 4] = [0.95, 0.12, 0.12, 1.0];
/// Highlight tint rendered on the selected target solid when Solid is active.
pub(crate) const SCULPT_SOLID_HIGHLIGHT_COLOR: [f32; 4] = [0.22, 0.56, 0.96, 0.45];

#[derive(Clone)]
enum SculptCommit {
    Create(Box<PreparedSculpt>),
    Edit(FeatureId, Box<SculptDefinition>),
}

enum SculptOutcome {
    Ready {
        commit: SculptCommit,
        curve_count: usize,
        solid_highlighted: bool,
    },
    Incomplete {
        curve_count: usize,
        solid_highlighted: bool,
    },
}

pub(in crate::owner) struct SculptPreview {
    request: GuiSculptRequest,
    result: Result<SculptOutcome, String>,
}

#[derive(Default)]
pub(in crate::owner) struct SculptOwnerState {
    pub(in crate::owner) active: bool,
    pub(in crate::owner) editing: Option<FeatureId>,
    pub(in crate::owner) pick_mode: GuiSculptPickMode,
    pub(in crate::owner) pick_seq: u64,
    pub(in crate::owner) pick: Option<GuiSculptPick>,
    pub(in crate::owner) preview: Option<SculptPreview>,
}

pub(in crate::owner) fn edit_seeds(
    snapshot: &DocumentSnapshot,
) -> BTreeMap<FeatureId, GuiSculptEditSeed> {
    snapshot
        .work_geometry
        .features()
        .iter()
        .filter_map(|feature| {
            let PartFeatureDefinition::Sculpt(definition) = feature.definition() else {
                return None;
            };
            let recipe = definition.recipe();
            let surface_names = definition
                .surface_sources()
                .iter()
                .map(|id| {
                    snapshot
                        .work_geometry
                        .get(*id)
                        .map_or_else(|_| format!("Surface{}", id.0), |f| f.name().to_string())
                })
                .collect();
            let target_solid_name = definition.target_solid_source().map(|id| {
                snapshot
                    .work_geometry
                    .get(id)
                    .map_or_else(|_| format!("Solid{}", id.0), |f| f.name().to_string())
            });
            Some((
                feature.id(),
                GuiSculptEditSeed {
                    operation: recipe.operation,
                    surfaces: recipe.surfaces,
                    surface_names,
                    target_solid: recipe.target_solid,
                    target_solid_name,
                },
            ))
        })
        .collect()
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
    pub(in crate::owner) fn gui_sculpt_preview(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiSculptPreviewState> {
        let preview = self.create_features.sculpt.preview.as_ref()?;
        (preview.request.document == document && preview.request.generation == generation).then(
            || {
                let (result, curve_count, solid_highlighted) = match &preview.result {
                    Ok(SculptOutcome::Ready {
                        curve_count,
                        solid_highlighted,
                        ..
                    }) => (GuiSculptPreview::Ready, *curve_count, *solid_highlighted),
                    Ok(SculptOutcome::Incomplete {
                        curve_count,
                        solid_highlighted,
                    }) => (
                        GuiSculptPreview::Incomplete,
                        *curve_count,
                        *solid_highlighted,
                    ),
                    Err(cause) => (GuiSculptPreview::Failed(cause.clone()), 0, false),
                };
                GuiSculptPreviewState {
                    request: preview.request.clone(),
                    result,
                    curve_count,
                    solid_highlighted,
                }
            },
        )
    }

    pub(in crate::owner) fn gui_sculpt_pick(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiSculptPick> {
        self.create_features
            .sculpt
            .pick
            .as_ref()
            .filter(|pick| pick.document == document && pick.generation == generation)
            .cloned()
    }

    pub(in crate::owner) fn sculpt_command(
        &mut self,
        action: GuiSculptAction,
    ) -> Result<bool, String> {
        match action {
            GuiSculptAction::Open => {
                let state = &mut self.create_features.sculpt;
                state.active = true;
                state.editing = None;
                state.pick_mode = GuiSculptPickMode::Surfaces;
                Ok(false)
            }
            GuiSculptAction::OpenEdit(id) => {
                let state = &mut self.create_features.sculpt;
                state.active = true;
                state.editing = Some(id);
                state.pick_mode = GuiSculptPickMode::Surfaces;
                Ok(false)
            }
            GuiSculptAction::SetPickMode(mode) => {
                self.create_features.sculpt.pick_mode = mode;
                Ok(false)
            }
            GuiSculptAction::Clear => {
                let state = &mut self.create_features.sculpt;
                let had_state =
                    state.active | state.preview.take().is_some() | state.pick.take().is_some();
                state.active = false;
                state.editing = None;
                Ok(had_state | self.clear_extrusion_preview())
            }
            GuiSculptAction::Preview(request) => {
                let request = *request;
                self.require_sculpt_generation(&request)?;
                let state = &mut self.create_features.sculpt;
                state.active = true;
                state.editing = request.editing;
                let result = self.preview_sculpt(&request);
                self.create_features.sculpt.preview = Some(SculptPreview { request, result });
                Ok(true)
            }
            GuiSculptAction::Commit(request) => {
                let request = *request;
                self.require_sculpt_generation(&request)?;
                let commit = self
                    .create_features
                    .sculpt
                    .preview
                    .as_ref()
                    .filter(|preview| preview.request == request)
                    .and_then(|preview| preview.result.as_ref().ok())
                    .and_then(|outcome| match outcome {
                        SculptOutcome::Ready { commit, .. } => Some(commit),
                        SculptOutcome::Incomplete { .. } => None,
                    })
                    .ok_or("sculpt: expected a current certified preview")?
                    .clone();
                self.commit_sculpt(request.document, commit)?;
                let state = &mut self.create_features.sculpt;
                state.preview = None;
                state.pick = None;
                state.active = false;
                state.editing = None;
                self.clear_extrusion_preview();
                Ok(true)
            }
        }
    }

    fn require_sculpt_generation(&self, request: &GuiSculptRequest) -> Result<(), String> {
        self.require_browser_document(request.document)?;
        let session = self
            .files
            .workspace()
            .session(request.document)
            .map_err(|cause| cause.to_string())?;
        if session.generation() != request.generation {
            return Err("sculpt: expected the current document generation".into());
        }
        Ok(())
    }

    fn preview_sculpt(&mut self, request: &GuiSculptRequest) -> Result<SculptOutcome, String> {
        if request.surfaces.is_empty() {
            self.clear_extrusion_preview();
            return Ok(SculptOutcome::Incomplete {
                curve_count: 0,
                solid_highlighted: false,
            });
        }
        let solid_needed = request.operation.requires_solid();
        if solid_needed && request.target_solid.is_none() {
            self.clear_extrusion_preview();
            return Ok(SculptOutcome::Incomplete {
                curve_count: 0,
                solid_highlighted: false,
            });
        }
        let (scene, curve_count, solid_highlighted) = self.build_sculpt_preview_scene(request)?;
        let inputs = SculptFeatureInputs {
            operation: request.operation,
            surfaces: request.surfaces.clone(),
            target_solid: if solid_needed {
                request.target_solid.clone()
            } else {
                None
            },
        };
        let commit = match request.editing {
            None => {
                let snapshot = self
                    .files
                    .workspace()
                    .session(request.document)
                    .map_err(|cause| cause.to_string())?
                    .snapshot();
                let prepared = prepare_sculpt_definition(snapshot, &inputs)
                    .map_err(|cause| cause.to_string())?;
                SculptCommit::Create(Box::new(prepared))
            }
            Some(id) => {
                let edited = build_sculpt_definition(&inputs).map_err(|cause| cause.to_string())?;
                SculptCommit::Edit(id, Box::new(edited))
            }
        };
        if let Err(err) = self.validate_sculpt_candidate(request.document, &commit) {
            self.set_preview_scene(request.document, request.generation, scene);
            return Err(err);
        }
        self.set_preview_scene(request.document, request.generation, scene);
        Ok(SculptOutcome::Ready {
            commit,
            curve_count,
            solid_highlighted,
        })
    }

    fn validate_sculpt_candidate(
        &self,
        document: u64,
        commit: &SculptCommit,
    ) -> Result<(), String> {
        let workspace = self.files.workspace();
        let session = workspace
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let policy =
            <crate::part_scene::DesktopPartScenes as PartUpdateAccess<O, W, F>>::resolution_policy(
                &self.part_scenes,
            );
        let (candidate, feature_id) = match commit {
            SculptCommit::Create(prepared) => {
                let cloned = (**prepared).clone();
                session
                    .preview_projected(
                        |candidate, ids| cloned.create(candidate, ids),
                        |candidate, id| Ok((candidate.clone(), id)),
                    )
                    .map_err(|cause| cause.to_string())?
            }
            SculptCommit::Edit(id, definition) => {
                let id = *id;
                let edited = (**definition).clone();
                session
                    .preview_projected(
                        |candidate, _| replace_sculpt(candidate, id, edited.clone()),
                        |candidate, ()| Ok((candidate.clone(), id)),
                    )
                    .map_err(|cause| cause.to_string())?
            }
        };
        let preview = workspace
            .preview_owned_part(document, policy, &candidate)
            .map_err(|cause| cause.to_string())?;
        if let Some(record) = preview
            .evaluation
            .health()
            .iter()
            .find(|r| r.feature == feature_id)
            && !matches!(
                record.status,
                oblikovati_model::feature::FeatureEvaluationStatus::Healthy
            )
        {
            return Err(format!("sculpt preview failed: {:?}", record.status));
        }
        Ok(())
    }

    fn build_sculpt_preview_scene(
        &self,
        request: &GuiSculptRequest,
    ) -> Result<(ViewportScene, usize, bool), String> {
        let workspace = self.files.workspace();
        let session = workspace
            .session(request.document)
            .map_err(|cause| cause.to_string())?;
        let guid = workspace
            .identity(request.document)
            .map_err(|cause| cause.to_string())?
            .internal_name;
        let owned_eval;
        let eval = if let Some(edit_id) = request.editing {
            let mut candidate = session.snapshot().clone();
            candidate
                .work_geometry
                .set_suppressed(edit_id, true)
                .map_err(|cause| cause.to_string())?;
            let policy = <crate::part_scene::DesktopPartScenes as PartUpdateAccess<O, W, F>>::resolution_policy(&self.part_scenes);
            owned_eval = workspace
                .preview_owned_part(request.document, policy, &candidate)
                .map_err(|cause| cause.to_string())?;
            &owned_eval.evaluation
        } else {
            self.part_scenes.current(session)?
        };
        let mut surfaces: Vec<&NamedSolid> = Vec::with_capacity(request.surfaces.len());
        for sel in &request.surfaces {
            let (_, body) = pick::find_body_by_key(eval, session.history(), guid, &sel.body)?;
            surfaces.push(body);
        }
        let target_body = match (&request.target_solid, request.operation.requires_solid()) {
            (Some(key), true) => {
                Some(pick::find_body_by_key(eval, session.history(), guid, key)?.1)
            }
            _ => None,
        };
        let report = preview_sculpt_curves(target_body, &surfaces, session.history(), guid)?;
        let mut scene = ViewportScene::from_colored_triangles([0.16, 0.18, 0.21], &[])
            .map_err(|cause| cause.to_string())?;
        let mut solid_highlighted = false;
        if let Some(solid) = target_body {
            solid_highlighted = true;
            if let Ok(face_meshes) =
                solid.body_face_display_triangles(crate::part_scene::DISPLAY_MESH)
            {
                for tri in face_meshes.into_iter().flatten() {
                    scene.triangles.push(ViewportTriangle {
                        positions: tri.positions.map(|p| p.map(|c| c as f32)),
                        normals: tri.normals.map(|ns| ns.map(|n| n.map(|c| c as f32))),
                        color: SCULPT_SOLID_HIGHLIGHT_COLOR,
                        face_index: None,
                    });
                }
            }
        }
        let curve_count = if request.preview_enabled {
            for poly in &report.section_polylines {
                pick::append_curve_ribbon(
                    &mut scene.triangles,
                    poly,
                    0.12,
                    SCULPT_PREVIEW_CURVE_COLOR,
                );
            }
            report.curve_count
        } else {
            0
        };
        Ok((scene, curve_count, solid_highlighted))
    }

    fn set_preview_scene(&mut self, document: u64, generation: u64, scene: ViewportScene) {
        self.extrusion_preview = Some((
            document,
            generation,
            scene,
            super::super::owner_extrusion_preview::PreviewKind::Additive,
        ));
        self.part_scenes.invalidate_presentation();
    }

    fn commit_sculpt(&mut self, document: u64, commit: SculptCommit) -> Result<(), String> {
        match commit {
            SculptCommit::Create(prepared) => {
                oblikovati_automation::edit_part_with_checkpoints(
                    &mut self.files,
                    &mut self.part_scenes,
                    document,
                    "Sculpt",
                    |snapshot, ids| prepared.create(snapshot, ids),
                )
                .map_err(|cause| cause.to_string())?;
            }
            SculptCommit::Edit(id, definition) => {
                oblikovati_automation::edit_part_with_checkpoints(
                    &mut self.files,
                    &mut self.part_scenes,
                    document,
                    "Edit Sculpt",
                    |snapshot, _| replace_sculpt(snapshot, id, *definition),
                )
                .map_err(|cause| cause.to_string())?;
            }
        }
        Ok(())
    }
}
