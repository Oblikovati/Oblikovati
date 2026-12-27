// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Manage.IMate`: a constraint that a part takes along (#4424).
mod panel;
mod wire_add;

use crate::features::{arg_edit::edit_with_args, spec::prelude::*};
pub(crate) use wire_add::{ARGS, wire_add};

/// The name that the previous host had for this kind; the contract has no name for it.
pub(crate) const KIND_IMATE: &str = "iMate";

pub(crate) const SPEC: PartSliceSpec = modify_slice_spec(ModifySliceConfig {
    command_id: "Manage.IMate",
    label: "Create iMate",
    alias: "IMT",
    primary_word: "IMATE",
    aliases: &["CREATEIMATE", "Part.CreateIMate"],
    syntax: "IMATE (face)",
    prompt: "Select a face for the iMate",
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

fn hydrate_edit(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::IMate(imate) = def else {
        return InitialPanelValues::new();
    };
    let shown = imate.recipe();
    let text = |value: &str| PanelValue::Text(value.to_owned());
    let limit = |enabled, value: &str| text(if enabled { value } else { "" });
    let (_, solution) = wire_add::names_of(&shown);
    panel_map([
        ("face", face_values(std::slice::from_ref(&shown.entity))),
        ("type", choice_value(wire_add::type_label(&shown))),
        ("solution", choice_value(solution)),
        ("offset", text(&shown.offset)),
        ("angle", text(&shown.angle)),
        ("ratio", text(&shown.ratio)),
        ("maximum", limit(shown.max_limit_enabled, &shown.max_limit)),
        ("minimum", limit(shown.min_limit_enabled, &shown.min_limit)),
        ("matching", text(&shown.matching_list.join(", "))),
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
