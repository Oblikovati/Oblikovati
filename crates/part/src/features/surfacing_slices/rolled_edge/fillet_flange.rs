// SPDX-License-Identifier: GPL-2.0-only
//! Fillet Flange: a fillet against a wall through the edge of a panel, and a flange (#4405).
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
    one_side::{CHAIN, SHOW_WALL, add_one_side, shown_one_side},
    range_fields::{self, RANGE, add_range, range_fields},
    roll_args::{SizeUnit, law_arg, refuse_flange_flip},
    rolled_edge,
    side_fields::{self, flange_args, flange_fields, section_args, section_fields},
    side_names::FILLET,
    stations::{self, TABLES, VARIABLE, VARIABLES, rows_field},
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
    surfacing::fillets_blends::{
        FilletTrimType,
        edge_roll::{RollStart, RollWall, WallDirection},
    },
};
use oblikovati_api::wire::featureargs::{FilletFlange, KIND_FILLET_FLANGE};
use serde_json::{Value, json};

pub(crate) const COMMAND: &str = "Surface.FilletFlange";
const WALL_TYPE: &str = "wallType";
pub(super) const WALL_ANGLE: &str = "wallAngle";
const WALL_DIRECTION: &str = "wallDirection";
const FLIP_WALL: &str = "flipWall";
const SHIFT: &str = "shiftMethod";
const FLIP_FILLET: &str = "flipFillet";
const TRIM: &str = "autoTrim";

/// Panel text and API name; the first value is the default.
const WALLS: [(&str, &str); 2] = [("Normal", "normal"), ("Draft", "draft")];
/// The other method, which moves the fillet only, has no function yet.
const SHIFTS: [(&str, &str); 1] = [("Flange+Fillet", "flangeAndFillet")];

const VECTOR: [FieldBlueprint; 3] = vector_fields("Draft Vector");
const SECTION: [FieldBlueprint; 6] = section_fields(&FILLET, "10 mm", "1");
const RANGES: [FieldBlueprint; 3] =
    range_fields(&RANGE, ["Modify Range", "Range Start", "Range End"]);

const PANEL: &[SectionBlueprint] = &[
    open_section(
        "fillet_flange_wall",
        "Wall",
        &[
            picks(CONTACT_CURVES, "Edges", SelectorKind::Edge, 1, None),
            choice(
                WALL_TYPE,
                "Wall Type",
                &[WALLS[0].0, WALLS[1].0],
                WALLS[0].0,
            ),
            VECTOR[0],
            VECTOR[1],
            VECTOR[2],
            quantity(WALL_ANGLE, "Wall Angle", Dimension::Angle, "0 deg"),
            toggle(FLIP_WALL, "Flip Wall", false),
            choice(SHIFT, "Shift Method", &[SHIFTS[0].0], SHIFTS[0].0),
        ],
    ),
    open_section(
        "fillet_flange_fillet",
        "Fillet",
        &[
            SECTION[0],
            SECTION[1],
            SECTION[2],
            SECTION[3],
            SECTION[4],
            SECTION[5],
            toggle(FLIP_FILLET, "Flip Fillet", false),
        ],
    ),
    open_section(
        "fillet_flange_flange",
        "Flange",
        &flange_fields(&FILLET, &[ENDS[0].0, ENDS[1].0]),
    ),
    SectionBlueprint {
        id: "fillet_flange_range",
        title: "Fillet Flange Range",
        collapsed: true,
        fields: &RANGES,
    },
    open_section(
        "fillet_flange_options",
        "Control Options",
        &[
            choice(
                VARIABLE,
                "Variable",
                &[
                    VARIABLES[0].0,
                    VARIABLES[1].0,
                    VARIABLES[2].0,
                    VARIABLES[3].0,
                ],
                VARIABLES[0].0,
            ),
            rows_field(0),
            rows_field(1),
            rows_field(2),
            rows_field(3),
            toggle(CHAIN, "Chain Select", false),
            toggle(SHOW_WALL, "Show Wall", false),
            toggle(TRIM, "Auto Trim", false),
            RESET,
        ],
    ),
];

pub(crate) const FILLET_FLANGE_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: COMMAND,
    label: "Fillet Flange",
    tab: "Surface",
    category: "Create",
    alias: "FFL",
    primary_word: "FILLETFLANGE",
    aliases: &[],
    syntax: "FILLETFLANGE (edges of a surface)",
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

pub(crate) const FILLET_FLANGE_ARGS: ArgTable = ArgTable {
    number: &[RANGE.ends[0], RANGE.ends[1]],
    text: &[WALL_ANGLE],
    boolean: &[FLIP_WALL, SHOW_WALL, CHAIN],
    list: &[CONTACT_CURVES, WALL_DIRECTION, "wallAngleStations"],
    object: &["wallDirectionRef", "section", "flange", "structure"],
    choice: &[
        (WALL_TYPE, &[WALLS[0].1, WALLS[1].1]),
        (SHIFT, &[SHIFTS[0].1]),
        (
            VARIABLE,
            &[
                VARIABLES[0].1,
                VARIABLES[1].1,
                VARIABLES[2].1,
                VARIABLES[3].1,
            ],
        ),
        ("trimType", &[TRIMS[0].1, TRIMS[1].1]),
    ],
    // The draft does not follow a work axis yet; the vector gives the same direction.
    limited: &[("wallDirectionRef", &[])],
    ..NO_ARGS
};

