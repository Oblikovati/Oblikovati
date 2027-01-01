// SPDX-License-Identifier: GPL-2.0-only
//! The results of Check Model: a table with a row for each object and a column for each check, or the
//! details with a row for each problem (#4405).

use super::{
    LocatorOptions,
    model_check::ModelDefect,
    model_check_panel::{Check, chosen_checks},
    panel::{button, section, switch},
    pick::amount_text,
    table_tools::TableTools,
    table_view::note,
};
use crate::{PartDocument, eval::EvaluatedPart};
use oblikovati_command_core::{PanelControlSpec, PanelSection, PanelValue, PropertyPanelSpec};
use oblikovati_foundation::{Dimension, UnitsOfMeasure};

const TABLE: &str = "defects";
const DETAILS: &str = "details";
const DETAIL_COLUMNS: [&str; 4] = ["Problem", "Object", "Limit", "Location"];
const NO_PROBLEM: &str = "\u{2014}";

/// The index of the problem that the row shows in the view, and its cells.
type ResultRow = (usize, Vec<String>);

/// What the user wants to see of the results.
#[derive(Default)]
struct ResultsView {
    shows_details: bool,
    tools: TableTools,
}

impl ResultsView {
    fn of(fields: &[(String, PanelValue)]) -> Self {
        let mut view = Self::default();
        for (field, value) in fields {
            match value {
                PanelValue::Toggle(is_on) if field == DETAILS => view.shows_details = *is_on,
                _ => view.tools.take(field, value, TABLE),
            }
        }
        view
    }

    fn sections(&self, table: &ResultsTable) -> Vec<PanelSection> {
        let controls = vec![
            switch(DETAILS, "Details", self.shows_details),
            button("selectAll", "Select All", true),
            table.control(),
            options_button(),
        ];
        let results = section("results", "Results", controls);
        vec![results, self.tools.file_section()]
    }
}

/// The titles and the rows of a view.
struct ResultsTable {
    titles: Vec<String>,
    rows: Vec<ResultRow>,
}

/// The count of the problems in a cell is not a part of the value.
fn value_text((_, cells): &ResultRow, index: usize) -> &str {
    let text = &cells[index];
    text.split_once(" \u{d7}").map_or(text, |(value, _)| value)
}

impl ResultsTable {
    fn of(
        defects: &[ModelDefect],
        (options, view): (&LocatorOptions, &ResultsView),
        units: &UnitsOfMeasure,
    ) -> Self {
        let mut table = match view.shows_details {
            true => Self::of_problems(defects, units),
            false => Self::of_objects(defects, &chosen_checks(options, units)),
        };
        let titles = table.titles.iter().map(String::as_str);
        view.tools.sort(titles, &mut table.rows, value_text);
        table
    }

    fn of_problems(defects: &[ModelDefect], units: &UnitsOfMeasure) -> Self {
        let row = |it: &ModelDefect| {
            let at = it
                .at
                .map(|part| amount_text(part, Dimension::Length, units));
            let [problem, object, limit] = [&it.problem, &it.object, &it.limit].map(String::clone);
            vec![problem, object, limit, at.join(", ")]
        };
        Self {
            titles: DETAIL_COLUMNS.map(String::from).to_vec(),
            rows: defects.iter().map(row).enumerate().collect(),
        }
    }

    fn of_objects(defects: &[ModelDefect], checks: &[(Check, String)]) -> Self {
        let mut surfaces: Vec<&str> = Vec::new();
        for defect in defects {
            if !surfaces.contains(&&*defect.surface) {
                surfaces.push(&defect.surface);
            }
        }
        let titles = checks.iter().map(|(_, title)| title.clone());
        let rows = surfaces.iter().map(|it| object_row(defects, it, checks));
        Self {
            titles: std::iter::once("Name".to_owned()).chain(titles).collect(),
            rows: rows.collect(),
        }
    }

