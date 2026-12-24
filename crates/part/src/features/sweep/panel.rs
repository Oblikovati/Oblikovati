// SPDX-License-Identifier: GPL-2.0-only
//! Make the `features.add` request of the Sweep panel.
use crate::features::panel_input::{PanelInput, PanelRequest};
use oblikovati_api::wire::featureargs;
use oblikovati_foundation::DomainError;
use serde_json::json;

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let (sketch, profile) = input.profile("profile")?;
    let (path_sketch, path) = input.sweep_path("path")?;
    let orientations = [
        ("FollowPath", "normalToPath"),
        ("Fixed", "parallelToOriginalProfile"),
    ];
    let args = json!({
        "sketchIndex": sketch.index,
        "profileIndex": profile,
        "pathSketchIndex": path_sketch.index,
        "pathIndex": path,
        "orientation": input.choice_as("orientation", &orientations)?,
        "twist": input.nonzero_expression("twist")?,
        "taper": input.nonzero_expression("taper")?,
        "operation": input.body_operation("boolean")?,
    });
    Ok(PanelRequest::feature(featureargs::KIND_SWEEP, args))
}
