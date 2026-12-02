// SPDX-License-Identifier: GPL-2.0-only
//! Edit seeds, live red cut-volume preview, and commit for Part Modify Hole (#4093).
#[path = "owner_hole_pick.rs"]
mod pick;
#[path = "owner_hole_seed.rs"]
pub(in crate::owner) mod seed;

use oblikovati_automation::{
    PreparedHole, build_hole_definition, prepare_hole_definition, replace_hole,
};
use oblikovati_gui::{
    GuiHoleAction, GuiHoleEditSeed, GuiHolePick, GuiHolePreview, GuiHolePreviewState,
    GuiHoleRequest, GuiHoleTermination,
};
use oblikovati_model::{
    feature::{FeatureId, hole::HoleDefinition},
    history::DocumentSnapshot,
};
use std::collections::BTreeMap;

const CUT_PREVIEW_RED: [f32; 4] = [0.88, 0.20, 0.18, 1.0];

#[derive(Clone)]
enum HoleCommit {
    Create(Box<PreparedHole>),
    Edit(FeatureId, Box<HoleDefinition>),
}

enum HoleOutcome {
    Ready(HoleCommit),
    Incomplete,
    UnchangedCut(String),
}

pub(in crate::owner) struct HolePreview {
    request: GuiHoleRequest,
    result: Result<HoleOutcome, String>,
}

#[derive(Default)]
pub(in crate::owner) struct HoleOwnerState {
    pub(in crate::owner) active: bool,
    pub(in crate::owner) pick: Option<GuiHolePick>,
    pub(in crate::owner) preview: Option<HolePreview>,
}

pub(in crate::owner) fn edit_seeds(
    snapshot: &DocumentSnapshot,
) -> BTreeMap<FeatureId, GuiHoleEditSeed> {
    seed::edit_seeds(snapshot)
}

type TerminationPlaneFrame = ([f64; 3], [f64; 3]);

