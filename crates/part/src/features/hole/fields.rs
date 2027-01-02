// SPDX-License-Identifier: GPL-2.0-only
//! The fields of the Hole panel, and the rules that connect them.
use super::clearance::clearance_size;
use crate::features::{
    field::{FieldBlueprint, choice, one_pick, picks, size, toggle},
    panel_values::value_text,
    spec::{InitialPanelValues, SectionBlueprint, open_section},
};
use oblikovati_command_core::{PanelValue, SelectorKind};
use oblikovati_foundation::Dimension;
use oblikovati_parameters::ParameterSheet;

pub(super) const SIMPLE: &str = "Simple";
pub(super) const CLEARANCE: &str = "Clearance";
pub(super) const TAPPED: &str = "Tapped";
pub(super) const TAPER_TAPPED: &str = "Taper Tapped";
pub(super) const ISO_METRIC: &str = "ISO Metric profile";
pub(super) const UNIFIED: &str = "ANSI Unified Screw Threads";
pub(super) const LEFT_HAND: &str = "Left Hand";
const THROUGH_ALL: &str = "Through All";
const TO_SURFACE: &str = "To Surface";
const NO_SEAT: &str = "None";
const COUNTERSINK: &str = "Countersink";

/// The API names of the terminations.
pub(super) const TERMINATIONS: [(&str, &str); 3] = [
    (THROUGH_ALL, "through-all"),
    ("Distance", "distance"),
    (TO_SURFACE, "to-face"),
];

/// The API names of the seats.
pub(super) const SEATS: [(&str, &str); 4] = [
    (NO_SEAT, "drilled"),
    ("Counterbore", "counterbore"),
    ("Spotface", "spotface"),
    (COUNTERSINK, "countersink"),
];

/// The first part of each row: the names that a list shows.
const fn names<const N: usize>(rows: &[(&'static str, &'static str); N]) -> [&'static str; N] {
    let mut names = [""; N];
    let mut at = 0;
    while at < N {
        names[at] = rows[at].0;
        at += 1;
    }
    names
}

/// A thread, and the drill that a tap for it needs.
const METRIC_THREADS: [(&str, &str); 6] = [
    ("M3x0.5", "2.5 mm"),
    ("M4x0.7", "3.3 mm"),
    ("M5x0.8", "4.2 mm"),
    ("M6x1", "5 mm"),
    ("M8x1.25", "6.8 mm"),
    ("M10x1.5", "8.5 mm"),
];
const UNIFIED_THREADS: [(&str, &str); 6] = [
    ("#6-32 UNC", "0.1065 in"),
    ("#8-32 UNC", "0.136 in"),
    ("#10-24 UNC", "0.1495 in"),
    ("1/4-20 UNC", "0.201 in"),
    ("3/8-16 UNC", "0.3125 in"),
    ("1/2-13 UNC", "0.4219 in"),
];
const PIPE_THREADS: [(&str, &str); 5] = [
    ("1/16-27 NPT", "6.2 mm"),
    ("1/8-27 NPT", "8.5 mm"),
    ("1/4-18 NPT", "11.1 mm"),
    ("3/8-18 NPT", "14.5 mm"),
    ("1/2-14 NPT", "18 mm"),
];
const METRIC_NAMES: &[&str] = &names(&METRIC_THREADS);
const UNIFIED_NAMES: &[&str] = &names(&UNIFIED_THREADS);
const PIPE_NAMES: &[&str] = &names(&PIPE_THREADS);

/// One option of a row that is always in view.
const fn row(
    id: &'static str,
    label: &'static str,
    options: &'static [&'static str],
) -> FieldBlueprint {
    FieldBlueprint::Choice {
        id,
        label,
        options,
        default_selected: options[0],
        radio: true,
    }
}

const INPUT: &[FieldBlueprint] = &[one_pick("placement", "Positions", SelectorKind::Face)];

