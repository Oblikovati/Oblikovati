// SPDX-License-Identifier: GPL-2.0-only
//! Make the `features.add` request of the Sweep panel.
use super::{FIXED, FOLLOW_PATH};
use crate::features::panel_input::{PanelInput, PanelRequest};
use oblikovati_api::wire::featureargs;
use oblikovati_foundation::DomainError;
use serde_json::json;

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let (sketch, profile) = input.profile("profile")?;
    let (path_sketch, path) = input.sweep_path("path")?;
    let orientations = [
        (FOLLOW_PATH, "normalToPath"),
        (FIXED, "parallelToOriginalProfile"),
    ];
    // A fixed section does not turn and does not change its size.
    let orientation = input.choice_as("orientation", &orientations)?;
    let is_fixed = orientation == orientations[1].1;
    let mut turn = |id| match is_fixed {
        true => {
            input.not_applicable(&[id]);
            Ok(None)
        }
        false => input.nonzero_expression(id),
    };
    let (taper, twist) = (turn("taper")?, turn("twist")?);
    let (surface, operation) = input.body_output()?;
    let args = json!({
        "sketchIndex": sketch.index,
        "profileIndex": profile,
        "pathSketchIndex": path_sketch.index,
        "pathIndex": path,
        "orientation": orientation,
        "twist": twist,
        "taper": taper,
        "operation": operation,
        "surface": surface,
    });
    Ok(PanelRequest::feature(featureargs::KIND_SWEEP, args))
}
