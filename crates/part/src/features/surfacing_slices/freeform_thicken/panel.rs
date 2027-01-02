// SPDX-License-Identifier: GPL-2.0-only
//! The panel of Freeform Thicken and its request.
use super::{
    super::panel_parts::{choice, quantity, shown_surfaces, surfaces, toggle},
    KIND_FREEFORM_THICKEN, TYPE_NAMES, TYPES, thicken_of,
};
use crate::{
    features::{
        field::picks,
        panel_input::{PanelInput, PanelRequest},
        panel_values::axis_values,
        spec::{open_section, prelude::*},
    },
    surfacing::subd::ThickenBorder,
};
use serde_json::json;

const NORMAL: &str = "Normal";
const AXIS: &str = "Axis";

pub(super) const SECTIONS: &[SectionBlueprint] = &[open_section(
    "freeform_thicken",
    "Freeform Thicken",
    &[
        surfaces("Body", 1, 1),
        FieldBlueprint::Choice {
            id: "type",
            label: "Type",
            options: &[TYPE_NAMES[0].0, TYPE_NAMES[1].0, TYPE_NAMES[2].0],
            default_selected: TYPE_NAMES[0].0,
            radio: true,
        },
        quantity("thickness", "Thickness", Dimension::Length, "2.5 mm"),
        choice("direction", "Direction", &[NORMAL, AXIS], NORMAL),
        picks("axis", "Axis", SelectorKind::Axis, 0, Some(1)),
        toggle("flip", "Flip", false),
    ],
)];

/// The normal direction has no axis.
pub(crate) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    field != "axis" || values.get("direction") == Some(&choice_value(AXIS))
}

pub(super) fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    input.single_pick("surfaces")?;
    let mut args = json!({
        "body": input.surfaces("surfaces")?.remove(0),
        "type": input.choice_as("type", &TYPE_NAMES)?,
        "thickness": input.expression("thickness")?,
        "flip": input.toggle("flip")?,
    });
    match input.choice("direction")? == AXIS {
        true => args["axis"] = json!(input.axis("axis")?.direction),
        false => input.not_applicable(&["axis"]),
    }
    Ok(PanelRequest::feature(KIND_FREEFORM_THICKEN, args))
}

pub(super) fn show(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some(thicken) = thicken_of(def) else {
        return InitialPanelValues::new();
    };
    let direction = thicken.axis.map_or(NORMAL, |_| AXIS);
    let mut shown = panel_map([
        ("surfaces", shown_surfaces(def)),
        ("type", choice_value(type_label(thicken.border))),
        ("thickness", expr_val(thicken.thickness_cm, "cm")),
        ("direction", choice_value(direction)),
        ("flip", PanelValue::Toggle(thicken.flip)),
    ]);
    if let Some(axis) = thicken.axis {
        shown.extend(panel_map([("axis", axis_values([0.0; 3], axis))]));
    }
    shown
}

fn type_label(border: ThickenBorder) -> &'static str {
    let place = TYPES.iter().position(|known| *known == border);
    place.map_or("", |place| TYPE_NAMES[place].0)
}
