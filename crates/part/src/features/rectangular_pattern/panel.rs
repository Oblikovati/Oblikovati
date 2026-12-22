// SPDX-License-Identifier: GPL-2.0-only
//! Make the `features.add` request of the Rectangular Pattern panel.
use crate::features::panel_input::{PanelInput, PanelRequest, along};
use oblikovati_api::wire::featureargs;
use oblikovati_foundation::DomainError;
use serde_json::json;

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
    let args = json!({
        "sourceFeatures": input.source_features("sources")?,
        "countX": counts[0],
        "countY": counts[1],
        "stepX": along(first, input.length_cm("spacing1")?),
        "stepY": along(second, input.length_cm("spacing2")?),
        "midPlaneX": mid_plane,
        "midPlaneY": mid_plane && counts[1] > 1,
        "spacingType": spacing,
    });
    Ok(PanelRequest::feature(
        featureargs::KIND_PATTERN_RECTANGULAR,
        args,
    ))
}
