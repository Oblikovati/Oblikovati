// SPDX-License-Identifier: GPL-2.0-only
//! The panels of the freeform box, plane, and ball as API arguments (#4308).
use super::panel_parts::number;
use crate::feature::freeform::FreeformPrimitive;
use crate::features::{
    field::{choice, picks, quantity, toggle},
    panel_input::{PanelInput, PanelRequest},
    spec::prelude::*,
    wire_helpers::dto::format_plane_ref,
};
use oblikovati_api::wire::featureargs::{
    KIND_FREEFORM_BOX, KIND_FREEFORM_PLANE, KIND_FREEFORM_QUAD_BALL,
};
use serde_json::{Value, json};

/// The number of cage faces along each side.
pub(super) const LEVEL_OPTS: &[&str] = &["Level1", "Level2", "Level3", "Level4"];
const SPAN_OPTS: &[&str] = &["1 Span", "2 Span", "3 Span", "4 Span"];

const PLANE: FieldBlueprint = picks("plane", "Plane", SelectorKind::WorkPlane, 1, Some(1));

const fn size(id: &'static str, label: &'static str, default_expr: &'static str) -> FieldBlueprint {
    quantity(id, label, Dimension::Length, default_expr)
}

const fn faces(id: &'static str, label: &'static str, default: &'static str) -> FieldBlueprint {
    quantity(id, label, Dimension::Unitless, default)
}

pub(super) const BOX_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "freeform_box",
    title: "Freeform Box",
    collapsed: false,
    fields: &[
        PLANE,
        size("sizeX", "Length", "75 mm"),
        size("sizeY", "Width", "50 mm"),
        size("sizeZ", "Height", "25 mm"),
        faces("faces", "Faces", "2"),
        toggle("symLength", "Length Symmetry", false),
        toggle("symWidth", "Width Symmetry", false),
        toggle("symHeight", "Height Symmetry", false),
    ],
}];

pub(super) const PLANE_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "freeform_plane",
    title: "Freeform Plane",
    collapsed: false,
    fields: &[
        PLANE,
        size("sizeX", "Length", "75 mm"),
        size("sizeY", "Width", "50 mm"),
        faces("faces", "Faces", "2"),
        toggle("symLength", "Length Symmetry", false),
        toggle("symWidth", "Width Symmetry", false),
    ],
}];

pub(super) const BALL_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "freeform_quadball",
    title: "Freeform QuadBall",
    collapsed: false,
    fields: &[
        PLANE,
        size("radius", "Radius", "50 mm"),
        choice("faces", "Faces", SPAN_OPTS, "2 Span"),
        toggle("symX", "X Symmetry", false),
        toggle("symY", "Y Symmetry", false),
        toggle("symZ", "Z Symmetry", false),
    ],
}];

fn span_level(input: &mut PanelInput<'_>) -> Result<Value, DomainError> {
    let picked = input.choice("faces")?;
    let pos = SPAN_OPTS.iter().position(|option| *option == picked);
    let pos = pos.ok_or_else(|| input.refuse("faces", SPAN_OPTS.join(", ")))?;
    Ok(json!(pos + 1))
}

pub(super) fn box_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let plane = input.plane_links("plane")?.pop();
    let args = json!({
        "plane": plane,
        "sizeX": input.expression("sizeX")?,
        "sizeY": input.expression("sizeY")?,
        "sizeZ": input.expression("sizeZ")?,
        "level": input.count("faces")?,
        "symLength": input.toggle("symLength")?,
        "symWidth": input.toggle("symWidth")?,
        "symHeight": input.toggle("symHeight")?,
    });
    Ok(PanelRequest::feature(KIND_FREEFORM_BOX, args))
}

pub(super) fn plane_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let plane = input.plane_links("plane")?.pop();
    let args = json!({
        "plane": plane,
        "sizeX": input.expression("sizeX")?,
        "sizeY": input.expression("sizeY")?,
        "level": input.count("faces")?,
        "symLength": input.toggle("symLength")?,
        "symWidth": input.toggle("symWidth")?,
    });
    Ok(PanelRequest::feature(KIND_FREEFORM_PLANE, args))
}

pub(super) fn ball_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let plane = input.plane_links("plane")?.pop();
    let args = json!({
        "plane": plane,
        "radius": input.expression("radius")?,
        "level": span_level(input)?,
        "symX": input.toggle("symX")?,
        "symY": input.toggle("symY")?,
        "symZ": input.toggle("symZ")?,
    });
    Ok(PanelRequest::feature(KIND_FREEFORM_QUAD_BALL, args))
}

/// A freeform body that another tool made can have more than one primitive.
pub(super) fn only_primitive(def: &PartFeatureDefinition) -> Option<&FreeformPrimitive> {
    match def {
        PartFeatureDefinition::Freeform(body) => match body.primitives() {
            [only] => Some(only),
            _ => None,
        },
        _ => None,
    }
}

pub(super) fn hydrate_box(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some(FreeformPrimitive::Box(shown)) = only_primitive(def) else {
        return InitialPanelValues::new();
    };
    panel_map([
        ("plane", sel_val(vec![format_plane_ref(&shown.plane)])),
        ("sizeX", expr_val(shown.length_cm, "cm")),
        ("sizeY", expr_val(shown.width_cm, "cm")),
        ("sizeZ", expr_val(shown.height_cm, "cm")),
        ("faces", number(f64::from(shown.length_faces))),
        ("symLength", PanelValue::Toggle(shown.symmetry_length)),
        ("symWidth", PanelValue::Toggle(shown.symmetry_width)),
        ("symHeight", PanelValue::Toggle(shown.symmetry_height)),
    ])
}

pub(super) fn hydrate_plane(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some(FreeformPrimitive::Plane(shown)) = only_primitive(def) else {
        return InitialPanelValues::new();
    };
    panel_map([
        ("plane", sel_val(vec![format_plane_ref(&shown.plane)])),
        ("sizeX", expr_val(shown.length_cm, "cm")),
        ("sizeY", expr_val(shown.width_cm, "cm")),
        ("faces", number(f64::from(shown.length_faces))),
        ("symLength", PanelValue::Toggle(shown.symmetry_length)),
        ("symWidth", PanelValue::Toggle(shown.symmetry_width)),
    ])
}

pub(super) fn hydrate_ball(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some(FreeformPrimitive::Quadball(shown)) = only_primitive(def) else {
        return InitialPanelValues::new();
    };
    panel_map([
        ("plane", sel_val(vec![format_plane_ref(&shown.plane)])),
        ("radius", expr_val(shown.radius_cm, "cm")),
        ("faces", choice_value(&format!("{} Span", shown.faces))),
        ("symX", PanelValue::Toggle(shown.symmetry_x)),
        ("symY", PanelValue::Toggle(shown.symmetry_y)),
        ("symZ", PanelValue::Toggle(shown.symmetry_z)),
    ])
}
