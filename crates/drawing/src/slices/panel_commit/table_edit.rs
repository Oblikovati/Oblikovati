// SPDX-License-Identifier: GPL-2.0-only
//! The panel that changes a table of the sheet: title, headings, column widths, the cells of one
//! row at a time, and the order of the rows (#4399).

use super::table::{HEADINGS, heading, heading_label};
use crate::{
    model::{DrawingDocument, DrawingGeneralTableDefinition, TableRowDefinition, TableSortKey},
    slices::wire::wire_err,
};
use oblikovati_command_core::{
    CommandToken, InteractiveTool, PanelControlSpec, PanelSection, PanelValue, PropertyPanelSpec,
    ToolLaunchMode, ToolPick, ToolStepOutcome,
};
use oblikovati_foundation::{Dimension, DomainError, FeatureId};
use std::collections::BTreeMap;

const PROMPT: &str = "Change the table, then press OK";
const ROW_ACTIONS: &[&str] = &["Keep Row", "Insert Row Below", "Delete Row"];
const UNSORTED: &str = "Keep Order";

/// A copy of the table with the changes of the user, and the changes for OK.
struct TableEditTool {
    mode: ToolLaunchMode,
    table: DrawingGeneralTableDefinition,
    changes: BTreeMap<String, PanelValue>,
}

/// The panel of the table with this position among the tables of the active sheet.
pub(in crate::slices) fn table_tool(
    doc: &DrawingDocument,
    index: usize,
) -> Result<Box<dyn InteractiveTool>, DomainError> {
    let target_id = FeatureId::new(index as u64 + 1)?;
    Ok(Box::new(TableEditTool {
        mode: ToolLaunchMode::Edit { target_id },
        table: table_at(doc, target_id)?.clone(),
        changes: BTreeMap::new(),
    }))
}

fn table_at(
    doc: &DrawingDocument,
    target: FeatureId,
) -> Result<&DrawingGeneralTableDefinition, DomainError> {
    let tables = doc.general_tables_on_sheet(doc.active_sheet());
    let found = tables.get(target.raw() as usize - 1).copied();
    let expected = || format!("one of {} tables, got {}", tables.len(), target.raw());
    found.ok_or_else(|| wire_err("editTable", expected()))
}

pub(super) fn commit(
    doc: &mut DrawingDocument,
    target: FeatureId,
    changes: &BTreeMap<String, PanelValue>,
) -> Result<String, DomainError> {
    let refusal = |cause| wire_err("editTable", cause);
    let mut table = table_at(doc, target)?.clone();
    for (field, value) in changes {
        change(&mut table, field, value).map_err(refusal)?;
    }
    act_on_row(&mut table, changes).map_err(refusal)?;
    sort(&mut table, changes);
    let done = format!("Changed table {}", table.name);
    let changed = doc.update_general_table(doc.active_sheet(), table);
    changed.map_err(|cause| wire_err("editTable", cause))?;
    Ok(done)
}

/// Write one field into the table. The fields of the row action and of the order wait for OK.
fn change(
    table: &mut DrawingGeneralTableDefinition,
    field: &str,
    value: &PanelValue,
) -> Result<(), String> {
    let (name, place) = field.split_once(':').unwrap_or((field, ""));
    match (name, value) {
        ("title", PanelValue::Text(text)) => table.title.clone_from(text),
        ("show_title", PanelValue::Toggle(shown)) => table.show_title = *shown,
        ("heading", PanelValue::Choice(label)) => {
            table.heading_placement = heading(label).map_err(|cause| cause.to_string())?;
        }
        ("head", PanelValue::Text(text)) => {
            let index = index_in(place, table.columns.len())?;
            table.columns[index].heading.clone_from(text);
        }
        ("width", PanelValue::Expression(text)) => {
            let index = index_in(place, table.columns.len())?;
            table.columns[index].width_mm = width(text)?;
        }
        ("shown", PanelValue::Toggle(shown)) => row_at(table, place)?.visible = *shown,
        ("cell", PanelValue::Text(text)) => write_cell(table, place, text)?,
        ("row", PanelValue::Expression(text)) => {
            row_number(text, table.rows.len())?;
        }
        ("row_action" | "sort", PanelValue::Choice(_)) | ("descending", PanelValue::Toggle(_)) => {}
        _ => {
            return Err(format!(
                "a field of the table panel, got {field:?} = {value:?}"
            ));
        }
    }
    Ok(())
}

fn index_in(text: &str, count: usize) -> Result<usize, String> {
    let index = text.parse().ok().filter(|index| *index < count);
    index.ok_or_else(|| format!("a position below {count}, got {text:?}"))
}

