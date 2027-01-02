// SPDX-License-Identifier: GPL-2.0-only
//! The panel of Boundary Patch as API arguments. All boundaries have one continuity, or each
//! boundary has its own one. A boundary at a surface continues that surface, and a free curve can
//! only continue the mirror image of the patch (#4308, #4405).
use super::{
    edge_loops::with_complete_loops,
    panel_parts::{choice, continuity, number, quantity, shown_continuity, toggle},
    primary_values::{boundary_edge_refs, shown_list},
    sketch_loop::sketch_loop,
    symmetric_fillet::curve_edges,
};
use crate::{
    feature::surfacing_feature::{
        SquareBoundaryOptions, SurfacingFeatureDefinition, SurfacingOperation,
    },
    features::{
        field::note,
        panel_input::{PanelInput, PanelRequest},
        shown_fields::selected_count,
        spec::prelude::*,
        wire_surfacing_boundary_patch::implied,
    },
    surfacing::tool_contract::ContinuityOrder,
};
use oblikovati_api::wire::featureargs::KIND_BOUNDARY_PATCH;
use serde_json::json;

pub(crate) const COMMAND: &str = "Surface.BoundaryPatch";
pub(super) const EDGES: &str = "edges";
pub(super) const CHAIN: &str = "automaticEdgeChain";
pub(super) const REQUIRE_PLANAR: &str = "requirePlanar";
const PER_EDGE: &str = "perEdge";
/// The selected boundaries that are free curves, one on each line. The window writes this, because
/// a selection text does not tell which body has the edge. The user does not see it.
const FREE: &str = "freeBoundaries";
const NAMES: [&str; 8] = [
    "Boundary 1 Continuity",
    "Boundary 2 Continuity",
    "Boundary 3 Continuity",
    "Boundary 4 Continuity",
    "Boundary 5 Continuity",
    "Boundary 6 Continuity",
    "Boundary 7 Continuity",
    "Boundary 8 Continuity",
];
/// The continuity of each boundary at a surface, in the order of the selection.
const AT_SURFACE: [&str; 8] = [
    "edge1", "edge2", "edge3", "edge4", "edge5", "edge6", "edge7", "edge8",
];
/// The continuity of each boundary that is a free curve, in the order of the selection.
const AT_CURVE: [&str; 8] = [
    "curve1", "curve2", "curve3", "curve4", "curve5", "curve6", "curve7", "curve8",
];
const SURFACE_ORDERS: [(&str, &str); 4] = [
    ("G0 Position", "g0"),
    ("G1 Tangent", "g1"),
    ("G2 Curvature", "g2"),
    ("G3 Curvature", "g3"),
];
const CURVE_ORDERS: [(&str, &str); 3] = [
    ("G0 Position", "g0"),
    ("Implied Tangent", "impliedTangent"),
    ("Implied Curvature", "impliedCurvature"),
];

const fn at_surface(id: &'static str, label: &'static str) -> FieldBlueprint {
    const ORDERS: &[&str] = &["G0 Position", "G1 Tangent", "G2 Curvature", "G3 Curvature"];
    choice(id, label, ORDERS, "G0 Position")
}

const fn at_curve(id: &'static str, label: &'static str) -> FieldBlueprint {
    const ORDERS: &[&str] = &["G0 Position", "Implied Tangent", "Implied Curvature"];
    choice(id, label, ORDERS, "G0 Position")
}