    fn control(&self) -> PanelControlSpec {
        let row = |(problem, cells): &ResultRow| {
            let cells = self.titles.iter().zip(cells);
            let cells = cells.map(|(title, text)| note(format!("{problem}/{title}"), text.clone()));
            (problem.to_string(), cells.collect())
        };
        PanelControlSpec::Table {
            id: TABLE.into(),
            columns: self.titles.clone(),
            rows: self.rows.iter().map(row).collect(),
            row_actions: vec!["Show".into()],
        }
    }
}

/// A problem with its index in the results.
type Indexed<'a> = (usize, &'a ModelDefect);

fn worst<'a>(found: impl Iterator<Item = &'a Indexed<'a>>) -> Option<&'a Indexed<'a>> {
    found.max_by(|a, b| a.1.badness.total_cmp(&b.1.badness))
}

/// The worst value of each check for one object, and how many problems the check found.
fn object_row(defects: &[ModelDefect], surface: &str, checks: &[(Check, String)]) -> ResultRow {
    let own = defects.iter().enumerate();
    let own: Vec<Indexed> = own.filter(|(_, it)| it.surface == surface).collect();
    let cells = checks.iter().map(|(check, _)| check_cell(&own, *check));
    let (index, name) = worst(own.iter()).map_or((0, ""), |(index, it)| (*index, &it.object));
    (
        index,
        std::iter::once(name.to_owned()).chain(cells).collect(),
    )
}

fn check_cell(own: &[Indexed], check: Check) -> String {
    let found = own.iter().filter(|(_, it)| it.check == Some(check));
    let count = found.clone().count();
    match worst(found) {
        None => NO_PROBLEM.to_owned(),
        Some((_, it)) if count == 1 => it.value.clone(),
        Some((_, it)) => format!("{} \u{d7}{count}", it.value),
    }
}

impl EvaluatedPart {
    /// The results of the last [`Self::model_defects`] with its `options` as a panel. `view` has the
    /// changed fields of the results. The action of a row has the index of a problem.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// let panel = evaluated.model_check_results(&part, "Inspect.CheckModel", [&[], &[]]);
    /// assert_eq!(panel.title, "Check Model Results");
    /// ```
    pub fn model_check_results(
        &self,
        part: &PartDocument,
        command: &str,
        [options, view]: [&[(String, PanelValue)]; 2],
    ) -> PropertyPanelSpec {
        let (table, view) = self.results_table(part, [options, view]);
        let mut panel = PropertyPanelSpec::new(command, "Check Model Results");
        if table.rows.is_empty() {
            let controls = vec![no_problems(), options_button()];
            panel.sections = vec![section("results", "Results", controls)];
        } else {
            panel.sections = view.sections(&table);
            panel.sorted_tables.insert(TABLE.into(), view.tools.order);
        }
        // A larger window would hide the mark in the view.
        panel.has_small_tables = true;
        panel.actions.can_apply = false;
        panel
    }

    /// The titles and the rows that the results show, as cells for a file.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// assert_eq!(evaluated.model_check_lines(&part, [&[], &[]])[0][..2], ["Name", "Copies"]);
    /// ```
    pub fn model_check_lines(
        &self,
        part: &PartDocument,
        [options, view]: [&[(String, PanelValue)]; 2],
    ) -> Vec<Vec<String>> {
        let (table, _) = self.results_table(part, [options, view]);
        let rows = table.rows.into_iter().map(|(_, cells)| cells);
        std::iter::once(table.titles).chain(rows).collect()
    }

    fn results_table(
        &self,
        part: &PartDocument,
        [options, view]: [&[(String, PanelValue)]; 2],
    ) -> (ResultsTable, ResultsView) {
        let (units, view) = (part.parameters().units(), ResultsView::of(view));
        let options = LocatorOptions::shown(options, units);
        let defects = self.locator_cache().last_check.clone();
        let table = ResultsTable::of(&defects, (&options, &view), units);
        (table, view)
    }
}

fn no_problems() -> PanelControlSpec {
    note("none".into(), "No problems found".into())
}

fn options_button() -> PanelControlSpec {
    button("options", "Options", true)
}
