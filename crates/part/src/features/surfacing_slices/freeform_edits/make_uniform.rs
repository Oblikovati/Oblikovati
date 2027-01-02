// SPDX-License-Identifier: GPL-2.0-only
//! Freeform Make Uniform: equal distances between the edges of a body.
use super::{
    super::{
        panel_parts::{shown_surfaces, surfaces},
        source_args::SourceArgs,
    },
    EditCommand,
    parts::{add_edited_cage, edit_slice},
};
use crate::{
    feature::surfacing_feature::CageEdit,
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, contract::fields_of},
        panel_input::{PanelInput, PanelRequest},
        spec::{open_section, prelude::*},
    },
};
use oblikovati_api::wire::featureargs;
use serde_json::{Value, json};

pub(crate) const KIND: &str = "freeformMakeUniform";

pub(crate) const ARGS: ArgTable = ArgTable::of(fields_of::<featureargs::FreeformMakeUniform>);

const SECTIONS: &[SectionBlueprint] = &[open_section(
    "freeform_make_uniform",
    "Make Uniform",
    &[surfaces("Bodies", 1, 1)],
)];

pub(crate) const SPEC: PartSliceSpec = edit_slice(
    EditCommand {
        command_id: "Freeform.MakeUniform",
        label: "Make Uniform",
        alias: "FFMU",
        primary_word: "FREEFORMUNIFORM",
        syntax: "FREEFORMUNIFORM (body)",
        prompt: "Select a freeform body",
    },
    SECTIONS,
    |def, _| panel_map([("surfaces", shown_surfaces(def))]),
    request,
);

fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    input.single_pick("surfaces")?;
    let body = input.surfaces("surfaces")?.remove(0);
    Ok(PanelRequest::feature(KIND, json!({ "body": body })))
}

/// Give the edges of a subdivision body equal distances.
pub(crate) fn add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let source = SourceArgs { args, kind: KIND };
    let edit = CageEdit::MakeUniform;
    add_edited_cage((doc, eval), source, edit)
}
