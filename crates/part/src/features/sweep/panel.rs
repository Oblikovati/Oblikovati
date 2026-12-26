// SPDX-License-Identifier: GPL-2.0-only
//! Make the `features.add` request of the Sweep panel.
use super::{FIXED, FOLLOW_PATH};
use crate::features::panel_input::{PanelInput, PanelRequest};
use oblikovati_api::wire::featureargs;
use oblikovati_foundation::DomainError;
use serde_json::json;

const PARALLEL: &str = "parallelToOriginalProfile";
const ORIENTATIONS: &[(&str, &str)] = &[(FOLLOW_PATH, "normalToPath"), (FIXED, PARALLEL)];

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let (sketch, profile) = input.profile("profile")?;
    let (path_sketch, path) = input.sweep_path("path")?;
    let orientation = input.choice_as("orientation", ORIENTATIONS)?;
    let [taper, twist] = turns(input, orientation)?;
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

/// The taper and the twist. A fixed section does not turn and does not change its size.
fn turns(
    input: &mut PanelInput<'_>,
    orientation: &str,
) -> Result<[Option<String>; 2], DomainError> {
    if orientation == PARALLEL {
        input.not_applicable(&["taper", "twist"]);
        return Ok([None, None]);
    }
    let taper = input.nonzero_expression("taper")?;
    Ok([taper, input.nonzero_expression("twist")?])
}
