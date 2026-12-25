// SPDX-License-Identifier: GPL-2.0-only
//! What one field of a panel does to the other fields: a value that follows, or a field that the
//! user cannot change now (#4434).

use crate::model::DrawingToleranceMethod;

use super::{
    panel_commit::unit_attributes, sheet_paper, spec_view_fields::DEPTH_PICKS, view_panel,
};
use oblikovati_command_core::{PanelValue, PropertyPanelSpec, ToolLaunchMode};
use std::collections::BTreeMap;

type Values = BTreeMap<String, PanelValue>;

/// Change the values that follow `field`. `before` has the values from before the change.
pub(super) fn after_edit(command: &str, field: &str, before: &Values, values: &mut Values) {
    if command == "Drawing.AddSheet" && ["size", "orientation"].contains(&field) {
        sheet_paper::follow_paper(before, values);
    }
    if command == "Drawing.GeneralDimension" && field == "overridden" {
        start_override(values);
    }
}

/// The override starts with the value of the model, thus the user changes a number that is there.
fn start_override(values: &mut Values) {
    let is_on = values.get("overridden") == Some(&PanelValue::Toggle(true));
    let is_empty =
        matches!(values.get("override"), Some(PanelValue::Text(text)) if text.is_empty());
    if let Some(value) = values.get("model_value").filter(|_| is_on && is_empty) {
        values.insert("override".into(), value.clone());
    }
}

/// Show which fields the user can change with these values.
pub(super) fn adapt(panel: &mut PropertyPanelSpec, mode: ToolLaunchMode, values: &Values) {
    match panel.command_id.as_str() {
        "Drawing.AddSheet" => sheet_paper::lock_lengths(panel, values),
        // A format keeps the paper, the border, and the title block, and no views.
        "Drawing.CreateSheetFormat" => panel.set_enabled("fit", false),
        "Drawing.EditSection" => view_panel::lock_section(panel),
        "Drawing.EditDetail" => view_panel::lock_detail(panel),
        "Drawing.BreakView" => adapt_break(panel, mode),
        "Drawing.BreakOutView" => adapt_break_out(panel, values),
        "Drawing.OverlayView" => adapt_overlay(panel, mode),
        "Drawing.GeneralDimension" => adapt_dimension(panel),
        "Drawing.OrdinateEditor" => panel.set_enabled("model_value", false),
        "Drawing.GeneralTable" => adapt_table(panel, values),
        unit_attributes::COMMAND => unit_attributes::adapt(panel),
        command if view_panel::makes_a_view(command) => view_panel::adapt(panel, mode),
        _ => {}
    }
}

/// If a click can fill a selection field with these values. A break-out has one field for each
/// type of depth, and only the field of the chosen type is in the panel.
pub(super) fn takes_clicks(command: &str, field: &str, values: &Values) -> bool {
    let owner = DEPTH_PICKS.iter().find(|(_, own)| *own == field);
    let chosen = match values.get("depth") {
        Some(PanelValue::Choice(depth)) => depth.as_str(),
        _ => DEPTH_PICKS[0].0,
    };
    command != "Drawing.BreakOutView" || owner.is_none_or(|(depth, _)| *depth == chosen)
}

fn adapt_break_out(panel: &mut PropertyPanelSpec, values: &Values) {
    let command = panel.command_id.clone();
    for (_, field) in DEPTH_PICKS {
        if !takes_clicks(&command, field, values) {
            view_panel::remove(panel, field);
        }
    }
    let from_point = view_panel::is_chosen(panel, "depth", DEPTH_PICKS[0].0);
    panel.set_enabled("depth_mm", from_point);
    // One part has no other parts that a break-out can leave whole.
    panel.set_enabled("all_parts", shows_assembly(values));
}

pub(super) fn shows_assembly(values: &Values) -> bool {
    matches!(values.get("model_kind"), Some(PanelValue::Text(kind)) if kind == view_panel::ASSEMBLY)
}

fn adapt_overlay(panel: &mut PropertyPanelSpec, mode: ToolLaunchMode) {
    view_panel::add_button(panel, "label", ("edit_label", "Edit View Label"));
    // The drawing gives the identifier, which is the name of the overlay in the browser.
    panel.set_enabled("name", false);
    if mode == ToolLaunchMode::Create {
        view_panel::remove(panel, "name");
    }
    panel.set_enabled("work_features", false);
    let shows_tangent = view_panel::is_checked(panel, "tangent");
    panel.set_enabled("foreshortened", shows_tangent);
}

/// A source gives the columns and the rows of its table, thus the user cannot choose their number.
fn adapt_table(panel: &mut PropertyPanelSpec, values: &Values) {
    view_panel::add_button(panel, "source", ("browse", "Browse..."));
    view_panel::add_button(panel, "source", ("select_view", "Select View"));
    let has_source =
        matches!(values.get("source"), Some(PanelValue::Text(path)) if !path.trim().is_empty());
    let unused: &[&str] = match has_source {
        true => &["columns", "rows"],
        false => &["first_row_headings"],
    };
    for field in unused {
        view_panel::remove(panel, field);
    }
}

fn adapt_dimension(panel: &mut PropertyPanelSpec) {
    let mut methods = DrawingToleranceMethod::ALL.into_iter();
    let method = methods.find(|it| view_panel::is_chosen(panel, "tolerance", it.label()));
    let method = method.unwrap_or_default();
    panel.set_enabled("model_value", false);
    let is_overridden = view_panel::is_checked(panel, "overridden");
    panel.set_enabled("override", is_overridden);
    for (field, takes_value) in ["upper", "lower"].into_iter().zip(method.limits()) {
        panel.set_enabled(field, takes_value);
    }
    for field in ["hole", "shaft"] {
        panel.set_enabled(field, method.has_fit());
    }
    let is_inspected = view_panel::is_checked(panel, "inspected");
    for field in ["shape", "label", "rate"] {
        panel.set_enabled(field, is_inspected);
    }
}

fn adapt_break(panel: &mut PropertyPanelSpec, mode: ToolLaunchMode) {
    // The jagged line of the first style has no symbols.
    let has_symbols = view_panel::is_chosen(panel, "break_style", "Structural");
    panel.set_enabled("symbols", has_symbols);
    // The break of the parent is an item of its own, thus the user changes it there.
    if mode != ToolLaunchMode::Create {
        view_panel::remove(panel, "propagate");
    }
}

/// The title of a new item, or of an item that the panel changes.
pub(super) fn title(command: &str, label: &str, mode: ToolLaunchMode) -> String {
    let is_new = mode == ToolLaunchMode::Create;
    match command {
        "Drawing.BaseView" => view_panel::TITLE.to_owned(),
        // This panel always starts from a sheet, and it makes a new format.
        "Drawing.CreateSheetFormat"
        | "Drawing.SectionArrowhead"
        | "Drawing.DimensionArrowhead"
        | unit_attributes::COMMAND => label.to_owned(),
        _ if is_new => label.to_owned(),
        "Drawing.AddSheet" => "Edit Sheet".to_owned(),
        // One editor changes each kind of view.
        _ if view_panel::makes_a_view(command) => view_panel::TITLE.to_owned(),
        _ => format!("Edit {label}"),
    }
}
