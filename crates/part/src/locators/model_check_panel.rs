// SPDX-License-Identifier: GPL-2.0-only
//! The options of Check Model and the list of its results (#4405).

use super::{
    LocatorOptions,
    list_field::OBJECTS,
    model_check_fields::{
        ALWAYS_OPEN, CHECK_ANGLE, CHECK_GAP, CHECK_RATIO, CUSTOM, DUPLICATES, KINDS, LEAST_RADIUS,
        PLANE_FACTOR, REPORT, TINY_SPAN, TRIM_GAP,
    },
    number_field::{INDISTINCT_KNOTS, MOST_DEGREE, MOST_SPANS, NumberField, SHORT_EDGE},
    panel::{button, reset_button, section, switch},
    table_view::note,
};
use crate::PartDocument;
use oblikovati_command_core::{PanelControlSpec, PanelSection, PanelValue, PropertyPanelSpec};
use oblikovati_foundation::UnitsOfMeasure;

const TOLERANCES: [&NumberField; 3] = [&CHECK_GAP, &CHECK_ANGLE, &CHECK_RATIO];

/// One check that the user can switch on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Check {
    /// Its list is not a switch.
    Duplicates,
    Rationals,
    Periodics,
    TrimRegions,
    MultipleKnots,
    TangentBreaks,
    ShortEdges,
    TinySpans,
    IndistinctKnots,
    SmallRadius,
    Boundary,
    TrimBoundary,
    Degree,
    Spans,
    Planar,
    Degenerate,
    VisualNormals,
    GeometricNormals,
}

/// A check with the field of its switch, its name, its usual state, and its limit.
type CheckRow = (
    Check,
    &'static str,
    &'static str,
    bool,
    Option<&'static NumberField>,
);

const PARAMETERS: [CheckRow; 5] = [
    (Check::Rationals, "checkRationals", "Rationals", false, None),
    (Check::Periodics, "checkPeriodics", "Periodics", false, None),
    (
        Check::TrimRegions,
        "checkTrimRegions",
        "Multiple Trim Regions",
        false,
        None,
    ),
    (
        Check::MultipleKnots,
        "checkMultipleKnots",
        "Multiple Knots",
        true,
        None,
    ),
    (
        Check::TangentBreaks,
        "checkTangentBreaks",
        "Internal Tangent Discontinuity",
        true,
        None,
    ),
];

const RECOMMENDED: [CheckRow; 10] = [
    (
        Check::ShortEdges,
        "checkShortEdges",
        "Short Edges",
        true,
        Some(&SHORT_EDGE),
    ),
    (
        Check::TinySpans,
        "checkTinySpans",
        "Tiny Spans",
        false,
        Some(&TINY_SPAN),
    ),
    (
        Check::IndistinctKnots,
        "checkIndistinctKnots",
        "Indistinct Knots",
        false,
        Some(&INDISTINCT_KNOTS),
    ),
    (
        Check::SmallRadius,
        "checkSmallRadius",
        "Minimum Radius of Curvature",
        false,
        Some(&LEAST_RADIUS),
    ),
    (
        Check::Boundary,
        "checkBoundary",
        "Curve or Surface Boundary",
        false,
        None,
    ),
    (
        Check::TrimBoundary,
        "checkTrimBoundary",
        "Trimmed-Surface Boundary",
        false,
        Some(&TRIM_GAP),
    ),
    (
        Check::Degree,
        "checkDegree",
        "Maximum Degree",
        false,
        Some(&MOST_DEGREE),
    ),
    (
        Check::Spans,
        "checkSpans",
        "Maximum spans allowed",
        false,
        Some(&MOST_SPANS),
    ),
    (
        Check::Planar,
        "checkPlanar",
        "Surface or Planar Curve",
        false,
        Some(&PLANE_FACTOR),
    ),
    (
        Check::Degenerate,
        "checkDegenerate",
        "Degenerate Surfaces",
        false,
        None,
    ),
];

const NORMALS: [CheckRow; 2] = [
    (
        Check::VisualNormals,
        "checkVisualNormals",
        "Visual Normal Consistency",
        false,
        None,
    ),
    (
        Check::GeometricNormals,
        "checkGeometricNormals",
        "Geometric Normal Consistency",
        false,
        None,
    ),
];
/// Short edges give wrong neighbours, thus the user must correct them first.
const NORMALS_WAIT: &str = "Uncheck Short Edge to enable normal checks";

fn all_checks() -> impl Iterator<Item = &'static CheckRow> {
    PARAMETERS.iter().chain(&RECOMMENDED).chain(&NORMALS)
}

/// Whether `item` is a switch of the panel.
pub(super) fn is_check_switch(item: &str) -> bool {
    [CUSTOM, ALWAYS_OPEN].contains(&item) || all_checks().any(|(_, id, ..)| *id == item)
}