pub(super) const BOUNDARY_SECTIONS: &[SectionBlueprint] = &[
    SectionBlueprint {
        id: "boundary_patch",
        title: "Boundary Patch",
        collapsed: false,
        fields: &[
            FieldBlueprint::Selector {
                id: EDGES,
                label: "Edges or Profile",
                kind: SelectorKind::AnyEntity,
                min_count: 1,
                max_count: None,
            },
            note(FREE, "Free Boundaries"),
            toggle(CHAIN, "Automatic Edge Chain", true),
            toggle(REQUIRE_PLANAR, "Require Planar Boundary", false),
            continuity("condition", "Continuity", "G0"),
            quantity("weight", "Tangent Weight", Dimension::Unitless, "1.0"),
            quantity("crown", "Crown", Dimension::Length, "0 cm"),
            FieldBlueprint::Selector {
                id: "guideRails",
                label: "Guide Rails",
                // As the boundary, a rail is an edge or a curve of a sketch (#4432).
                kind: SelectorKind::AnyEntity,
                min_count: 0,
                max_count: None,
            },
        ],
    },
    SectionBlueprint {
        id: "boundary_continuity",
        title: "Boundary Continuity",
        collapsed: false,
        fields: &[
            toggle(PER_EDGE, "Continuity per Boundary", false),
            at_surface(AT_SURFACE[0], NAMES[0]),
            at_surface(AT_SURFACE[1], NAMES[1]),
            at_surface(AT_SURFACE[2], NAMES[2]),
            at_surface(AT_SURFACE[3], NAMES[3]),
            at_surface(AT_SURFACE[4], NAMES[4]),
            at_surface(AT_SURFACE[5], NAMES[5]),
            at_surface(AT_SURFACE[6], NAMES[6]),
            at_surface(AT_SURFACE[7], NAMES[7]),
            at_curve(AT_CURVE[0], NAMES[0]),
            at_curve(AT_CURVE[1], NAMES[1]),
            at_curve(AT_CURVE[2], NAMES[2]),
            at_curve(AT_CURVE[3], NAMES[3]),
            at_curve(AT_CURVE[4], NAMES[4]),
            at_curve(AT_CURVE[5], NAMES[5]),
            at_curve(AT_CURVE[6], NAMES[6]),
            at_curve(AT_CURVE[7], NAMES[7]),
        ],
    },
];

/// True when the panel shows `field`. Each selected boundary has one continuity.
pub(crate) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    let is_per_edge = values.get(PER_EDGE) == Some(&PanelValue::Toggle(true));
    if field == FREE {
        return false;
    }
    if field == "condition" {
        return !is_per_edge;
    }
    let place = |ids: &[&str]| ids.iter().position(|id| *id == field);
    let (index, is_for_curve) = match (place(&AT_SURFACE), place(&AT_CURVE)) {
        (Some(index), _) => (index, false),
        (_, Some(index)) => (index, true),
        _ => return true,
    };
    is_per_edge
        && index < selected_count(EDGES, values)
        && is_free_curve(index, values) == is_for_curve
}

fn is_free_curve(index: usize, values: &InitialPanelValues) -> bool {
    let Some(PanelValue::Selection(items)) = values.get(EDGES) else {
        return false;
    };
    let Some(item) = items.get(index) else {
        return false;
    };
    let is_noted = match values.get(FREE) {
        Some(PanelValue::Text(noted)) => noted.lines().any(|line| line == item),
        _ => false,
    };
    is_noted || item.starts_with("sketch:")
}

pub(super) fn edge_arguments(input: &mut PanelInput<'_>) -> Result<Value, DomainError> {
    let chained = input.toggle(CHAIN)?;
    if let Some(profile) = sketch_loop(input, EDGES, chained)? {
        return Ok(profile);
    }
    if let Some(profile) = input.sketch_profile(EDGES)? {
        return Ok(profile);
    }
    let mut edges = input.edges(EDGES)?;
    if chained {
        edges = with_complete_loops(input.part, edges);
    }
    Ok(json!({ "sketchIndex": 0, "profileIndex": 0, "edgeLoopRefs": edges }))
}

pub(super) fn boundary_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    input.not_applicable(&[FREE]);
    input.not_applicable(&AT_SURFACE);
    input.not_applicable(&AT_CURVE);
    let mut args = match input.toggle(PER_EDGE)? {
        true => boundaries_with_own_orders(input)?,
        false => boundaries_with_one_order(input)?,
    };
    let rails = input.edge_or_curve_refs("guideRails")?;
    // The patch of one closed profile has no sides that a rail can go between.
    if !rails.is_empty() && args.get("edgeLoopRefs").is_none() {
        return Err(input.refuse("guideRails", "no rail in a patch of one closed profile"));
    }
    args["tangentWeight"] = json!(input.number("weight")?);
    args["crown"] = json!(input.expression("crown")?);
    args["guideRailRefs"] = json!(rails);
    args[REQUIRE_PLANAR] = json!(input.toggle(REQUIRE_PLANAR)?);
    Ok(PanelRequest::feature(KIND_BOUNDARY_PATCH, args))
}

fn boundaries_with_one_order(input: &mut PanelInput<'_>) -> Result<Value, DomainError> {
    let mut args = edge_arguments(input)?;
    args["condition"] = json!(input.choice("condition")?.to_lowercase());
    Ok(args)
}

/// Only a selected boundary has a field for its continuity, thus the request adds no edge.
fn boundaries_with_own_orders(input: &mut PanelInput<'_>) -> Result<Value, DomainError> {
    input.not_applicable(&["condition", CHAIN]);
    let edges = input.edge_or_curve_refs(EDGES)?;
    if edges.is_empty() || edges.len() > NAMES.len() {
        return Err(input.refuse(EDGES, "1 to 8 edges or curves, each with its continuity"));
    }
    let orders = own_orders(input, &edges)?;
    Ok(json!({
        "sketchIndex": 0,
        "profileIndex": 0,
        "edgeLoopRefs": edges,
        "boundaryContinuities": orders,
    }))
}

