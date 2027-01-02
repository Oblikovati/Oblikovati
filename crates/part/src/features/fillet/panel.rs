// SPDX-License-Identifier: GPL-2.0-only
//! Make the `features.add` request of the Fillet panel.
use super::{ARC, CONIC, G2, SETBACK, VARIABLE, edge_sets};
use crate::features::{
    list_field::RowSpec,
    panel_input::{PanelInput, PanelRequest, VertexOrPoint},
};
use oblikovati_api::wire::featureargs;
use oblikovati_foundation::{Dimension, DomainError};
use serde_json::{Value, json};

/// The radius at each position along the edge; 0 is its start and 1 is its end.
pub(crate) const POSITIONS: RowSpec = RowSpec {
    columns: &[
        ("Position", Dimension::Unitless),
        ("Radius", Dimension::Length),
    ],
    defaults: &[&["0", "2 mm"], &["1", "2 mm"]],
    add_label: "Add Position",
    new_row: |rows| middle_of_largest_gap(rows, "2 mm"),
};

/// A new position goes where the edge has the fewest positions. It takes the value before it, or
/// `first` when no position is before it. The two ends of the edge count as positions.
pub(crate) fn middle_of_largest_gap(rows: &[Vec<String>], first: &str) -> Vec<String> {
    let given = rows
        .iter()
        .filter_map(|row| Some((row.first()?.trim().parse().ok()?, row.get(1)?.as_str())));
    let mut at: Vec<(f64, &str)> = [(0.0, first), (1.0, first)]
        .into_iter()
        .chain(given)
        .collect();
    at.sort_by(|a, b| a.0.total_cmp(&b.0));
    let gaps = at.windows(2).map(|pair| (pair[1].0 - pair[0].0, pair[0]));
    let largest = gaps.reduce(|best, gap| if gap.0 > best.0 { gap } else { best });
    let (gap, (start, value)) = largest.unwrap_or((1.0, (0.0, first)));
    vec![(start + gap / 2.0).to_string(), value.to_owned()]
}

const OPTIONAL_FIELDS: &[&str] = &[
    "radius",
    "positions",
    "smooth_transition",
    "chain",
    "select",
    "rho",
    "setback_vertex",
    "setback_minimal",
    "setback_edge_1",
    "setback_edge_2",
    "setback_edge_3",
    "roll_along_sharp",
    "rolling_ball",
    "preserve_all",
];

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let kind = input.choice("type")?;
    let mut args = match edge_sets::several(input, &kind)? {
        Some(sets) => json!({
            "edgeSets": sets,
            "tangentPropagation": input.toggle("chain")?,
        }),
        None => one_set_args(input, &kind)?,
    };
    if kind == SETBACK {
        add_setback_args(input, &mut args)?;
    }
    add_section_args(input, &mut args)?;
    add_advanced_args(input, &mut args)?;
    input.not_applicable(OPTIONAL_FIELDS);
    Ok(PanelRequest::feature(featureargs::KIND_FILLET, args))
}

fn one_set_args(input: &mut PanelInput<'_>, kind: &str) -> Result<Value, DomainError> {
    let edges = input.edges("edges")?;
    Ok(match kind {
        VARIABLE => json!({
            "edgeSets": [radius_along(input, &edges)?],
            "smoothRadiusTransition": input.toggle("smooth_transition")?,
        }),
        _ => json!({
            "edgeRefs": edges,
            "radius": input.expression("radius")?,
            "tangentPropagation": input.toggle("chain")?,
        }),
    })
}

fn add_advanced_args(input: &mut PanelInput<'_>, args: &mut Value) -> Result<(), DomainError> {
    args["rollAlongSharpEdges"] = json!(input.toggle("roll_along_sharp")?);
    args["rollingBallWherePossible"] = json!(input.toggle("rolling_ball")?);
    args["preserveAllFeatures"] = json!(input.toggle("preserve_all")?);
    Ok(())
}

fn add_setback_args(input: &mut PanelInput<'_>, args: &mut Value) -> Result<(), DomainError> {
    let Some(VertexOrPoint::Vertex(vertex)) = input.vertex_or_point("setback_vertex")? else {
        return Err(input.refuse("setback_vertex", "a vertex shared by filleted edges"));
    };
    let minimal = input.toggle("setback_minimal")?;
    let distances = match minimal {
        true => Vec::new(),
        false => vec![
            input.expression("setback_edge_1")?,
            input.expression("setback_edge_2")?,
            input.expression("setback_edge_3")?,
        ],
    };
    args["cornerSetback"] = json!({
        "vertexRef": vertex,
        "minimal": minimal,
        "distances": distances,
    });
    Ok(())
}

fn add_section_args(input: &mut PanelInput<'_>, args: &mut Value) -> Result<(), DomainError> {
    let sections = [(ARC, "arc"), (CONIC, "conic"), (G2, "g2")];
    let section = input.choice_as("section", &sections)?;
    if section != "arc" {
        args["crossSection"] = json!(section);
    }
    if section == "conic" {
        args["rho"] = json!(input.number("rho")?);
    }
    Ok(())
}

fn sorted_radius_points(input: &mut PanelInput<'_>) -> Result<Vec<(f64, String)>, DomainError> {
    let mut points = Vec::new();
    for row in input.rows("positions", &POSITIONS) {
        let [position, radius] = row.as_slice() else {
            return Err(input.refuse("positions", "a position and a radius in each row"));
        };
        points.push((input.evaluate("positions", position)?.value, radius.clone()));
    }
    points.sort_by(|a, b| a.0.total_cmp(&b.0));
    Ok(points)
}

fn radius_along(input: &mut PanelInput<'_>, edges: &[String]) -> Result<Value, DomainError> {
    let points = sorted_radius_points(input)?;
    let [(first, start), middle @ .., (last, end)] = points.as_slice() else {
        return Err(input.refuse("positions", "two or more positions"));
    };
    if *first != 0.0 || *last != 1.0 {
        return Err(input.refuse("positions", "a radius at position 0 and at position 1"));
    }
    let middle: Vec<_> = middle
        .iter()
        .map(|(t, r)| json!({ "t": t, "radius": r }))
        .collect();
    Ok(json!({ "edgeRefs": edges, "startRadius": start, "radiusPoints": middle, "endRadius": end }))
}
