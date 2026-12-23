// SPDX-License-Identifier: GPL-2.0-only
//! The fields of the Sketch Driven Pattern panel, and its `features.add` request.
use crate::features::{
    field::picks,
    panel_input::{PanelInput, PanelRequest},
    spec::{open_section, prelude::*},
};
use serde_json::json;

pub(super) const SECTIONS: &[SectionBlueprint] = &[open_section(
    "sketch_pattern",
    "Sketch Driven Pattern",
    &[
        picks("sources", "Features", SelectorKind::Body, 1, None),
        picks(
            "points",
            "Sketch Points",
            SelectorKind::SketchEntity,
            1,
            None,
        ),
    ],
)];

pub(super) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let picks = input.sketch_picks("points")?;
    let refuse = || input.refuse("points", "one sketch, or points of one sketch");
    let sketch = picks[0].sketch;
    if picks.iter().any(|pick| pick.sketch != sketch) {
        return Err(refuse());
    }
    let mut entities = Vec::new();
    for pick in &picks {
        match &pick.item {
            Some((kind, number)) if kind == "entity" => entities.push(*number),
            None if picks.len() == 1 => {}
            _ => return Err(refuse()),
        }
    }
    let args = json!({
        "sourceFeatures": input.source_features("sources")?,
        "sketchIndex": sketch,
        "pointEntities": entities,
    });
    Ok(PanelRequest::feature(
        featureargs::KIND_PATTERN_SKETCH_DRIVEN,
        args,
    ))
}
