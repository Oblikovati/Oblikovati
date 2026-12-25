// SPDX-License-Identifier: GPL-2.0-only
//! Make the `features.add` request of the Extrude panel.
use super::direction;
use crate::document::PartDocument;
use crate::feature::sketch_prism::{ExtrudeEndCondition, SketchPrismExtent, SketchPrismRecipe};
use crate::features::panel_input::{PanelInput, PanelRequest};
use crate::features::panel_values::length_value;
use crate::features::spec::expr_val;
use crate::features::wire_helpers::dto::format_plane_ref;
use oblikovati_api::wire::featureargs;
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DomainError;
use serde_json::{Value, json};

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let (sketch, profiles) = input.profiles("profiles")?;
    let extent = extent(input)?;
    let distance = match extent {
        "distance" => Some(input.expression("distance")?),
        _ => {
            input.not_applicable(&["distance"]);
            None
        }
    };
    let direction = direction::arguments(input, extent)?;
    let mut args = json!({
        "sketchIndex": sketch.index,
        "profileIndices": profiles,
        "extent": extent,
        "distance": distance,
        "toFace": target_face(input, extent)?,
        "taper": input.nonzero_expression("taper")?,
        "operation": input.body_operation("boolean")?,
    });
    for (key, value) in direction {
        args[key] = value;
    }
    Ok(PanelRequest::feature(featureargs::KIND_EXTRUDE, args))
}

fn extent(input: &mut PanelInput<'_>) -> Result<&'static str, DomainError> {
    let names = [
        ("Distance", "distance"),
        ("ThroughAll", "through-all"),
        ("ToNext", "to-next"),
        ("ToFace", "to-face"),
    ];
    input.choice_as("extent", &names)
}

fn target_face(input: &mut PanelInput<'_>, extent: &str) -> Result<Value, DomainError> {
    if extent != "to-face" {
        input.not_applicable(&["to_face"]);
        return Ok(Value::Null);
    }
    let item = input.single_pick("to_face")?;
    input.face_key("to_face", &item).map(Value::String)
}

/// The end choice of the panel, and the selected face, for an existing extrusion.
///
/// A form that the panel does not have becomes the nearest choice; the edit then finds a different
/// feature and refuses.
pub(super) fn shown_extent(recipe: &SketchPrismRecipe) -> (&'static str, Option<String>) {
    let up_to = |face| ("ToFace", Some(format_plane_ref(face)));
    match &recipe.extent {
        None => ("Distance", None),
        Some(SketchPrismExtent::ToFace { to }) => up_to(to),
        Some(SketchPrismExtent::Directional { first, .. }) => match first {
            ExtrudeEndCondition::UpToNext => ("ToNext", None),
            ExtrudeEndCondition::UpToSurface { target } => up_to(target),
            ExtrudeEndCondition::Blind { .. } => ("Distance", None),
            _ => ("ThroughAll", None),
        },
        Some(_) => ("ThroughAll", None),
    }
}

/// The depth is the third component, because the engine sweeps along the sketch normal.
pub(super) fn shown_distance(recipe: &SketchPrismRecipe, doc: &PartDocument) -> PanelValue {
    match recipe.extent {
        None => length_value(&recipe.displacement[2], doc),
        Some(_) => expr_val(1.0, "cm"),
    }
}
