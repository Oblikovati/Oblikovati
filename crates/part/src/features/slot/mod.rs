// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Modify.Slot`: a machined slot from a face into a body (#4424).
mod panel;
mod wire_add;

use crate::{
    feature::{
        hole::{HoleExtent, HoleSeat},
        slot::{SlotSeat, SlotShape},
    },
    features::{
        arg_edit::{ScalarArg, edit_with_args, scalar_list},
        hole::{extent_values, seat_values},
        spec::prelude::*,
    },
};
pub(crate) use wire_add::{ARGS, wire_add};

/// The name that the previous host had for this kind; the contract has no name for it.
pub(crate) const KIND_SLOT: &str = "slot";

const SCALARS: [ScalarArg; 3] = [
    ScalarArg {
        key: "length",
        label: "Length",
        unit: "cm",
    },
    ScalarArg {
        key: "width",
        label: "Width",
        unit: "cm",
    },
    ScalarArg {
        key: "depth",
        label: "Depth",
        unit: "cm",
    },
];

pub(crate) const SPEC: PartSliceSpec = modify_slice_spec(ModifySliceConfig {
    command_id: "Modify.Slot",
    label: "Slot",
    alias: "SLT",
    primary_word: "SLOTFEATURE",
    aliases: &[],
    syntax: "SLOTFEATURE (face) <length> [Rounded|Rectangular]",
    prompt: "Select planar face for the slot",
    options: &["Rounded", "Rectangular"],
    button_style: LARGE_ICON_BUTTON,
    sections: panel::SECTIONS,
    primary_quantity_id: Some("length"),
    require_positive_primary: true,
    hydrate_edit,
    scalars,
    apply_edit,
    panel_request: panel::panel_request,
});

fn hydrate_edit(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::Slot(slot) = def else {
        return InitialPanelValues::new();
    };
    let recipe = slot.recipe();
    let shape = match recipe.shape {
        SlotShape::Rounded => "Rounded",
        SlotShape::Rectangular => "Rectangular",
    };
    let mut values = panel_map([
        ("placement", face_values(std::slice::from_ref(&recipe.face))),
        ("shape", choice_value(shape)),
        ("length", length_value(&recipe.length, doc)),
        ("width", length_value(&recipe.width, doc)),
        ("rotation", expr_val(recipe.rotation_deg, "deg")),
        ("flip", PanelValue::Toggle(recipe.direction_flipped)),
        ("extend_start", PanelValue::Toggle(recipe.extend_start)),
    ]);
    values.extend(extent_values(&recipe.extent, doc));
    values.extend(seat_values(&seat_as_of_hole(&recipe.seat), doc));
    values
}

/// The seat of a slot has the same sizes as the seat of a hole; its width is the diameter there.
fn seat_as_of_hole(seat: &SlotSeat) -> HoleSeat {
    match *seat {
        SlotSeat::None => HoleSeat::None,
        SlotSeat::Counterbore { width, depth } => HoleSeat::Counterbore {
            diameter: width,
            depth,
        },
        SlotSeat::Spotface { width, depth } => HoleSeat::Spotface {
            diameter: width,
            depth,
        },
        SlotSeat::Countersink { width, angle_deg } => HoleSeat::Countersink {
            diameter: width,
            angle_deg,
        },
    }
}

fn scalars(def: &PartFeatureDefinition, params: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Slot(slot) = def else {
        return Vec::new();
    };
    let recipe = slot.recipe();
    let depth = match recipe.extent {
        HoleExtent::Distance(depth) => depth.resolve(params).ok(),
        _ => None,
    };
    let [length, width] = [recipe.length, recipe.width].map(|size| size.resolve(params).ok());
    scalar_list(&SCALARS, [length, width, depth])
}

fn apply_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    _def: &PartFeatureDefinition,
    request: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    edit_with_args(doc, eval, request, &SCALARS)
}
