// SPDX-License-Identifier: GPL-2.0-only
//! Edit seed hydration, auto point-sketch detection, and request conversion for Sketch Driven Pattern (#3918).
use crate::runtime::gui_dto_bridge::{FromGui, ToGui};
use oblikovati_automation::SketchDrivenPatternInputs;
use oblikovati_gui::{
    GuiSketchDrivenPatternAutoPoints, GuiSketchDrivenPatternEditSeed,
    GuiSketchDrivenPatternOrientation, GuiSketchDrivenPatternRequest,
};
use oblikovati_martensite::{EvaluationFailure, NamedSolid};
use oblikovati_model::{
    feature::{
        FeatureId,
        part::{PartFeatureDefinition, PartFeatureEvaluation},
    },
    history::{DocumentEditHistory, DocumentSnapshot},
    identity::DocumentGuid,
    sketch::SketchEntityId,
};
use std::collections::BTreeMap;

pub(super) fn auto_point_sketch(
    snapshot: &DocumentSnapshot,
) -> Option<GuiSketchDrivenPatternAutoPoints> {
    // Prefer the most recent completed sketch that contains only standalone point entities.
    for entry in snapshot.sketches.sketches().iter().rev() {
        let g = entry.geometry();
        if !g.points().is_empty()
            && g.lines().is_empty()
            && g.circles().is_empty()
            && g.arcs().is_empty()
            && g.ellipses().is_empty()
            && g.splines().is_empty()
            && g.offset_splines().is_empty()
            && g.texts().is_empty()
        {
            let points: Vec<SketchEntityId> = g.points().iter().map(|p| p.id).collect();
            return Some(GuiSketchDrivenPatternAutoPoints {
                sketch: entry.id(),
                points,
            });
        }
    }
    None
}

pub(super) fn edit_seeds(
    snapshot: &DocumentSnapshot,
    evaluation: Option<&PartFeatureEvaluation<NamedSolid, EvaluationFailure>>,
    history: &DocumentEditHistory,
    guid: DocumentGuid,
) -> BTreeMap<FeatureId, GuiSketchDrivenPatternEditSeed> {
    let mut seeds = BTreeMap::new();
    for feature in snapshot.work_geometry.features() {
        let PartFeatureDefinition::SketchDrivenPattern(def) = feature.definition() else {
            continue;
        };
        let recipe = def.recipe();
        let reference_face_label = recipe.reference_face.as_ref().map(|_| "1 Face".to_string());
        let base_point_label = recipe.base_point.as_ref().map(|_| "1 Point".to_string());
        let target_body_label = recipe
            .target_body
            .as_deref()
            .map(|key| body_label(snapshot, evaluation, history, guid, key));
        seeds.insert(
            feature.id(),
            GuiSketchDrivenPatternEditSeed {
                sources: recipe.sources.clone(),
                point_sketch: recipe.point_sketch,
                points: recipe.points.clone(),
                orientation: recipe.orientation.to_gui(),
                reference_face: recipe.reference_face.clone(),
                reference_face_label,
                base_point: recipe.base_point.clone().to_gui(),
                base_point_label,
                target_body: recipe.target_body.clone(),
                target_body_label,
                compute_method: recipe.compute_method.to_gui(),
            },
        );
    }
    seeds
}

pub(super) fn request_to_inputs(
    request: &GuiSketchDrivenPatternRequest,
) -> Option<SketchDrivenPatternInputs> {
    let point_sketch = request.point_sketch?;
    if request.sources.is_empty() || request.points.is_empty() {
        return None;
    }
    if request.orientation == GuiSketchDrivenPatternOrientation::ReferenceFace
        && request.reference_face.is_none()
    {
        return None;
    }
    Some(SketchDrivenPatternInputs {
        sources: request.sources.clone(),
        point_sketch,
        points: request.points.clone(),
        orientation: request.orientation.from_gui(),
        reference_face: request.reference_face.clone(),
        base_point: request.base_point.clone().from_gui(),
        target_body: request.target_body.clone(),
        compute_method: request.compute_method.from_gui(),
    })
}

use crate::owner::owner_blend::owner_mirror::seed::body_label;

pub(super) fn decode_hex(hex: &str) -> Result<Vec<u8>, String> {
    crate::owner::owner_shared::decode_hex_key(hex)
}