const TYPE: &[FieldBlueprint] = &[
    row(
        "hole_type",
        "Hole Type",
        &[SIMPLE, CLEARANCE, TAPPED, TAPER_TAPPED],
    ),
    choice(
        "fastener",
        "Fastener Size",
        &[
            "M2", "M2.5", "M3", "M4", "M5", "M6", "M8", "M10", "M12", "M16", "M20", "M24", "#2",
            "#4", "#6", "#8", "#10", "1/4", "5/16", "3/8", "1/2",
        ],
        "M6",
    ),
    choice("fit", "Fit", &["Close", "Normal", "Loose"], "Normal"),
    choice(
        "thread_type",
        "Thread Type",
        &[ISO_METRIC, UNIFIED],
        ISO_METRIC,
    ),
    choice("thread", "Designation", METRIC_NAMES, "M6x1"),
    choice("thread_unified", "Designation", UNIFIED_NAMES, "1/4-20 UNC"),
    choice("thread_pipe", "Designation", PIPE_NAMES, PIPE_NAMES[0]),
    toggle("full_depth", "Full Depth", true),
    row("thread_direction", "Direction", &["Right Hand", LEFT_HAND]),
    size("diameter", "Diameter", Dimension::Length, "6 mm"),
];

pub(crate) const TERMINATION: &[FieldBlueprint] = &[
    choice(
        "termination",
        "Termination",
        &[THROUGH_ALL, "Distance", TO_SURFACE],
        THROUGH_ALL,
    ),
    picks(
        "termination_surface",
        "Termination Surface",
        SelectorKind::WorkPlane,
        0,
        Some(1),
    ),
    size("depth", "Depth", Dimension::Length, "10 mm"),
];

const BEHAVIOR: &[FieldBlueprint] = &[
    TERMINATION[0],
    TERMINATION[1],
    TERMINATION[2],
    row("drill_point", "Drill Point", &["Flat", "Angle"]),
    size(
        "tip_angle",
        "Drill Point Angle",
        Dimension::Angle,
        "118 deg",
    ),
    toggle("extend_start", "Extend Start", false),
];

pub(crate) const SEAT: &[FieldBlueprint] = &[
    row(
        "seat",
        "Seat",
        &[NO_SEAT, "Counterbore", "Spotface", COUNTERSINK],
    ),
    size("seat_diameter", "Seat Diameter", Dimension::Length, "10 mm"),
    size("seat_depth", "Seat Depth", Dimension::Length, "3 mm"),
    size(
        "seat_angle",
        "Countersink Angle",
        Dimension::Angle,
        "90 deg",
    ),
];

pub(super) const SECTIONS: &[SectionBlueprint] = &[
    open_section("input", "Input Geometry", INPUT),
    open_section("type", "Type", TYPE),
    open_section("seat", "Seat", SEAT),
    open_section("behavior", "Behavior", BEHAVIOR),
];

fn chosen(values: &InitialPanelValues, id: &str, first: &str) -> String {
    match values.get(id) {
        Some(PanelValue::Choice(choice)) => choice.clone(),
        _ => first.to_owned(),
    }
}

/// True when the field has an effect for the chosen type, seat, and termination. A Slot has the
/// same seat and termination.
pub(crate) fn is_shown(field: &str, values: &InitialPanelValues) -> bool {
    let kind = chosen(values, "hole_type", SIMPLE);
    let seat = chosen(values, "seat", NO_SEAT);
    let term = chosen(values, "termination", THROUGH_ALL);
    match field {
        "diameter" => kind == SIMPLE,
        "fastener" | "fit" => kind == CLEARANCE,
        "thread_type" => kind == TAPPED,
        "thread" | "thread_unified" | "thread_pipe" => thread_field(values) == Some(field),
        "full_depth" | "thread_direction" => thread_field(values).is_some(),
        "termination_surface" => term == TO_SURFACE,
        "depth" => term == "Distance",
        "drill_point" => term != THROUGH_ALL,
        "tip_angle" => term != THROUGH_ALL && chosen(values, "drill_point", "Flat") == "Angle",
        "seat_diameter" => seat != NO_SEAT,
        "seat_depth" => seat != NO_SEAT && seat != COUNTERSINK,
        "seat_angle" => seat == COUNTERSINK,
        _ => true,
    }
}

/// The list that has the designation of the thread; a hole without a thread has none.
pub(super) fn thread_field(values: &InitialPanelValues) -> Option<&'static str> {
    match chosen(values, "hole_type", SIMPLE).as_str() {
        TAPER_TAPPED => Some("thread_pipe"),
        TAPPED if chosen(values, "thread_type", ISO_METRIC) == UNIFIED => Some("thread_unified"),
        TAPPED => Some("thread"),
        _ => None,
    }
}

