// SPDX-License-Identifier: GPL-2.0-only
//! What the user wants to see in Deviation Table, and its window (#4405).

use super::{
    Locator, LocatorOptions,
    deviation_table::DeviationTable,
    number_field::number_field,
    panel::{button, section},
    table_fields::BANDS,
    table_rows::{SampleBands, TableRow, number_of},
};
use oblikovati_command_core::{PanelControlSpec, PanelSection, PanelValue, PropertyPanelSpec};
use oblikovati_foundation::{Dimension, UnitsOfMeasure};
use std::cmp::Ordering;

/// The fields of the window. A click on a title of a column gives its name to the table.
const TABLE: &str = "deviations";
const SHOW: &str = "show";
const TYPE: &str = "type";
const CLIP: &str = "clipToBand";
const RESET: &str = "resetBand";
const FILE: &str = "file";
const REPLACE: &str = "replace";
const SAVE: &str = "save";

const LOCATORS: &str = "Locators";
const SAMPLES: &str = "Samples";
const ALL: &str = "All";
const NO_LOCATOR: &str = "No deviation locators";
/// The action of a row that selects its locator in the view.
const SELECT: &str = "Select";

/// The choices of the user in the window of the table.
#[derive(Default)]
pub(super) struct TableView {
    pub(super) shows_samples: bool,
    pub(super) bands: SampleBands,
    /// The name of the only tool whose locators are in the table.
    tool: Option<String>,
    /// The title of the column, and whether the largest value is the first one.
    order: Option<(String, bool)>,
    file: String,
    /// The file that the user permits to replace with a second click.
    replaced: String,
}

impl TableView {
    pub(super) fn of(fields: &[(String, PanelValue)], units: &UnitsOfMeasure) -> Self {
        let mut view = Self::default();
        for (field, value) in fields {
            view.take((field, value), units);
        }
        view
    }

    fn take(&mut self, (field, value): (&str, &PanelValue), units: &UnitsOfMeasure) {
        match (field, value) {
            (TABLE, PanelValue::Choice(column)) => self.turn_order(column),
            (SHOW, PanelValue::Choice(shown)) => self.shows_samples = shown == SAMPLES,
            (TYPE, PanelValue::Choice(tool)) => self.tool = (tool != ALL).then(|| tool.clone()),
            (CLIP, _) => self.bands.is_clipped = true,
            (RESET, _) => self.bands = SampleBands::default(),
            (FILE, PanelValue::Text(path)) => self.file.clone_from(path),
            (REPLACE, PanelValue::Text(path)) => self.replaced.clone_from(path),
            _ if number_field(field).is_some() => {
                let typed = [(field.to_owned(), value.clone())];
                let limits = std::mem::take(&mut self.bands.limits);
                self.bands.limits = limits.with_correct(&typed, units);
            }
            _ => {}
        }
    }

    /// A second click on a title turns the sequence.
    fn turn_order(&mut self, column: &str) {
        let is_turned = match &self.order {
            Some((last, is_turned)) if last == column => !is_turned,
            _ => false,
        };
        self.order = Some((column.to_owned(), is_turned));
    }

    pub(super) fn lists(&self, locator: &Locator) -> bool {
        let tool = self.tool.as_ref();
        tool.is_none_or(|tool| tool == locator.kind.tool().name)
    }

    /// The rows with the value of the chosen column as their sequence. Equal rows keep their places.
    pub(super) fn sort(&self, rows: &mut [TableRow]) {
        let Some((column, is_turned)) = &self.order else {
            return;
        };
        let Some(index) = self.columns().iter().position(|it| it == column) else {
            return;
        };
        rows.sort_by(|a, b| compared(&a.cells[index].0, &b.cells[index].0, *is_turned));
    }

    /// The titles for a file, each with the unit of its numbers.
    pub(super) fn titles(&self, units: &UnitsOfMeasure) -> Vec<String> {
        let length = units.preferred_name(Dimension::Length);
        let title = |column: &&str| match *column {
            name if !self.shows_samples || ["Name", "Status"].contains(&name) => name.to_owned(),
            "Angle G1" => format!("Angle G1 ({})", units.preferred_name(Dimension::Angle)),
            "Curvature G2" => "Curvature G2 (%)".to_owned(),
            name => format!("{name} ({length})"),
        };
        self.columns().iter().map(title).collect()
    }

