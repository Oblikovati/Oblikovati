// SPDX-License-Identifier: GPL-2.0-only
//! Vertical `FeatureSlice` for `Modify.DirectEdit` (alias `"DE"`) (#3918).

mod edit;
mod panel;
mod wire_add;

use self::{edit::apply_edit, panel::FIELDS};
use crate::{feature::direct_edit::DirectEditOperationKind, features::spec::prelude::*};
pub(crate) use panel::{panel_request, primary_quantity};
pub(crate) use wire_add::{ARGS, wire_add};

const SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "direct_edit",
    title: "Direct Edit",
    collapsed: false,
    fields: FIELDS,
}];

pub(crate) const SPEC: PartSliceSpec = modify_slice_spec(ModifySliceConfig {
    command_id: "Modify.DirectEdit",
    label: "Direct Edit",
    alias: "DE",
    primary_word: "DIRECTEDIT",
    aliases: &["DIRECT"],
    syntax: "DIRECTEDIT (body or faces) [Move|Size|Scale|Rotate|Delete] <value>",
    prompt: "Select solid or faces for direct edit operation",
    options: &["Move", "Size", "Scale", "Rotate", "Delete"],
    button_style: LARGE_ICON_BUTTON,
    sections: SECTIONS,
    primary_quantity_id: Some("scale"),
    require_positive_primary: false,
    hydrate_edit,
    scalars,
    apply_edit,
    panel_request,
});

fn primary_scalar(kind: &DirectEditOperationKind) -> (&'static str, &'static str, f64) {
    match kind {
        DirectEditOperationKind::Scale { uniform, .. } => ("Scale Factor", "", *uniform),
        DirectEditOperationKind::Move { translation, .. } => ("Move X", "cm", translation[0]),
        DirectEditOperationKind::Size { offset, .. } => ("Offset", "cm", *offset),
        DirectEditOperationKind::Rotate { angle_deg, .. } => ("Angle", "deg", *angle_deg),
        DirectEditOperationKind::Delete { faces } => ("Deleted Faces", "", faces.len() as f64),
    }
}

fn hydrate_edit(def: &PartFeatureDefinition, _doc: &PartDocument) -> InitialPanelValues {
    let PartFeatureDefinition::DirectEdit(d) = def else {
        return InitialPanelValues::new();
    };
    match d.operations() {
        [only] => panel::shown_values(&d.recipe().body, &only.kind),
        _ => InitialPanelValues::new(),
    }
}

fn scalars(def: &PartFeatureDefinition, _params: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::DirectEdit(d) = def else {
        return Vec::new();
    };
    let Some(first) = d.operations().first() else {
        return Vec::new();
    };
    let (label, unit, value) = primary_scalar(&first.kind);
    vec![scalar(0, label, unit, value)]
}
