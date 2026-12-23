// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Modify.Mark`: sketch curves that mark the faces of a body (#4424).
mod panel;
mod wire_add;

use crate::{
    feature::mark::{MarkMethod, MarkType},
    features::{arg_edit::edit_with_args, spec::prelude::*},
};
pub(crate) use wire_add::{ARGS, wire_add};

/// The name that the previous host had for this kind; the contract has no name for it.
pub(crate) const KIND_MARK: &str = "mark";

pub(crate) const SPEC: PartSliceSpec = modify_slice_spec(ModifySliceConfig {
    command_id: "Modify.Mark",
    label: "Mark",
    alias: "MRK",
    primary_word: "MARK",
    aliases: &[],
    syntax: "MARK (sketch curves)...",
    prompt: "Select sketch geometry to mark on the body",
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

/// The panel shows a mark that has one sketch; an edit refuses a mark with more of them.
fn hydrate_edit(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::Mark(mark) = def else {
        return InitialPanelValues::new();
    };
    let sets = mark.geometry_sets().iter();
    let curves = sets.flat_map(|set| {
        let tag = |curve: &crate::sketch::SketchEntityId| {
            format!("sketch:{}/entity/{}", set.sketch.0, curve.0)
        };
        set.curves.iter().map(tag)
    });
    let kind = mark.geometry_sets().first().map(|set| set.mark_type);
    panel_map([
        ("curves", sel_val(curves.collect())),
        (
            "type",
            choice_value(MarkType::label(kind.unwrap_or_default())),
        ),
        ("method", choice_value(MarkMethod::label(mark.method()))),
        ("faces", face_values(mark.faces())),
        ("body", body_values([mark.body()])),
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
