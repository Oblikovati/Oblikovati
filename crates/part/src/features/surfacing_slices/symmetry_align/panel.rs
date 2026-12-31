// SPDX-License-Identifier: GPL-2.0-only
//! The panel of Symmetry Plane Align.
use super::{
    super::{
        achieved,
        panel_parts::{
            RESET, choice, continuity, number, operation, quantity, shown_choice, shown_continuity,
            shown_reference, shown_surfaces, toggle,
        },
    },
    CONTINUITY, EDGE, EDGES, NEAREST, PLANE, PROJECT, SCALE, TARGET, edge_name,
};
use crate::{
    feature::surfacing_feature::SurfacingOperation,
    features::{
        field::picks,
        panel_input::{PanelInput, PanelRequest},
        spec::{open_section, prelude::*},
    },
};
use oblikovati_api::wire::featureargs::KIND_SYMMETRY_PLANE_ALIGN;
use serde_json::json;

const SIDES: &[&str] = &[NEAREST, EDGES[0].0, EDGES[1].0, EDGES[2].0, EDGES[3].0];

pub(super) const SECTION: &[SectionBlueprint] = &[open_section(
    "symmetry_plane_align",
    "Symmetry Plane Align Control",
    &[
        picks(TARGET, "Surface", SelectorKind::Face, 1, Some(1)),
        choice(EDGE, "Edge", SIDES, NEAREST),
        // Without a pick it is the symmetry plane of the part.
        picks(PLANE, "Symmetry Plane", SelectorKind::WorkPlane, 0, Some(1)),
        continuity(CONTINUITY, "Continuity", "G1"),
        toggle(PROJECT, "Project For Position", true),
        quantity(SCALE, "Tangent Scale", Dimension::Unitless, "1.0"),
        achieved::REACHED_ROW,
        achieved::RATE_ROW,
        RESET,
    ],
)];

pub(super) fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    input.not_applicable(&[achieved::REACHED, achieved::RATE]);
    let mut args = json!({
        TARGET: { "referenceKey": input.surfaces(TARGET)?.remove(0) },
        CONTINUITY: input.choice(CONTINUITY)?.to_lowercase(),
        PROJECT: input.toggle(PROJECT)?,
        SCALE: input.expression(SCALE)?,
    });
    if input.choice(EDGE)? != NEAREST {
        args[EDGE] = json!(input.choice_as(EDGE, &EDGES)?);
    }
    if !input.picks(PLANE)?.is_empty() {
        args[PLANE] = json!(input.work_plane_ref(PLANE)?);
    }
    Ok(PanelRequest::feature(KIND_SYMMETRY_PLANE_ALIGN, args))
}

pub(super) fn show(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let (
        PartFeatureDefinition::Surfacing(surface),
        Some(SurfacingOperation::SymmetryPlaneAlign { align, .. }),
    ) = (def, operation(def))
    else {
        return InitialPanelValues::new();
    };
    let plane = surface.input_refs().face_refs.iter();
    let side = align.edge.map_or(NEAREST, edge_name);
    panel_map([
        (TARGET, shown_surfaces(def)),
        (EDGE, shown_choice(&EDGES, side)),
        (PLANE, sel_val(plane.filter_map(shown_reference).collect())),
        (CONTINUITY, shown_continuity(align.continuity)),
        (PROJECT, PanelValue::Toggle(align.project_position)),
        (SCALE, number(align.tangent_scale)),
    ])
}
