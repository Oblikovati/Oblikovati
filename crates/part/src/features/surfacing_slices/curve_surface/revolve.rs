// SPDX-License-Identifier: GPL-2.0-only
//! The panel and the arguments of the revolved surface. Its angles and its number of segments
//! follow each other (#4395, #4405).
use super::{
    super::{
        curve_input::{CurveInputs, shown_curve},
        panel_parts::{choice, number, operation, quantity, shown_choice, toggle},
    },
    KIND_REVOLVE,
    panel::one_curve,
    revolve_axis,
    wire_add::finish,
};
use crate::{
    feature::surfacing_feature::SurfacingOperation,
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, contract::fields_of},
        field::one_pick,
        panel_input::{PanelInput, PanelRequest},
        quantity_check::extract_quantity_value,
        spec::{open_section, prelude::*},
    },
    surfacing::primary_surfaces::RevolveTurn,
    tolerances::DIRECTION_TOL,
};
use oblikovati_api::wire::featureargs;
use serde_json::{Value, json};
use std::f64::consts::{FRAC_PI_2, TAU};

pub(crate) const REVOLVE_COMMAND: &str = "Surface.Revolve";

const FREEFORM: &str = "Freeform";
const BARREL: &str = "Side Glass - Barrel";
/// Panel text and API name of each surface type.
const TYPES: &[(&str, &str)] = &[(FREEFORM, "freeform"), (BARREL, "barrel")];

/// The sizes that follow each other, with their first values in degrees or segments.
const START: (&str, f64) = ("startAngle", 0.0);
const END: (&str, f64) = ("endAngle", 360.0);
const SWEEP: (&str, f64) = ("angle", 360.0);
const PER_SEGMENT: (&str, f64) = ("perSegment", 90.0);
const SEGMENTS: (&str, f64) = ("segments", 4.0);
/// The turn of a new side glass. The freeform turn of 360 degrees is not a side glass.
const GLASS_TURN: f64 = 90.0;

pub(super) const SECTIONS: &[SectionBlueprint] = &[open_section(
    "revolve_surface",
    "Revolved Surface",
    &[
        one_pick("profile", "Profile", SelectorKind::Curve),
        one_pick("axis", "Axis", SelectorKind::Axis),
        choice("surfaceType", "Surface Type", &[FREEFORM, BARREL], FREEFORM),
        quantity(START.0, "Start Angle", Dimension::Angle, "0 deg"),
        quantity(END.0, "End Angle", Dimension::Angle, "360 deg"),
        quantity(SWEEP.0, "Sweep Angle", Dimension::Angle, "360 deg"),
        quantity(PER_SEGMENT.0, "Per Segment", Dimension::Angle, "90 deg"),
        quantity(SEGMENTS.0, "Segments", Dimension::Unitless, "4"),
        quantity("degree", "Degree", Dimension::Unitless, "3"),
        quantity("pitch", "Pitch", Dimension::Length, "0 mm"),
        toggle("periodic", "Periodic", false),
    ],
)];

pub(crate) const REVOLVE_ARGS: ArgTable = ArgTable {
    choice: &[("surfaceType", &["freeform", "barrel"])],
    ..ArgTable::of(fields_of::<featureargs::SurfaceRevolve>)
};

/// The arguments that only a freeform turn has.
const FREEFORM_ONLY: [&str; 3] = ["segments", "degree", "pitch"];

/// A side glass is one arc between two angles, thus it has no segments and no pitch.
pub(crate) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    let is_of_freeform = [SWEEP.0, PER_SEGMENT.0, SEGMENTS.0].contains(&field)
        || ["degree", "pitch", "periodic"].contains(&field);
    !is_of_freeform || !is_barrel(values)
}

fn is_barrel(values: &InitialPanelValues) -> bool {
    values.get("surfaceType") == Some(&choice_value(BARREL))
}

/// Change the angles and the segments that depend on `field`, which the user changed.
///
/// Example: with 90 degrees for each of two segments, the sweep angle becomes 180 degrees.
pub(crate) fn follow_turn(field: &str, values: &mut InitialPanelValues, sheet: &ParameterSheet) {
    let Some(turn) = PanelTurn::read(values, sheet) else {
        return;
    };
    let sweep = match field {
        "segments" | "perSegment" => turn.per_segment * turn.segments,
        "endAngle" => turn.end - turn.start,
        "startAngle" | "angle" => turn.sweep,
        "surfaceType" if is_barrel(values) && turn.sweep > 180.0 => GLASS_TURN,
        _ => return,
    };
    let changed = [
        (SWEEP.0, sweep),
        (PER_SEGMENT.0, sweep / turn.segments),
        (END.0, turn.start + sweep),
    ];
    for (id, angle) in changed.into_iter().filter(|(id, _)| *id != field) {
        values.insert(id.into(), expr_val(angle, "deg"));
    }
}

/// The values of the panel in degrees.
struct PanelTurn {
    start: f64,
    end: f64,
    sweep: f64,
    per_segment: f64,
    segments: f64,
}

impl PanelTurn {
    /// Nothing while one of the fields has no correct number, because the user still types.
    fn read(values: &InitialPanelValues, sheet: &ParameterSheet) -> Option<Self> {
        let read = |(id, first): (&str, f64)| match values.get(id) {
            None => Some(first),
            Some(value) => degrees(value, sheet),
        };
        Some(Self {
            start: read(START)?,
            end: read(END)?,
            sweep: read(SWEEP)?,
            per_segment: read(PER_SEGMENT)?,
            segments: read(SEGMENTS).filter(|count| *count >= 1.0)?,
        })
    }
}

