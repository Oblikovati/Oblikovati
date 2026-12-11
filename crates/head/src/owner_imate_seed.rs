// SPDX-License-Identifier: GPL-2.0-only
//! Browser Edit iMate hydration for Part Author iMate features (#3918).
use crate::runtime::gui_dto_bridge::ToGui;
use oblikovati_gui::GuiIMateEditSeed;
use oblikovati_martensite::{EvaluationFailure, NamedSolid};
use oblikovati_model::{
    feature::{
        FeatureId,
        part::{PartFeatureDefinition, PartFeatureEvaluation},
    },
    history::{DocumentEditHistory, DocumentSnapshot},
    identity::DocumentGuid,
};
use std::collections::BTreeMap;

pub(in crate::owner) fn edit_seeds(
    snapshot: &DocumentSnapshot,
    evaluation: Option<&PartFeatureEvaluation<NamedSolid, EvaluationFailure>>,
    history: &DocumentEditHistory,
    guid: DocumentGuid,
) -> BTreeMap<FeatureId, GuiIMateEditSeed> {
    snapshot
        .work_geometry
        .features()
        .iter()
        .filter_map(|feature| {
            let PartFeatureDefinition::IMate(definition) = feature.definition() else {
                return None;
            };
            let recipe = definition.recipe();
            let (body, entity) = match evaluation {
                Some(ev) => resolve_live_imate_geometry(ev, history, guid, &recipe.entity),
                None => (Some(recipe.body.clone()), Some(recipe.entity.clone())),
            };
            Some((
                feature.id(),
                GuiIMateEditSeed {
                    name: feature.name().to_owned(),
                    suppressed: feature.suppressed(),
                    body,
                    entity,
                    category: recipe.category.to_gui(),
                    assembly_type: recipe.assembly_type.to_gui(),
                    motion_type: recipe.motion_type.to_gui(),
                    solution: recipe.solution.to_gui(),
                    offset: recipe.offset,
                    angle: recipe.angle,
                    ratio: recipe.ratio,
                    max_limit_enabled: recipe.max_limit_enabled,
                    max_limit: recipe.max_limit,
                    min_limit_enabled: recipe.min_limit_enabled,
                    min_limit: recipe.min_limit,
                    matching_list: recipe.matching_list,
                },
            ))
        })
        .collect()
}

fn resolve_live_imate_geometry(
    evaluation: &PartFeatureEvaluation<NamedSolid, EvaluationFailure>,
    history: &DocumentEditHistory,
    guid: DocumentGuid,
    entity: &[u8],
) -> (Option<Vec<u8>>, Option<Vec<u8>>) {
    for (_, solid) in evaluation.ordered_body_outputs() {
        let Ok(keys) = solid.face_reference_keys(history, guid) else {
            continue;
        };
        if keys.iter().any(|k| k.as_slice() == entity) {
            let body = solid
                .body_reference_key(history, guid)
                .ok()
                .map(<[u8]>::to_vec);
            return (body, Some(entity.to_vec()));
        }
    }
    (None, None)
}
