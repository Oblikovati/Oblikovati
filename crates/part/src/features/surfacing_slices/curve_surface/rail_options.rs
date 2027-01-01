// SPDX-License-Identifier: GPL-2.0-only
//! The options of the rail surface: how its curves move, and which part of them it uses (#4405).
//! The names in the requests are those in the saved feature.
use super::super::{
    panel_parts::{choice, number, quantity, shown_choice, toggle},
    source_args::SourceArgs,
};
use crate::{
    features::{panel_input::PanelInput, shown_fields::selected_count, spec::prelude::*},
    surfacing::primary_surfaces::rail::{CurveSegments, RailShape, SingleRail},
};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

type Names = [(&'static str, &'static str)];

const TRANSFORM: &str = "transformControl";
const TRANSFORMS: &Names = &[
    ("Scale", "proportional"),
    ("Non-proportional scale", "nonProportional"),
    ("Rotate no trim", "rotateNoTrim"),
    ("Rotate and trim", "rotateAndTrim"),
];
const MODE: &str = "sweepMode";
const VIEW_MODE: &str = "View";
const MODES: &Names = &[
    ("Natural", "natural"),
    (VIEW_MODE, "view"),
    ("Parallel", "parallel"),
];
const VIEW: &str = "viewVector";
const VIEWS: &Names = &[("X", "x"), ("Y", "y"), ("Z", "z")];
const PIVOT: &str = "sweepPivot";
const ON_CURVE: &str = "On curve";
const PIVOTS: &Names = &[
    ("Closest", "closest"),
    ("Off curve", "offCurve"),
    (ON_CURVE, "onCurve"),
];
const FIXED: &str = "fixedCurve";
const FIXED_CURVES: &Names = &[("Rail", "rail"), ("Gen.", "generation")];
/// The places of the pivot on the generation curve and on the rail.
const PIVOT_PLACES: [&str; 2] = ["curvePivot", "railPivot"];
const ROTATION: &str = "rotation";
const SCALE: &str = "scale";
const SEGMENTS: &str = "curveSegments";
/// The start and the end of the used part of the generation curves and of each rail.
const PARTS: [[&str; 2]; 3] = [
    ["generationStart", "generationEnd"],
    ["rail1Start", "rail1End"],
    ["rail2Start", "rail2End"],
];
const REBUILD: &str = "rebuildRails";

/// The arguments of these options, by their type.
pub(super) const TEXT_ARGS: &[&str] = &[
    "crown",
    "rail1Continuity",
    "rail2Continuity",
    TRANSFORM,
    MODE,
    VIEW,
    PIVOT,
    FIXED,
    ROTATION,
];
pub(super) const NUMBER_ARGS: &[&str] = &[
    PIVOT_PLACES[0],
    PIVOT_PLACES[1],
    SCALE,
    PARTS[0][0],
    PARTS[0][1],
    PARTS[1][0],
    PARTS[1][1],
    PARTS[2][0],
    PARTS[2][1],
];
pub(super) const SWITCH_ARGS: &[&str] = &[SEGMENTS, REBUILD];

const fn share(id: &'static str, label: &'static str, default: &'static str) -> FieldBlueprint {
    quantity(id, label, Dimension::Unitless, default)
}

pub(super) const TRANSFORM_ROW: FieldBlueprint = choice(
    TRANSFORM,
    "Transform Control",
    &[
        "Scale",
        "Non-proportional scale",
        "Rotate no trim",
        "Rotate and trim",
    ],
    "Scale",
);
pub(super) const MODE_ROW: FieldBlueprint = choice(
    MODE,
    "Sweep Mode",
    &["Natural", VIEW_MODE, "Parallel"],
    "Natural",
);
pub(super) const VIEW_ROW: FieldBlueprint = choice(VIEW, "View Vector", &["X", "Y", "Z"], "X");
pub(super) const PIVOT_ROW: FieldBlueprint = choice(
    PIVOT,
    "Sweep Pivot",
    &["Closest", "Off curve", ON_CURVE],
    "Closest",
);
pub(super) const CURVE_PIVOT_ROW: FieldBlueprint =
    share(PIVOT_PLACES[0], "Generation Curve Pivot Parameter", "0");
pub(super) const RAIL_PIVOT_ROW: FieldBlueprint =
    share(PIVOT_PLACES[1], "Rail Pivot Parameter", "0");
