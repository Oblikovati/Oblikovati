// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::accessible_controls::AccessibleControls;
use crate::declarative::accessible_values::name_hidden_caption;
pub(super) fn draw_parameter_row(
    ui: &Ui,
    doc: u64,
    row: &GuiParameterRow,
    drafts: &mut GuiParameterDrafts,
    actions: &mut Vec<GuiParameterAction>,
) {
    let _identity = ui.push_id(format!("document:{doc}:parameter:{}", row.parameter));
    let ed = row.is_editable();
    ui.table_next_row();
    let name = (doc, row, GuiParameterTextField::Name);
    text_cell(ui, name, ed, drafts, actions);
    draw_row_info_columns(ui, row);
    equation_cell(ui, doc, row, ed, drafts, actions);
    draw_row_value_columns(ui, row);
    draw_row_tail_columns(ui, doc, row, ed, drafts, actions);
}
fn draw_row_tail_columns(
    ui: &Ui,
    doc: u64,
    row: &GuiParameterRow,
    ed: bool,
    drafts: &mut GuiParameterDrafts,
    actions: &mut Vec<GuiParameterAction>,
) {
    let key = (doc, row, GuiParameterToggleField::Key);
    toggle_cell(ui, key, row.detail.is_key, ed, actions);
    let export = (doc, row, GuiParameterToggleField::Export);
    toggle_cell(ui, export, row.detail.exposed_as_property, ed, actions);
    let comment = (doc, row, GuiParameterTextField::Comment);
    text_cell(ui, comment, ed, drafts, actions);
}
fn draw_row_info_columns(ui: &Ui, row: &GuiParameterRow) {
    ui.table_next_column();
    let consumers = row.feature_consumers.iter().map(|(_, name)| name.as_str());
    let deps = row
        .detail
        .dependents
        .as_deref()
        .into_iter()
        .flatten()
        .map(String::as_str);
    ui.plain_text(consumers.chain(deps).collect::<Vec<_>>().join(", "));
    ui.table_next_column();
    ui.plain_text(&row.detail.units);
}
fn draw_row_value_columns(ui: &Ui, row: &GuiParameterRow) {
    ui.table_next_column();
    draw_parameter_value(ui, row);
    ui.table_next_column();
    ui.plain_text(&row.model_value_text);
    ui.table_next_column();
    draw_parameter_tolerance(ui, row);
}
fn text_cell(
    ui: &Ui,
    (doc, row, field): (u64, &GuiParameterRow, GuiParameterTextField),
    editable: bool,
    drafts: &mut GuiParameterDrafts,
    actions: &mut Vec<GuiParameterAction>,
) {
    ui.table_next_column();
    let (label, seed) = parameter_text_seed(row, field);
    if !editable {
        ui.plain_text(seed);
        if field == GuiParameterTextField::Name {
            draw_parameter_row_menu(ui, doc, row, false, actions);
        }
        return;
    }
    let target = parameter_text_target(doc, row.parameter, field);
    draw_text_editor(ui, (label, seed), target, Some(row), drafts, actions);
}
fn parameter_text_target(
    document: u64,
    parameter: u64,
    field: GuiParameterTextField,
) -> GuiParameterTextTarget {
    GuiParameterTextTarget {
        document,
        parameter,
        field,
    }
}
fn draw_text_editor(
    ui: &Ui,
    (label, seed): (&str, &str),
    target: GuiParameterTextTarget,
    row: Option<&GuiParameterRow>,
    drafts: &mut GuiParameterDrafts,
    actions: &mut Vec<GuiParameterAction>,
) {
    ui.set_next_item_width(-1.);
    if drafts.is_pending(target) {
        return draw_pending_text(ui, label, seed, target, drafts);
    }
    let outcome = edit_text_widget(ui, label, seed, target, drafts);
    if let Some(row) = row.filter(|_| target.field == GuiParameterTextField::Name) {
        draw_parameter_row_menu(ui, target.document, row, true, actions);
    }
    record_text_outcome(ui, outcome, actions);
    draw_parameter_draft_issue(ui, drafts, target);
}
fn draw_pending_text(
    ui: &Ui,
    label: &str,
    seed: &str,
    target: GuiParameterTextTarget,
    drafts: &GuiParameterDrafts,
) {
    let mut text = drafts.text(target).unwrap_or(seed).to_owned();
    let _disabled = ui.begin_disabled(true);
    ui.input_text(label, &mut text).build();
    ui.tell_field(spoken_name(target.field), &text);
}
fn record_text_outcome(
    ui: &Ui,
    outcome: Result<Option<GuiParameterTextEdit>, String>,
    actions: &mut Vec<GuiParameterAction>,
) {
    match outcome {
        Ok(Some(edit)) => actions.push(GuiParameterAction::Text(edit)),
        Ok(None) => {}
        Err(issue) => ui.plain_text_wrapped(issue.replace('\0', "\\0")),
    }
}
/// The column gives the caption of a cell, thus the label of its field is hidden.
fn spoken_name(field: GuiParameterTextField) -> &'static str {
    match field {
        GuiParameterTextField::Name => "Name",
        GuiParameterTextField::Equation => "Equation",
        GuiParameterTextField::Comment => "Comment",
    }
}
fn edit_text_widget(
    ui: &Ui,
    label: &str,
    seed: &str,
    target: GuiParameterTextTarget,
    drafts: &mut GuiParameterDrafts,
) -> Result<Option<GuiParameterTextEdit>, String> {
    let text = drafts.text_buffer(target, seed)?;
    ui.input_text(label, text).build();
    ui.tell_field(spoken_name(target.field), text);
    if !ui.is_item_deactivated_after_edit() {
        return Ok(None);
    }
    drafts.submit(target)
}
fn parameter_text_seed(
    row: &GuiParameterRow,
    field: GuiParameterTextField,
) -> (&'static str, &str) {
    match field {
        GuiParameterTextField::Name => ("##name", &row.detail.parameter_info.name),
        GuiParameterTextField::Equation => ("##equation", &row.detail.parameter_info.expression),
        GuiParameterTextField::Comment => ("##comment", &row.detail.comment),
    }
}
fn equation_cell(
    ui: &Ui,
    document: u64,
    row: &GuiParameterRow,
    editable: bool,
    drafts: &mut GuiParameterDrafts,
    actions: &mut Vec<GuiParameterAction>,
) {
    if row.detail.expression_list.is_some() {
        return draw_equation_choices(ui, document, row, editable, drafts, actions);
    }
    if row.detail.units == "boolean" {
        let is_true = row.detail.parameter_info.expression == "true";
        let cell = (document, row, GuiParameterToggleField::Boolean);
        return toggle_cell(ui, cell, is_true, editable, actions);
    }
    let cell = (document, row, GuiParameterTextField::Equation);
    text_cell(ui, cell, editable, drafts, actions);
}
fn draw_equation_choices(
    ui: &Ui,
    document: u64,
    row: &GuiParameterRow,
    editable: bool,
    drafts: &mut GuiParameterDrafts,
    actions: &mut Vec<GuiParameterAction>,
) {
    ui.table_next_column();
    ui.set_next_item_width(-1.);
    let target = GuiParameterTextTarget {
        document,
        parameter: row.parameter,
        field: GuiParameterTextField::Equation,
    };
    draw_parameter_choice_combo(ui, row, target, editable, drafts, actions);
    draw_parameter_draft_issue(ui, drafts, target);
}
fn draw_parameter_choice_combo(
    ui: &Ui,
    row: &GuiParameterRow,
    target: GuiParameterTextTarget,
    editable: bool,
    drafts: &mut GuiParameterDrafts,
    actions: &mut Vec<GuiParameterAction>,
) {
    let _disabled = ui.begin_disabled(!editable || drafts.is_pending(target));
    let cur = &row.detail.parameter_info.expression;
    let Some(_combo) = ui.drop_list("##equation-list", cur).name("Equation").open() else {
        return;
    };
    for choice in choice_labels(row) {
        if crate::widget_abi::selectable(ui, choice, false, false) {
            let outcome = choose_parameter_expression(drafts, target, cur, choice);
            record_text_outcome(ui, outcome, actions);
        }
    }
}
fn choice_labels(row: &GuiParameterRow) -> Vec<&str> {
    let choices = row
        .detail
        .expression_list
        .as_deref()
        .and_then(|list| list.expressions.as_deref())
        .unwrap_or_default();
    let current = row.detail.parameter_info.expression.as_str();
    let mut labels = choices.iter().map(String::as_str).collect::<Vec<_>>();
    if !labels.contains(&current) {
        labels.push(current);
    }
    labels
}
fn draw_parameter_draft_issue(
    ui: &Ui,
    drafts: &GuiParameterDrafts,
    target: GuiParameterTextTarget,
) {
    if let Some(issue) = drafts.issue(target) {
        ui.plain_text_wrapped(issue.replace('\0', "\\0"));
    }
}
fn choose_parameter_expression(
    drafts: &mut GuiParameterDrafts,
    target: GuiParameterTextTarget,
    seed: &str,
    choice: &str,
) -> Result<Option<GuiParameterTextEdit>, String> {
    *drafts.text_buffer(target, seed)? = choice.into();
    drafts.submit(target)
}
fn toggle_cell(
    ui: &Ui,
    (doc, row, field): (u64, &GuiParameterRow, GuiParameterToggleField),
    mut value: bool,
    editable: bool,
    actions: &mut Vec<GuiParameterAction>,
) {
    ui.table_next_column();
    let _disabled = ui.begin_disabled(!editable);
    let _name = name_hidden_caption(toggle_field_name(field));
    if ui.check_row(toggle_field_label(field), &mut value) {
        let action = GuiParameterAction::Toggle {
            document: doc,
            parameter: row.parameter,
            field,
            value,
        };
        actions.push(action);
    }
}
fn toggle_field_label(field: GuiParameterToggleField) -> &'static str {
    match field {
        GuiParameterToggleField::Boolean => "##boolean",
        GuiParameterToggleField::Key => "##key",
        GuiParameterToggleField::Export => "##export",
    }
}
/// The column gives the caption, thus the check box shows none.
fn toggle_field_name(field: GuiParameterToggleField) -> &'static str {
    match field {
        GuiParameterToggleField::Boolean => "Equation",
        GuiParameterToggleField::Key => "Key",
        GuiParameterToggleField::Export => "Export",
    }
}
fn draw_parameter_value(ui: &Ui, row: &GuiParameterRow) {
    ui.plain_text(parameter_value_label(row));
    if !row.detail.parameter_info.health.is_empty() && ui.is_item_hovered() {
        ui.tip_text(&row.detail.parameter_info.health);
    }
}
fn parameter_value_label(row: &GuiParameterRow) -> String {
    let info = &row.detail.parameter_info;
    if info.health.is_empty() {
        return info.value.clone();
    }
    format!("! {}", info.value)
}
fn draw_parameter_tolerance(ui: &Ui, row: &GuiParameterRow) {
    ui.plain_text(&row.tolerance_text);
}
#[cfg(test)]
#[path = "rows/tests.rs"]
mod tests;

