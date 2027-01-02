// SPDX-License-Identifier: GPL-2.0-only
//! Tube Flange: a round surface that starts at its contact line, and a flange (#4405).
use super::{
    super::{
        SurfacingSliceConfig,
        curve_line::CONTACT_CURVES,
        panel_parts::{RESET, choice, quantity, toggle},
        source_args::SourceArgs,
        surfacing_slice_spec,
    },
    ENDS, TRIMS, chosen,
    directions::{self, shown_vector, vector_arg, vector_fields},
    one_side::{add_one_side, shown_one_side},
    range_fields::{self, RANGE, add_range, range_fields},
    rolled_edge,
    side_fields::{self, flange_args, flange_fields, section_args, section_fields},
    side_names::TUBE,
    stations::{self, VARIABLE, VARIABLES, rows_field},
    trim_name,
};
use crate::{
    features::{
        add_registry::AddedFeature,
        arg_edit::edit_with_args,
        arg_schema::{ArgTable, NO_ARGS},
        field::picks,
        panel_input::{PanelInput, PanelRequest},
        spec::{open_section, prelude::*},
    },
    surfacing::fillets_blends::edge_roll::{RollEnd, RollStart},
};
use oblikovati_api::wire::featureargs::{KIND_TUBE_FLANGE, TubeFlange};
use serde_json::{Value, json};

pub(crate) const COMMAND: &str = "Surface.TubeFlange";
const FLIP_TUBE: &str = "flipTube";
const FLIP_FLANGE: &str = "flipFlange";
const PULL: &str = "pullDirection";
const TRIM: &str = "trimType";

const VECTOR: [FieldBlueprint; 3] = vector_fields("Pull Vector");
const SECTION: [FieldBlueprint; 6] = section_fields(&TUBE, "10 mm", "1");
const FLANGE: [FieldBlueprint; 4] = flange_fields(&TUBE, &[ENDS[0].0, ENDS[2].0]);
const RANGES: [FieldBlueprint; 3] =
    range_fields(&RANGE, ["Modify Range", "Range Start", "Range End"]);

const PANEL: &[SectionBlueprint] = &[
    open_section(
        "tube_flange_tube",
        "Tube",
        &[
            picks(CONTACT_CURVES, "Curves", SelectorKind::Edge, 1, None),
            SECTION[0],
            SECTION[1],
            SECTION[2],
            SECTION[3],
            SECTION[4],
            SECTION[5],
            toggle(FLIP_TUBE, "Flip Tube", false),
        ],
    ),
    open_section(
        "tube_flange_flange",
        "Flange",
        &[
            FLANGE[0],
            FLANGE[1],
            FLANGE[2],
            quantity(
                TUBE.angles[1].id,
                TUBE.angles[1].label,
                Dimension::Angle,
                "5 deg",
            ),
            VECTOR[0],
            VECTOR[1],
            VECTOR[2],
            FLANGE[3],
            toggle(FLIP_FLANGE, "Flip Flange", false),
        ],
    ),
    SectionBlueprint {
        id: "tube_flange_range",
        title: "Tube Flange Range",
        collapsed: true,
        fields: &RANGES,
    },
    open_section(
        "tube_flange_options",
        "Control Options",
        &[
            choice(
                VARIABLE,
                "Variable",
                &[VARIABLES[0].0, VARIABLES[1].0, VARIABLES[2].0],
                VARIABLES[0].0,
            ),
            rows_field(0),
            rows_field(1),
            rows_field(2),
            choice(TRIM, "Trim Type", &[TRIMS[0].0, TRIMS[1].0], TRIMS[0].0),
            RESET,
        ],
    ),
];

