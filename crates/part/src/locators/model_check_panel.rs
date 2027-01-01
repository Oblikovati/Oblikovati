// SPDX-License-Identifier: GPL-2.0-only
//! The options of Check Model and the list of its results (#4405).

use super::{
    LocatorOptions,
    list_field::OBJECTS,
    model_check::ModelDefect,
    number_field::{
        CHECK_ANGLE, INDISTINCT_KNOTS, MOST_DEGREE, MOST_SPANS, NumberField, SHORT_EDGE,
    },
    panel::{button, reset_button, section, switch},
    pick::amount_text,
};
use crate::PartDocument;
use oblikovati_command_core::{PanelControlSpec, PanelSection, PanelValue, PropertyPanelSpec};
use oblikovati_foundation::{Dimension, UnitsOfMeasure};

const COLUMNS: [&str; 4] = ["Problem", "Object", "Limit", "Location"];

/// One check that the user can switch on.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Check {
    Rationals,
    Periodics,
    MultipleKnots,
    TangentBreaks,
    ShortEdges,
    IndistinctKnots,
    Degree,
    Spans,
}

use Check::{
    Degree, IndistinctKnots, MultipleKnots, Periodics, Rationals, ShortEdges, Spans, TangentBreaks,
};

/// The checks with the field of each switch, its name, and its usual state.
const CHECKS: [(Check, &str, &str, bool); 8] = [
    (Rationals, "checkRationals", "Rationals", false),
    (Periodics, "checkPeriodics", "Periodics", false),
    (MultipleKnots, "checkMultipleKnots", "Multiple Knots", true),
    (
        TangentBreaks,
        "checkTangentBreaks",
        "Internal Tangent Discontinuity",
        true,
    ),
    (ShortEdges, "checkShortEdges", "Short Edges", true),
    (
        IndistinctKnots,
        "checkIndistinctKnots",
        "Indistinct Knots",
        false,
    ),
    (Degree, "checkDegree", "Maximum Degree", false),
    (Spans, "checkSpans", "Maximum spans allowed", false),
];

/// Whether `item` is the switch of a check.
pub(super) fn is_check_switch(item: &str) -> bool {
    CHECKS.iter().any(|(_, id, ..)| *id == item)
}

impl Check {
    pub(super) fn is_on(self, options: &LocatorOptions) -> bool {
        let found = CHECKS.iter().find(|(check, ..)| *check == self);
        found.is_some_and(|(_, id, _, usual)| options.switched.get(*id).copied().unwrap_or(*usual))
    }

    fn limit(self) -> Option<&'static NumberField> {
        match self {
            ShortEdges => Some(&SHORT_EDGE),
            IndistinctKnots => Some(&INDISTINCT_KNOTS),
            Degree => Some(&MOST_DEGREE),
            Spans => Some(&MOST_SPANS),
            _ => None,
        }
    }
}

fn check_controls(
    checks: &[(Check, &str, &str, bool)],
    options: &LocatorOptions,
    units: &UnitsOfMeasure,
) -> Vec<PanelControlSpec> {
    let controls = checks.iter().flat_map(|(check, id, name, _)| {
        let limit = check.limit().map(|limit| limit.control(options, units));
        [Some(switch(id, name, check.is_on(options))), limit]
    });
    controls.flatten().collect()
}

fn option_sections(options: &LocatorOptions, units: &UnitsOfMeasure) -> Vec<PanelSection> {
    let (parameters, recommended) = CHECKS.split_at(4);
    let checks = |checks| check_controls(checks, options, units);
    let recommended_title = "Product Data Quality Recommended Checks";
    let limits = vec![CHECK_ANGLE.control(options, units)];
    let actions = vec![reset_button(), button("check", "Check", true)];
    vec![
        section("control", "Control Options", vec![OBJECTS.control(options)]),
        section("parameters", "Check Model Parameters", checks(parameters)),
        section("quality", recommended_title, checks(recommended)),
        section("tolerances", "Tolerances", limits),
        section("actions", "Actions", actions),
    ]
}

/// The rows of the problems, or a text when the check found none.
fn defect_list(defects: &[ModelDefect], units: &UnitsOfMeasure) -> PanelControlSpec {
    if defects.is_empty() {
        return note("none".into(), "No problems found".into());
    }
    let rows = defects.iter().enumerate();
    PanelControlSpec::Table {
        id: "defects".into(),
        columns: COLUMNS.map(String::from).to_vec(),
        rows: rows
            .map(|(index, it)| defect_row(index, it, units))
            .collect(),
        row_actions: vec!["Show".into()],
    }
}

fn note(id: String, text: String) -> PanelControlSpec {
    PanelControlSpec::Note { id, text }
}

fn defect_row(
    index: usize,
    defect: &ModelDefect,
    units: &UnitsOfMeasure,
) -> (String, Vec<PanelControlSpec>) {
    let at = defect
        .at
        .map(|part| amount_text(part, Dimension::Length, units));
    let texts = [
        defect.problem.clone(),
        defect.object.clone(),
        defect.limit.clone(),
        at.join(", "),
    ];
    let cells = COLUMNS.into_iter().zip(texts);
    let cells = cells.map(|(column, text)| note(format!("{index}/{column}"), text));
    (index.to_string(), cells.collect())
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
        panel.actions.can_apply = false;
        panel
    }

    /// The list of the `defects`. The action of a row has the index of its problem.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let panel = doc.model_check_results("Inspect.CheckModel", &[]);
    /// assert_eq!(panel.title, "Check Model Results");
    /// ```
    pub fn model_check_results(&self, command: &str, defects: &[ModelDefect]) -> PropertyPanelSpec {
        let list = defect_list(defects, self.parameters().units());
        let mut panel = PropertyPanelSpec::new(command, "Check Model Results");
        let back = button("options", "Options", true);
        panel.sections = vec![section("results", "Results", vec![list, back])];
        // A larger window would hide the mark in the view.
        panel.has_small_tables = true;
        panel.actions.can_apply = false;
        panel
    }
}