fn own_orders(
    input: &mut PanelInput<'_>,
    edges: &[String],
) -> Result<Vec<&'static str>, DomainError> {
    let free = curve_edges(input.part);
    let is_free =
        |edge: &String| edge.starts_with("sketch:") || free.iter().any(|it| it.0 == *edge);
    let mut orders = Vec::new();
    for (index, edge) in edges.iter().enumerate() {
        orders.push(match is_free(edge) {
            true => input.choice_as(AT_CURVE[index], &CURVE_ORDERS)?,
            false => input.choice_as(AT_SURFACE[index], &SURFACE_ORDERS)?,
        });
    }
    Ok(orders)
}

/// The continuity of each edge. An older file has the conditions of the sides only, and then all
/// edges must have the same one.
fn edge_orders(options: &SquareBoundaryOptions, count: usize) -> Option<Vec<ContinuityOrder>> {
    if options.edge_orders.len() == count {
        return Some(options.edge_orders.clone());
    }
    let mut sides = options.constraints.iter().map(|side| side.continuity);
    let first = sides.next().unwrap_or(ContinuityOrder::G0Position);
    sides
        .all(|order| order == first)
        .then(|| vec![first; count])
}

fn tangent_weight(options: &SquareBoundaryOptions) -> f64 {
    let curves = options.side_curve_refs.iter();
    let implied = curves.filter(|side| side.implied.is_some());
    let mut weights = options.constraints.iter().map(|side| side.tangent_scale);
    let first = weights.next();
    first
        .or_else(|| implied.map(|side| side.implied_scale).next())
        .unwrap_or(1.0)
}

/// Edges with unknown conditions show nothing, and the edit then refuses the feature.
pub(super) fn shown_edges(surface: &SurfacingFeatureDefinition) -> InitialPanelValues {
    let options = surface.boundary_options().cloned().unwrap_or_default();
    let edges = boundary_edge_refs(surface, options.guide_rail_refs.len());
    let Some(orders) = edge_orders(&options, edges.len()) else {
        return InitialPanelValues::new();
    };
    let mut shown = panel_map([
        (EDGES, shown_list(&edges)),
        (CHAIN, PanelValue::Toggle(true)),
        (REQUIRE_PLANAR, PanelValue::Toggle(options.require_planar)),
        ("weight", number(tangent_weight(&options))),
        ("crown", expr_val(crown(surface), "cm")),
        ("guideRails", shown_list(&options.guide_rail_refs)),
    ]);
    show_orders(&orders, &mut shown);
    shown
}

fn crown(surface: &SurfacingFeatureDefinition) -> f64 {
    match surface.operation() {
        SurfacingOperation::Square { crown, .. } => *crown,
        _ => 0.0,
    }
}

fn show_orders(orders: &[ContinuityOrder], shown: &mut InitialPanelValues) {
    let first = orders.first().copied().unwrap_or_default();
    let is_common = implied(first).is_none() && orders.iter().all(|order| *order == first);
    shown.insert(PER_EDGE.into(), PanelValue::Toggle(!is_common));
    if is_common {
        shown.insert("condition".into(), shown_continuity(first));
        return;
    }
    for (index, order) in orders.iter().enumerate().take(NAMES.len()) {
        let (field, name) = field_of(index, *order);
        shown.insert(field.into(), choice_value(name));
    }
}

fn field_of(index: usize, order: ContinuityOrder) -> (&'static str, &'static str) {
    match order {
        ContinuityOrder::ImpliedTangent => (AT_CURVE[index], CURVE_ORDERS[1].0),
        ContinuityOrder::ImpliedCurvature => (AT_CURVE[index], CURVE_ORDERS[2].0),
        ContinuityOrder::G1Tangent => (AT_SURFACE[index], SURFACE_ORDERS[1].0),
        ContinuityOrder::G2Curvature => (AT_SURFACE[index], SURFACE_ORDERS[2].0),
        ContinuityOrder::G3CurvatureRate => (AT_SURFACE[index], SURFACE_ORDERS[3].0),
        _ => (AT_SURFACE[index], SURFACE_ORDERS[0].0),
    }
}

#[cfg(test)]
#[path = "boundary_panel_tests.rs"]
mod tests;
