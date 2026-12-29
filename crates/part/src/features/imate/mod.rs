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
    hydrate_recipe(&imate.recipe())
}

fn hydrate_recipe(s: &crate::feature::imate::IMateRecipe) -> InitialPanelValues {
    let text = |v: &str| PanelValue::Text(v.to_owned());
    let limit = |on, v: &str| text(if on { v } else { "" });
    let (_, solution) = wire_add::names_of(s);
    panel_map([
        ("face", face_values(std::slice::from_ref(&s.entity))),
        ("type", choice_value(wire_add::type_label(s))),
        ("solution", choice_value(solution)),
        ("offset", text(&s.offset)),
        ("angle", text(&s.angle)),
        ("ratio", text(&s.ratio)),
        ("maximum", limit(s.max_limit_enabled, &s.max_limit)),
        ("minimum", limit(s.min_limit_enabled, &s.min_limit)),
        ("matching", text(&s.matching_list.join(", "))),
        ("suppress", PanelValue::Toggle(s.suppressed)),
    ])
}

fn apply_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    _def: &PartFeatureDefinition,
    request: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let edited = edit_with_args(doc, eval, request, &[])?;
    if let PartFeatureDefinition::IMate(imate) = &edited {
        doc.set_suppressed(crate::feature::FeatureId(request.id), imate.suppressed())?;
    }
    Ok(edited)
}