/// The chosen checks with the titles of their columns, each with its limit.
pub(super) fn chosen_checks(
    options: &LocatorOptions,
    units: &UnitsOfMeasure,
) -> Vec<(Check, String)> {
    let copies = (DUPLICATES.of(options) != 2).then(|| (Check::Duplicates, "Copies".to_owned()));
    let chosen = all_checks().filter(|(check, ..)| check.is_on(options));
    let titled = chosen.map(|(check, _, name, _, limit)| {
        let limit = limit.map(|limit| format!(" ({})", limit.shown(limit.of(options), units)));
        (*check, format!("{name}{}", limit.unwrap_or_default()))
    });
    copies.into_iter().chain(titled).collect()
}

/// Each check that has a switch.
pub(super) fn switched_checks() -> impl Iterator<Item = Check> {
    all_checks().map(|(check, ..)| *check)
}

impl Check {
    /// The identity of the switch and the limit; `None` for a check that has a list.
    pub(super) fn row(self) -> Option<(&'static str, Option<&'static NumberField>)> {
        let found = all_checks().find(|(check, ..)| *check == self);
        found.map(|(_, id, _, _, limit)| (*id, *limit))
    }

    pub(super) fn is_on(self, options: &LocatorOptions) -> bool {
        let found = all_checks().find(|(check, ..)| *check == self);
        found.is_some_and(|(_, id, _, usual, _)| {
            options.switched.get(*id).copied().unwrap_or(*usual)
        })
    }
}

fn check_controls(
    checks: &[CheckRow],
    options: &LocatorOptions,
    units: &UnitsOfMeasure,
) -> Vec<PanelControlSpec> {
    let controls = checks.iter().flat_map(|(check, id, name, _, limit)| {
        let limit = limit.map(|limit| limit.control(options, units));
        [Some(switch(id, name, check.is_on(options))), limit]
    });
    controls.flatten().collect()
}

fn is_switched(options: &LocatorOptions, item: &str) -> bool {
    options.switched.get(item).copied().unwrap_or_default()
}

fn control_section(options: &LocatorOptions) -> PanelSection {
    let always = is_switched(options, ALWAYS_OPEN);
    let controls = vec![
        switch(ALWAYS_OPEN, "Always Open Option Box", always),
        KINDS.control(options),
        OBJECTS.control(options),
        REPORT.control(options),
    ];
    section("control", "Control Options", controls)
}

fn quality_section(options: &LocatorOptions, units: &UnitsOfMeasure) -> PanelSection {
    let mut controls = vec![DUPLICATES.control(options)];
    controls.extend(check_controls(&RECOMMENDED, options, units));
    controls.push(note("normals".into(), NORMALS_WAIT.into()));
    controls.extend(check_controls(&NORMALS, options, units));
    section(
        "quality",
        "Product Data Quality Recommended Checks",
        controls,
    )
}

fn tolerance_section(options: &LocatorOptions, units: &UnitsOfMeasure) -> PanelSection {
    let custom = is_switched(options, CUSTOM);
    let mut controls = vec![switch(CUSTOM, "Use Custom Tolerances", custom)];
    controls.extend(TOLERANCES.map(|field| field.control(options, units)));
    section("tolerances", "Tolerances", controls)
}

fn option_sections(options: &LocatorOptions, units: &UnitsOfMeasure) -> Vec<PanelSection> {
    let parameters = check_controls(&PARAMETERS, options, units);
    let actions = vec![reset_button(), button("check", "Check", true)];
    // The panel is longer than its window, thus the buttons stand near its top.
    vec![
        control_section(options),
        section("actions", "Actions", actions),
        section("parameters", "Check Model Parameters", parameters),
        quality_section(options, units),
        tolerance_section(options, units),
    ]
}

/// The fields that have no effect with the other `options`.
fn waiting_fields(options: &LocatorOptions) -> impl Iterator<Item = &'static str> {
    let has_short = Check::ShortEdges.is_on(options);
    let is_usual = !is_switched(options, CUSTOM);
    let normals = NORMALS.iter().map(|(_, id, ..)| *id);
    let tolerances = TOLERANCES.into_iter().map(|field| field.id);
    let normals = normals.filter(move |_| has_short);
    normals.chain(tolerances.filter(move |_| is_usual))
}

impl PartDocument {
    /// The options of Check Model with the changed `fields`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let panel = doc.model_check_panel("Inspect.CheckModel", &[]);
    /// assert_eq!(panel.title, "Check Model Options");
    /// ```
    pub fn model_check_panel(
        &self,
        command: &str,
        fields: &[(String, PanelValue)],
    ) -> PropertyPanelSpec {
        let units = self.parameters().units();
        let options = LocatorOptions::shown(fields, units);
        let mut panel = PropertyPanelSpec::new(command, "Check Model Options");
        panel.sections = option_sections(&options, units);
        panel.disabled_fields = waiting_fields(&options).map(str::to_owned).collect();
        panel.actions.can_apply = false;
        panel
    }
}