/// True when the panel shows `field`.
pub(crate) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    let is_draft = chosen(values, WALL_TYPE, WALLS[0].0) == WALLS[1].0;
    side_fields::is_shown(&FILLET, field, values)
        .or_else(|| directions::is_shown(field, is_draft, values))
        .or_else(|| stations::is_shown(field, values))
        .or_else(|| range_fields::is_shown(&RANGE, field, values))
        .unwrap_or(true)
}

fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let mut args = json!({
        CONTACT_CURVES: input.curves(CONTACT_CURVES)?,
        SHIFT: input.choice_as(SHIFT, &SHIFTS)?,
        VARIABLE: input.choice_as(VARIABLE, &VARIABLES)?,
        "trimType": TRIMS[usize::from(input.toggle(TRIM)?)].1,
        SHOW_WALL: input.toggle(SHOW_WALL)?,
        CHAIN: input.toggle(CHAIN)?,
        "section": section_args(input, &FILLET)?,
        "flange": flange_args(input, &FILLET)?,
    });
    args["section"]["flip"] = json!(input.toggle(FLIP_FILLET)?);
    add_wall(input, &mut args)?;
    add_range(input, &RANGE, &mut args)?;
    stations::add_side_stations(input, &mut args)?;
    Ok(PanelRequest::feature(KIND_FILLET_FLANGE, args))
}

fn add_wall(input: &mut PanelInput<'_>, args: &mut Value) -> Result<(), DomainError> {
    let wall = input.choice_as(WALL_TYPE, &WALLS)?;
    args[WALL_TYPE] = json!(wall);
    args[WALL_DIRECTION] = vector_arg(input, wall == WALLS[1].1)?;
    args[WALL_ANGLE] = json!(input.expression(WALL_ANGLE)?);
    args[FLIP_WALL] = json!(input.toggle(FLIP_WALL)?);
    let constant = args[WALL_ANGLE].clone();
    args[TABLES[3].field] = TABLES[3].args(input, &constant)?;
    Ok(())
}

fn show(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let Some(spec) = rolled_edge(def) else {
        return InitialPanelValues::new();
    };
    let mut shown = shown_one_side((def, doc), spec, &FILLET);
    let side = &spec.sides[0];
    if let RollStart::Wall(wall) = &side.start {
        let stations = TABLES[3].shown((def, doc), &wall.angle);
        shown.extend(shown_wall(wall));
        shown.insert(TABLES[3].field.into(), stations);
    }
    let is_trimmed = spec.trim == FilletTrimType::Automatic;
    shown.extend(panel_map([
        (FLIP_FILLET, PanelValue::Toggle(side.section.flip)),
        (CHAIN, PanelValue::Toggle(spec.chain)),
        (SHOW_WALL, PanelValue::Toggle(spec.show_wall)),
        (TRIM, PanelValue::Toggle(is_trimmed)),
    ]));
    shown
}

fn shown_wall(wall: &RollWall) -> InitialPanelValues {
    let (kind, vector) = match wall.direction {
        WallDirection::Normal => (WALLS[0].0, None),
        WallDirection::Draft(vector) => (WALLS[1].0, Some(vector)),
    };
    let mut shown = panel_map([
        (WALL_TYPE, choice_value(kind)),
        (WALL_ANGLE, expr_val(wall.angle.value(), "deg")),
        (FLIP_WALL, PanelValue::Toggle(wall.flip)),
        (SHIFT, choice_value(SHIFTS[0].0)),
    ]);
    shown.extend(vector.map(shown_vector).into_iter().flatten());
    shown
}

/// The wall through the edges. A direction and a draft need each other.
fn wall_of(doc: &PartDocument, source: SourceArgs<'_>) -> Result<RollWall, DomainError> {
    let given = source.vector(WALL_DIRECTION)?;
    let is_draft = source.choice_or_first(WALL_TYPE, &WALLS)? == WALLS[1].1;
    let direction = match (is_draft, given) {
        (true, Some(vector)) => WallDirection::Draft(vector),
        (false, None) => WallDirection::Normal,
        _ => {
            let label = format!("{} {given:?}", source.label(WALL_DIRECTION));
            return Err(wire_err(
                label,
                "a vector for the wall type draft, and only for it",
            ));
        }
    };
    Ok(RollWall {
        direction,
        angle: law_arg(doc, source, (WALL_ANGLE, Some(0.0)), SizeUnit::Degrees)?,
        flip: source.args[FLIP_WALL] == true,
    })
}

/// Make a fillet and a flange along edges or along curves on a surface.
pub(crate) fn add_fillet_flange(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let kind = KIND_FILLET_FLANGE;
    let request: FilletFlange =
        serde_json::from_value(args.clone()).map_err(|cause| wire_err(kind, cause))?;
    let source = SourceArgs { args, kind };
    refuse_flange_flip(source, &FILLET)?;
    source.choice_or_first(SHIFT, &SHIFTS)?;
    let wall = RollStart::Wall(wall_of(doc, source)?);
    let picked = ("FilletFlange", request.contact_curves.as_deref());
    add_one_side((doc, eval), (source, &FILLET), picked, (wall, None))
}
