// SPDX-License-Identifier: GPL-2.0-only
//! Make the `features.add` request of the Circular Pattern panel.
use crate::features::panel_input::{PanelInput, PanelRequest};
use oblikovati_api::wire::featureargs;
use oblikovati_foundation::DomainError;
use serde_json::json;

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let spacings = [
        ("Sweep", "spacing"),
        ("Between", "between"),
        ("Fitted", "fitted"),
    ];
    let axis = input.axis("axis")?;
    let args = json!({
        "sourceFeatures": input.source_features("sources")?,
        "axisPoint": axis.origin,
        "axisDir": axis.direction,
        "angle": input.expression("angle")?,
        "count": input.count("count")?,
        "spacingType": input.choice_as("spacing", &spacings)?,
        "midPlane": input.toggle("mid_plane")?,
    });
    Ok(PanelRequest::feature(
        featureargs::KIND_PATTERN_CIRCULAR,
        args,
    ))
}
