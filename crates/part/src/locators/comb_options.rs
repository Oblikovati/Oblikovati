// SPDX-License-Identifier: GPL-2.0-only
//! The options of the comb of a curve: its panel, and the rows of the browser (#4405).

use super::{
    LocatorKind, LocatorOptions,
    angle_comb::AUTO_SCALE,
    gap::MODIFY_RANGE,
    list_field::{COMB_LOOK, PLOT},
    number_field::{COMB_SAMPLES, COMB_SCALE, CUTOFF, NumberField, RADIUS_MAX, RADIUS_MIN},
    panel::{button, range_fields, reset_button, section, switch},
};
use oblikovati_command_core::{PanelControlSpec, PanelSection, PropertyPanelSpec};
use oblikovati_foundation::UnitsOfMeasure;

/// The needles show only the curvature square to the surface of the curve.
pub(super) const SURFACE_RELATIVE: &str = "Surface Relative";
/// A press moves the comb to the other side of the curve.
pub(super) const INVERT: &str = "Invert Comb";
/// The needles show the torsion and not the plot value.
pub(super) const TORSION: &str = "Torsion";
/// The places where the curve starts to bend to its other side have a mark.
pub(super) const INFLECTIONS: &str = "Inflection Points";
/// The needles at a smaller radius than the limit have a mark.
pub(super) const SHOW_RADIUS_LIMIT: &str = "Show Radius Limit";
/// The needles of a radius are not shorter than the smallest radius.
pub(super) const LIMIT_MIN: &str = "Radius Min";
/// The needles of a radius are not longer than the largest radius. The panel shows "Max".
pub(super) const LIMIT_MAX: &str = "Radius Max";
/// No needle is longer than the value.
pub(super) const CUT: &str = "Enable Comb Cutoff";
/// The comb has all of the curve, and the two ends of the range wait.
pub(super) const AUTO_RANGE: &str = "Auto Range";

/// The switches that are off until the user changes them, in the sequence of the panel.
pub(super) const SWITCHES: [&str; 8] = [
    SURFACE_RELATIVE,
    TORSION,
    INFLECTIONS,
    SHOW_RADIUS_LIMIT,
    LIMIT_MIN,
    LIMIT_MAX,
    CUT,
    AUTO_RANGE,
];

pub(super) fn is_on(options: &LocatorOptions, item: &str) -> bool {
    LocatorKind::CurveCurvature.shows(options, item)
}

fn shown(options: &LocatorOptions, item: &str) -> PanelControlSpec {
    let label = if item == LIMIT_MAX { "Max" } else { item };
    switch(item, label, is_on(options, item))
}

pub(super) fn comb_sections(options: &LocatorOptions, units: &UnitsOfMeasure) -> Vec<PanelSection> {
    let look = vec![
        PLOT.control(options),
        shown(options, SURFACE_RELATIVE),
        shown(options, AUTO_SCALE),
        COMB_SCALE.control(options, units),
        button(INVERT, INVERT, true),
        COMB_SAMPLES.control(options, units),
        COMB_LOOK.control(options),
    ];
    vec![
        section("options", "Options", look),
        section("marks", "Limits and Marks", limits(options, units)),
        section("range", MODIFY_RANGE, range(options)),
    ]
}

fn limits(options: &LocatorOptions, units: &UnitsOfMeasure) -> Vec<PanelControlSpec> {
    let mut controls: Vec<_> = SWITCHES[1..7].iter().map(|it| shown(options, it)).collect();
    let numbers = used_numbers(options).into_iter();
    controls.extend(numbers.map(|number| number.control(options, units)));
    controls
}

/// The limits that have an effect now.
fn used_numbers(options: &LocatorOptions) -> Vec<&'static NumberField> {
    let has_least = is_on(options, LIMIT_MIN) || is_on(options, SHOW_RADIUS_LIMIT);
    let numbers = [
        (has_least, &RADIUS_MIN),
        (is_on(options, LIMIT_MAX), &RADIUS_MAX),
        (is_on(options, CUT), &CUTOFF),
    ];
    let used = numbers.into_iter().filter(|(is_used, _)| *is_used);
    used.map(|(_, number)| number).collect()
}

fn range(options: &LocatorOptions) -> Vec<PanelControlSpec> {
    let mut range = vec![shown(options, MODIFY_RANGE)];
    if is_on(options, MODIFY_RANGE) {
        range.push(shown(options, AUTO_RANGE));
        range.extend(range_fields(options));
    }
    range.push(reset_button());
    range
}

/// The scale and the ends of the range wait until they are not automatic.
pub(super) fn disable_automatic_fields(panel: &mut PropertyPanelSpec, options: &LocatorOptions) {
    panel.set_enabled(COMB_SCALE.id, !is_on(options, AUTO_SCALE));
    for field in ["start", "end"] {
        panel.set_enabled(field, !is_on(options, AUTO_RANGE));
    }
}

/// What the browser tells about the options. A switch that is off as usual has no row.
pub(super) fn comb_rows(options: &LocatorOptions, units: &UnitsOfMeasure) -> Vec<String> {
    let is_automatic = is_on(options, AUTO_SCALE);
    let word = if is_automatic { "on" } else { "off" };
    let mut rows = vec![
        PLOT.row(options),
        COMB_SAMPLES.row(options, units),
        COMB_LOOK.row(options),
        format!("{AUTO_SCALE}: {word}"),
    ];
    if !is_automatic {
        rows.push(COMB_SCALE.row(options, units));
    }
    let switches = SWITCHES.iter().chain([&INVERT]);
    let changed = switches.filter(|item| is_on(options, item));
    rows.extend(changed.map(|item| format!("{item}: on")));
    let numbers = used_numbers(options).into_iter();
    rows.extend(numbers.map(|number| number.row(options, units)));
    rows.push(range_row(options));
    rows
}

fn range_row(options: &LocatorOptions) -> String {
    let [start, end] = shown_part(options);
    format!("Range: {start} to {end}")
}

/// The part of the curve that has a comb.
pub(super) fn shown_part(options: &LocatorOptions) -> [f64; 2] {
    match is_on(options, MODIFY_RANGE) && !is_on(options, AUTO_RANGE) {
        true => options.part(),
        false => [0.0, 1.0],
    }
}