pub(crate) const TUBE_FLANGE_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: COMMAND,
    label: "Tube Flange",
    tab: "Surface",
    category: "Create",
    alias: "TFL",
    primary_word: "TUBEFLANGE",
    aliases: &[],
    syntax: "TUBEFLANGE (curves on a surface)",
    prompt: "Pick input surface curves.",
    options: &[],
    button_style: SMALL_ICON_BUTTON,
    min_picks: 1,
    sections: PANEL,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit: show,
    scalars: |_, _| Vec::new(),
    apply_edit: |doc, eval, _, request| edit_with_args(doc, eval, request, &[]),
    panel_request: request,
});

pub(crate) const TUBE_FLANGE_ARGS: ArgTable = ArgTable {
    number: &[RANGE.ends[0], RANGE.ends[1]],
    list: &[CONTACT_CURVES, PULL],
    object: &["section", "flange", "structure"],
    choice: &[
        (VARIABLE, &[VARIABLES[0].1, VARIABLES[1].1, VARIABLES[2].1]),
        (TRIM, &[TRIMS[0].1, TRIMS[1].1]),
    ],
    ..NO_ARGS
};

/// True when the panel shows `field`.
pub(crate) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    let is_draft = chosen(values, TUBE.end.id, ENDS[0].0) == ENDS[2].0;
    side_fields::is_shown(&TUBE, field, values)
        .or_else(|| directions::is_shown(field, is_draft, values))
        .or_else(|| stations::is_shown(field, values))
        .or_else(|| range_fields::is_shown(&RANGE, field, values))
        .unwrap_or(true)
}

fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let mut args = json!({
        CONTACT_CURVES: input.curves(CONTACT_CURVES)?,
        "section": section_args(input, &TUBE)?,
        "flange": flange_args(input, &TUBE)?,
        VARIABLE: input.choice_as(VARIABLE, &VARIABLES)?,
        TRIM: input.choice_as(TRIM, &TRIMS)?,
    });
    args["section"]["flip"] = json!(input.toggle(FLIP_TUBE)?);
    args["flange"]["flip"] = json!(input.toggle(FLIP_FLANGE)?);
    args[PULL] = vector_arg(input, args["flange"]["type"] == ENDS[2].1)?;
    add_range(input, &RANGE, &mut args)?;
    stations::add_side_stations(input, &mut args)?;
    Ok(PanelRequest::feature(KIND_TUBE_FLANGE, args))
}

fn show(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let Some(spec) = rolled_edge(def) else {
        return InitialPanelValues::new();
    };
    let mut shown = shown_one_side((def, doc), spec, &TUBE);
    let side = &spec.sides[0];
    if let RollEnd::Draft(pull) = side.flange.end {
        shown.extend(shown_vector(pull));
    }
    shown.extend(panel_map([
        (FLIP_TUBE, PanelValue::Toggle(side.section.flip)),
        (FLIP_FLANGE, PanelValue::Toggle(side.flange.flip)),
        (TRIM, choice_value(trim_name(spec.trim))),
    ]));
    shown
}

/// Make a tube and a flange along curves on a surface or along its edges.
pub(crate) fn add_tube_flange(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let kind = KIND_TUBE_FLANGE;
    let request: TubeFlange =
        serde_json::from_value(args.clone()).map_err(|cause| wire_err(kind, cause))?;
    let source = SourceArgs { args, kind };
    let start = (RollStart::Contact, pull_of(source)?);
    let picked = ("TubeFlange", request.contact_curves.as_deref());
    add_one_side((doc, eval), (source, &TUBE), picked, start)
}

/// The pull direction of a draft angle. Another flange would not use it.
fn pull_of(source: SourceArgs<'_>) -> Result<Option<[f64; 3]>, DomainError> {
    let pull = source.vector(PULL)?;
    let is_draft = source.args["flange"]["type"] == ENDS[2].1;
    match pull {
        Some(vector) if !is_draft => Err(wire_err(
            format!("{} {vector:?}", source.label(PULL)),
            "no vector: only the flange type draftAngle has a pull direction",
        )),
        _ => Ok(pull),
    }
}