pub(super) const FIXED_ROW: FieldBlueprint =
    choice(FIXED, "Fixed Curve", &["Rail", "Gen."], "Rail");
pub(super) const ROTATION_ROW: FieldBlueprint =
    quantity(ROTATION, "Rotate Xform", Dimension::Angle, "0 deg");
pub(super) const SCALE_ROW: FieldBlueprint = share(SCALE, "Scale Xform", "1");
pub(super) const REBUILD_ROW: FieldBlueprint = toggle(REBUILD, "Rebuild Rails", true);
pub(super) const SEGMENTS_ROW: FieldBlueprint = toggle(SEGMENTS, "Curve Segments", false);
pub(super) const PART_ROWS: [FieldBlueprint; 6] = [
    share(PARTS[0][0], "Generation Curve Start", "0"),
    share(PARTS[0][1], "Generation Curve End", "1"),
    share(PARTS[1][0], "First Rail Start", "0"),
    share(PARTS[1][1], "First Rail End", "1"),
    share(PARTS[2][0], "Second Rail Start", "0"),
    share(PARTS[2][1], "Second Rail End", "1"),
];

/// True when the panel shows `field`: two rails and one rail have different options.
pub(super) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    let is_on = |id: &str, wanted: PanelValue| values.get(id) == Some(&wanted);
    let has_second = selected_count("rail2", values) > 0;
    let has_parts = is_on(SEGMENTS, PanelValue::Toggle(true));
    match field {
        TRANSFORM => has_second,
        MODE | PIVOT | FIXED | ROTATION | SCALE => !has_second,
        VIEW => !has_second && is_on(MODE, choice_value(VIEW_MODE)),
        _ if PIVOT_PLACES.contains(&field) => !has_second && is_on(PIVOT, choice_value(ON_CURVE)),
        _ if PARTS[2].contains(&field) => has_parts && has_second,
        _ if PARTS.as_flattened().contains(&field) => has_parts,
        _ => true,
    }
}

/// Put the options of the panel that have a meaning for these rails into the request.
pub(super) fn add_shape(input: &mut PanelInput<'_>, args: &mut Value) -> Result<(), DomainError> {
    args[REBUILD] = json!(input.toggle(REBUILD)?);
    if args["rail2"].is_null() {
        input.not_applicable(&[TRANSFORM]);
        add_single(input, args)?;
    } else {
        args[TRANSFORM] = json!(input.choice_as(TRANSFORM, TRANSFORMS)?);
        input.not_applicable(&[MODE, VIEW, PIVOT, FIXED, ROTATION, SCALE]);
        input.not_applicable(&PIVOT_PLACES);
    }
    add_parts(input, args)
}

fn add_single(input: &mut PanelInput<'_>, args: &mut Value) -> Result<(), DomainError> {
    for (id, names) in [(MODE, MODES), (PIVOT, PIVOTS), (FIXED, FIXED_CURVES)] {
        args[id] = json!(input.choice_as(id, names)?);
    }
    args[ROTATION] = json!(input.expression(ROTATION)?);
    args[SCALE] = json!(input.number(SCALE)?);
    input.not_applicable(&[VIEW]);
    input.not_applicable(&PIVOT_PLACES);
    if args[MODE] == MODES[1].1 {
        args[VIEW] = json!(input.choice_as(VIEW, VIEWS)?);
    }
    if args[PIVOT] == PIVOTS[2].1 {
        for id in PIVOT_PLACES {
            args[id] = json!(input.number(id)?);
        }
    }
    Ok(())
}

fn add_parts(input: &mut PanelInput<'_>, args: &mut Value) -> Result<(), DomainError> {
    input.not_applicable(PARTS.as_flattened());
    let is_on = input.toggle(SEGMENTS)?;
    args[SEGMENTS] = json!(is_on);
    let used = if args["rail2"].is_null() { 2 } else { 3 };
    let ids = PARTS[..used].as_flattened().iter().filter(|_| is_on);
    for id in ids {
        args[*id] = json!(input.number(id)?);
    }
    Ok(())
}

/// The options that the arguments give; an absent one has the value of a surface without options.
pub(super) fn read_shape(
    source: SourceArgs<'_>,
    doc: &PartDocument,
) -> Result<RailShape, DomainError> {
    Ok(RailShape {
        transform_control: named(source, TRANSFORM, TRANSFORMS)?,
        single: read_single(source, doc)?,
        segments: read_parts(source)?,
        without_rebuild: source.args.get(REBUILD) == Some(&Value::Bool(false)),
    })
}

