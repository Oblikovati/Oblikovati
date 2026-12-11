// SPDX-License-Identifier: GPL-2.0-only
//! Edit-seed hydration and automation-input conversion for Part Modify Slot.
use super::super::owner_hole::seed as hole_seed;
use crate::runtime::gui_dto_bridge::{FromGui, ToGui};
use oblikovati_automation::{SlotFeatureInputs, SlotSeatInput};
use oblikovati_gui::{GuiHoleSeatKind, GuiSlotEditSeed, GuiSlotRequest};
use oblikovati_model::{
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        slot::{SlotEndMill, SlotSeat},
    },
    history::DocumentSnapshot,
};
use std::collections::BTreeMap;

pub(super) fn edit_seeds(snapshot: &DocumentSnapshot) -> BTreeMap<FeatureId, GuiSlotEditSeed> {
    snapshot
        .work_geometry
        .features()
        .iter()
        .filter_map(|feature| {
            let PartFeatureDefinition::Slot(definition) = feature.definition() else {
                return None;
            };
            let recipe = definition.recipe();
            let length = hole_seed::length_text(snapshot, recipe.length);
            let width = hole_seed::length_text(snapshot, recipe.width);
            let rotation = hole_seed::format_angle_deg(recipe.rotation_deg);
            let (termination, depth, termination_surface) =
                hole_seed::extent_seed_fields(snapshot, &recipe.extent);
            let (seat, seat_width, seat_depth, seat_angle) = match &recipe.seat {
                SlotSeat::None => (
                    GuiHoleSeatKind::None,
                    width.clone(),
                    "2 mm".into(),
                    "90 deg".into(),
                ),
                SlotSeat::Counterbore { width, depth } => (
                    GuiHoleSeatKind::Counterbore,
                    hole_seed::length_text(snapshot, *width),
                    hole_seed::length_text(snapshot, *depth),
                    "90 deg".into(),
                ),
                SlotSeat::Spotface { width, depth } => (
                    GuiHoleSeatKind::Spotface,
                    hole_seed::length_text(snapshot, *width),
                    hole_seed::length_text(snapshot, *depth),
                    "90 deg".into(),
                ),
                SlotSeat::Countersink { width, angle_deg } => (
                    GuiHoleSeatKind::Countersink,
                    hole_seed::length_text(snapshot, *width),
                    "2 mm".into(),
                    hole_seed::format_angle_deg(*angle_deg),
                ),
            };
            let (end_mill_pointed, end_mill_angle) = match recipe.end_mill {
                SlotEndMill::Flat => (false, "90 deg".into()),
                SlotEndMill::Point { angle_deg } => (true, hole_seed::format_angle_deg(angle_deg)),
            };
            let position = hole_seed::resolve_hole_position(snapshot, &recipe.position)?;
            Some((
                feature.id(),
                GuiSlotEditSeed {
                    body: recipe.body.clone(),
                    face: recipe.face.clone(),
                    position,
                    shape: recipe.shape.to_gui(),
                    kind: recipe.kind.to_gui(),
                    seat,
                    length,
                    width,
                    rotation,
                    depth,
                    seat_width,
                    seat_depth,
                    seat_angle,
                    termination,
                    termination_surface: termination_surface.to_gui(),
                    end_mill_pointed,
                    end_mill_angle,
                    center_marks: recipe.center_marks.to_gui(),
                    direction_flipped: recipe.direction_flipped,
                    extend_start: recipe.extend_start,
                    imate: recipe.imate,
                    fastener: recipe.fastener.clone().to_gui(),
                },
            ))
        })
        .collect()
}

pub(super) fn request_to_inputs(
    request: &GuiSlotRequest,
    body: Vec<u8>,
    face: Vec<u8>,
) -> Result<SlotFeatureInputs, String> {
    let termination = hole_seed::termination_input(
        request.termination,
        &request.depth,
        request.termination_surface.clone().from_gui().as_ref(),
        "slot",
    )?;
    let seat = match request.seat {
        GuiHoleSeatKind::None => SlotSeatInput::None,
        GuiHoleSeatKind::Counterbore => SlotSeatInput::Counterbore {
            width: request.seat_width.clone(),
            depth: request.seat_depth.clone(),
        },
        GuiHoleSeatKind::Spotface => SlotSeatInput::Spotface {
            width: request.seat_width.clone(),
            depth: request.seat_depth.clone(),
        },
        GuiHoleSeatKind::Countersink => SlotSeatInput::Countersink {
            width: request.seat_width.clone(),
            angle_deg: hole_seed::parse_open_angle(&request.seat_angle, "slot")?,
        },
    };
    let end_mill = if request.end_mill_pointed {
        SlotEndMill::Point {
            angle_deg: hole_seed::parse_open_angle(&request.end_mill_angle, "slot")?,
        }
    } else {
        SlotEndMill::Flat
    };
    Ok(SlotFeatureInputs {
        body,
        face,
        position: request.position,
        shape: request.shape.from_gui(),
        length: request.length.clone(),
        width: request.width.clone(),
        rotation_deg: hole_seed::parse_finite_angle(&request.rotation, "slot rotation")?,
        termination,
        kind: request.kind.from_gui(),
        seat,
        end_mill,
        center_marks: request.center_marks.from_gui(),
        direction_flipped: request.direction_flipped,
        extend_start: request.extend_start,
        imate: request.imate,
        fastener: request.fastener.clone().from_gui(),
    })
}
