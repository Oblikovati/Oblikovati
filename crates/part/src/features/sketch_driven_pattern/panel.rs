// SPDX-License-Identifier: GPL-2.0-only
//! The fields of the Sketch Driven Pattern panel, and its `features.add` request.
use crate::features::{
    field::{choice, picks},
    panel_input::{PanelInput, PanelRequest, VertexOrPoint},
    spec::{open_section, prelude::*},
};
use serde_json::json;

const ORIENTATIONS: &[(&str, &str)] = &[
    ("Identical", "identical"),
    ("Reference Face", "referenceFace"),
];

const COMPUTE_METHODS: &[(&str, &str)] = &[
    ("Optimized", "optimized"),
    ("Identical", "identical"),
    ("Adjust", "adjust"),
];

pub(super) const SECTIONS: &[SectionBlueprint] = &[open_section(
    "input",
    "Input Geometry",
    &[
        picks("sources", "Features", SelectorKind::Body, 1, None),
        picks(
            "points",
            "Sketch Points",
            SelectorKind::SketchEntity,
            1,
            None,
        ),
        choice(
            "orientation",
            "Orientation",
            &["Identical", "Reference Face"],
            "Identical",
        ),
        picks("base_point", "Base Point", SelectorKind::Vertex, 0, Some(1)),
        picks(
            "reference_face",
            "Reference Face",
            SelectorKind::Face,
            1,
            Some(1),
        ),
        choice(
            "compute_method",
            "Creation Method",
            &["Optimized", "Identical", "Adjust"],
            "Identical",
        ),
    ],
)];

pub(super) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let (sketch, entities) = picked_points(input)?;
    let mut args = json!({
        "sourceFeatures": input.source_features("sources")?,
        "sketchIndex": sketch,
        "pointEntities": entities,
        "computeMethod": input.choice_as("compute_method", COMPUTE_METHODS)?,
    });
    fill_orientation_and_base(input, &mut args)?;
    let kind = featureargs::KIND_PATTERN_SKETCH_DRIVEN;
    Ok(PanelRequest::feature(kind, args))
}

fn fill_orientation_and_base(
    input: &mut PanelInput<'_>,
    args: &mut serde_json::Value,
) -> Result<(), DomainError> {
    if input.choice_as("orientation", ORIENTATIONS)? == "referenceFace" {
        let faces = input.faces("reference_face")?;
        let first = faces
            .first()
            .ok_or_else(|| input.refuse("reference_face", "one reference face"))?;
        args["referenceFaceRef"] = json!(first);
    } else {
        input.not_applicable(&["reference_face"]);
    }
    match input.vertex_or_point("base_point")? {
        None => {}
        Some(VertexOrPoint::Vertex(key)) => args["baseVertexRef"] = json!(key),
        Some(VertexOrPoint::Point(at)) => args["basePoint"] = json!(at),
    }
    Ok(())
}

/// The number of the one sketch, and its picked points. A picked sketch gives no points.
fn picked_points(input: &mut PanelInput<'_>) -> Result<(i64, Vec<u64>), DomainError> {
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
    Ok((sketch.index, entities))
}
