// SPDX-License-Identifier: GPL-2.0-only
//! Face picking, tangent expansion, live preview, and commit for Shell v2 (#4106).
#[path = "owner_shell_v2_seed.rs"]
mod seed;

use oblikovati_automation::{
    PreparedShell, build_shell_v2_definition, prepare_shell_v2, replace_shell,
};
use oblikovati_gui::{
    GuiShellPickMode, GuiShellV2Action, GuiShellV2EditSeed, GuiShellV2Pick, GuiShellV2Preview,
    GuiShellV2PreviewState, GuiShellV2Request,
};
use oblikovati_model::{
    feature::{FeatureId, shell::ShellDefinition},
    history::DocumentSnapshot,
};
use std::collections::BTreeMap;

#[derive(Clone)]
enum ShellV2Commit {
    Create(Box<PreparedShell>),
    Edit(FeatureId, Box<ShellDefinition>),
}

enum ShellV2Outcome {
    Ready(ShellV2Commit),
    Incomplete,
}

pub(in crate::owner) struct ShellV2Preview {
    request: GuiShellV2Request,
    result: Result<ShellV2Outcome, String>,
}

#[derive(Default)]
pub(in crate::owner) struct ShellV2OwnerState {
    pub(in crate::owner) pick_mode: GuiShellPickMode,
    pub(in crate::owner) pick_seq: u64,
    pub(in crate::owner) pick: Option<GuiShellV2Pick>,
    pub(in crate::owner) preview: Option<ShellV2Preview>,
}

pub(in crate::owner) fn edit_seeds(
    snapshot: &DocumentSnapshot,
    generation: u64,
) -> BTreeMap<FeatureId, GuiShellV2EditSeed> {
    seed::edit_seeds(snapshot, generation)
}

