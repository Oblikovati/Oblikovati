// SPDX-License-Identifier: GPL-2.0-only
//! Freeform Subdivide: a grid of new faces in each selected face.
use super::insert_edge::MODES;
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
    surfacing::subd::FaceDivision,
};
use serde_json::{Value, json};

pub(crate) const KIND: &str = "freeformSubdivide";
const FACES: &str = "faces";
const WIDTH: &str = "width";
const LENGTH: &str = "length";
/// The mode Exact: the surface goes through the same points as before.
const EXACT: &str = "exact";

const DEFAULT_PARTS: usize = 2;

pub(crate) const ARGS: ArgTable = ArgTable {
    text: &["body"],
    integer: &[WIDTH, LENGTH],
    boolean: &[EXACT],
    list: &[FACES],
    ..NO_ARGS
};

const SECTIONS: &[SectionBlueprint] = &[open_section(
    "freeform_subdivide",
    "Subdivide",
    &[
        picks(FACES, "Faces", SelectorKind::Face, 1, None),
        choice("mode", "Insertion Mode", MODES, "Simple"),
        quantity(WIDTH, "Width", Dimension::Unitless, "2"),
        quantity(LENGTH, "Length", Dimension::Unitless, "2"),
    ],
)];

pub(crate) const SPEC: PartSliceSpec = edit_slice(
    EditCommand {
        command_id: "Freeform.Subdivide",
        label: "Subdivide",
        alias: "FFSD",
        primary_word: "FREEFORMSUBDIVIDE",
        syntax: "FREEFORMSUBDIVIDE (faces) [width] [length]",
        prompt: "Select faces",
    },
    SECTIONS,
    show,
    request,
);

fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let (id, faces) = CagePart::Face.picked(input, FACES)?;
    let args = json!({
        "body": format!("#{id}"),
        FACES: faces,
        WIDTH: input.count(WIDTH)?,
        LENGTH: input.count(LENGTH)?,
        EXACT: input.choice("mode")? == MODES[1],
    });
    Ok(PanelRequest::feature(KIND, args))
}

fn show(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some((cage, CageEdit::DivideFaces { faces, division })) = edit_of(def) else {
        return InitialPanelValues::new();
    };
    panel_map([
        (FACES, CagePart::Face.shown(cage, faces)),
        (
            "mode",
            choice_value(MODES[usize::from(division.keeps_surface)]),
        ),
        (WIDTH, expr_val(division.parts[0] as f64, "")),
        (LENGTH, expr_val(division.parts[1] as f64, "")),
    ])
}

/// Divide faces of a subdivision body into grids.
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
    let count = |key| source.count(key, DEFAULT_PARTS);
    Ok(CageEdit::DivideFaces {
        faces: numbers(source, FACES)?,
        division: FaceDivision {
            parts: [count(WIDTH)?, count(LENGTH)?],
            keeps_surface: source.switch(EXACT, false)?,
        },
    })
}
