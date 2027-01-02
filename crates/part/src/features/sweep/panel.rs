// SPDX-License-Identifier: GPL-2.0-only
//! Make the `features.add` request of the Sweep panel.
use super::{FIXED, FOLLOW_PATH, GUIDE};
use crate::features::panel_input::{PanelInput, PanelRequest};
use oblikovati_api::wire::featureargs;
use oblikovati_foundation::DomainError;
use serde_json::{Value, json};

const PARALLEL: &str = "parallelToOriginalProfile";
const GUIDE_SURFACE: &str = "guideSurface";
const ORIENTATIONS: &[(&str, &str)] = &[
    (FOLLOW_PATH, "normalToPath"),
    (FIXED, PARALLEL),
    (GUIDE, GUIDE_SURFACE),
];

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let mut args = source_args(input)?;
    let orientation = input.choice_as("orientation", ORIENTATIONS)?;
    let _ = input.toggle("optimize_single_selection")?;
    attach_behavior(input, &mut args, orientation)?;
    Ok(PanelRequest::feature(featureargs::KIND_SWEEP, args))
}

fn source_args(input: &mut PanelInput<'_>) -> Result<Value, DomainError> {
    let (sketch, profile) = input.profile("profile")?;
    let (path_sketch, path) = input.sweep_path("path")?;
    Ok(json!({
        "sketchIndex": sketch.index,
        "profileIndex": profile,
        "pathSketchIndex": path_sketch.index,
        "pathIndex": path,
    }))
}

fn attach_behavior(
    input: &mut PanelInput<'_>,
    args: &mut Value,
    orientation: &str,
) -> Result<(), DomainError> {
    let guide_face = guide_surface_key(input, orientation)?;
    let [taper, twist] = turns(input, orientation)?;
    let (surface, operation) = input.body_output()?;
    args["orientation"] = json!(orientation);
    args["taper"] = json!(taper);
    args["twist"] = json!(twist);
    args["operation"] = json!(operation);
    args["surface"] = json!(surface);
    if let Some(face_key) = guide_face {
        args["definitionType"] = json!("pathAndGuideSurface");
        args["guideFaceKey"] = json!(face_key);
    }
    Ok(())
}

fn guide_surface_key(
    input: &mut PanelInput<'_>,
    orientation: &str,
) -> Result<Option<String>, DomainError> {
    if orientation != GUIDE_SURFACE {
        input.not_applicable(&["guide"]);
        return Ok(None);
    }
    let key = input.faces("guide")?.into_iter().next();
    let key = key.ok_or_else(|| input.refuse("guide", "a guide rail or surface"))?;
    Ok(Some(key))
}

/// The taper and the twist. A fixed or guided section does not turn by taper/twist.
fn turns(
    input: &mut PanelInput<'_>,
    orientation: &str,
) -> Result<[Option<String>; 2], DomainError> {
    if matches!(orientation, PARALLEL | GUIDE_SURFACE) {
        input.not_applicable(&["taper", "twist"]);
        return Ok([None, None]);
    }
    let taper = input.nonzero_expression("taper")?;
    Ok([taper, input.nonzero_expression("twist")?])
}
