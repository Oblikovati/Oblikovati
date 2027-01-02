// SPDX-License-Identifier: GPL-2.0-only
//! The panel of Symmetry Plane Align.
use super::{
    super::{
        achieved,
        curve_input::shown_curve,
        panel_parts::{
            RESET, choice, continuity, number, operation, quantity, shown_choice, shown_continuity,
            shown_reference, shown_surfaces, toggle,
        },
    },
    CONTINUITY, CURVE, CURVE_END, EDGE, EDGES, ENDS, NEAREST, PLANE, PROJECT, SCALE, TARGET,
    edge_name, end_name,
};
use crate::{
    feature::surfacing_feature::SurfacingOperation,
    features::{
        field::picks,
        panel_input::{PanelInput, PanelRequest},
        shown_fields::missing_selection,
        spec::{open_section, prelude::*},
    },
};
use oblikovati_api::wire::featureargs::KIND_SYMMETRY_PLANE_ALIGN;
use serde_json::{Value, json};

const CURVE_ENDS: &[&str] = &[NEAREST, ENDS[0].0, ENDS[1].0];
const SIDES: &[&str] = &[NEAREST, EDGES[0].0, EDGES[1].0, EDGES[2].0, EDGES[3].0];

pub(super) const SECTION: &[SectionBlueprint] = &[open_section(
    "symmetry_plane_align",
    "Symmetry Plane Align Control",
    &[
        // The target is a surface or a curve.
        picks(TARGET, "Surface", SelectorKind::Face, 0, Some(1)),
        picks(CURVE, "Curve", SelectorKind::Curve, 0, Some(1)),
        choice(EDGE, "Edge", SIDES, NEAREST),
        choice(CURVE_END, "Curve End", CURVE_ENDS, NEAREST),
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

/// True when the panel shows `field`: a surface has a side, and a curve has an end.
pub(crate) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    match field {
        EDGE => missing_selection(CURVE, values),
        CURVE_END => !missing_selection(CURVE, values),
        _ => true,
    }
}

/// Why the panel cannot align yet.
pub(crate) fn refusal(field: &str, values: &InitialPanelValues) -> Option<String> {
    let missing = [TARGET, CURVE].map(|field| missing_selection(field, values));
    match (field, missing) {
        (TARGET, [true, true]) => Some("select a surface or a curve".into()),
        (CURVE, [false, false]) => Some("select a surface or a curve, not both".into()),
        _ => None,
    }
}

pub(super) fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    input.not_applicable(&[achieved::REACHED, achieved::RATE]);
    let mut args = json!({
        CONTINUITY: input.choice(CONTINUITY)?.to_lowercase(),
        PROJECT: input.toggle(PROJECT)?,
        SCALE: input.expression(SCALE)?,
    });
    add_target(input, &mut args)?;
    if !input.picks(PLANE)?.is_empty() {
        args[PLANE] = json!(input.work_plane_ref(PLANE)?);
    }
    Ok(PanelRequest::feature(KIND_SYMMETRY_PLANE_ALIGN, args))
}

fn add_target(input: &mut PanelInput<'_>, args: &mut Value) -> Result<(), DomainError> {
    let (names, side): (&[_], _) = if input.picks(CURVE)?.is_empty() {
        input.not_applicable(&[CURVE_END]);
        args[TARGET] = json!({ "referenceKey": input.surfaces(TARGET)?.remove(0) });
        (&EDGES, EDGE)
    } else {
        input.not_applicable(&[EDGE]);
        if !input.picks(TARGET)?.is_empty() {
            return Err(input.refuse(CURVE, "a surface or a curve, not both"));
        }
        args[TARGET] = input.curves(CURVE)?.remove(0);
        (&ENDS, CURVE_END)
    };
    if input.choice(side)? != NEAREST {
        args[side] = json!(input.choice_as(side, names)?);
    }
    Ok(())
}

pub(super) fn show(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::Surfacing(surface) = def else {
        return InitialPanelValues::new();
    };
    let (align, end) = match operation(def) {
        Some(SurfacingOperation::SymmetryPlaneAlign { align, .. }) => (align, None),
        Some(SurfacingOperation::SymmetryAlignCurve { align, end, .. }) => (align, *end),
        _ => return InitialPanelValues::new(),
    };
    let plane = surface.input_refs().face_refs.iter();
    let mut shown = shown_target(def, align.edge.map(edge_name), end.map(end_name));
    shown.extend(panel_map([
        (PLANE, sel_val(plane.filter_map(shown_reference).collect())),
        (CONTINUITY, shown_continuity(align.continuity)),
        (PROJECT, PanelValue::Toggle(align.project_position)),
        (SCALE, number(align.tangent_scale)),
    ]));
    shown
}

fn shown_target(
    def: &PartFeatureDefinition,
    side: Option<&str>,
    end: Option<&str>,
) -> InitialPanelValues {
    panel_map([
        (TARGET, shown_surfaces(def)),
        (CURVE, shown_curve(def, 0)),
        (EDGE, shown_choice(&EDGES, side.unwrap_or(NEAREST))),
        (CURVE_END, shown_choice(&ENDS, end.unwrap_or(NEAREST))),
    ])
}
