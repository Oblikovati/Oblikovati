// SPDX-License-Identifier: GPL-2.0-only
//! The panel of Surface Primitive. Each shape reads its own sizes; the request names the others.
use super::{
    HISTORY, KIND_PRIMITIVE, NO_POLES, PrimitiveShape, SHAPES, SPHERE_TYPES, shown_primitive,
};
use crate::features::{
    field::{choice, note, picks, quantity, toggle},
    panel_input::{PanelInput, PanelRequest, point_text},
    spec::{open_section, prelude::*},
    wire_helpers::json_opt_length_cm,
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

const SPHERE_LABELS: &[&str] = &[SPHERE_TYPES[0].0, SPHERE_TYPES[1].0];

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
        note(TYPED_POSITION, "Position (x, y, z)"),
        choice("sphereType", "Sphere Type", SPHERE_LABELS, "Surface"),
        picks("axis", "Axis", SelectorKind::Axis, 0, Some(1)),
        length("radius", "Radius", "0.5 mm"),
        length("secondRadius", "Second Radius", "0 mm"),
        length("majorRadius", "Major Radius", "0.4 mm"),
        length("minorRadius", "Minor Radius", "0.1 mm"),
        length("width", "Width", "1 mm"),
        length("depth", "Depth", "1 mm"),
        length("height", "Height", "1 mm"),
        quantity("sweep", "Sweep", Dimension::Angle, "360 deg"),
        toggle("capped", "Close the Ends", false),
        toggle(HISTORY, "Construction History", false),
    ],
)];

/// The field for a position that the user types. A picked point has its own field.
const TYPED_POSITION: &str = "typedPosition";

/// The fields that only some shapes read. The argument has the name of the field.
const FIELDS: [&str; 11] = [
    "sphereType",
    "axis",
    "radius",
    "secondRadius",
    "majorRadius",
    "minorRadius",
    "width",
    "depth",
    "height",
    "sweep",
    "capped",
];

/// True when the shape reads `field`. The closed shell of a sphere without poles has no sweep.
fn reads(shape: &PrimitiveShape, sphere_type: &str, field: &str) -> bool {
    let no_sweep = shape.name == "sphere" && sphere_type == SPHERE_TYPES[1].0;
    shape.args.contains(&field) && !(no_sweep && field == "sweep")
}

/// True when `field` has an effect for the chosen shape and sphere type.
pub(crate) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    let choice = |id: &str, first: &'static str| match values.get(id) {
        Some(PanelValue::Choice(choice)) => choice.clone(),
        _ => first.to_owned(),
    };
    let label = choice("shape", LABELS[0]);
    let shape = SHAPES.iter().find(|shape| shape.label == label);
    let sphere_type = choice("sphereType", SPHERE_LABELS[0]);
    !FIELDS.contains(&field) || shape.is_some_and(|shape| reads(shape, &sphere_type, field))
}

pub(super) fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let label = input.choice("shape")?;
    let shape = SHAPES.iter().find(|shape| shape.label == label);
    let shape = shape.ok_or_else(|| input.refuse("shape", "a shape of the list"))?;
    if shape.name == "torus" {
        check_torus(input)?;
    }
    let sphere_type = input.choice("sphereType")?;
    let mut args = json!({ "shape": shape.name, "position": position(input)? });
    args[HISTORY] = json!(input.toggle(HISTORY)?);
    for field in FIELDS {
        match reads(shape, &sphere_type, field) {
            true => args[field] = field_value(input, field)?,
            false => input.not_applicable(&[field]),
        }
    }
    Ok(PanelRequest::feature(KIND_PRIMITIVE, args))
}

/// A tube as thick as the ring has no surface. The panel then tells the reason and stops OK.
fn check_torus(input: &mut PanelInput<'_>) -> Result<(), DomainError> {
    let [major, minor] = [
        input.length_cm("majorRadius")?,
        input.length_cm("minorRadius")?,
    ];
    match minor < major {
        true => Ok(()),
        false => Err(input.refuse(
            "minorRadius",
            "a value below the major radius: the minor radius must be smaller",
        )),
    }
}

fn field_value(input: &mut PanelInput<'_>, field: &'static str) -> Result<Value, DomainError> {
    Ok(match field {
        "axis" => json!(input.axis_or(field, "origin/axis/z")?.direction),
        "capped" => json!(input.toggle(field)?),
        "sphereType" => json!(input.choice_as(field, &SPHERE_TYPES)?),
        _ => json!(input.expression(field)?),
    })
}

/// The typed or the picked position in cm. Without one, the primitive is at the origin.
fn position(input: &mut PanelInput<'_>) -> Result<Option<[f64; 3]>, DomainError> {
    let picked = input.points("position")?.first().copied();
    let Some(text) = input.note(TYPED_POSITION)? else {
        return Ok(picked);
    };
    if picked.is_some() {
        return Err(input.refuse(TYPED_POSITION, "a typed or a picked position, not the two"));
    }
    typed_position(input, &text).map(Some)
}

/// Three lengths, such as `0 0 0` or `5 mm, 1 in, 0`. A number has the unit of the document.
fn typed_position(input: &PanelInput<'_>, text: &str) -> Result<[f64; 3], DomainError> {
    let parts: Vec<&str> = match text.contains(',') {
        true => text.split(',').collect(),
        false => text.split_whitespace().collect(),
    };
    let parameters = input.doc.parameters();
    let lengths = parts.iter().map(|part| {
        let length = parameters.qualify_authored(part, Dimension::Length);
        json_opt_length_cm(
            input.doc,
            &json!({ (TYPED_POSITION): length }),
            TYPED_POSITION,
        )
    });
    let lengths: Option<Vec<f64>> = lengths.collect::<Result<_, _>>()?;
    let point = lengths.and_then(|lengths| <[f64; 3]>::try_from(lengths).ok());
    point.ok_or_else(|| input.refuse(TYPED_POSITION, "three lengths: x, y, z"))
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
        ("sphereType", choice_value(sphere_label(primitive.no_poles))),
        (HISTORY, PanelValue::Toggle(true)),
    ]);
    if let Some(axis) = primitive.axis {
        shown.extend(panel_map([("axis", axis_values([0.0; 3], axis))]));
    }
    let sizes = super::SCALARS.iter().zip(primitive.sizes);
    let given = sizes.filter_map(|(size, value)| Some((size.key, expr_val(value?, size.unit))));
    shown.extend(given.map(|(key, value)| (key.to_owned(), value)));
    shown
}

fn sphere_label(no_poles: bool) -> &'static str {
    let name = if no_poles {
        NO_POLES
    } else {
        SPHERE_TYPES[0].1
    };
    let found = SPHERE_TYPES.iter().find(|(_, api)| *api == name);
    found.map_or("", |(label, _)| label)
}
