// SPDX-License-Identifier: GPL-2.0-only
//! Make the `features.add` request of the Revolve panel.
use super::ASYMMETRIC;
use crate::feature::sketch_revolve::{SketchRevolveDirection, SketchRevolveRecipe};
use crate::features::panel_input::{PanelInput, PanelRequest, PickedSketch};
use oblikovati_api::wire::featureargs;
use oblikovati_foundation::DomainError;
use serde_json::json;

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let (sketch, profile) = input.profile("profile")?;
    if input.choice_as("extent", &[("Angle", "angle"), ("To", "to")])? == "to" {
        return refuse_to_extent(input);
    }
    input.not_applicable(&["from", "to_face"]);
    let (direction, second_angle) = direction(input)?;
    let (surface, operation) = input.body_output()?;
    let args = json!({
        "sketchIndex": sketch.index,
        "profileIndex": profile,
        "axisRef": axis_line(input, sketch)?,
        "angle": input.expression("angle")?,
        "angle2": second_angle,
        "direction": direction,
        "operation": operation,
        "surface": surface,
    });
    Ok(PanelRequest::feature(featureargs::KIND_REVOLVE, args))
}

fn refuse_to_extent(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    input.not_applicable(&["direction", "angle", "angle2"]);
    let _ = input.choice_as("from", &[("Sketch Plane", "sketch_plane")])?;
    input.single_pick("to_face")?;
    Err(input.refuse(
        "to_face",
        "an angle extent; face-terminated revolve is not yet available",
    ))
}

/// The side of the turn, and the second angle that only an asymmetric turn has.
fn direction(input: &mut PanelInput<'_>) -> Result<(&'static str, Option<String>), DomainError> {
    let names = [
        ("Default", "positive"),
        ("Flipped", "negative"),
        ("Symmetric", "symmetric"),
        (ASYMMETRIC, ""),
    ];
    let direction = input.choice_as("direction", &names)?;
    if direction.is_empty() {
        return Ok((direction, Some(input.expression("angle2")?)));
    }
    input.not_applicable(&["angle2"]);
    Ok((direction, None))
}

/// The name of the direction in the panel.
pub(super) fn shown_direction(recipe: &SketchRevolveRecipe) -> &'static str {
    match recipe.direction {
        SketchRevolveDirection::Positive => "Default",
        SketchRevolveDirection::Negative => "Flipped",
        SketchRevolveDirection::Symmetric => "Symmetric",
        SketchRevolveDirection::Asymmetric => ASYMMETRIC,
    }
}

/// The axis is a line of the profile sketch.
fn axis_line(input: &mut PanelInput<'_>, sketch: PickedSketch) -> Result<String, DomainError> {
    input.single_pick("axis")?;
    let expected = format!(
        "sketch:{}/entity/<n> of a line in the profile sketch",
        sketch.id.0
    );
    let pick = input.sketch_picks("axis");
    let pick = pick.map_err(|_| input.refuse("axis", &expected))?.remove(0);
    match pick.item {
        Some((kind, line)) if kind == "entity" && pick.sketch == sketch => {
            Ok(format!("entity/{line}"))
        }
        _ => Err(input.refuse("axis", expected)),
    }
}
