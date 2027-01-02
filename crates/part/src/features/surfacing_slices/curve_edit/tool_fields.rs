// SPDX-License-Identifier: GPL-2.0-only
//! The fields of the tools that change, copy, or cut a curve, in the panel of Edit Curve (#4405).
//! Each tool has a section of its own with the name of its window.
use super::{
    super::keep_source::KEEP_ORIGINALS,
    super::{
        curve_options::radio,
        panel_parts::{choice, quantity, toggle},
    },
    ENDS, TARGET_CURVES,
    division_args::{CRITERIA, MODES, SLICES, TRIM},
    reshape_args::{FIXED_ENDS, TRANSFORMS},
    tangent_args::{ALIGNS, REGIONS, TURNS},
};
use crate::features::{
    field::{note, picks},
    shown_fields::missing_selection,
    spec::{open_section, prelude::*},
};

/// What a slice makes when the host has no function for it.
pub(super) const POINTS: &str = "Insert Points";
/// Project Tangent matches the tangent, or also the curvature.
pub(super) const CONTROLS: [&str; 2] = ["Tangent", "Curvature"];
/// The field of them.
pub(super) const CONTROL: &str = "transformControl";
const END_LABELS: &[&str] = &[ENDS[0].0, ENDS[1].0];
const CRITERION: &str = "criterion";
const MODE: &str = "sectionMode";

/// Keep Originals of the operations that change a curve in place, thus it starts without a mark.
pub(super) const KEEP_SOURCE: &str = "keepSource";
const IN_PLACE: [&str; 4] = [
    "Stretch",
    "Section",
    "Transform to Rails",
    "Project Tangent",
];

/// The operations that work on many curves at once. Each curve gets a feature.
const MANY: [&str; 4] = [
    "Section",
    "Duplicate",
    "Break at Inflections",
    "Break at Crossings",
];

pub(super) const STRETCH: SectionBlueprint = open_section(
    "stretch",
    "Stretch Curve Options",
    &[
        choice("movedEnd", "Moved End", END_LABELS, ENDS[0].0),
        picks("position", "New Position", SelectorKind::Vertex, 0, Some(1)),
        radio(
            "fixedEnd",
            "Parameter",
            &[FIXED_ENDS[1].0, FIXED_ENDS[0].0],
            FIXED_ENDS[0].0,
        ),
    ],
);

pub(super) const SECTION: SectionBlueprint = open_section(
    "section",
    "Curve Section Options",
    &[
        radio(
            MODE,
            "Sectioning Mode",
            &[TRIM, MODES[0].0, MODES[1].0],
            TRIM,
        ),
        radio(
            "sliceOutput",
            "Slice Creation Mode",
            &[SLICES[0].0, SLICES[1].0, POINTS],
            SLICES[0].0,
        ),
        radio(
            CRITERION,
            "Sectioning Criterion",
            &[CRITERIA[0].0, CRITERIA[1].0, CRITERIA[2].0],
            CRITERIA[0].0,
        ),
        picks("cutters", "Section Curves", SelectorKind::Curve, 0, None),
        note("keptPieces", "Kept Pieces"),
        note("cutParameter", "Parameter"),
        quantity("count", "Count", Dimension::Unitless, "1"),
        quantity("repeat", "Repeat", Dimension::Unitless, "1"),
    ],
);

pub(super) const TRANSFORM: SectionBlueprint = open_section(
    "transform",
    "Curve Transform Options",
    &[
        radio(
            "transform",
            "Transform type",
            &[TRANSFORMS[0].0, TRANSFORMS[1].0, TRANSFORMS[2].0],
            TRANSFORMS[0].0,
        ),
        picks("rail1", "First Rail", SelectorKind::Curve, 0, Some(1)),
        picks("rail2", "Second Rail", SelectorKind::Curve, 0, Some(1)),
        // Without a number the curve goes to the nearest place of the rail.
        note("param1", "Place on First Rail"),
        note("param2", "Place on Second Rail"),
    ],
);

pub(super) const TANGENT: SectionBlueprint = open_section(
    "tangent",
    "Project Tangent Adjustment",
    &[
        picks(
            TARGET_CURVES,
            "Target Curves",
            SelectorKind::Curve,
            0,
            Some(2),
        ),
        choice("end", "Curve End", END_LABELS, ENDS[0].0),
        choice(CONTROL, "Transform Control", &CONTROLS, CONTROLS[0]),
        choice(
            "region",
            "Region Control",
            &[REGIONS[0].0, REGIONS[1].0],
            REGIONS[0].0,
        ),
        choice(
            "tangentAlign",
            "Tangent Align",
            &[ALIGNS[0].0, ALIGNS[1].0, ALIGNS[2].0],
            ALIGNS[0].0,
        ),
        toggle("reverse", "Reverse", false),
        toggle("matchPosition", "Match Position", true),
        toggle("matchTangent", "Match Tangent", true),
        toggle("keepTangentLength", "Keep Tangent Length", false),
        quantity("parameter", "Parameter", Dimension::Unitless, "0"),
        quantity("tangentScale", "Scale", Dimension::Unitless, "0"),
        quantity(TURNS[0], "Rotation X", Dimension::Angle, "0 deg"),
        quantity(TURNS[1], "Rotation Y", Dimension::Angle, "0 deg"),
        quantity(TURNS[2], "Rotation Z", Dimension::Angle, "0 deg"),
        note("targetUv", "Contact U, V"),
        quantity(
            "contactTolerance",
            "Contact Tolerance",
            Dimension::Length,
            "0.01 mm",
        ),
    ],
);