fn row_at<'a>(
    table: &'a mut DrawingGeneralTableDefinition,
    place: &str,
) -> Result<&'a mut TableRowDefinition, String> {
    let index = index_in(place, table.rows.len())?;
    Ok(&mut table.rows[index])
}

/// A cell that the user wrote keeps its text when the source file changes.
fn write_cell(
    table: &mut DrawingGeneralTableDefinition,
    place: &str,
    text: &str,
) -> Result<(), String> {
    let (row, column) = place.split_once(':').unwrap_or((place, ""));
    let columns = table.columns.len();
    let column = index_in(column, columns)?;
    let row = row_at(table, row)?;
    row.cells.resize(columns, String::new());
    text.clone_into(&mut row.cells[column]);
    row.static_value = row.source_derived;
    Ok(())
}

fn width(text: &str) -> Result<f64, String> {
    let width = text.trim().parse::<f64>().ok();
    let width = width.filter(|width| width.is_finite() && *width > 0.0);
    width.ok_or_else(|| format!("a column width above 0 mm, got {text:?}"))
}

/// The user counts the rows from one.
fn row_number(text: &str, count: usize) -> Result<usize, String> {
    let number = text.trim().parse::<usize>().ok();
    let index = number.and_then(|number| number.checked_sub(1));
    let index = index.filter(|index| *index < count);
    index.ok_or_else(|| format!("a row from 1 to {count}, got {text:?}"))
}

/// The row that the panel shows. A table without rows has none.
fn current_row(
    table: &DrawingGeneralTableDefinition,
    changes: &BTreeMap<String, PanelValue>,
) -> Option<usize> {
    let typed = match changes.get("row") {
        Some(PanelValue::Expression(text)) => row_number(text, table.rows.len()).ok(),
        _ => None,
    };
    typed.or((!table.rows.is_empty()).then_some(0))
}

fn chosen<'a>(changes: &'a BTreeMap<String, PanelValue>, field: &str) -> Option<&'a str> {
    match changes.get(field) {
        Some(PanelValue::Choice(label)) => Some(label),
        _ => None,
    }
}

fn act_on_row(
    table: &mut DrawingGeneralTableDefinition,
    changes: &BTreeMap<String, PanelValue>,
) -> Result<(), String> {
    let row = current_row(table, changes);
    match (chosen(changes, "row_action"), row) {
        (Some("Insert Row Below"), Some(row)) => table.insert_row_after(row),
        (Some("Insert Row Below"), None) => table.insert_row_after(0),
        (Some("Delete Row"), Some(row)) if !table.remove_row(row) => {
            let number = row + 1;
            return Err(format!("a row without a source file, got row {number}"));
        }
        _ => {}
    }
    Ok(())
}

fn sort(table: &mut DrawingGeneralTableDefinition, changes: &BTreeMap<String, PanelValue>) {
    let labels = sort_labels(table);
    let label = chosen(changes, "sort");
    let position = labels.iter().position(|own| Some(own.as_str()) == label);
    let descending = changes.get("descending") == Some(&PanelValue::Toggle(true));
    if let Some(column_index) = position.and_then(|position| position.checked_sub(1)) {
        let ascending = !descending;
        table.sort_rows(&[TableSortKey {
            column_index,
            ascending,
        }]);
    }
}

/// Two columns can have the same heading, thus a label has the number of its column.
fn sort_labels(table: &DrawingGeneralTableDefinition) -> Vec<String> {
    let columns = (1..).zip(&table.columns);
    let columns = columns.map(|(number, column)| format!("{number}: {}", column.heading));
    std::iter::once(UNSORTED.to_owned())
        .chain(columns)
        .collect()
}

impl TableEditTool {
    fn table_section(&self) -> PanelSection {
        let options: Vec<String> = HEADINGS.iter().map(|label| (*label).to_owned()).collect();
        let now = heading_label(self.table.heading_placement);
        let controls = vec![
            text("title".into(), "Title", &self.table.title),
            toggle("show_title".into(), "Show Title", self.table.show_title),
            choice("heading", "Heading", options, now),
        ];
        section("table", "Table", controls)
    }

    fn column_section(&self) -> PanelSection {
        let columns = self.table.columns.iter().enumerate();
        let controls = columns.flat_map(|(index, column)| {
            let number = index + 1;
            let width = column.width_mm.to_string();
            [
                text(
                    format!("head:{index}"),
                    &format!("Heading {number}"),
                    &column.heading,
                ),
                quantity(
                    format!("width:{index}"),
                    &format!("Width {number} (mm)"),
                    width,
                ),
            ]
        });
        section("columns", "Columns", controls.collect())
    }

