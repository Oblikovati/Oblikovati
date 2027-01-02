// SPDX-License-Identifier: GPL-2.0-only
//! Panel Gap: two rolled edges with a gap between them, in one panel or between two (#4405).
use super::{
    super::{
        SurfacingSliceConfig,
        curve_input::shown_curves,
        curve_line::CurveLine,
        panel_parts::{RESET, choice, quantity, toggle},
        source_args::SourceArgs,
        surfacing_slice_spec,
    },
    ENDS, TRIMS,
    range_fields::{self, RangeFields, add_range, range_fields, shown_range},
    roll_args::{
        Part, SideArgs, SideLine, SidePicks, SizeUnit, add_rolled_edge, check_structure, law_arg,
        read_line, refuse_flange_flip,
    },
    rolled_edge,
    side_fields::{self, flange_args, flange_fields, section_args, section_fields, shown_side},
    side_names::{PRIMARY, SECONDARY, SideNames},
    trim_name, trim_of,
};
use crate::{
    features::{
        add_registry::AddedFeature,
        arg_edit::edit_with_args,
        arg_schema::ArgTable,
        field::picks,
        panel_input::{PanelInput, PanelRequest},
        shown_fields::selected_count,
        spec::{open_section, prelude::*},
    },
    surfacing::fillets_blends::{
        FilletTrimType,
        edge_roll::{
            RollGap, RollLaw, RollPiece, RollSide, RollStart, RollVariable, RollWall,
            RolledEdgeSpec, WallDirection,
        },
    },
};
use oblikovati_api::wire::featureargs::{KIND_PANEL_GAP, PanelGap};
use serde_json::{Value, json};

pub(crate) const COMMAND: &str = "Surface.PanelGap";
pub(crate) const PRIMARY_CURVES: &str = "primaryCurves";
pub(crate) const SECONDARY_CURVES: &str = "secondaryCurves";
const FLIP_SURFACE: &str = "flipSurfaceSide";
const FLIP_GAP: &str = "flipGapSide";
const POSITION: &str = "gapPosition";
pub(super) const DISTANCE: &str = "gapDistance";
const CLOSEOUT: &str = "closeoutFlanges";
const TRIM: &str = "trimType";

/// Panel text and API name; the first value is the default.
const POSITIONS: [(&str, &str); 2] = [
    ("Primary Side", "primarySide"),
    ("Centre line", "centerLine"),
];

/// A gap removes its part of the panel, if the user does not ask for the opposite.
const GAP_TRIMS: [(&str, &str); 2] = [TRIMS[1], TRIMS[0]];

const PRIMARY_RANGE: RangeFields = RangeFields {
    modify: "modifyPrimaryRange",
    ends: ["primaryRangeStart", "primaryRangeEnd"],
};
const SECONDARY_RANGE: RangeFields = RangeFields {
    modify: "modifySecondaryRange",
    ends: ["secondaryRangeStart", "secondaryRangeEnd"],
};
const SIDES: [(&SideNames, &RangeFields); 2] =
    [(&PRIMARY, &PRIMARY_RANGE), (&SECONDARY, &SECONDARY_RANGE)];

const FLANGE_ENDS: &[&str] = &[ENDS[0].0, ENDS[1].0];
const FIRST: [FieldBlueprint; 3] = range_fields(
    &PRIMARY_RANGE,
    [
        "Modify Primary Range",
        "Primary Range Start",
        "Primary Range End",
    ],
);
const SECOND: [FieldBlueprint; 3] = range_fields(
    &SECONDARY_RANGE,
    [
        "Modify Secondary Range",
        "Secondary Range Start",
        "Secondary Range End",
    ],
);

