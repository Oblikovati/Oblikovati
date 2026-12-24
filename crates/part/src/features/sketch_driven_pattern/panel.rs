// SPDX-License-Identifier: GPL-2.0-only
//! The fields of the Sketch Driven Pattern panel, and its `features.add` request.
use crate::features::{
    field::picks,
    panel_input::{PanelInput, PanelRequest, VertexOrPoint},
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
        picks("base_point", "Base Point", SelectorKind::Vertex, 0, Some(1)),
        picks(
            "reference_face",
            "Reference Face",
            SelectorKind::Face,
            0,
            Some(1),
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
    let base = input.vertex_or_point("base_point")?;
    let mut args = json!({
        "sourceFeatures": input.source_features("sources")?,
        "sketchIndex": sketch.index,
        "pointEntities": entities,
    });
    if !input.picks("reference_face")?.is_empty() {
        args["referenceFaceRef"] = json!(input.faces("reference_face")?[0]);
    }
    match base {
        None => {}
        Some(VertexOrPoint::Vertex(key)) => args["baseVertexRef"] = json!(key),
        Some(VertexOrPoint::Point(at)) => args["basePoint"] = json!(at),
    }
    Ok(PanelRequest::feature(
        featureargs::KIND_PATTERN_SKETCH_DRIVEN,
        args,
    ))
}
