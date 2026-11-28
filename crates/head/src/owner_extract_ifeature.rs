// SPDX-License-Identifier: GPL-2.0-only
//! Feature selection, parameter inspection, and `.oif` saving for Part Author Extract iFeature (#3918).
use super::*;
use oblikovati_automation::{
    ExtractedFeatureNode, ExtractedPositionGeometry, ExtractedSizeParameter, IFeaturePackage,
    IFeatureType, inspect_extractable_feature, write_ifeature_file,
};
use oblikovati_gui::{
    GuiExtractFeatureNode, GuiExtractFeatureParameter, GuiExtractIFeatureAction,
    GuiExtractIFeatureMode, GuiExtractIFeaturePick, GuiExtractIFeatureSaveRequest,
    GuiExtractIFeatureState, GuiExtractPositionGeometry,
};
use oblikovati_model::feature::FeatureId;
use std::path::Path;

#[derive(Default)]
pub(in crate::owner) struct ExtractIFeatureOwnerState {
    pub(in crate::owner) active: bool,
    pick_seq: u64,
    pub(in crate::owner) pick: Option<GuiExtractIFeaturePick>,
    pub(in crate::owner) state: Option<GuiExtractIFeatureState>,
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
    pub(in crate::owner) fn gui_extract_ifeature_state(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiExtractIFeatureState> {
        self.create_features
            .extract_ifeature
            .state
            .as_ref()
            .filter(|state| state.document == document && state.generation == generation)
            .cloned()
    }

    pub(in crate::owner) fn gui_extract_ifeature_pick(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiExtractIFeaturePick> {
        self.create_features
            .extract_ifeature
            .pick
            .as_ref()
            .filter(|pick| pick.document == document && pick.generation == generation)
            .cloned()
    }

    pub(in crate::owner) fn extract_ifeature_command(
        &mut self,
        action: GuiExtractIFeatureAction,
    ) -> Result<bool, String> {
        match action {
            GuiExtractIFeatureAction::Open => {
                let state = &mut self.create_features.extract_ifeature;
                state.active = true;
                state.pick = None;
                state.state = None;
                Ok(false)
            }
            GuiExtractIFeatureAction::Clear => {
                let state = &mut self.create_features.extract_ifeature;
                let had = state.active | state.pick.take().is_some() | state.state.take().is_some();
                state.active = false;
                Ok(had)
            }
            GuiExtractIFeatureAction::SyncState(snapshot) => {
                self.create_features.extract_ifeature.state = Some(*snapshot);
                Ok(false)
            }
            GuiExtractIFeatureAction::Save(request) => self.save_extracted_ifeature(&request),
        }
    }

    pub(in crate::owner) fn handle_extract_ifeature_browser_feature(
        &mut self,
        document: u64,
        feature: FeatureId,
    ) -> Result<Option<bool>, String> {
        if !self.create_features.extract_ifeature.active {
            return Ok(None);
        }
        self.push_extract_ifeature_pick(document, feature)?;
        let _ = self
            .files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .set_browser_feature_selection(feature);
        Ok(Some(true))
    }

    pub(in crate::owner) fn pick_extract_ifeature_geometry(
        &mut self,
        document: u64,
        ray: [[f64; 3]; 2],
        tolerance: Option<f64>,
    ) -> Result<Option<bool>, String> {
        if !self.create_features.extract_ifeature.active {
            return Ok(None);
        }
        let allowed = oblikovati_session::selection::SelectionFilter::only([
            oblikovati_session::selection::SelectionKind::Face,
        ]);
        let candidates = self
            .part_scenes
            .part_candidates(&self.files, document, ray, &allowed)?;
        let Ok(Some(picked)) =
            candidates.resolve_hit(&allowed, &self.ambient_selection, tolerance.unwrap_or(0.0))
        else {
            return Ok(None);
        };
        let crate::part_scene::pick_candidates::PickTarget::Face(_, key) = picked.target else {
            return Ok(None);
        };
        let feature = self.resolve_extract_face_feature(document, &key)?;
        self.push_extract_ifeature_pick(document, feature)?;
        Ok(Some(true))
    }

    fn push_extract_ifeature_pick(
        &mut self,
        document: u64,
        feature: FeatureId,
    ) -> Result<(), String> {
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let generation = session.generation();
        let node = inspect_extractable_feature(session.snapshot(), feature)?;
        let state = &mut self.create_features.extract_ifeature;
        state.pick_seq = state.pick_seq.saturating_add(1);
        state.pick = Some(GuiExtractIFeaturePick {
            document,
            generation,
            sequence: state.pick_seq,
            node: gui_node_from_extracted(node),
        });
        Ok(())
    }

    fn resolve_extract_face_feature(
        &self,
        document: u64,
        face: &[u8],
    ) -> Result<FeatureId, String> {
        let workspace = self.files.workspace();
        let session = workspace
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let guid = workspace
            .identity(document)
            .map_err(|cause| cause.to_string())?
            .internal_name;
        let evaluation = self.part_scenes.current(session)?;
        for (feature, body) in evaluation.ordered_body_outputs() {
            let Ok(keys) = body.face_reference_keys(session.history(), guid) else {
                continue;
            };
            if keys.iter().any(|k| k.as_slice() == face) {
                return Ok(feature);
            }
        }
        Err("extract iFeature: expected a current body face".into())
    }

    fn save_extracted_ifeature(
        &mut self,
        request: &GuiExtractIFeatureSaveRequest,
    ) -> Result<bool, String> {
        self.require_browser_document(request.document)?;
        let package = IFeaturePackage {
            version: 1,
            ifeature_type: match request.mode {
                GuiExtractIFeatureMode::Standard => IFeatureType::Standard,
                GuiExtractIFeatureMode::SheetMetalPunch => IFeatureType::SheetMetalPunch,
            },
            selected_features: request.selected_features.clone(),
            size_parameters: request
                .size_parameters
                .iter()
                .map(|row| ExtractedSizeParameter {
                    name: row.name.clone(),
                    value: row.value.clone(),
                    limit: row.limit.clone(),
                    prompt: row.prompt.clone(),
                })
                .collect(),
            position_geometry: request
                .position_geometry
                .iter()
                .map(|row| ExtractedPositionGeometry {
                    name: row.name.clone(),
                    prompt: row.prompt.clone(),
                })
                .collect(),
            punch_id: (!request.punch_id.trim().is_empty()).then(|| request.punch_id.clone()),
            custom_depth: (!request.custom_depth.trim().is_empty())
                .then(|| request.custom_depth.clone()),
            simplified_representation: (!request.simplified_representation.trim().is_empty())
                .then(|| request.simplified_representation.clone()),
        };
        write_ifeature_file(Path::new(&request.path), &package)?;
        let state = &mut self.create_features.extract_ifeature;
        state.active = false;
        state.pick = None;
        state.state = None;
        Ok(true)
    }
}

fn gui_node_from_extracted(node: ExtractedFeatureNode) -> GuiExtractFeatureNode {
    GuiExtractFeatureNode {
        feature_id: node.feature_id,
        name: node.name,
        kind: node.kind,
        parameters: node
            .parameters
            .into_iter()
            .map(|param| GuiExtractFeatureParameter {
                parameter_id: param.parameter_id,
                name: param.name,
                expression: param.expression,
                value_display: param.value_display,
                default_prompt: param.default_prompt,
            })
            .collect(),
        position_geometry: node
            .position_geometry
            .into_iter()
            .map(|geom| GuiExtractPositionGeometry {
                name: geom.name,
                prompt: geom.prompt,
            })
            .collect(),
        punch_eligible: node.punch_eligibility.is_eligible(),
        punch_reason: node.punch_eligibility.rejection_reason().map(str::to_owned),
    }
}