const PANEL: &[SectionBlueprint] = &[
    open_section(
        "panel_gap",
        "Fillets-Flanges",
        &[
            picks(
                PRIMARY_CURVES,
                "Primary Curves",
                SelectorKind::Edge,
                1,
                None,
            ),
            picks(
                SECONDARY_CURVES,
                "Secondary Curves",
                SelectorKind::Edge,
                0,
                None,
            ),
            toggle(FLIP_SURFACE, "Flip surface side", false),
            toggle(FLIP_GAP, "Flip gap side", false),
            choice(
                POSITION,
                "Gap Position",
                &[POSITIONS[0].0, POSITIONS[1].0],
                POSITIONS[0].0,
            ),
            quantity(DISTANCE, "Gap distance", Dimension::Length, "5 mm"),
            toggle(CLOSEOUT, "Closeout Flanges", false),
        ],
    ),
    open_section(
        "panel_gap_primary",
        "Primary Section",
        &section_fields(&PRIMARY, "5 mm", "0.5"),
    ),
    open_section(
        "panel_gap_secondary",
        "Secondary Section",
        &section_fields(&SECONDARY, "5 mm", "0.5"),
    ),
    open_section(
        "panel_gap_primary_flange",
        "Primary Flange",
        &flange_fields(&PRIMARY, FLANGE_ENDS),
    ),
    open_section(
        "panel_gap_secondary_flange",
        "Secondary Flange",
        &flange_fields(&SECONDARY, FLANGE_ENDS),
    ),
    SectionBlueprint {
        id: "panel_gap_range",
        title: "Fillet-Flange Range",
        collapsed: true,
        fields: &[
            FIRST[0], FIRST[1], FIRST[2], SECOND[0], SECOND[1], SECOND[2],
        ],
    },
    open_section(
        "panel_gap_options",
        "Control Options",
        &[
            choice(
                TRIM,
                "Trim Type",
                &[GAP_TRIMS[0].0, GAP_TRIMS[1].0],
                GAP_TRIMS[0].0,
            ),
            RESET,
        ],
    ),
];

pub(crate) const PANEL_GAP_SPEC: PartSliceSpec = surfacing_slice_spec(SurfacingSliceConfig {
    command_id: COMMAND,
    label: "Panel Gap",
    tab: "Surface",
    category: "Create",
    alias: "PGAP",
    primary_word: "PANELGAP",
    aliases: &[],
    syntax: "PANELGAP (curves on a surface) (edges of a second surface)",
    prompt: PRIMARY_PROMPT,
    options: &[],
    button_style: SMALL_ICON_BUTTON,
    min_picks: 1,
    sections: PANEL,
    primary_quantity_id: None,
    require_positive_primary: false,
    hydrate_edit: |def, _| show(def),
    scalars: |_, _| Vec::new(),
    apply_edit: |doc, eval, _, request| edit_with_args(doc, eval, request, &[]),
    panel_request: request,
});

const PRIMARY_PROMPT: &str = "Select primary surface curves.";

/// The secondary curves are not necessary: without them the gap divides one panel.
pub(crate) fn prompt(values: &InitialPanelValues) -> &'static str {
    match selected_count(PRIMARY_CURVES, values) {
        0 => PRIMARY_PROMPT,
        _ => "Select secondary surface curves, or click OK to divide the panel.",
    }
}

pub(crate) const PANEL_GAP_ARGS: ArgTable = ArgTable {
    integer: &["gapCheckSamples"],
    number: &[
        PRIMARY_RANGE.ends[0],
        PRIMARY_RANGE.ends[1],
        SECONDARY_RANGE.ends[0],
        SECONDARY_RANGE.ends[1],
    ],
    text: &[DISTANCE, "gapCheckThreshold"],
    boolean: &[FLIP_SURFACE, FLIP_GAP, CLOSEOUT, "gapCheck"],
    list: &[PRIMARY_CURVES, SECONDARY_CURVES, "gapStations"],
    object: &[
        PRIMARY.section[0],
        SECONDARY.section[0],
        PRIMARY.flange[0],
        SECONDARY.flange[0],
        "structure",
    ],
    choice: &[
        (POSITION, &[POSITIONS[0].1, POSITIONS[1].1]),
        (TRIM, &[TRIMS[0].1, TRIMS[1].1]),
    ],
    // The contract has no option that tells which stations the panel edits. The check of the gap
    // has no report yet.
    limited: &[
        ("gapStations", &[]),
        ("gapCheck", &["false"]),
        ("gapCheckSamples", &["0", "50"]),
        ("gapCheckThreshold", &["0.01 mm"]),
    ],
};

/// True when the panel shows `field`.
pub(crate) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    SIDES
        .iter()
        .find_map(|(names, range)| {
            side_fields::is_shown(names, field, values)
                .or_else(|| range_fields::is_shown(range, field, values))
        })
        .unwrap_or(true)
}

fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let has_second = selected_count(SECONDARY_CURVES, input.values()) > 0;
    input.not_applicable(&[SECONDARY_CURVES]);
    let mut args = json!({
        PRIMARY_CURVES: input.curves(PRIMARY_CURVES)?,
        FLIP_SURFACE: input.toggle(FLIP_SURFACE)?,
        FLIP_GAP: input.toggle(FLIP_GAP)?,
        POSITION: input.choice_as(POSITION, &POSITIONS)?,
        DISTANCE: input.expression(DISTANCE)?,
        CLOSEOUT: input.toggle(CLOSEOUT)?,
        TRIM: input.choice_as(TRIM, &TRIMS)?,
    });
    if has_second {
        args[SECONDARY_CURVES] = json!(input.curves(SECONDARY_CURVES)?);
    }
    add_sides(input, &mut args)?;
    Ok(PanelRequest::feature(KIND_PANEL_GAP, args))
}

fn add_sides(input: &mut PanelInput<'_>, args: &mut Value) -> Result<(), DomainError> {
    for (names, range) in SIDES {
        args[names.section[0]] = section_args(input, names)?;
        args[names.flange[0]] = flange_args(input, names)?;
        add_range(input, range, args)?;
    }
    Ok(())
}

fn show(def: &PartFeatureDefinition) -> InitialPanelValues {
    let Some((spec, gap)) = rolled_edge(def).and_then(|spec| Some((spec, spec.gap.as_ref()?)))
    else {
        return InitialPanelValues::new();
    };
    let is_other_side = !is_flipped(&spec.sides[0]);
    let mut shown = shown_gap(gap);
    shown.extend(panel_map([
        (FLIP_SURFACE, PanelValue::Toggle(is_other_side)),
        (TRIM, choice_value(trim_name(spec.trim))),
    ]));
    shown.extend(shown_lines(def, spec));
    for ((names, range), side) in SIDES.iter().zip(&spec.sides) {
        shown.extend(shown_side(names, side));
        shown.extend(shown_range(range, side.range));
    }
    shown
}

fn shown_gap(gap: &RollGap) -> InitialPanelValues {
    let position = POSITIONS[usize::from(gap.is_centered)].0;
    panel_map([
        (FLIP_GAP, PanelValue::Toggle(gap.flip)),
        (POSITION, choice_value(position)),
        (DISTANCE, expr_val(gap.distance.value(), "cm")),
        (CLOSEOUT, PanelValue::Toggle(gap.closeout)),
    ])
}

/// The references have the curves of the primary side first. The two sides of a divided panel have
/// the same curves, and the selection of the secondary side is then empty.
fn shown_lines(def: &PartFeatureDefinition, spec: &RolledEdgeSpec) -> InitialPanelValues {
    let PanelValue::Selection(mut first) = shown_curves(def) else {
        return InitialPanelValues::new();
    };
    let second = match spec.has_two_panels() {
        true => first.split_off(spec.sides[0].curves.len().min(first.len())),
        false => Vec::new(),
    };
    panel_map([
        (PRIMARY_CURVES, sel_val(first)),
        (SECONDARY_CURVES, sel_val(second)),
    ])
}

fn is_flipped(side: &RollSide) -> bool {
    matches!(&side.start, RollStart::Wall(wall) if wall.flip)
}

/// The sides of a gap follow from the curve and from the two options of the gap, thus a side has no
/// other direction. Stations along a side have no table in the panel yet.
fn refuse_side_options(source: SourceArgs<'_>) -> Result<(), DomainError> {
    for (names, _) in SIDES {
        refuse_flange_flip(source, names)?;
        for [object, label] in [names.section, names.flange] {
            let given = &source.args[object];
            let is_used = |key: &&str| !matches!(&given[*key], Value::Null | Value::Bool(false));
            let keys = ["flip", "radiusStations", "angleStations", "lengthStations"];
            let has_rows = |key: &&str| given[*key].as_array().is_none_or(|rows| !rows.is_empty());
            if let Some(key) = keys.iter().copied().filter(is_used).find(has_rows) {
                let expected = "no value: a side of a gap has one size and one direction";
                return Err(wire_err(format!("{label}.{key} {}", given[key]), expected));
            }
        }
    }
    Ok(())
}