    fn row_section(&self) -> PanelSection {
        let options = ROW_ACTIONS
            .iter()
            .map(|label| (*label).to_owned())
            .collect();
        let action = chosen(&self.changes, "row_action").unwrap_or(ROW_ACTIONS[0]);
        let action = choice("row_action", "On OK", options, action);
        let Some(index) = current_row(&self.table, &self.changes) else {
            return section("row", "Row", vec![action]);
        };
        let row = &self.table.rows[index];
        let count = self.table.rows.len();
        let number = (index + 1).to_string();
        let mut controls = vec![quantity(
            "row".into(),
            &format!("Row (1 to {count})"),
            number,
        )];
        for (column, definition) in self.table.columns.iter().enumerate() {
            let cell = row.cells.get(column).map_or("", String::as_str);
            controls.push(text(
                format!("cell:{index}:{column}"),
                &definition.heading,
                cell,
            ));
        }
        controls.push(toggle(format!("shown:{index}"), "Show Row", row.visible));
        controls.push(action);
        section("row", "Row", controls)
    }

    fn order_section(&self) -> PanelSection {
        let options = sort_labels(&self.table);
        let label =
            chosen(&self.changes, "sort").filter(|label| options.iter().any(|o| o == label));
        let label = label.unwrap_or(UNSORTED).to_owned();
        let descending = self.changes.get("descending") == Some(&PanelValue::Toggle(true));
        let controls = vec![
            choice("sort", "Sort by", options, &label),
            toggle("descending".into(), "Descending", descending),
        ];
        section("order", "Sort", controls)
    }
}

impl InteractiveTool for TableEditTool {
    fn command_id(&self) -> &str {
        "Drawing.GeneralTable"
    }

    fn launch_mode(&self) -> ToolLaunchMode {
        self.mode
    }

    fn prompt(&self) -> &str {
        PROMPT
    }

    fn options(&self) -> &[&str] {
        &["OK"]
    }

    fn panel_spec(&self) -> PropertyPanelSpec {
        let title = format!("Edit Table {}", self.table.name);
        let mut panel = PropertyPanelSpec::new(self.command_id(), title);
        panel.sections = vec![
            self.table_section(),
            self.row_section(),
            self.order_section(),
            self.column_section(),
        ];
        panel
    }

    fn commit_values(&self) -> BTreeMap<String, PanelValue> {
        self.changes.clone()
    }

    fn on_viewport_pick(&mut self, _: ToolPick) -> ToolStepOutcome {
        rejected("Edit Table: press OK or Cancel first".into())
    }

    fn on_panel_edit(&mut self, field_id: &str, value: PanelValue) -> ToolStepOutcome {
        if let Err(expected) = change(&mut self.table, field_id, &value) {
            return rejected(format!("Edit Table: expected {expected}"));
        }
        self.changes.insert(field_id.to_owned(), value);
        ToolStepOutcome::Continue {
            prompt: PROMPT.into(),
            message: None,
        }
    }

    fn on_command_token(&mut self, token: &CommandToken) -> ToolStepOutcome {
        match token {
            CommandToken::Keyword(word) if word.eq_ignore_ascii_case("OK") => self.on_enter(),
            other => rejected(format!("Edit Table: expected OK, got {other:?}")),
        }
    }

    fn on_enter(&mut self) -> ToolStepOutcome {
        ToolStepOutcome::Committed {
            message: "Committed Edit Table".into(),
        }
    }

    fn on_escape(&mut self) -> ToolStepOutcome {
        ToolStepOutcome::Cancelled {
            message: "Cancelled Edit Table".into(),
        }
    }
}

fn rejected(reason: String) -> ToolStepOutcome {
    ToolStepOutcome::Rejected { reason }
}

fn section(id: &str, title: &str, controls: Vec<PanelControlSpec>) -> PanelSection {
    PanelSection {
        id: id.into(),
        title: title.into(),
        collapsed: false,
        controls,
    }
}

fn text(id: String, label: &str, value: &str) -> PanelControlSpec {
    PanelControlSpec::TextInput {
        id,
        label: label.into(),
        value: value.into(),
        required: false,
    }
}

fn toggle(id: String, label: &str, checked: bool) -> PanelControlSpec {
    PanelControlSpec::Toggle {
        id,
        label: label.into(),
        checked,
    }
}

fn quantity(id: String, label: &str, expression: String) -> PanelControlSpec {
    PanelControlSpec::QuantityInput {
        id,
        label: label.into(),
        dimension: Dimension::Unitless,
        expression,
        parameter_menu: false,
    }
}

fn choice(id: &str, label: &str, options: Vec<String>, selected: &str) -> PanelControlSpec {
    PanelControlSpec::EnumChoice {
        id: id.into(),
        label: label.into(),
        options,
        selected: selected.into(),
        radio: false,
    }
}
