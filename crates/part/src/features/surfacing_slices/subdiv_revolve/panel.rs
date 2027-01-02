// SPDX-License-Identifier: GPL-2.0-only
//! The panel of Subdiv Revolve and its request.
use super::{
    super::{
        curve_input::shown_curve,
        panel_parts::{RESET, choice, number, quantity},
    },
    AXES, DIRECTIONS, KIND_SUBDIV_REVOLVE, revolve_of,
};
use crate::features::{
    field::one_pick,
    panel_input::{PanelInput, PanelRequest},
    spec::{open_section, prelude::*},
};
use serde_json::json;

pub(super) const SECTIONS: &[SectionBlueprint] = &[open_section(
    "subdiv_revolve",
    "Subdiv Revolve",
    &[
        one_pick("curve", "Curve", SelectorKind::Curve),
        choice(
            "axis",
            "Axis",
            &[AXES[0].0, AXES[1].0, AXES[2].0],
            AXES[2].0,
        ),
        quantity("start", "Sweep Start", Dimension::Angle, "0 deg"),
        quantity("end", "Sweep End", Dimension::Angle, "360 deg"),
        quantity("radial", "Radial Segments", Dimension::Unitless, "8"),
        quantity("profile", "Profile Segments", Dimension::Unitless, "6"),
        RESET,
    ],
)];

pub(super) fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    input.single_pick("curve")?;
    let args = json!({
        "curve": input.curves("curve")?.remove(0),
        "axis": input.choice_as("axis", &AXES)?,
        "sweepStart": input.expression("start")?,
        "sweepEnd": input.expression("end")?,
        "radialSegments": input.count("radial")?,
        "profileSegments": input.count("profile")?,
    });
    Ok(PanelRequest::feature(KIND_SUBDIV_REVOLVE, args))
}

pub(super) fn show(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some(revolve) = revolve_of(def) else {
        return InitialPanelValues::new();
    };
    let place = DIRECTIONS.iter().position(|axis| *axis == revolve.axis);
    let [start, end] = revolve.sweep_rad.map(f64::to_degrees);
    panel_map([
        ("curve", shown_curve(def, 0)),
        (
            "axis",
            choice_value(place.map_or("", |place| AXES[place].0)),
        ),
        ("start", expr_val(start, "deg")),
        ("end", expr_val(end, "deg")),
        ("radial", number(revolve.radial_segments as f64)),
        ("profile", number(revolve.profile_segments as f64)),
    ])
}
