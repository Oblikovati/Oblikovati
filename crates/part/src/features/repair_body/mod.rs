// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Part.RepairBodies`: stitch, turn, or heal the faces of a body
//! (#4424).
mod panel;
mod wire_add;

use crate::{
    feature::repair_bodies::RepairBodyOperation as Operation,
    features::{arg_edit::edit_with_args, spec::prelude::*},
};
pub(crate) use wire_add::{ARGS, wire_add};

/// The name that the previous host had for this kind; the contract has no name for it.
pub(crate) const KIND_REPAIR_BODIES: &str = "repairBodies";

pub(crate) const SPEC: PartSliceSpec = modify_slice_spec(ModifySliceConfig {
    command_id: "Part.RepairBodies",
    label: "Repair Bodies",
    alias: "RPR",
    primary_word: "REPAIRBODIES",
    aliases: &[],
    syntax: "REPAIRBODIES (body)",
    prompt: "Select a body to repair",
    options: &[],
    button_style: LARGE_ICON_BUTTON,
    sections: panel::SECTIONS,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit,
    scalars: |_, _| Vec::new(),
    apply_edit,
    panel_request: panel::panel_request,
});

/// The panel shows a feature with one operation; an edit refuses other ones.
fn hydrate_edit(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::RepairBodies(repair) = def else {
        return InitialPanelValues::new();
    };
    let (operation, tolerance) = match repair.operations() {
        [Operation::StitchBody { tolerance_cm, .. }] => (panel::STITCH, *tolerance_cm),
        [Operation::ReverseNormalLump] => (panel::REVERSE, wire_add::DEFAULT_TOLERANCE_CM),
        [Operation::HealErrors { .. }] => (panel::HEAL, wire_add::DEFAULT_TOLERANCE_CM),
        _ => return InitialPanelValues::new(),
    };
    panel_map([
        ("body", body_values([repair.source_body()])),
        ("operation", choice_value(operation)),
        ("tolerance", expr_val(tolerance, "cm")),
    ])
}

fn apply_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    _def: &PartFeatureDefinition,
    request: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    edit_with_args(doc, eval, request, &[])
}
