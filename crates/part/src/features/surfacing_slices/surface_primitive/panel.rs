// SPDX-License-Identifier: GPL-2.0-only
//! The panel of Surface Primitive. Each shape reads its own sizes; the request names the others.
use super::{KIND_PRIMITIVE, SHAPES, shown_primitive};
use crate::features::{
    field::{choice, picks, quantity, toggle},
    panel_input::{PanelInput, PanelRequest, point_text},
    spec::{open_section, prelude::*},
};
use serde_json::{Value, json};

const LABELS: &[&str] = &[
    SHAPES[0].label,
    SHAPES[1].label,
    SHAPES[2].label,
    SHAPES[3].label,
    SHAPES[4].label,
    SHAPES[5].label,
];

const fn length(
    id: &'static str,
    label: &'static str,
    default_expr: &'static str,
) -> FieldBlueprint {
    quantity(id, label, Dimension::Length, default_expr)
}

pub(super) const SECTIONS: &[SectionBlueprint] = &[open_section(
    "surface_primitive",
    "Surface Primitive",
    &[
        choice("shape", "Shape", LABELS, "Plane"),
        picks("position", "Position", SelectorKind::Vertex, 0, Some(1)),
        picks("axis", "Axis", SelectorKind::Axis, 0, Some(1)),
        length("radius", "Radius", "2 cm"),
        length("secondRadius", "Second Radius", "1 cm"),
        length("width", "Width", "4 cm"),
        length("depth", "Depth", "4 cm"),
        length("height", "Height", "4 cm"),
        quantity("sweep", "Sweep", Dimension::Angle, "360 deg"),
        toggle("capped", "Close the Ends", false),
    ],
)];

/// The fields that only some shapes read. The argument has the name of the field.
const FIELDS: [&str; 8] = [
    "axis",
    "radius",
    "secondRadius",
    "width",
    "depth",
    "height",
    "sweep",
    "capped",
];

pub(super) fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let label = input.choice("shape")?;
    let shape = SHAPES.iter().find(|shape| shape.label == label);
    let shape = shape.ok_or_else(|| input.refuse("shape", "a shape of the list"))?;
    let position = input.points("position")?;
    let mut args = json!({ "shape": shape.name, "position": position.first() });
    for field in FIELDS {
        match shape.args.contains(&field) {
            true => args[field] = field_value(input, field)?,
            false => input.not_applicable(&[field]),
        }
    }
    Ok(PanelRequest::feature(KIND_PRIMITIVE, args))
}

fn field_value(input: &mut PanelInput<'_>, field: &'static str) -> Result<Value, DomainError> {
    Ok(match field {
        "axis" => json!(input.axis_or(field, "origin/axis/z")?.direction),
        "capped" => json!(input.toggle(field)?),
        _ => json!(input.expression(field)?),
    })
}

pub(super) fn show(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some(primitive) = shown_primitive(def) else {
        return InitialPanelValues::new();
    };
    let shape = SHAPES.iter().find(|shape| shape.name == primitive.name);
    let mut shown = panel_map([
        ("shape", choice_value(shape.map_or("", |shape| shape.label))),
        ("position", sel_val(vec![point_text(primitive.position)])),
        ("capped", PanelValue::Toggle(primitive.capped)),
    ]);
    if let Some(axis) = primitive.axis {
        shown.extend(panel_map([("axis", axis_values([0.0; 3], axis))]));
    }
    for (size, value) in super::SCALARS.iter().zip(primitive.sizes) {
        if let Some(value) = value {
            shown.extend(panel_map([(size.key, expr_val(value, size.unit))]));
        }
    }
    shown
}
