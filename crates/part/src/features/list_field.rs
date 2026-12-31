// SPDX-License-Identifier: GPL-2.0-only
//! Fields with a changing number of rows: the radius positions of a fillet and the moves of Move
//! Bodies (#4432). The value of such a field is a JSON text, as in the other panel tables.

use super::spec::InitialPanelValues;
use oblikovati_command_core::{PanelControlSpec, PanelValue};
use oblikovati_foundation::Dimension;
use serde_json::{Value, json};

pub(crate) const REMOVE: &str = "Remove";
pub(crate) const EDIT: &str = "Edit";

/// A table with cells that the user types.
#[derive(Debug)]
pub(crate) struct RowSpec {
    pub(crate) columns: &'static [(&'static str, Dimension)],
    pub(crate) defaults: &'static [&'static [&'static str]],
    pub(crate) add_label: &'static str,
    /// The cells of a new row, from the rows that the table has.
    pub(crate) new_row: fn(&[Vec<String>]) -> Vec<String>,
}

/// An ordered list of steps. The fields of the panel show the active step.
#[derive(Debug)]
pub(crate) struct StepSpec {
    pub(crate) add_label: &'static str,
    /// The fields that each step has.
    pub(crate) fields: &'static [&'static str],
    /// The titles of the two texts of a step.
    pub(crate) titles: [&'static str; 2],
    /// The text of one step in the list.
    pub(crate) summary: fn(&InitialPanelValues) -> [String; 2],
    /// The list can have no steps, thus its fields are not in the panel at the start.
    pub(crate) is_optional: bool,
    /// Show a list that has one step. That step is also in the fields, thus a panel in which most
    /// features have one step can omit it.
    pub(crate) lists_one: bool,
}

impl RowSpec {
    pub(crate) fn rows(&self, value: Option<&PanelValue>) -> Vec<Vec<String>> {
        let text = match value {
            Some(PanelValue::Text(text)) => text.as_str(),
            _ => "",
        };
        serde_json::from_str(text).unwrap_or_else(|_| {
            let cells = |row: &&[&str]| row.iter().map(|cell| (*cell).to_owned()).collect();
            self.defaults.iter().map(cells).collect()
        })
    }

    pub(crate) fn controls(&self, id: &str, value: Option<&PanelValue>) -> Vec<PanelControlSpec> {
        let titles = self.columns.iter().map(|(title, _)| (*title).to_owned());
        let rows = self.rows(value).into_iter().enumerate();
        let rows = rows.map(|(at, cells)| (format!("{id}/{at}"), self.cells(id, at, cells)));
        vec![
            table(id, titles.collect(), rows.collect(), &[REMOVE]),
            add_button(id, self.add_label),
        ]
    }

    fn cells(&self, id: &str, row: usize, cells: Vec<String>) -> Vec<PanelControlSpec> {
        let columns = self.columns.iter().zip(cells).enumerate();
        columns
            .map(|(at, ((title, _), value))| PanelControlSpec::TextInput {
                id: format!("{id}/{row}/{at}"),
                label: (*title).into(),
                value,
                required: true,
            })
            .collect()
    }

    /// Change a cell, or add or remove a row; `place` is the control below the field.
    pub(crate) fn edit(
        &self,
        rows: &mut Vec<Vec<String>>,
        place: &str,
        value: &PanelValue,
    ) -> Result<(), String> {
        if place == "add" {
            rows.push((self.new_row)(rows));
            return Ok(());
        }
        edit_row_cell(rows, place, value)
    }
}

fn edit_row_cell(
    rows: &mut Vec<Vec<String>>,
    place: &str,
    value: &PanelValue,
) -> Result<(), String> {
    let refuse = || format!("table edit {place:?} {value:?}: expected a cell or an existing row");
    let (row, column) = place.split_once('/').unwrap_or((place, ""));
    let row: usize = row.parse().map_err(|_| refuse())?;
    match value {
        PanelValue::Choice(action) if action == REMOVE && row < rows.len() => remove_row(rows, row),
        PanelValue::Text(text) => {
            text.clone_into(cell_at(rows, row, column).ok_or_else(refuse)?);
            Ok(())
        }
        _ => Err(refuse()),
    }
}

/// The steps of a list, and the position of the step that the panel fields show.
#[derive(Debug, PartialEq)]
pub(crate) struct Steps {
    pub(crate) active: usize,
    pub(crate) steps: Vec<InitialPanelValues>,
}

impl Steps {
    /// Remove a step. The active step stays active when it is another one.
    fn remove(&mut self, row: usize) {
        self.steps.remove(row);
        let before = usize::from(row < self.active);
        let last = self.steps.len().saturating_sub(1);
        self.active = (self.active - before).min(last);
    }
}