impl_desktop_owner! {
    pub(in crate::owner) fn gui_shell_v2_preview(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiShellV2PreviewState> {
        let preview = self.create_features.shell_v2.preview.as_ref()?;
        (preview.request.document == document && preview.request.generation == generation).then(
            || GuiShellV2PreviewState {
                request: preview.request.clone(),
                result: match &preview.result {
                    Ok(ShellV2Outcome::Ready(_)) => GuiShellV2Preview::Ready,
                    Ok(ShellV2Outcome::Incomplete) => GuiShellV2Preview::Incomplete,
                    Err(cause) => GuiShellV2Preview::Failed(cause.clone()),
                },
            },
        )
    }

    pub(in crate::owner) fn gui_shell_v2_pick(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiShellV2Pick> {
        self.create_features
            .shell_v2
            .pick
            .as_ref()
            .filter(|pick| pick.document == document && pick.generation == generation)
            .cloned()
    }

    pub(in crate::owner) fn shell_v2_command(
        &mut self,
        action: GuiShellV2Action,
    ) -> Result<bool, String> {
        match action {
            GuiShellV2Action::SetPickMode(mode) => {
                self.create_features.shell_v2.pick_mode = mode;
                Ok(true)
            }
            GuiShellV2Action::ClearPreview => {
                let had = self.create_features.shell_v2.preview.take().is_some();
                Ok(had | self.clear_extrusion_preview())
            }
            GuiShellV2Action::Clear => {
                let had = self.create_features.shell_v2.pick_mode != GuiShellPickMode::None
                    || self.create_features.shell_v2.preview.take().is_some()
                    || self.create_features.shell_v2.pick.take().is_some();
                self.create_features.shell_v2.pick_mode = GuiShellPickMode::None;
                Ok(had | self.clear_extrusion_preview())
            }
            GuiShellV2Action::Preview(request) => {
                let request = *request;
                self.require_shell_v2_generation(&request)?;
                let result = self.preview_shell_v2(&request);
                self.create_features.shell_v2.preview = Some(ShellV2Preview { request, result });
                Ok(true)
            }
            GuiShellV2Action::Commit(request) => {
                let request = *request;
                self.finish_shell_v2(request)
            }
        }
    }

    fn finish_shell_v2(&mut self, request: GuiShellV2Request) -> Result<bool, String> {
        self.require_shell_v2_generation(&request)?;
        let commit = self
            .create_features
            .shell_v2
            .preview
            .as_ref()
            .filter(|preview| preview.request == request)
            .and_then(|preview| preview.result.as_ref().ok())
            .and_then(|outcome| match outcome {
                ShellV2Outcome::Ready(commit) => Some(commit),
                ShellV2Outcome::Incomplete => None,
            })
            .ok_or("shell: expected a current certified preview")?
            .clone();
        self.commit_shell_v2(request.document, commit)?;
        self.create_features.shell_v2.preview = None;
        self.create_features.shell_v2.pick = None;
        self.create_features.shell_v2.pick_mode = GuiShellPickMode::None;
        self.model_face = None;
        self.face_appearance_picks.clear();
        self.clear_extrusion_preview();
        Ok(true)
    }

    pub(in crate::owner) fn pick_shell_v2_geometry(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<Option<bool>, String> {
        let mode = self.create_features.shell_v2.pick_mode;
        if mode == GuiShellPickMode::None {
            return Ok(None);
        }
        let Some(picked) = self.pick_part_hit(document, ray, tolerance, [
            oblikovati_session::selection::SelectionKind::Face,
        ])? else {
            return Ok(None);
        };
        let crate::part_scene::pick_candidates::PickTarget::Face(feature, face_key) = picked.target
        else {
            return Ok(None);
        };
        let workspace = self.files.workspace();
        let session = workspace
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let generation = session.generation();
        let guid = workspace
            .identity(document)
            .map_err(|cause| cause.to_string())?
            .internal_name;
        let editing_feature = self
            .create_features
            .shell_v2
            .preview
            .as_ref()
            .and_then(|p| p.request.feature);
        let resolved_face = unwrap_edited_shell_face(&face_key, editing_feature);
        let (body_key, faces) = self
            .part_scenes
            .current(session)?
            .inspect_body_reference(feature, &face_key, |body| {
                body.face_topology(session.history(), guid, &face_key)?;
                let body_key = body.body_reference_key(session.history(), guid)?.to_vec();
                let faces = match mode {
                    GuiShellPickMode::Remove => body
                        .shell_tangent_face_chain(session.history(), guid, &resolved_face)
                        .unwrap_or_else(|_| vec![resolved_face.clone()]),
                    GuiShellPickMode::Override(_) => vec![resolved_face.clone()],
                    GuiShellPickMode::None => Vec::new(),
                };
                Ok((body_key, faces))
            })?;
        self.create_features.shell_v2.pick_seq += 1;
        self.create_features.shell_v2.pick = Some(GuiShellV2Pick {
            document,
            generation,
            sequence: self.create_features.shell_v2.pick_seq,
            mode,
            body: body_key,
            faces,
        });
        if matches!(mode, GuiShellPickMode::Override(_)) {
            self.create_features.shell_v2.pick_mode = GuiShellPickMode::None;
        }
        Ok(Some(true))
    }

    fn require_shell_v2_generation(&self, request: &GuiShellV2Request) -> Result<(), String> {
        self.require_document_generation(request.document, request.generation, "shell")
    }

    fn resolve_body_for_shell_face(
        &self,
        document: u64,
        face_key: &[u8],
    ) -> Result<Vec<u8>, String> {
        let (session, guid) = self.workspace_session_and_guid(document)?;
        let evaluation = self.part_scenes.current(session)?;
        for body in evaluation.ordered_bodies().filter(|b| !b.is_surface()) {
            let faces = body.face_reference_keys(session.history(), guid)?;
            if faces
                .iter()
                .any(|candidate| candidate.as_slice() == face_key)
            {
                return Ok(body.body_reference_key(session.history(), guid)?.to_vec());
            }
        }
        Err("shell face: expected a face on a current solid body".into())
    }

    fn preview_shell_v2(&mut self, request: &GuiShellV2Request) -> Result<ShellV2Outcome, String> {
        if request.openings.is_empty() {
            self.clear_extrusion_preview();
            return Ok(ShellV2Outcome::Incomplete);
        }
        let body = match request.body.clone() {
            Some(body) if !body.is_empty() => body,
            _ => self.resolve_body_for_shell_face(request.document, &request.openings[0])?,
        };
        let inputs = seed::request_to_inputs(request, body);
        let commit = match request.feature {
            None => {
                let snapshot = self.workspace_snapshot(request.document)?;
                let prepared =
                    prepare_shell_v2(snapshot, &inputs).map_err(|cause| cause.to_string())?;
                ShellV2Commit::Create(Box::new(prepared))
            }
            Some(id) => {
                let snapshot = self.workspace_snapshot(request.document)?;
                let edited = build_shell_v2_definition(snapshot, &inputs)
                    .map_err(|cause| cause.to_string())?;
                ShellV2Commit::Edit(id, Box::new(edited))
            }
        };
        match self.evaluate_shell_v2_preview_scene(request, &commit) {
            Ok(scene) => {
                self.set_replacement_preview(request.document, request.generation, scene);
                Ok(ShellV2Outcome::Ready(commit))
            }
            Err(cause) => {
                self.clear_extrusion_preview();
                Err(cause)
            }
        }
    }

    fn evaluate_shell_v2_preview_scene(
        &mut self,
        request: &GuiShellV2Request,
        commit: &ShellV2Commit,
    ) -> Result<oblikovati_viewport::ViewportScene, String> {
        match commit {
            ShellV2Commit::Create(prepared) => {
                let cloned = (**prepared).clone();
                self.preview_create_feature_scene(request.document, |candidate, ids| cloned.create(candidate, ids))
            }
            ShellV2Commit::Edit(id, definition) => {
                let id = *id;
                let edited = (**definition).clone();
                self.preview_edit_feature_scene(request.document, id, |candidate, _| replace_shell(candidate, id, edited.clone()))
            }
        }
    }

    fn commit_shell_v2(&mut self, document: u64, commit: ShellV2Commit) -> Result<(), String> {
        match commit {
            ShellV2Commit::Create(prepared) => {
                self.commit_part_feature_edit(document, "Shell", |snapshot, ids| prepared.create(snapshot, ids))?;
            }
            ShellV2Commit::Edit(id, definition) => {
                self.commit_part_feature_edit(document, "Edit Shell", |snapshot, _| replace_shell(snapshot, id, *definition))?;
            }
        }
        Ok(())
    }
}

fn unwrap_edited_shell_face(face_key: &[u8], editing_feature: Option<FeatureId>) -> Vec<u8> {
    let Some(feature) = editing_feature else {
        return face_key.to_vec();
    };
    let Ok(derived) = oblikovati_model::identity::DerivedReferenceName::decode(face_key) else {
        return face_key.to_vec();
    };
    if derived.feature() != feature.0 {
        return face_key.to_vec();
    }
    for parent in derived.parents() {
        if let Ok(env) = oblikovati_model::identity::ReferenceEnvelope::decode(parent)
            && env.kind == 1
        {
            return parent.clone();
        }
    }
    face_key.to_vec()
}
