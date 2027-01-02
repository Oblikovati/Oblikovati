// SPDX-License-Identifier: GPL-2.0-only
//! The panel of Symmetric Fillet.
use super::{
    super::{
        curve_input::shown_curves,
        curve_line::CONTACT_CURVES,
        panel_parts::{RESET, choice, number, quantity, toggle},
    },
    FLOWS, MODES, SECTIONS, SIDES, TRIMS, fillet, place,
};
use crate::{
    feature::surfacing_feature::SurfacingGeometryRef,
    features::{
        field::picks,
        panel_input::{PanelInput, PanelRequest},
        spec::{open_section, prelude::*},
    },
    surfacing::fillets_blends::{
        FilletContact, FilletCurvatureSide, FilletTrimType, SurfaceFilletSpec,
    },
};
use oblikovati_api::wire::featureargs::KIND_SYMMETRIC_FILLET;
use serde_json::json;

const SET_B: &str = "setB";
const SHAPE: &str = "sectionMode";
const SIDE: &str = "curvatureSide";
const FORM_FACTOR: &str = "formFactor";
const FLIP: &str = "flipFillet";
const FLOW: &str = "flowInterior";
const MODIFY_RANGE: &str = "modifyRange";
const START: &str = "rangeStart";
const END: &str = "rangeEnd";
const CHAIN: &str = "chainSelect";
const TRIM: &str = "trimType";

pub(super) const SECTION: &[SectionBlueprint] = &[open_section(
    "symmetric_fillet",
    "Symmetric Fillet Control",
    &[
        picks(CONTACT_CURVES, "Set A", SelectorKind::Curve, 1, None),
        picks(SET_B, "Set B", SelectorKind::Face, 1, Some(1)),
        choice(
            SHAPE,
            "Section Type",
            &[SECTIONS[0].0, SECTIONS[1].0, SECTIONS[2].0, SECTIONS[3].0],
            SECTIONS[2].0,
        ),
        choice(
            SIDE,
            "Curvature",
            &[SIDES[0].0, SIDES[1].0, SIDES[2].0],
            SIDES[0].0,
        ),
        quantity(FORM_FACTOR, "Form Factor", Dimension::Unitless, "1"),
        toggle(FLIP, "Flip Fillet", false),
        choice(
            FLOW,
            "Flow Control Interior",
            &[FLOWS[0].0, FLOWS[1].0],
            FLOWS[1].0,
        ),
        toggle(MODIFY_RANGE, "Modify Range", false),
        quantity(START, "Range Start", Dimension::Unitless, "0"),
        quantity(END, "Range End", Dimension::Unitless, "1"),
        choice(
            TRIM,
            "Trim Type",
            &[TRIMS[0].0, TRIMS[1].0, TRIMS[2].0],
            TRIMS[0].0,
        ),
        toggle(CHAIN, "Chain Select", false),
        RESET,
    ],
)];

fn section(values: &InitialPanelValues) -> &str {
    match values.get(SHAPE) {
        Some(PanelValue::Choice(shape)) => shape,
        _ => SECTIONS[2].0,
    }
}

/// A section with a tangent only has no side with a curvature.
fn has_curvature(values: &InitialPanelValues) -> bool {
    [SECTIONS[2].0, SECTIONS[3].0].contains(&section(values))
}

/// The range is a part of the panel only while the user changes it.
pub(crate) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    match field {
        START | END => values.get(MODIFY_RANGE) == Some(&PanelValue::Toggle(true)),
        _ => true,
    }
}

/// The fields that have no effect for the chosen section: a circular arc has no form factor.
pub(crate) fn disabled(values: &InitialPanelValues) -> &'static [&'static str] {
    if section(values) == SECTIONS[0].0 {
        return &[SIDE, FORM_FACTOR];
    }
    match has_curvature(values) {
        true => &[],
        false => &[SIDE],
    }
}

pub(super) fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let mut args = json!({
        CONTACT_CURVES: input.curves(CONTACT_CURVES)?,
        SET_B: [{ "referenceKey": input.surfaces(SET_B)?.remove(0) }],
        SHAPE: input.choice_as(SHAPE, &SECTIONS)?,
        FLIP: input.toggle(FLIP)?,
        "flowControl": { "interior": input.choice_as(FLOW, &FLOWS)? },
        CHAIN: input.toggle(CHAIN)?,
        TRIM: input.choice_as(TRIM, &TRIMS)?,
    });
    add_section_args(input, &mut args)?;
    if input.toggle(MODIFY_RANGE)? {
        args[START] = json!(input.number(START)?);
        args[END] = json!(input.number(END)?);
    } else {
        input.not_applicable(&[START, END]);
    }
    Ok(PanelRequest::feature(KIND_SYMMETRIC_FILLET, args))
}

fn add_section_args(input: &mut PanelInput<'_>, args: &mut Value) -> Result<(), DomainError> {
    let unused = disabled(input.values());
    input.not_applicable(unused);
    if !unused.contains(&SIDE) {
        args[SIDE] = json!(input.choice_as(SIDE, &SIDES)?);
    }
    if !unused.contains(&FORM_FACTOR) {
        args[FORM_FACTOR] = json!(input.expression(FORM_FACTOR)?);
    }
    Ok(())
}

pub(super) fn show(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some(spec) = fillet(def) else {
        return InitialPanelValues::new();
    };
    let mut shown = shown_section(spec);
    shown.insert(CONTACT_CURVES.into(), shown_curves(def));
    shown.insert(SET_B.into(), shown_set_b(def));
    shown.extend(spec.contact.iter().flat_map(shown_contact));
    shown
}

fn shown_section(spec: &SurfaceFilletSpec) -> InitialPanelValues {
    let side = match spec.curvature_side {
        FilletCurvatureSide::Both => 0,
        FilletCurvatureSide::First => 1,
        FilletCurvatureSide::Second => 2,
    };
    let trim = match spec.trim_type {
        FilletTrimType::Automatic => 0,
        FilletTrimType::None => 1,
        FilletTrimType::Manual => 2,
    };
    panel_map([
        (SHAPE, choice_value(SECTIONS[place(&MODES, &spec.mode)].0)),
        (SIDE, choice_value(SIDES[side].0)),
        (TRIM, choice_value(TRIMS[trim].0)),
        (FORM_FACTOR, number(spec.form_factor)),
    ])
}

fn shown_contact(contact: &FilletContact) -> InitialPanelValues {
    let flow = FLOWS[usize::from(contact.follows_line)].0;
    let [start, end] = contact.range;
    panel_map([
        (FLIP, PanelValue::Toggle(contact.flip)),
        (FLOW, choice_value(flow)),
        (CHAIN, PanelValue::Toggle(contact.chain)),
        (MODIFY_RANGE, PanelValue::Toggle(start > 0.0 || end < 1.0)),
        (START, number(start)),
        (END, number(end)),
    ])
}

/// The first body of the feature is the surface of the contact line, which the user did not select.
fn shown_set_b(def: &PartFeatureDefinition) -> PanelValue {
    let PartFeatureDefinition::Surfacing(surface) = def else {
        return sel_val(Vec::new());
    };
    let key = match surface.input_refs().body_refs.get(1) {
        Some(SurfacingGeometryRef::SurfaceBody { reference_key, .. }) => reference_key.clone(),
        _ => None,
    };
    sel_val(key.into_iter().collect())
}