impl_desktop_owner! {
    pub(in crate::owner) fn gui_hole_preview(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiHolePreviewState> {
        let preview = self.create_features.hole.preview.as_ref()?;
        (preview.request.document == document && preview.request.generation == generation).then(
            || GuiHolePreviewState {
                request: preview.request.clone(),
                result: match &preview.result {
                    Ok(HoleOutcome::Ready(_)) => GuiHolePreview::Ready,
                    Ok(HoleOutcome::Incomplete) => GuiHolePreview::Incomplete,
                    Ok(HoleOutcome::UnchangedCut(cause)) => {
                        GuiHolePreview::UnchangedCut(cause.clone())
                    }
                    Err(cause) => GuiHolePreview::Failed(cause.clone()),
                },
            },
        )
    }

    pub(in crate::owner) fn gui_hole_pick(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiHolePick> {
        self.create_features
            .hole
            .pick
            .as_ref()
            .filter(|pick| pick.document == document && pick.generation == generation)
            .cloned()
    }

    pub(in crate::owner) fn hole_command(&mut self, action: GuiHoleAction) -> Result<bool, String> {
        match action {
            GuiHoleAction::Open | GuiHoleAction::OpenEdit(_) => {
                self.create_features.hole.active = true;
                Ok(false)
            }
            GuiHoleAction::Clear => {
                let had_state = self.create_features.hole.active
                    | self.create_features.hole.preview.take().is_some()
                    | self.create_features.hole.pick.take().is_some();
                self.create_features.hole.active = false;
                Ok(had_state | self.clear_extrusion_preview())
            }
            GuiHoleAction::Preview(request) => {
                let request = *request;
                self.require_hole_generation(&request)?;
                self.create_features.hole.active = true;
                let result = self.preview_hole(&request);
                self.create_features.hole.preview = Some(HolePreview { request, result });
                Ok(true)
            }
            GuiHoleAction::Commit(request) => {
                let request = *request;
                self.require_hole_generation(&request)?;
                let commit = self
                    .create_features
                    .hole
                    .preview
                    .as_ref()
                    .filter(|preview| preview.request == request)
                    .and_then(|preview| preview.result.as_ref().ok())
                    .and_then(|outcome| match outcome {
                        HoleOutcome::Ready(commit) => Some(commit),
                        HoleOutcome::Incomplete | HoleOutcome::UnchangedCut(_) => None,
                    })
                    .ok_or("hole: expected a current certified preview")?
                    .clone();
                self.commit_hole(request.document, commit)?;
                self.create_features.hole.preview = None;
                self.create_features.hole.pick = None;
                self.create_features.hole.active = false;
                self.model_face = None;
                self.face_appearance_picks.clear();
                self.clear_extrusion_preview();
                Ok(true)
            }
        }
    }

    fn require_hole_generation(&self, request: &GuiHoleRequest) -> Result<(), String> {
        self.require_document_generation(request.document, request.generation, "hole")
    }

    fn preview_hole(&mut self, request: &GuiHoleRequest) -> Result<HoleOutcome, String> {
        let Some(face) = request.face.clone() else {
            self.clear_extrusion_preview();
            return Ok(HoleOutcome::Incomplete);
        };
        if request.termination == GuiHoleTermination::ToSurface
            && request.termination_surface.is_none()
        {
            self.clear_extrusion_preview();
            return Ok(HoleOutcome::Incomplete);
        }
        let body = match request.body.clone() {
            Some(body) => body,
            None => self.resolve_hole_body_for_face(request.document, &face)?,
        };
        let inputs = seed::request_to_inputs(request, body.clone(), face.clone())?;
        let (definition, commit) = match request.feature {
            None => {
                let snapshot = self.workspace_snapshot(request.document)?;
                let prepared = prepare_hole_definition(snapshot, &inputs)
                    .map_err(|cause| cause.to_string())?;
                let def = prepared.definition().clone();
                (def, HoleCommit::Create(Box::new(prepared)))
            }
            Some(id) => {
                let snapshot = self.workspace_snapshot(request.document)?;
                let edited =
                    build_hole_definition(snapshot, &inputs).map_err(|cause| cause.to_string())?;
                (edited.clone(), HoleCommit::Edit(id, Box::new(edited)))
            }
        };
        let red_triangles = self
            .build_red_hole_tool_triangles(request.document, &body, &face, &definition)
            .unwrap_or_default();
        if request.preview_hidden {
            self.clear_extrusion_preview();
            return Ok(HoleOutcome::Ready(commit));
        }
        let eval_result = self.evaluate_hole_preview_scene(request, &commit);
        match self.apply_cut_preview_result(
            request.document,
            request.generation,
            request.direction_flipped,
            red_triangles,
            eval_result,
        )? {
            None => Ok(HoleOutcome::Ready(commit)),
            Some(cause) => Ok(HoleOutcome::UnchangedCut(cause)),
        }
    }

    fn evaluate_hole_preview_scene(
        &mut self,
        request: &GuiHoleRequest,
        commit: &HoleCommit,
    ) -> Result<oblikovati_viewport::ViewportScene, String> {
        match commit {
            HoleCommit::Create(prepared) => {
                let cloned = (**prepared).clone();
                self.preview_create_feature_scene(request.document, |candidate, ids| cloned.create(candidate, ids))
            }
            HoleCommit::Edit(id, definition) => {
                let id = *id;
                let edited = (**definition).clone();
                self.preview_edit_feature_scene(request.document, id, |candidate, _| replace_hole(candidate, id, edited.clone()))
            }
        }
    }

    fn build_red_hole_tool_triangles(
        &self,
        document: u64,
        body_key: &[u8],
        face_key: &[u8],
        definition: &HoleDefinition,
    ) -> Result<Vec<oblikovati_viewport::ViewportTriangle>, String> {
        self.hole_preview_triangles_for_definition(document, body_key, face_key, definition, CUT_PREVIEW_RED)
    }

    fn resolve_hole_body_for_face(&self, document: u64, face: &[u8]) -> Result<Vec<u8>, String> {
        self.resolve_face_body_key(document, face, "hole: expected a current solid face")
    }

    pub(in crate::owner) fn resolve_termination_work_plane(
        datums: &oblikovati_model::feature::work_geometry::WorkGeometryEvaluation,
        surface: Option<&oblikovati_model::feature::hole::HoleTerminationSurface>,
    ) -> Result<Option<TerminationPlaneFrame>, String> {
        let Some(oblikovati_model::feature::hole::HoleTerminationSurface::WorkPlane(plane_id)) =
            surface
        else {
            return Ok(None);
        };
        use oblikovati_model::feature::work_plane::WorkPlaneResolver;
        let frame = datums.plane(*plane_id).map_err(|cause| cause.to_string())?;
        Ok(Some((frame.recipe().origin, frame.normal())))
    }

    pub(in crate::owner) fn body_cut_preview_triangles(
        &self,
        document: u64,
        body_key: &[u8],
        color: [f32; 4],
        missing_err: &str,
        build: impl FnOnce(
            &oblikovati_model::feature::work_geometry::WorkGeometryEvaluation,
            &oblikovati_martensite::NamedSolid,
            &oblikovati_model::history::DocumentEditHistory,
            oblikovati_model::identity::DocumentGuid,
        ) -> Result<Vec<oblikovati_martensite::DisplayTriangle>, String>,
    ) -> Result<Vec<oblikovati_viewport::ViewportTriangle>, String> {
        let (session, guid) = self.workspace_session_and_guid(document)?;
        let evaluation = self.part_scenes.current(session)?;
        for body in evaluation.ordered_bodies() {
            let Ok(key) = body.body_reference_key(session.history(), guid) else {
                continue;
            };
            if key != body_key {
                continue;
            }
            let tris = build(
                &evaluation.datum_evaluation(),
                body,
                session.history(),
                guid,
            )?;
            return Ok(tris
                .into_iter()
                .map(|tri| oblikovati_viewport::ViewportTriangle {
                    positions: tri.positions.map(|p| p.map(|c| c as f32)),
                    normals: tri.normals.map(|ns| ns.map(|n| n.map(|c| c as f32))),
                    color,
                    face_index: None,
                })
                .collect());
        }
        Err(missing_err.into())
    }

    pub(in crate::owner) fn apply_cut_preview_result(
        &mut self,
        document: u64,
        generation: u64,
        direction_flipped: bool,
        red_triangles: Vec<oblikovati_viewport::ViewportTriangle>,
        eval_result: Result<oblikovati_viewport::ViewportScene, String>,
    ) -> Result<Option<String>, String> {
        match eval_result {
            Ok(mut scene) => {
                scene.triangles.extend(red_triangles);
                self.set_replacement_preview(document, generation, scene);
                Ok(None)
            }
            Err(cause) => {
                if !red_triangles.is_empty() {
                    let scene = oblikovati_viewport::ViewportScene {
                        background: [0.0, 0.0, 0.0],
                        triangles: red_triangles,
                    };
                    self.extrusion_preview = Some((
                        document,
                        generation,
                        scene,
                        crate::owner::owner_extrusion_preview::PreviewKind::Additive,
                    ));
                    self.part_scenes.invalidate_presentation();
                    if direction_flipped {
                        return Ok(Some(cause));
                    }
                } else {
                    self.clear_extrusion_preview();
                }
                Err(cause)
            }
        }
    }

    fn commit_hole(&mut self, document: u64, commit: HoleCommit) -> Result<(), String> {
        match commit {
            HoleCommit::Create(prepared) => {
                self.commit_part_feature_edit(document, "Hole", |snapshot, ids| prepared.create(snapshot, ids))?;
            }
            HoleCommit::Edit(id, definition) => {
                self.commit_part_feature_edit(document, "Edit Hole", |snapshot, _| replace_hole(snapshot, id, *definition))?;
            }
        }
        Ok(())
    }
}