fn gap_of(
    doc: &PartDocument,
    source: SourceArgs<'_>,
    request: &PanelGap,
) -> Result<RollGap, DomainError> {
    Ok(RollGap {
        distance: law_arg(doc, source, (DISTANCE, Some(0.5)), SizeUnit::Cm)?,
        is_centered: source.choice_or_first(POSITION, &POSITIONS)? == POSITIONS[1].1,
        flip: request.flip_gap_side,
        closeout: request.closeout_flanges,
    })
}

/// The two sides with the curves of each panel. Without secondary curves the gap divides the
/// primary panel, and its second side has the same curves.
fn gap_sides(
    (doc, eval): Part<'_>,
    source: SourceArgs<'_>,
    request: &PanelGap,
) -> Result<(Vec<RollSide>, Vec<CurveLine>), DomainError> {
    let lines = gap_lines((&mut *doc, eval), source, request)?;
    let start = (RollStart::Wall(gap_wall(request.flip_surface_side)), None);
    let sides = SIDES.iter().zip([0, lines.len() - 1]);
    let sides = sides.map(|((names, range), line)| {
        let side = SideArgs { doc, source, names };
        side.side(&lines[line], range, start.clone())
    });
    let sides = sides.collect::<Result<_, _>>()?;
    Ok((sides, lines.into_iter().map(|read| read.line).collect()))
}

/// The primary line, and the secondary one when the request has it.
fn gap_lines(
    (doc, eval): Part<'_>,
    source: SourceArgs<'_>,
    request: &PanelGap,
) -> Result<Vec<SideLine>, DomainError> {
    let mut read = |items, key| {
        let chain = false;
        let picks = SidePicks { items, key, chain };
        read_line((&mut *doc, &mut *eval), source, &picks)
    };
    let mut lines = vec![read(request.primary_curves.as_deref(), PRIMARY_CURVES)?];
    let second = request.secondary_curves.as_deref();
    if second.is_some_and(|items| !items.is_empty()) {
        lines.push(read(second, SECONDARY_CURVES)?);
    }
    Ok(lines)
}

/// The first side of a panel is the one against its normal.
fn gap_wall(is_other_side: bool) -> RollWall {
    RollWall {
        direction: WallDirection::Normal,
        angle: RollLaw::constant(0.0),
        flip: !is_other_side,
    }
}

/// Each trimmed panel takes the place of its body, thus two panels in one body have no place for
/// two results.
fn refuse_one_body_for_two(
    (doc, eval): Part<'_>,
    source: SourceArgs<'_>,
    lines: &[CurveLine],
) -> Result<(), DomainError> {
    let part = eval.evaluate(doc)?;
    match lines {
        [first, second] if first.is_in_body_of(second, &part) => Err(wire_err(
            format!(
                "{} of two surfaces in one body",
                source.label("trimType auto")
            ),
            "trimType off, or two surfaces that are bodies of their own",
        )),
        _ => Ok(()),
    }
}

/// Make a gap with a rolled edge on each side.
pub(crate) fn add_panel_gap(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let kind = KIND_PANEL_GAP;
    let request: PanelGap =
        serde_json::from_value(args.clone()).map_err(|cause| wire_err(kind, cause))?;
    let source = SourceArgs { args, kind };
    check_structure(source)?;
    refuse_side_options(source)?;
    let gap = gap_of(doc, source, &request)?;
    let trim = trim_of(source.choice_or_first(TRIM, &GAP_TRIMS)?);
    let (sides, lines) = gap_sides((&mut *doc, &mut *eval), source, &request)?;
    if trim == FilletTrimType::Automatic {
        refuse_one_body_for_two((&mut *doc, eval), source, &lines)?;
    }
    add_rolled_edge(doc, (kind, "PanelGap"), gap_spec(sides, gap, trim), lines)
}

fn gap_spec(sides: Vec<RollSide>, gap: RollGap, trim: FilletTrimType) -> RolledEdgeSpec {
    RolledEdgeSpec {
        sides,
        gap: Some(gap),
        trim,
        show_wall: false,
        variable: RollVariable::default(),
        chain: false,
        piece: RollPiece::FirstRoll,
    }
}