impl StepSpec {
    /// The steps in `values`, with the active step from the fields of the panel.
    pub(crate) fn steps(&self, id: &str, values: &InitialPanelValues) -> Steps {
        let mut list = match values.get(id) {
            Some(PanelValue::Text(text)) => read_steps(text),
            _ => None,
        }
        .unwrap_or_else(|| self.first_steps());
        let is_own = |(field, _): &(&String, &PanelValue)| self.fields.contains(&field.as_str());
        let shown = values.iter().filter(is_own);
        if let Some(active) = list.steps.get_mut(list.active) {
            *active = shown
                .map(|(id, value)| (id.clone(), value.clone()))
                .collect();
        }
        list
    }

    fn first_steps(&self) -> Steps {
        let count = usize::from(!self.is_optional);
        Steps {
            active: 0,
            steps: vec![InitialPanelValues::new(); count],
        }
    }

    pub(crate) fn controls(&self, id: &str, values: &InitialPanelValues) -> Vec<PanelControlSpec> {
        let list = self.steps(id, values);
        if list.steps.is_empty() || (list.steps.len() == 1 && !self.lists_one) {
            return vec![add_button(id, self.add_label)];
        }
        let rows = self.step_rows(id, &list);
        let titles = self.titles.map(str::to_owned).to_vec();
        let actions: &[&str] = if self.can_remove(&list) {
            &[EDIT, REMOVE]
        } else {
            &[EDIT]
        };
        vec![
            table(id, titles, rows, actions),
            add_button(id, self.add_label),
        ]
    }

    fn step_rows(&self, id: &str, list: &Steps) -> Vec<(String, Vec<PanelControlSpec>)> {
        list.steps
            .iter()
            .enumerate()
            .map(|(at, step)| self.step_row(id, at, at == list.active, step))
            .collect()
    }

    fn step_row(
        &self,
        id: &str,
        at: usize,
        is_active: bool,
        step: &InitialPanelValues,
    ) -> (String, Vec<PanelControlSpec>) {
        let row = format!("{id}/{at}");
        let mark = if is_active { "> " } else { "" };
        let [kind, size] = (self.summary)(step);
        let cells = [format!("{mark}{kind}"), size]
            .into_iter()
            .enumerate()
            .map(|(column, text)| PanelControlSpec::Note {
                id: format!("{row}/{column}"),
                text,
            })
            .collect();
        (row, cells)
    }

    fn can_remove(&self, list: &Steps) -> bool {
        self.is_optional || list.steps.len() > 1
    }

    /// Add a step, remove one, or show another one in the fields of the panel.
    pub(crate) fn edit(
        &self,
        id: &str,
        values: &mut InitialPanelValues,
        place: &str,
        value: &PanelValue,
    ) -> Result<(), String> {
        let mut list = self.steps(id, values);
        self.apply_step_edit(&mut list, place, value)?;
        self.show(id, values, &list);
        Ok(())
    }

    fn apply_step_edit(
        &self,
        list: &mut Steps,
        place: &str,
        value: &PanelValue,
    ) -> Result<(), String> {
        if place == "add" {
            list.steps.push(InitialPanelValues::new());
            list.active = list.steps.len() - 1;
            return Ok(());
        }
        self.apply_row_action(list, place, value)
    }

    fn apply_row_action(
        &self,
        list: &mut Steps,
        place: &str,
        value: &PanelValue,
    ) -> Result<(), String> {
        let row = place.parse().ok().filter(|row| *row < list.steps.len());
        match (row, value) {
            (Some(r), PanelValue::Choice(a)) if a == EDIT => list.active = r,
            (Some(r), PanelValue::Choice(a)) if a == REMOVE && self.can_remove(list) => {
                list.remove(r)
            }
            _ => {
                let msg = "expected an existing row, and one row must stay";
                return Err(format!("list edit {place:?} {value:?}: {msg}"));
            }
        }
        Ok(())
    }

    /// Put the fields of the panel into the active step of the list.
    pub(crate) fn store_active(&self, id: &str, values: &mut InitialPanelValues) {
        let list = self.steps(id, values);
        self.show(id, values, &list);
    }

    /// Put the active step of the list into the fields of the panel.
    pub(crate) fn show_stored(&self, id: &str, values: &mut InitialPanelValues) {
        let Some(PanelValue::Text(text)) = values.get(id) else {
            return;
        };
        if let Some(list) = read_steps(text) {
            self.show(id, values, &list);
        }
    }