fn named<T: DeserializeOwned>(
    source: SourceArgs<'_>,
    key: &str,
    names: &Names,
) -> Result<T, DomainError> {
    let name = source.choice_or_first(key, names)?;
    serde_json::from_value(json!(name)).map_err(|cause| wire_err(source.label(key), cause))
}

fn read_single(source: SourceArgs<'_>, doc: &PartDocument) -> Result<SingleRail, DomainError> {
    let view = source.choice_or_first(VIEW, VIEWS)?;
    let rotation = source.text(ROTATION).unwrap_or_default();
    Ok(SingleRail {
        mode: named(source, MODE, MODES)?,
        view: [0, 1, 2].map(|axis| f64::from(u8::from(VIEWS[axis].1 == view))),
        pivot: named(source, PIVOT, PIVOTS)?,
        fixed: named(source, FIXED, FIXED_CURVES)?,
        curve_pivot: source.number(PIVOT_PLACES[0], 0.0)?,
        rail_pivot: source.number(PIVOT_PLACES[1], 0.0)?,
        rotation_rad: eval_angle_expr_rad(doc, rotation, &source.label(ROTATION), 0.0)?,
        scale: source.number(SCALE, 1.0)?,
    })
}

fn read_parts(source: SourceArgs<'_>) -> Result<Option<CurveSegments>, DomainError> {
    let is_given = |id: &&&str| source.args.get(**id).is_some_and(|value| !value.is_null());
    let is_on = source.args.get(SEGMENTS) == Some(&Value::Bool(true));
    if let (false, Some(id)) = (is_on, PARTS.as_flattened().iter().find(is_given)) {
        return Err(wire_err(source.label(id), format!("{SEGMENTS} = true")));
    }
    let part = |[start, end]: [&str; 2]| {
        Ok::<_, DomainError>([source.number(start, 0.0)?, source.number(end, 1.0)?])
    };
    let [generation, first, second] = PARTS;
    let parts = is_on.then(|| {
        Ok(CurveSegments {
            generation: part(generation)?,
            first: part(first)?,
            second: part(second)?,
        })
    });
    parts.transpose()
}

pub(super) fn shown(shape: &RailShape, has_second: bool) -> InitialPanelValues {
    let mut shown = panel_map([
        (REBUILD, PanelValue::Toggle(!shape.without_rebuild)),
        (SEGMENTS, PanelValue::Toggle(shape.segments.is_some())),
    ]);
    shown.extend(match has_second {
        true => panel_map([(TRANSFORM, label_of(TRANSFORMS, shape.transform_control))]),
        false => shown_single(&shape.single),
    });
    if let Some(parts) = shape.segments {
        let used = [parts.generation, parts.first, parts.second];
        let used = used.into_iter().take(2 + usize::from(has_second));
        let places = PARTS
            .into_iter()
            .zip(used)
            .flat_map(|(ids, part)| ids.into_iter().zip(part));
        shown.extend(places.map(|(id, at)| (id.to_owned(), number(at))));
    }
    shown
}

fn shown_single(single: &SingleRail) -> InitialPanelValues {
    let axis = single.view.iter().position(|part| *part != 0.0);
    panel_map([
        (MODE, label_of(MODES, single.mode)),
        (VIEW, shown_choice(VIEWS, VIEWS[axis.unwrap_or(0)].1)),
        (PIVOT, label_of(PIVOTS, single.pivot)),
        (FIXED, label_of(FIXED_CURVES, single.fixed)),
        (PIVOT_PLACES[0], number(single.curve_pivot)),
        (PIVOT_PLACES[1], number(single.rail_pivot)),
        (ROTATION, expr_val(single.rotation_rad.to_degrees(), "deg")),
        (SCALE, number(single.scale)),
    ])
}

/// The panel text of a value, which has the same name in a request and in a saved feature.
fn label_of(names: &Names, value: impl Serialize) -> PanelValue {
    let name = serde_json::to_value(value).unwrap_or_default();
    shown_choice(names, name.as_str().unwrap_or_default())
}

#[cfg(test)]
#[path = "rail_options_tests.rs"]
mod tests;