fn degrees(value: &PanelValue, sheet: &ParameterSheet) -> Option<f64> {
    let size = extract_quantity_value(value, sheet)?.0.ok()?;
    Some(match size.dimension {
        Dimension::Angle => size.value.to_degrees(),
        _ => size.value,
    })
}

pub(super) fn request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let surface_type = input.choice_as("surfaceType", TYPES)?;
    let mut args = json!({
        "profile": one_curve(input, "profile")?,
        "surfaceType": surface_type,
        "startAngle": input.expression("startAngle")?,
        "angle": input.expression("angle")?,
    });
    revolve_axis::add_axis(input, &mut args)?;
    input.not_applicable(&[END.0, PER_SEGMENT.0, SEGMENTS.0]);
    input.not_applicable(&["degree", "pitch", "periodic"]);
    if surface_type == TYPES[0].1 {
        args["segments"] = json!(input.count("segments")?);
        args["degree"] = json!(input.count("degree")?);
        args["pitch"] = json!(input.expression("pitch")?);
        args["periodic"] = json!(input.toggle("periodic")?);
    }
    Ok(PanelRequest::feature(KIND_REVOLVE, args))
}

pub(super) fn show(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some(made) = operation(def) else {
        return InitialPanelValues::new();
    };
    let SurfacingOperation::Revolve {
        angle_rad, turn, ..
    } = made
    else {
        return InitialPanelValues::new();
    };
    let mut shown = shown_turn(turn.unwrap_or(plain_turn(*angle_rad)), *angle_rad);
    shown.extend(panel_map([
        ("profile", shown_curve(def, 0)),
        ("axis", revolve_axis::shown_axis(made)),
    ]));
    shown
}

/// A surface without options has one arc of degree 2 for each quarter of a turn.
fn plain_turn(angle: f64) -> RevolveTurn {
    RevolveTurn {
        start_rad: 0.0,
        segments: ((angle - DIRECTION_TOL) / FRAC_PI_2).ceil().max(1.0) as usize,
        degree: 2,
        pitch: 0.0,
        barrel: false,
        periodic: false,
    }
}

fn shown_turn(turn: RevolveTurn, angle: f64) -> InitialPanelValues {
    let [start, sweep] = [turn.start_rad, angle].map(f64::to_degrees);
    let segments = turn.segments as f64;
    let name = TYPES[usize::from(turn.barrel)].1;
    panel_map([
        ("surfaceType", shown_choice(TYPES, name)),
        (START.0, expr_val(start, "deg")),
        (END.0, expr_val(start + sweep, "deg")),
        (SWEEP.0, expr_val(sweep, "deg")),
        (PER_SEGMENT.0, expr_val(sweep / segments, "deg")),
        (SEGMENTS.0, number(segments)),
        ("degree", number(turn.degree as f64)),
        ("pitch", expr_val(10.0 * turn.pitch, "mm")),
        ("periodic", PanelValue::Toggle(turn.periodic)),
    ])
}

/// Turn a profile about an axis.
pub(crate) fn add_revolve(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let mut curves = CurveInputs::new(doc, eval, args, KIND_REVOLVE);
    let angle = angle_arg(&curves, "angle", TAU.to_degrees())?;
    let axis = revolve_axis::read_axis(&mut curves)?;
    let operation = SurfacingOperation::Revolve {
        turn: read_turn(&curves, angle)?,
        profile: curves.curve("profile")?,
        axis_origin: axis.origin,
        axis_dir: axis.direction,
        angle_rad: angle,
        axis_feature: axis.feature,
    };
    finish(curves, operation)
}

fn angle_arg(curves: &CurveInputs<'_>, key: &str, default: f64) -> Result<f64, DomainError> {
    let source = curves.source();
    let text = source.text(key).unwrap_or_default();
    eval_angle_expr_rad(curves.doc, text, &source.label(key), default)
}

/// A request without one of the options makes the surface that it made before they existed. The
/// panel always gives all options, and a feature without them must stay as it is.
fn read_turn(curves: &CurveInputs<'_>, angle: f64) -> Result<Option<RevolveTurn>, DomainError> {
    let source = curves.source();
    let is_given = |key: &&&str| !source.args.get(**key).is_none_or(Value::is_null);
    let periodic = source.switch("periodic", false)?;
    let mut options = ["surfaceType", "startAngle"].iter().chain(&FREEFORM_ONLY);
    if !periodic && !options.any(|key| is_given(&key)) {
        return Ok(None);
    }
    let barrel = source.choice_or_first("surfaceType", TYPES)? == TYPES[1].1;
    if let Some(key) = FREEFORM_ONLY.iter().filter(|_| barrel).find(is_given) {
        return Err(wire_err(source.label(key), "no value for a side glass"));
    }
    let plain = plain_turn(angle);
    let turn = given_turn(curves, &plain, (barrel, periodic))?;
    Ok((turn != plain).then_some(turn))
}

fn given_turn(
    curves: &CurveInputs<'_>,
    plain: &RevolveTurn,
    (barrel, periodic): (bool, bool),
) -> Result<RevolveTurn, DomainError> {
    let source = curves.source();
    Ok(RevolveTurn {
        start_rad: angle_arg(curves, "startAngle", 0.0)?,
        segments: source.count("segments", if barrel { 1 } else { plain.segments })?,
        degree: source.count("degree", plain.degree)?,
        pitch: source.length_or(curves.doc, "pitch", 0.0)?,
        barrel,
        periodic,
    })
}

#[cfg(test)]
#[path = "revolve_tests.rs"]
mod tests;