fn draw_parameter_row_menu(
    ui: &Ui,
    document: u64,
    row: &GuiParameterRow,
    editable: bool,
    actions: &mut Vec<GuiParameterAction>,
) {
    let Some(_popup) = ui.item_menu(Some("##parameter-row-menu")) else {
        return;
    };
    draw_parameter_row_menu_items(ui, document, row.parameter, editable, actions);
    draw_parameter_value_menu(ui, document, row, editable, actions);
    super::value_type_menu::draw(ui, document, row, actions);
    draw_parameter_tolerance_menu(ui, document, row, editable, actions);
    draw_parameter_group_menu(ui, document, row, actions);
}
fn push_row_op(
    actions: &mut Vec<GuiParameterAction>,
    document: u64,
    parameter: u64,
    operation: GuiParameterRowOperation,
) {
    actions.push(GuiParameterAction::Row {
        document,
        parameter,
        operation,
    });
}

fn draw_parameter_row_menu_items(
    ui: &Ui,
    doc: u64,
    param: u64,
    editable: bool,
    actions: &mut Vec<GuiParameterAction>,
) {
    use GuiParameterRowOperation as Op;
    for (label, op, on) in [
        ("Copy to User Parameter", Op::CopyToUser, true),
        ("Delete Parameter", Op::Delete, editable),
    ] {
        if ui.menu_row_config(label).enabled(on).build() {
            push_row_op(actions, doc, param, op);
        }
    }
}

