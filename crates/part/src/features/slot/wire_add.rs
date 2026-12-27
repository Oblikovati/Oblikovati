// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of a Slot.
//!
//! The place, the end, and the seat have the names that the contract gives them for a hole.
use super::KIND_SLOT;
use crate::{
    eval::EvaluatedPart,
    feature::{
        hole::{HoleKind, HoleSeat},
        slot::{SlotCenterMarks, SlotDefinition, SlotEndMill, SlotRecipe, SlotSeat, SlotShape},
    },
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, NO_ARGS},
        feature_args::{contract_args, datum_angle, flag_arg, named_arg, positive_length},
        hole::{extent, placement_face, position, seat},
        spec::prelude::*,
    },
};
use oblikovati_api::wire::featureargs::Hole;

pub(crate) const ARGS: ArgTable = ArgTable {
    text: &[
        "faceRef",
        "length",
        "width",
        "rotation",
        "depth",
        "toFace",
        "counterDiameter",
        "counterDepth",
        "sinkDiameter",
        "includedAngle",
    ],
    boolean: &["flipDirection", "extendStart"],
    list: &["center", "centerExpr"],
    object: &["placementFaceGeom", "toFaceGeom"],
    choice: &[
        ("shape", &["rounded", "rectangular"]),
        ("termination", &["through-all", "distance", "to-face"]),
        (
            "type",
            &["drilled", "counterbore", "countersink", "spotface"],
        ),
    ],
    ..NO_ARGS
};

const SHAPES: &[(&str, SlotShape)] = &[
    ("rounded", SlotShape::Rounded),
    ("rectangular", SlotShape::Rectangular),
];

/// Cut one slot. The center is the centroid of the face when there is no `center`.
pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> AddedFeature {
    let tool: Hole = contract_args(v, KIND_SLOT)?;
    let part = eval.evaluate(doc)?;
    let recipe = recipe(doc, &part, v, &tool)?;
    let slot = SlotDefinition::from_recipe(recipe).map_err(|cause| wire_err(KIND_SLOT, cause))?;
    require_sizes(doc, &slot)?;
    let definition = PartFeatureDefinition::Slot(Box::new(slot));
    Ok((json_name(v, "Slot"), definition))
}

fn recipe(
    doc: &PartDocument,
    part: &EvaluatedPart,
    v: &Value,
    tool: &Hole,
) -> Result<SlotRecipe, DomainError> {
    let mut place = placement_face(part, tool, KIND_SLOT)?;
    let (body, face) = (place.body, place.keys.remove(0));
    let pos = position(doc, tool, KIND_SLOT)?;
    let extent = extent(doc, part, v, tool, KIND_SLOT)?;
    let mut r = empty_slot_recipe((body, face), pos, extent);
    r.shape = named_arg(v, "shape", SHAPES, KIND_SLOT)?;
    r.length = positive_length(doc, v, "length", KIND_SLOT)?;
    r.width = positive_length(doc, v, "width", KIND_SLOT)?;
    r.rotation_deg = rotation_deg(doc, v)?;
    populate_slot_flags(doc, v, tool, &mut r)?;
    Ok(r)
}

fn populate_slot_flags(
    doc: &PartDocument,
    v: &Value,
    tool: &Hole,
    r: &mut SlotRecipe,
) -> Result<(), DomainError> {
    r.seat = slot_seat(seat(doc, v, tool, KIND_SLOT)?);
    r.direction_flipped = flag_arg(v, "flipDirection", KIND_SLOT)?;
    r.extend_start = flag_arg(v, "extendStart", KIND_SLOT)?;
    Ok(())
}

fn empty_slot_recipe(
    (body, face): (Vec<u8>, Vec<u8>),
    position: crate::feature::hole::HolePosition,
    extent: crate::feature::hole::HoleExtent,
) -> SlotRecipe {
    let zero = crate::feature::work_geometry::DatumLength::Constant(0.0);
    SlotRecipe {
        version: 1,
        body,
        face,
        position,
        shape: SlotShape::Rounded,
        length: zero,
        width: zero,
        rotation_deg: 0.0,
        extent,
        kind: HoleKind::Simple,
        seat: SlotSeat::None,
        end_mill: SlotEndMill::Flat,
        center_marks: SlotCenterMarks::None,
        direction_flipped: false,
        extend_start: false,
        imate: false,
        fastener: None,
    }
}

/// The length includes the two round ends, so it cannot be less than the width.
fn require_sizes(doc: &PartDocument, slot: &SlotDefinition) -> Result<(), DomainError> {
    let sizes = slot.resolve(doc.parameters());
    sizes.map(drop).map_err(|cause| wire_err(KIND_SLOT, cause))
}

fn rotation_deg(doc: &PartDocument, v: &Value) -> Result<f64, DomainError> {
    let Some(angle) = datum_angle(doc, v, "rotation")? else {
        return Ok(0.0);
    };
    let radians = angle.resolve(doc.parameters());
    let radians = radians.map_err(|cause| wire_err("slot rotation", cause))?;
    Ok(radians.to_degrees())
}

fn slot_seat(seat: HoleSeat) -> SlotSeat {
    match seat {
        HoleSeat::None => SlotSeat::None,
        HoleSeat::Counterbore { diameter, depth } => SlotSeat::Counterbore {
            width: diameter,
            depth,
        },
        HoleSeat::Spotface { diameter, depth } => SlotSeat::Spotface {
            width: diameter,
            depth,
        },
        HoleSeat::Countersink {
            diameter,
            angle_deg,
        } => SlotSeat::Countersink {
            width: diameter,
            angle_deg,
        },
    }
}