pub(super) const FIT: SectionBlueprint = open_section(
    "fit",
    "Fit Curve Options",
    &[
        picks("moreCurves", "Next Curves", SelectorKind::Curve, 0, None),
        quantity("degree", "Degree", Dimension::Unitless, "3"),
        quantity("spans", "Spans", Dimension::Unitless, "1"),
        note("tolerance", "Tolerance"),
    ],
);

pub(super) const ADD_POINTS: SectionBlueprint = open_section(
    "add_points",
    "Add Points Options",
    &[
        picks("points", "Points", SelectorKind::Vertex, 0, None),
        choice("extendedEnd", "Extended End", END_LABELS, ENDS[0].0),
    ],
);

/// The operation of each section.
const OWNERS: [(SectionBlueprint, &str); 6] = [
    (STRETCH, "Stretch"),
    (SECTION, "Section"),
    (TRANSFORM, "Transform to Rails"),
    (TANGENT, "Project Tangent"),
    (FIT, "Fit"),
    (ADD_POINTS, "Add Points"),
];

pub(super) fn chosen<'a>(values: &'a InitialPanelValues, field: &str) -> &'a str {
    match values.get(field) {
        Some(PanelValue::Choice(choice)) => choice,
        _ => "",
    }
}

/// The result replaces the curve, except when the user wants to keep both.
pub(super) fn changes_in_place(operation: &str) -> bool {
    IN_PLACE.contains(&operation)
}

/// A new curve at each cut is not a replacement for the curve.
pub(super) fn only_adds(values: &InitialPanelValues) -> bool {
    let output = chosen(values, "sliceOutput");
    chosen(values, MODE) == MODES[1].0 && ["", SLICES[0].0].contains(&output)
}

pub(super) fn takes_many(operation: &str) -> bool {
    MANY.contains(&operation)
}

/// Whether the panel shows a field of this module; `None` for a field of another one.
pub(super) fn is_shown(field: &str, operation: &str, values: &InitialPanelValues) -> Option<bool> {
    match field {
        "curves" => return Some(takes_many(operation)),
        "curve" => return Some(!takes_many(operation)),
        KEEP_ORIGINALS if changes_in_place(operation) => return Some(false),
        KEEP_SOURCE => {
            let only_adds = operation == MANY[0] && only_adds(values);
            return Some(changes_in_place(operation) && !only_adds);
        }
        "cutters" if operation == MANY[3] => return Some(true),
        "keep" | "plane" | "distance" if operation == MANY[0] => {
            return Some(section_shows(field, values));
        }
        _ => {}
    }
    let has = |section: &SectionBlueprint| section.fields.iter().any(|it| it.id() == field);
    let (_, owner) = OWNERS.iter().find(|(section, _)| has(section))?;
    Some(*owner == operation && section_shows(field, values))
}

/// The fields of the sections that `operation` does not read.
pub(super) fn of_others(operation: &str) -> Vec<&'static str> {
    let others = OWNERS.iter().filter(|(_, owner)| *owner != operation);
    let fields = others.flat_map(|(section, _)| section.fields);
    fields.map(|field| field.id()).collect()
}

fn section_shows(field: &str, values: &InitialPanelValues) -> bool {
    let is_trim = [TRIM, ""].contains(&chosen(values, MODE));
    let rule = match chosen(values, CRITERION) {
        "" => CRITERIA[0].0,
        rule => rule,
    };
    match field {
        "keep" | "keptPieces" => is_trim,
        "plane" | "cutters" => rule == CRITERIA[0].0,
        "cutParameter" | "count" => rule == CRITERIA[1].0,
        "distance" | "repeat" => rule == CRITERIA[2].0,
        _ => true,
    }
}

/// The fields that have no effect with the chosen options.
pub(crate) fn disabled(values: &InitialPanelValues) -> &'static [&'static str] {
    match chosen(values, "operation") {
        "Section" if chosen(values, MODE) != MODES[1].0 => &["sliceOutput"],
        "Project Tangent" if chosen(values, CONTROL) != CONTROLS[1] => &["region"],
        _ => &[],
    }
}

/// The name of the window of each tool.
pub(crate) fn title(values: &InitialPanelValues) -> Option<&'static str> {
    Some(match chosen(values, "operation") {
        "Stretch" => STRETCH.title,
        "Section" => SECTION.title,
        "Duplicate" => "Duplicate Curve",
        "Transform to Rails" => TRANSFORM.title,
        "Project Tangent" => TANGENT.title,
        _ => return None,
    })
}

/// What the user does next.
pub(crate) fn prompt(values: &InitialPanelValues) -> Option<&'static str> {
    let is_missing = |field| missing_selection(field, values);
    Some(match chosen(values, "operation") {
        "Stretch" if is_missing("curve") => "Select curve to stretch.",
        "Stretch" => "Select the new position of the end.",
        "Section" if is_missing("curves") => "Select/drag select curve(s) to section.",
        "Section" => "Select section geometry",
        "Duplicate" => "Select curve(s) to duplicate.",
        "Transform to Rails" if is_missing("curve") => "Select curve to transform.",
        "Transform to Rails" if is_missing("rail1") => "Select first rail",
        "Transform to Rails" => "Select second rail",
        "Project Tangent" => {
            "Select curve or surface boundary to modify; the pick location is used to resolve \
             multiple intersections."
        }
        _ => return None,
    })
}