    /// Put the active step into the fields, and all steps into the value of the list.
    pub(crate) fn show(&self, id: &str, values: &mut InitialPanelValues, list: &Steps) {
        values.retain(|field, _| !self.fields.contains(&field.as_str()));
        values.extend(list.steps.get(list.active).cloned().unwrap_or_default());
        values.insert(id.to_owned(), PanelValue::Text(written(list)));
    }
}

/// Change each size in the value of a list field, for example to the unit of the document.
/// `change` gets the text of a cell, and gives nothing for a text that stays.
pub(crate) fn change_sizes(value: &mut PanelValue, change: &dyn Fn(&str) -> Option<String>) {
    let PanelValue::Text(text) = value else {
        return;
    };
    if let Ok(mut list) = serde_json::from_str::<Value>(text) {
        change_texts(&mut list, change);
        *text = list.to_string();
    }
}

fn change_texts(value: &mut Value, change: &dyn Fn(&str) -> Option<String>) {
    match value {
        Value::String(text) => {
            if let Some(changed) = change(text) {
                *text = changed;
            }
        }
        Value::Array(items) => items.iter_mut().for_each(|it| change_texts(it, change)),
        Value::Object(fields) => fields.values_mut().for_each(|it| change_texts(it, change)),
        _ => {}
    }
}

fn table(
    id: &str,
    columns: Vec<String>,
    rows: Vec<(String, Vec<PanelControlSpec>)>,
    actions: &[&str],
) -> PanelControlSpec {
    PanelControlSpec::Table {
        id: id.into(),
        columns,
        rows,
        row_actions: actions.iter().map(|action| (*action).to_owned()).collect(),
    }
}

fn add_button(id: &str, label: &str) -> PanelControlSpec {
    PanelControlSpec::Button {
        id: format!("{id}/add"),
        label: label.into(),
        enabled: true,
    }
}

fn written(list: &Steps) -> String {
    let step = |values: &InitialPanelValues| -> Value {
        let fields = values.iter().map(|(id, value)| (id.clone(), stored(value)));
        Value::Object(fields.collect())
    };
    let steps: Vec<_> = list.steps.iter().map(step).collect();
    json!({ "active": list.active, "steps": steps }).to_string()
}

/// True when the value of a list has at least one step.
pub(crate) fn has_steps(value: Option<&PanelValue>) -> bool {
    let Some(PanelValue::Text(text)) = value else {
        return false;
    };
    read_steps(text).is_some_and(|list| !list.steps.is_empty())
}

fn read_steps(text: &str) -> Option<Steps> {
    let raw: Value = serde_json::from_str(text).ok()?;
    let steps = raw["steps"].as_array()?.iter().map(|step| {
        let fields = step.as_object()?.iter();
        fields
            .map(|(id, value)| Some((id.clone(), restored(value)?)))
            .collect()
    });
    let steps: Vec<InitialPanelValues> = steps.collect::<Option<_>>()?;
    let active = usize::try_from(raw["active"].as_u64()?).ok()?;
    (active < steps.len().max(1)).then_some(Steps { active, steps })
}

fn stored(value: &PanelValue) -> Value {
    match value {
        PanelValue::Selection(items) => json!({ "items": items }),
        PanelValue::Expression(text) => json!({ "size": text }),
        PanelValue::Quantity(quantity) => json!({ "size": quantity.format_expr() }),
        PanelValue::Choice(choice) => json!({ "choice": choice }),
        PanelValue::Toggle(is_on) => json!({ "on": is_on }),
        PanelValue::Text(text) => json!({ "text": text }),
    }
}

fn restored(raw: &Value) -> Option<PanelValue> {
    let (tag, value) = raw.as_object()?.iter().next()?;
    let text = || value.as_str().map(str::to_owned);
    match tag.as_str() {
        "items" => serde_json::from_value(value.clone())
            .ok()
            .map(PanelValue::Selection),
        "size" => text().map(PanelValue::Expression),
        "choice" => text().map(PanelValue::Choice),
        "on" => value.as_bool().map(PanelValue::Toggle),
        _ => text().map(PanelValue::Text),
    }
}

fn remove_row(rows: &mut Vec<Vec<String>>, row: usize) -> Result<(), String> {
    if rows.len() == 1 {
        return Err("table: expected at least one row".into());
    }
    rows.remove(row);
    Ok(())
}

fn cell_at<'a>(rows: &'a mut [Vec<String>], row: usize, column: &str) -> Option<&'a mut String> {
    rows.get_mut(row)?.get_mut(column.parse::<usize>().ok()?)
}
