// SPDX-License-Identifier: GPL-2.0-only
//! Freeform Weld Vertices: the selected vertices become one, or one for each near group.
use super::{
    super::source_args::SourceArgs,
    EditCommand,
    parts::{CagePart, add_edited_cage, edit_of, edit_slice, numbers},
};
use crate::{
    feature::surfacing_feature::CageEdit,
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, contract::fields_of},
        field::{choice, picks, quantity},
        panel_input::{PanelInput, PanelRequest},
        spec::{open_section, prelude::*},
    },
    surfacing::subd::VertexWeld,
};
use oblikovati_api::wire::featureargs;
use serde_json::{Value, json};

pub(crate) const KIND: &str = "freeformWeldVertices";
pub(crate) const COMMAND: &str = "Freeform.WeldVertices";
const VERTICES: &str = "vertices";
const MODE: &str = "mode";
const TOLERANCE: &str = "tolerance";

/// The tolerance when the request gives none.
const DEFAULT_TOLERANCE_CM: f64 = 0.001;
const NAMES: [(&str, &str); 3] = [
    ("Vertex to Vertex", "vertex"),
    ("Vertex to Midpoint", "midpoint"),
    ("Weld to Tolerance", "tolerance"),
];

pub(crate) const ARGS: ArgTable = ArgTable::of(fields_of::<featureargs::FreeformWeldVertices>);

const SECTIONS: &[SectionBlueprint] = &[open_section(
    "freeform_weld_vertices",
    "Weld Vertices",
    &[
        picks(VERTICES, "Vertices", SelectorKind::Vertex, 2, None),
        choice(
            MODE,
            "Mode",
            &[NAMES[0].0, NAMES[1].0, NAMES[2].0],
            NAMES[0].0,
        ),
        quantity(TOLERANCE, "Tolerance", Dimension::Length, "0.010 mm"),
    ],
)];

pub(crate) const SPEC: PartSliceSpec = edit_slice(
    EditCommand {
        command_id: COMMAND,
        label: "Weld Vertices",
        alias: "FFWV",
        primary_word: "FREEFORMWELD",
        syntax: "FREEFORMWELD (vertices) [mode]",
        prompt: "Select vertices",
    },
    SECTIONS,
    show,
    request,
);

/// Only one mode has a tolerance.
pub(crate) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    field != TOLERANCE || values.get(MODE) == Some(&choice_value(NAMES[2].0))
}

fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let (id, vertices) = CagePart::Vertex.picked(input, VERTICES)?;
    let mode = input.choice_as(MODE, &NAMES)?;
    let mut args = json!({ "body": format!("#{id}"), VERTICES: vertices, MODE: mode });
    match mode == NAMES[2].1 {
        true => args[TOLERANCE] = json!(input.expression(TOLERANCE)?),
        false => input.not_applicable(&[TOLERANCE]),
    }
    Ok(PanelRequest::feature(KIND, args))
}

fn show(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some((cage, CageEdit::WeldVertices { vertices, weld })) = edit_of(def) else {
        return InitialPanelValues::new();
    };
    let (mode, tolerance) = match weld {
        VertexWeld::ToLast => (0, None),
        VertexWeld::ToMiddle => (1, None),
        VertexWeld::Within { tolerance_cm } => (2, Some(*tolerance_cm)),
    };
    let mut shown = panel_map([
        (VERTICES, CagePart::Vertex.shown(cage, vertices)),
        (MODE, choice_value(NAMES[mode].0)),
    ]);
    if let Some(tolerance) = tolerance {
        shown.extend(panel_map([(TOLERANCE, expr_val(tolerance, "cm"))]));
    }
    shown
}

/// Weld vertices of a subdivision body.
pub(crate) fn add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let source = SourceArgs { args, kind: KIND };
    let edit = read(doc, source)?;
    add_edited_cage((doc, eval), source, edit)
}

fn read(doc: &PartDocument, source: SourceArgs<'_>) -> Result<CageEdit, DomainError> {
    let mode = match source.text(MODE) {
        None => NAMES[0].1,
        Some(_) => source.choice(MODE, &NAMES)?,
    };
    let weld = match NAMES.iter().position(|(_, name)| *name == mode) {
        Some(2) => VertexWeld::Within {
            tolerance_cm: tolerance(doc, source)?,
        },
        _ if source.text(TOLERANCE).is_some() => {
            let expected = format!("no value in the mode {mode:?}");
            return Err(wire_err(source.label(TOLERANCE), expected));
        }
        Some(1) => VertexWeld::ToMiddle,
        _ => VertexWeld::ToLast,
    };
    let vertices = numbers(source, VERTICES)?;
    Ok(CageEdit::WeldVertices { vertices, weld })
}

fn tolerance(doc: &PartDocument, source: SourceArgs<'_>) -> Result<f64, DomainError> {
    match source.text(TOLERANCE) {
        Some(_) => source.length(doc, TOLERANCE),
        None => Ok(DEFAULT_TOLERANCE_CM),
    }
}
