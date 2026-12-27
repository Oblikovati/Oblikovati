// SPDX-License-Identifier: GPL-2.0-only
//! The `features.add` request that the Hole panel makes.
use super::fields::{
    CLEARANCE, ISO_METRIC, LEFT_HAND, SEATS, TAPER_TAPPED, TAPPED, TERMINATIONS, UNIFIED, tap_drill,
};
use crate::features::panel_input::{PanelInput, PanelRequest};
use oblikovati_api::wire::featureargs;
use oblikovati_foundation::DomainError;
use serde_json::{Value, json};

pub(crate) fn panel_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let face = input.single_pick("placement")?;
    let mut args = json!({ "faceRef": input.face_key("placement", &face)? });
    add_bore(input, &mut args)?;
    add_end(input, &mut args)?;
    add_seat(input, &mut args)?;
    if input.toggle("extend_start")? {
        args["extendStart"] = json!(true);
    }
    Ok(PanelRequest::feature(featureargs::KIND_HOLE, args))
}

fn add_bore(input: &mut PanelInput<'_>, args: &mut Value) -> Result<(), DomainError> {
    match input.choice("hole_type")?.as_str() {
        CLEARANCE => {
            let fits = [("Close", "close"), ("Normal", "medium"), ("Loose", "free")];
            let (fastener, fit) = (input.choice("fastener")?, input.choice_as("fit", &fits)?);
            args["clearance"] = json!({ "fastener": fastener, "fit": fit });
        }
        TAPPED => {
            let lists = [(ISO_METRIC, "thread"), (UNIFIED, "thread_unified")];
            let list = input.choice_as("thread_type", &lists)?;
            add_thread(input, args, ("tapped", list))?;
        }
        TAPER_TAPPED => add_thread(input, args, ("taperTapped", "thread_pipe"))?,
        _ => args["diameter"] = json!(input.expression("diameter")?),
    }
    input.not_applicable(&["diameter", "fastener", "fit", "thread_type", "thread"]);
    input.not_applicable(&["thread_unified", "thread_pipe"]);
    input.not_applicable(&["full_depth", "thread_direction"]);
    Ok(())
}

/// The bore of a threaded hole is the drill for its tap.
fn add_thread(
    input: &mut PanelInput<'_>,
    args: &mut Value,
    (tap, list): (&str, &'static str),
) -> Result<(), DomainError> {
    let thread = input.choice(list)?;
    let drill = tap_drill(&thread).ok_or_else(|| input.refuse(list, "a thread of the list"))?;
    args["tap"] = json!(tap);
    args["designation"] = json!(thread);
    args["diameter"] = json!(drill);
    args["leftHanded"] = json!(input.choice("thread_direction")? == LEFT_HAND);
    if input.toggle("full_depth")? {
        args["fullDepth"] = json!(true);
    }
    Ok(())
}

fn add_end(input: &mut PanelInput<'_>, args: &mut Value) -> Result<(), DomainError> {
    let termination = add_termination(input, args)?;
    let has_tip = input.choice("drill_point")? == "Angle";
    if has_tip && termination != "through-all" {
        args["drillPoint"] = json!("angled");
        args["tipAngle"] = json!(input.expression("tip_angle")?);
    }
    input.not_applicable(&["tip_angle"]);
    Ok(())
}

/// Read the fields of the termination; gives the API name of the choice.
pub(crate) fn add_termination(
    input: &mut PanelInput<'_>,
    args: &mut Value,
) -> Result<&'static str, DomainError> {
    let termination = input.choice_as("termination", &TERMINATIONS)?;
    args["termination"] = json!(termination);
    match termination {
        "distance" => args["depth"] = json!(input.expression("depth")?),
        "to-face" => args["toFace"] = json!(input.plane_ref("termination_surface")?),
        _ => {}
    }
    input.not_applicable(&["depth", "termination_surface"]);
    Ok(termination)
}

/// Read the fields of the seat.
pub(crate) fn add_seat(input: &mut PanelInput<'_>, args: &mut Value) -> Result<(), DomainError> {
    let seat = input.choice_as("seat", &SEATS)?;
    args["type"] = json!(seat);
    match seat {
        "counterbore" | "spotface" => {
            args["counterDiameter"] = json!(input.expression("seat_diameter")?);
            args["counterDepth"] = json!(input.expression("seat_depth")?);
        }
        "countersink" => {
            args["sinkDiameter"] = json!(input.expression("seat_diameter")?);
            args["includedAngle"] = json!(input.expression("seat_angle")?);
        }
        _ => {}
    }
    input.not_applicable(&["seat_diameter", "seat_depth", "seat_angle"]);
    Ok(())
}