/// The drill of a thread of the lists.
pub(super) fn tap_drill(designation: &str) -> Option<&'static str> {
    let rows = METRIC_THREADS.iter().chain(&UNIFIED_THREADS);
    let mut rows = rows.chain(&PIPE_THREADS);
    let row = rows.find(|(name, _)| *name == designation);
    row.map(|(_, drill)| *drill)
}

/// The diameter of the bore in cm, from the field, the fastener, or the thread.
fn bore_cm(values: &InitialPanelValues, parameters: &ParameterSheet) -> Option<f64> {
    if chosen(values, "hole_type", SIMPLE) == CLEARANCE {
        let size = chosen(values, "fastener", "M6");
        let fit = chosen(values, "fit", "Normal");
        return clearance_size(&size, &fit);
    }
    let Some(list) = thread_field(values) else {
        return length_cm(values, "diameter", parameters);
    };
    let first = match list {
        "thread" => "M6x1",
        "thread_unified" => "1/4-20 UNC",
        _ => PIPE_NAMES[0],
    };
    let drill = parameters.evaluate_expression(tap_drill(&chosen(values, list, first))?);
    drill.ok().map(|drill| drill.value)
}

fn length_cm(values: &InitialPanelValues, id: &str, parameters: &ParameterSheet) -> Option<f64> {
    let text = value_text(values.get(id)?);
    let read = |text: &str| parameters.evaluate_expression(text).ok();
    // A number without a unit is in the length unit of the document, as in the request.
    let length =
        |quantity: &oblikovati_foundation::Quantity| quantity.dimension == Dimension::Length;
    let quantity = read(&text).filter(length);
    let quantity = quantity.or_else(|| read(&format!("({text}) * 1 mm")).filter(length));
    quantity.map(|quantity| quantity.value)
}

/// The diameter that the fastener or the thread gives, for the line below its list.
pub(crate) fn bore_note(
    values: &InitialPanelValues,
    parameters: &ParameterSheet,
) -> Option<(&'static str, String)> {
    let below = match chosen(values, "hole_type", SIMPLE).as_str() {
        SIMPLE => return None,
        CLEARANCE => "fit",
        _ => thread_field(values)?,
    };
    let millimeters = bore_cm(values, parameters)? * 10.0;
    let digits = format!("{millimeters:.3}");
    let digits = digits.trim_end_matches('0').trim_end_matches('.');
    Some((below, format!("Hole Diameter {digits} mm")))
}

/// Why the hole cannot have the value of this field.
pub(crate) fn refusal(
    field: &str,
    values: &InitialPanelValues,
    parameters: &ParameterSheet,
) -> Option<String> {
    if !is_shown(field, values) {
        return None;
    }
    match field {
        "seat" => taper_seat_refusal(values),
        "seat_diameter" => small_seat(values, parameters),
        "length" => short_slot(values, parameters),
        "termination_surface" => empty_selection_refusal(values, field),
        _ => None,
    }
}

fn short_slot(values: &InitialPanelValues, parameters: &ParameterSheet) -> Option<String> {
    let length = length_cm(values, "length", parameters)? * 10.0;
    let width = length_cm(values, "width", parameters)? * 10.0;
    (length < width)
        .then(|| format!("Length: expected at least the slot width {width} mm, got {length} mm"))
}

fn taper_seat_refusal(values: &InitialPanelValues) -> Option<String> {
    let seat = chosen(values, "seat", NO_SEAT);
    let is_taper = chosen(values, "hole_type", SIMPLE) == TAPER_TAPPED;
    (is_taper && seat != NO_SEAT)
        .then(|| format!("Seat: expected None for a taper pipe thread, got {seat}"))
}

fn empty_selection_refusal(values: &InitialPanelValues, field: &str) -> Option<String> {
    let is_empty =
        !matches!(values.get(field), Some(PanelValue::Selection(items)) if !items.is_empty());
    is_empty.then(|| "Termination Surface: Select a plane or a face, got 0 of 1".into())
}

/// The text for a seat that is not larger than the hole.
fn small_seat(values: &InitialPanelValues, parameters: &ParameterSheet) -> Option<String> {
    let bore = bore_cm(values, parameters)? * 10.0;
    let seat = length_cm(values, "seat_diameter", parameters)? * 10.0;
    (seat <= bore).then(|| {
        format!("Seat Diameter: expected more than the hole diameter {bore} mm, got {seat} mm")
    })
}
