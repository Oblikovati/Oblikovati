// SPDX-License-Identifier: GPL-2.0-only
//! The panel of the N-sided fill (Multi-Edge Blend) as API arguments. All edges have one
//! continuity, or each edge has its own one (#4308, #4405).
use super::panel_parts::{continuity, shown_continuity, shown_surfaces, surfaces, toggle};
use crate::{
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{SquareBoundaryConstraint, SurfacingGeometryRef},
    },
    features::{
        panel_input::{PanelInput, PanelRequest},
        shown_fields::selected_count,
        spec::prelude::*,
    },
    surfacing::tool_contract::ContinuityOrder,
};
use oblikovati_api::wire::featureargs::KIND_FILL_SURFACE;
use serde_json::json;

pub(crate) const COMMAND: &str = "Surface.FillSurface";
const PER_EDGE: &str = "perEdge";
/// The continuity of each edge, in the order of the selected surfaces.
const EDGES: [&str; 8] = [
    "edge1", "edge2", "edge3", "edge4", "edge5", "edge6", "edge7", "edge8",
];

pub(super) const FILL_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "fill_surface",
    title: "Fill Surface",
    collapsed: false,
    fields: &[
        surfaces("Boundary Surfaces", 3, 8),
        toggle(PER_EDGE, "Continuity per Edge", false),
        continuity("continuity", "Continuity", "G1"),
        continuity(EDGES[0], "Edge 1 Continuity", "G1"),
        continuity(EDGES[1], "Edge 2 Continuity", "G1"),
        continuity(EDGES[2], "Edge 3 Continuity", "G1"),
        continuity(EDGES[3], "Edge 4 Continuity", "G1"),
        continuity(EDGES[4], "Edge 5 Continuity", "G1"),
        continuity(EDGES[5], "Edge 6 Continuity", "G1"),
        continuity(EDGES[6], "Edge 7 Continuity", "G1"),
        continuity(EDGES[7], "Edge 8 Continuity", "G1"),
    ],
}];

/// True when the panel shows `field`. Each selected surface has one edge.
pub(crate) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    let is_per_edge = values.get(PER_EDGE) == Some(&PanelValue::Toggle(true));
    if field == "continuity" {
        return !is_per_edge;
    }
    let Some(edge) = EDGES.iter().position(|id| *id == field) else {
        return true;
    };
    is_per_edge && edge < selected_count("surfaces", values)
}

pub(super) fn fill_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let keys = input.surfaces("surfaces")?;
    if keys.len() < 3 {
        return Err(input.refuse("surfaces", "three or more surfaces around the opening"));
    }
    let mut args = json!({ "sides": keys.len(), "surfaceKeys": keys });
    input.not_applicable(&EDGES);
    if input.toggle(PER_EDGE)? {
        let edges = EDGES.iter().take(keys.len());
        let orders = edges.map(|id| Ok(input.choice(id)?.to_lowercase()));
        args["boundaryContinuities"] = json!(orders.collect::<Result<Vec<_>, DomainError>>()?);
        input.not_applicable(&["continuity"]);
    } else {
        args["continuity"] = json!(input.choice("continuity")?.to_lowercase());
    }
    Ok(PanelRequest::feature(KIND_FILL_SURFACE, args))
}

pub(super) fn hydrate_fill(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let orders = edge_orders(def);
    let Some(first) = orders.first() else {
        return InitialPanelValues::new();
    };
    let is_per_edge = orders.iter().any(|order| order != first);
    let mut shown = panel_map([
        ("surfaces", shown_surfaces(def)),
        ("continuity", shown_continuity(*first)),
        (PER_EDGE, PanelValue::Toggle(is_per_edge)),
    ]);
    let edges = EDGES.iter().zip(orders);
    shown.extend(edges.map(|(id, order)| ((*id).to_owned(), shown_continuity(order))));
    shown
}

fn common_order(sides: &[SquareBoundaryConstraint]) -> Option<ContinuityOrder> {
    let first = sides.first()?.continuity;
    sides
        .iter()
        .all(|side| side.continuity == first)
        .then_some(first)
}

/// The continuity at each selected surface. The feature keeps its sides in the order of the loop.
///
/// A side that had to move to close the loop has no surface reference. When the sides differ, such
/// a side shows G0, and the edit refuses the feature when that is not its continuity.
fn edge_orders(def: &PartFeatureDefinition) -> Vec<ContinuityOrder> {
    let PartFeatureDefinition::Surfacing(surface) = def else {
        return Vec::new();
    };
    let sides = surface.boundary_options();
    let sides = sides.map_or(&[][..], |it| &it.constraints);
    let common = common_order(sides);
    let order_at = |reference: &SurfacingGeometryRef| {
        let mut sides = sides.iter();
        let own = sides.find(|side| side.master_ref.as_ref() == Some(reference));
        let order = common.or_else(|| Some(own?.continuity));
        order.unwrap_or(ContinuityOrder::G0Position)
    };
    surface
        .input_refs()
        .body_refs
        .iter()
        .map(order_at)
        .collect()
}

#[cfg(test)]
#[path = "fill_panel_tests.rs"]
mod tests;