    pub(super) fn panel(
        &self,
        command: &str,
        table: &DeviationTable,
        rows: &[TableRow],
        units: &UnitsOfMeasure,
    ) -> PropertyPanelSpec {
        let mut panel = PropertyPanelSpec::new(command, "Deviation Table");
        if table.measured.is_empty() {
            let empty = note("empty".into(), NO_LOCATOR.into());
            panel.sections = vec![section("values", "Values", vec![empty])];
            return panel;
        }
        panel.sections = self.sections(table, rows, units);
        panel.sorted_tables.insert(TABLE.into(), self.order.clone());
        let red = rows.iter().flat_map(|row| self.problem_cells(row));
        panel.refused_fields = red.collect();
        panel
    }

    fn sections(
        &self,
        table: &DeviationTable,
        rows: &[TableRow],
        units: &UnitsOfMeasure,
    ) -> Vec<PanelSection> {
        let values = section("values", "Values", vec![self.table(rows)]);
        let band = self.shows_samples.then(|| self.band_section(units));
        let first = [values, self.view_section(table)].into_iter();
        first.chain(band).chain([self.file_section()]).collect()
    }

    /// The identities of the red cells.
    fn problem_cells(&self, row: &TableRow) -> Vec<String> {
        let cells = row.cells.iter().enumerate();
        let problems = cells.filter(|(_, (_, is_problem))| *is_problem);
        problems
            .map(|(index, _)| self.cell_id(row, index))
            .collect()
    }

    fn cell_id(&self, row: &TableRow, index: usize) -> String {
        format!("{}/{}", row.id, self.columns()[index])
    }

    fn table(&self, rows: &[TableRow]) -> PanelControlSpec {
        let row = |row: &TableRow| {
            let cells = row.cells.iter().enumerate();
            let cells =
                cells.map(|(index, (text, _))| note(self.cell_id(row, index), text.clone()));
            (row.id.clone(), cells.collect())
        };
        PanelControlSpec::Table {
            id: TABLE.into(),
            columns: self.columns().iter().map(|it| (*it).to_owned()).collect(),
            rows: rows.iter().map(row).collect(),
            row_actions: vec![SELECT.into()],
        }
    }

    fn view_section(&self, table: &DeviationTable) -> PanelSection {
        let shown = [LOCATORS, SAMPLES][usize::from(self.shows_samples)];
        let both = [LOCATORS, SAMPLES].map(String::from).to_vec();
        let tool = self.tool.as_deref().unwrap_or(ALL);
        let controls = vec![
            list((SHOW, "Show"), both, shown),
            list((TYPE, "Filter Type"), listed_tools(table), tool),
        ];
        section("view", "View", controls)
    }

    fn band_section(&self, units: &UnitsOfMeasure) -> PanelSection {
        let limits: &LocatorOptions = &self.bands.limits;
        let fields = BANDS.into_iter().flatten();
        let mut controls: Vec<_> = fields.map(|it| it.control(limits, units)).collect();
        controls.push(button(CLIP, "Clip To Band", !self.bands.is_clipped));
        controls.push(button(RESET, "Reset Band", true));
        section("band", "Band", controls)
    }

    fn file_section(&self) -> PanelSection {
        let file = PanelControlSpec::TextInput {
            id: FILE.into(),
            label: "CSV File".into(),
            value: self.file.clone(),
            required: false,
        };
        let is_known = !self.file.is_empty() && self.file == self.replaced;
        let save = if is_known { "Replace" } else { "Save" };
        let save = button(SAVE, save, !self.file.trim().is_empty());
        section("file", "Export", vec![file, save])
    }
}

/// "All", and only the types that the document has.
fn listed_tools(table: &DeviationTable) -> Vec<String> {
    let mut tools = vec![ALL.to_owned()];
    for measured in &table.measured {
        let tool = measured.locator.kind.tool().name;
        if !tools.iter().any(|it| it == tool) {
            tools.push(tool.to_owned());
        }
    }
    tools
}

fn list((id, label): (&str, &str), options: Vec<String>, selected: &str) -> PanelControlSpec {
    PanelControlSpec::EnumChoice {
        id: id.into(),
        label: label.into(),
        options,
        selected: selected.into(),
        radio: false,
    }
}

fn note(id: String, text: String) -> PanelControlSpec {
    PanelControlSpec::Note { id, text }
}

/// Numbers by their size and texts by their letters. A cell without a number is after all numbers,
/// also when the largest one is the first.
fn compared(a: &str, b: &str, is_turned: bool) -> Ordering {
    let turned = |order: Ordering| if is_turned { order.reverse() } else { order };
    match (number_of(a), number_of(b)) {
        (Some(a), Some(b)) => turned(a.total_cmp(&b)),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => turned(a.cmp(b)),
    }
}
