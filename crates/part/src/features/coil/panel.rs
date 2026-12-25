// SPDX-License-Identifier: GPL-2.0-only
//! The fields of the Coil panel, and its `features.add` request.
use crate::{
    feature::sketch_coil::CoilEndTreatment,
    features::{
        body_name,
        field::{NEW_SOLID, choice, note, one_pick, quantity, size, toggle},
        panel_input::{PanelInput, PanelRequest, PickedSketch},
        spec::{open_section, prelude::*},
    },
};
use serde_json::json;

const SHAPE_FIELDS: &[FieldBlueprint] = &[
    one_pick("profile", "Profile", SelectorKind::Profile),
    one_pick("axis", "Axis", SelectorKind::Axis),
    toggle("flip_axis", "Flip Axis", false),
    choice("rotation", "Rotation", &["Left", "Right"], "Left"),
    choice(
        "boolean",
        "Boolean",
        &[NEW_SOLID, "Join", "Cut", "Intersect"],
        NEW_SOLID,
    ),
    note(body_name::FIELD, "Body Name"),
];

const SIZE_FIELDS: &[FieldBlueprint] = &[
    choice(
        "method",
        "Method",
        &[
            "PitchAndRevolution",
            "RevolutionAndHeight",
            "PitchAndHeight",
            "Spiral",
        ],
        "PitchAndRevolution",
    ),
    size("pitch", "Pitch", Dimension::Length, "15 mm"),
    size("revolutions", "Revolutions", Dimension::Unitless, "2.5"),
    size("height", "Height", Dimension::Length, "37.5 mm"),
    quantity("taper", "Taper", Dimension::Angle, "0 deg"),
];

const END_FIELDS: &[FieldBlueprint] = &[
    choice(START.kind, "Start", &["Natural", "Flat"], "Natural"),
    quantity(START.flat, "Start Flat Angle", Dimension::Angle, "90 deg"),
    quantity(
        START.transition,
        "Start Transition Angle",
        Dimension::Angle,
        "90 deg",
    ),
    choice(END.kind, "End", &["Natural", "Flat"], "Natural"),
    quantity(END.flat, "End Flat Angle", Dimension::Angle, "90 deg"),
    quantity(
        END.transition,
        "End Transition Angle",
        Dimension::Angle,
        "90 deg",
    ),
];

pub(super) const SECTIONS: &[SectionBlueprint] = &[
    open_section("input", "Input Geometry", SHAPE_FIELDS),
    open_section("behavior", "Behavior", SIZE_FIELDS),
    open_section("ends", "Ends", END_FIELDS),
];

/// The fields of one end of the coil.
pub(super) struct EndFields {
    kind: &'static str,
    flat: &'static str,
    transition: &'static str,
}

pub(super) const START: EndFields = EndFields {
    kind: "start_kind",
    flat: "start_flat",
    transition: "start_transition",
};
pub(super) const END: EndFields = EndFields {
    kind: "end_kind",
    flat: "end_flat",
    transition: "end_transition",
};

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let (sketch, profile) = input.profile("profile")?;
    let mut args = json!({
        "sketchIndex": sketch.index,
        "profileIndex": profile,
        "axisRef": axis_ref(input, sketch)?,
        "flipDirection": input.toggle("flip_axis")?,
        "handedness": input.choice("rotation")?.to_lowercase(),
        "operation": input.body_operation("boolean")?,
    });
    add_sizes(input, &mut args)?;
    let ends = [
        (&START, ["startFlatAngle", "startTransitionAngle"]),
        (&END, ["endFlatAngle", "endTransitionAngle"]),
    ];
    for (fields, keys) in ends {
        add_end(input, &mut args, fields, keys)?;
    }
    Ok(PanelRequest::feature(featureargs::KIND_COIL, args))
}

/// A line of the profile sketch, or an axis of the part.
fn axis_ref(input: &mut PanelInput<'_>, sketch: PickedSketch) -> Result<String, DomainError> {
    let item = input.single_pick("axis")?;
    if !item.starts_with("sketch:") {
        return Ok(item);
    }
    let pick = input.sketch_picks("axis")?.remove(0);
    match pick.item {
        Some((kind, line)) if kind == "entity" && pick.sketch == sketch => {
            Ok(format!("entity/{line}"))
        }
        _ => Err(input.refuse("axis", "an axis, or a line of the profile sketch")),
    }
}

/// Send only the sizes that the method uses; the add path refuses a third size.
fn add_sizes(input: &mut PanelInput<'_>, args: &mut Value) -> Result<(), DomainError> {
    let method = input.choice("method")?;
    let (used, unused): (&[&'static str], &[&'static str]) = match method.as_str() {
        "PitchAndRevolution" => (&["pitch", "revolutions", "taper"], &["height"]),
        "RevolutionAndHeight" => (&["revolutions", "height", "taper"], &["pitch"]),
        "PitchAndHeight" => (&["pitch", "height", "taper"], &["revolutions"]),
        _ => (&["pitch", "revolutions"], &["height", "taper"]),
    };
    input.not_applicable(unused);
    for id in used {
        args[*id] = json!(input.expression(id)?);
    }
    args["type"] = json!(if method == "Spiral" {
        "spiral"
    } else {
        "helical"
    });
    Ok(())
}

fn add_end(
    input: &mut PanelInput<'_>,
    args: &mut Value,
    fields: &EndFields,
    [flat, transition]: [&str; 2],
) -> Result<(), DomainError> {
    if input.choice(fields.kind)? == "Natural" {
        input.not_applicable(&[fields.flat, fields.transition]);
        return Ok(());
    }
    args[flat] = json!(input.expression(fields.flat)?);
    args[transition] = json!(input.expression(fields.transition)?);
    Ok(())
}

pub(super) fn end_values(
    fields: &EndFields,
    end: Option<CoilEndTreatment>,
    doc: &PartDocument,
) -> InitialPanelValues {
    match end {
        None => panel_map([(fields.kind, choice_value("Natural"))]),
        Some(end) => panel_map([
            (fields.kind, choice_value("Flat")),
            (fields.flat, angle_value(&end.flat_angle, doc)),
            (fields.transition, angle_value(&end.transition_angle, doc)),
        ]),
    }
}
