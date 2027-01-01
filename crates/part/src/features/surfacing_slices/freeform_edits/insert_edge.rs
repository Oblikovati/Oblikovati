// SPDX-License-Identifier: GPL-2.0-only
//! Freeform Insert Edge: new edges beside the selected edges.
use super::{
    super::source_args::SourceArgs,
    EditCommand,
    parts::{CagePart, add_edited_cage, edit_of, edit_slice, numbers},
};
use crate::{
    feature::surfacing_feature::CageEdit,
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, NO_ARGS},
        field::{choice, picks, quantity},
        panel_input::{PanelInput, PanelRequest},
        spec::{open_section, prelude::*},
    },
    surfacing::subd::EdgeInsertion,
};
use serde_json::{Value, json};

pub(crate) const KIND: &str = "freeformInsertEdge";
const EDGES: &str = "edges";
const LOCATION: &str = "location";
const BOTH_SIDES: &str = "bothSides";
/// The mode Exact: the surface goes through the same points as before.
const EXACT: &str = "exact";

const DEFAULT_LOCATION: f64 = 0.5;
const SIDES: &[&str] = &["Single", "Both"];
pub(super) const MODES: &[&str] = &["Simple", "Exact"];

pub(crate) const ARGS: ArgTable = ArgTable {
    text: &["body"],
    number: &[LOCATION],
    boolean: &[BOTH_SIDES, EXACT],
    list: &[EDGES],
    ..NO_ARGS
};

const SECTIONS: &[SectionBlueprint] = &[open_section(
    "freeform_insert_edge",
    "Insert Edge",
    &[
        picks(EDGES, "Edges", SelectorKind::Edge, 1, None),
        quantity(LOCATION, "Location", Dimension::Unitless, "0.5"),
        choice("side", "Insert Side", SIDES, "Single"),
        choice("mode", "Insertion Mode", MODES, "Simple"),
    ],
)];

pub(crate) const SPEC: PartSliceSpec = edit_slice(
    EditCommand {
        command_id: "Freeform.InsertEdge",
        label: "Insert Edge",
        alias: "FFIE",
        primary_word: "FREEFORMINSERTEDGE",
        syntax: "FREEFORMINSERTEDGE (edges) [location]",
        prompt: "Select edges",
    },
    SECTIONS,
    show,
    request,
);

fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let (id, edges) = CagePart::Edge.picked(input, EDGES)?;
    let args = json!({
        "body": format!("#{id}"),
        EDGES: edges,
        LOCATION: input.number(LOCATION)?,
        BOTH_SIDES: input.choice("side")? == SIDES[1],
        EXACT: input.choice("mode")? == MODES[1],
    });
    Ok(PanelRequest::feature(KIND, args))
}

fn show(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some((cage, CageEdit::InsertEdges { edges, insertion })) = edit_of(def) else {
        return InitialPanelValues::new();
    };
    panel_map([
        (EDGES, CagePart::Edge.shown(cage, edges)),
        (LOCATION, expr_val(insertion.location, "")),
        (
            "side",
            choice_value(SIDES[usize::from(insertion.is_on_both_sides)]),
        ),
        (
            "mode",
            choice_value(MODES[usize::from(insertion.keeps_surface)]),
        ),
    ])
}

/// Put new edges beside edges of a subdivision body.
pub(crate) fn add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let source = SourceArgs { args, kind: KIND };
    let edit = read(source)?;
    add_edited_cage((doc, eval), source, edit)
}

fn read(source: SourceArgs<'_>) -> Result<CageEdit, DomainError> {
    Ok(CageEdit::InsertEdges {
        edges: numbers(source, EDGES)?,
        insertion: EdgeInsertion {
            location: source.number(LOCATION, DEFAULT_LOCATION)?,
            is_on_both_sides: source.switch(BOTH_SIDES, false)?,
            keeps_surface: source.switch(EXACT, false)?,
            ..EdgeInsertion::MIDDLE
        },
    })
}