fn draw_parameter_value_menu(
    ui: &Ui,
    doc: u64,
    row: &GuiParameterRow,
    editable: bool,
    actions: &mut Vec<GuiParameterAction>,
) {
    use GuiParameterRowOperation as Op;
    if !editable || row.detail.units == "boolean" {
        return;
    }
    let has_list = row.detail.expression_list.is_some();
    if ui.menu_row(value_list_label(has_list)) {
        push_row_op(actions, doc, row.parameter, Op::EditValueList);
    }
    if has_list && ui.menu_row("Make Single Value") {
        push_row_op(actions, doc, row.parameter, Op::ClearValueList);
    }
}

fn value_list_label(has_list: bool) -> &'static str {
    if has_list {
        "Edit Multi-Value List…"
    } else {
        "Make Multi-Value…"
    }
}

fn draw_parameter_tolerance_menu(
    ui: &Ui,
    doc: u64,
    row: &GuiParameterRow,
    editable: bool,
    actions: &mut Vec<GuiParameterAction>,
) {
    if !editable || matches!(row.detail.units.as_str(), "text" | "boolean") {
        return;
    }
    use GuiParameterRowOperation as Op;
    for (label, operation) in [
        ("Custom Property Format…", Op::EditPropertyFormat),
        ("Edit Tolerance…", Op::EditTolerance),
    ] {
        if ui.menu_row(label) {
            push_row_op(actions, doc, row.parameter, operation);
        }
    }
}

fn draw_parameter_group_menu(
    ui: &Ui,
    doc: u64,
    row: &GuiParameterRow,
    actions: &mut Vec<GuiParameterAction>,
) {
    use GuiParameterRowOperation as Op;
    if ui.menu_row("Add to Group…") {
        push_row_op(actions, doc, row.parameter, Op::AddToGroup);
    }
    if row.has_groups && ui.menu_row("Remove from Group") {
        push_row_op(actions, doc, row.parameter, Op::RemoveFromGroups);
    }
}
