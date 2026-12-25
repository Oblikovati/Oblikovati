// SPDX-License-Identifier: GPL-2.0-only
//! Make the `features.add` request of the Rectangular Pattern panel.
use crate::features::{
    panel_input::{PanelInput, PanelRequest, along},
    spec::FieldBlueprint,
};
use oblikovati_api::wire::featureargs;
use oblikovati_foundation::DomainError;
use serde_json::json;

/// After a new open the direction that the panel shows is already the reversed one.
const fn reverse_box(id: &'static str, label: &'static str) -> FieldBlueprint {
    FieldBlueprint::Toggle {
        id,
        label,
        default_checked: false,
    }
}

pub(super) const REVERSE_1: FieldBlueprint = reverse_box("reverse1", "Reverse Direction 1");
pub(super) const REVERSE_2: FieldBlueprint = reverse_box("reverse2", "Reverse Direction 2");

/// The step between two occurrences, against the direction when its box is on.
fn step(
    input: &mut PanelInput<'_>,
    direction: [f64; 3],
    [spacing, reverse]: [&'static str; 2],
) -> Result<[f64; 3], DomainError> {
    let length = input.length_cm(spacing)?;
    let is_reversed = input.toggle(reverse)?;
    Ok(along(direction, if is_reversed { -length } else { length }))
}

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let mode = input.choice("spacing_mode")?;
    let (spacing, mid_plane) = match mode.as_str() {
        "Spacing" => ("spacing", false),
        "Distance" => ("fitted", false),
        "MidPlane" => ("spacing", true),
        _ => return Err(input.refuse("spacing_mode", "Spacing, Distance, or MidPlane")),
    };
    let counts = [input.count("count1")?, input.count("count2")?];
    let first = input.axis_or("direction1", "origin/axis/x")?.direction;
    let second = input.axis_or("direction2", "origin/axis/y")?.direction;
    let step_x = step(input, first, ["spacing1", "reverse1"])?;
    let step_y = step(input, second, ["spacing2", "reverse2"])?;
    let args = json!({
        "sourceFeatures": input.source_features("sources")?,
        "countX": counts[0],
        "countY": counts[1],
        "stepX": step_x,
        "stepY": step_y,
        "midPlaneX": mid_plane,
        "midPlaneY": mid_plane && counts[1] > 1,
        "spacingType": spacing,
    });
    Ok(PanelRequest::feature(
        featureargs::KIND_PATTERN_RECTANGULAR,
        args,
    ))
}
