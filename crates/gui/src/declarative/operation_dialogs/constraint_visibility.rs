// SPDX-License-Identifier: GPL-2.0-only
//! The Constraint Visibility dialog: the types of the relation marks that a 3D sketch shows.

use crate::accessible_controls::AccessibleControls;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

const TITLE: &str = "Constraint Visibility";
const COLUMN_WIDTH: f32 = 170.0;

/// The types in two columns, and if a 3D sketch can have a relation of the type.
const FILTERS: [(&str, bool); 14] = [
    ("Perpendicular", true),
    ("Parallel", true),
    ("Tangent", true),
    ("Smooth (G2)", true),
    ("Coincident", true),
    ("Equal", true),
    ("Concentric", false),
    ("Symmetric", true),
    ("Collinear", true),
    ("Fix", true),
    ("Horizontal", false),
    ("Vertical", false),
    ("Pattern", false),
    ("Reference", true),
];

/// The types of marks that the user hides.
///
/// # Example
/// ```
/// use oblikovati_gui::GuiConstraintFilters;
/// assert!(GuiConstraintFilters::default().shows("//"));
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GuiConstraintFilters {
    hidden: [bool; FILTERS.len()],
}

impl GuiConstraintFilters {
    /// True when the mark with this text has a visible type.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::GuiConstraintFilters;
    /// assert!(!GuiConstraintFilters::none().shows("Perp"));
    /// ```
    pub fn shows(&self, mark: &str) -> bool {
        let name = filter_of(mark);
        let place = FILTERS.iter().position(|(filter, _)| *filter == name);
        place.is_none_or(|place| !self.hidden[place])
    }

    /// Hide each type that a 3D sketch can have.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::GuiConstraintFilters;
    /// assert_ne!(GuiConstraintFilters::none(), GuiConstraintFilters::default());
    /// ```
    pub fn none() -> Self {
        Self {
            hidden: FILTERS.map(|(_, available)| available),
        }
    }
}

/// A line that is parallel to an axis or to a plane also has a parallel relation.
fn filter_of(mark: &str) -> &'static str {
    match mark {
        "C" | "Mid" | "Face" => "Coincident",
        "Perp" => "Perpendicular",
        "T" => "Tangent",
        "G2" => "Smooth (G2)",
        "Col" => "Collinear",
        "=" => "Equal",
        "Sym" => "Symmetric",
        "Fix" => "Fix",
        "H" => "Horizontal",
        "V" => "Vertical",
        "Con" => "Concentric",
        "Proj" => "Reference",
        _ => "Parallel",
    }
}

/// The boxes of the open dialog, before the user applies them.
#[derive(Default)]
pub(crate) struct ConstraintVisibilityUi {
    staged: Option<GuiConstraintFilters>,
}

impl ConstraintVisibilityUi {
    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(current) = state.constraint_filters else {
            self.staged = None;
            return;
        };
        if self.staged.is_none() {
            ui.open_popup(TITLE);
        }
        let staged = self.staged.get_or_insert(current);
        if let Some(_dialog) = ui.modal_dialog(TITLE) {
            draw_visibility_body(ui, staged, current, actions);
        }
    }
}

fn draw_visibility_body(
    ui: &Ui,
    staged: &mut GuiConstraintFilters,
    current: GuiConstraintFilters,
    actions: &mut Vec<GuiShellAction>,
) {
    draw_filters(ui, staged);
    if ui.push_button("Select All") {
        *staged = GuiConstraintFilters::default();
    }
    ui.same_line();
    if ui.push_button("Clear All") {
        *staged = GuiConstraintFilters::none();
    }
    ui.separator();
    draw_answers(ui, (*staged, current), actions);
}

fn draw_filters(ui: &Ui, staged: &mut GuiConstraintFilters) {
    for (place, (name, available)) in FILTERS.into_iter().enumerate() {
        if place % 2 == 1 {
            ui.same_line_with_pos(COLUMN_WIDTH);
        }
        let _gray = ui.begin_disabled(!available);
        let mut shown = available && !staged.hidden[place];
        if ui.check_row(name, &mut shown) {
            staged.hidden[place] = !shown;
        }
    }
}

fn draw_answers(
    ui: &Ui,
    (staged, current): (GuiConstraintFilters, GuiConstraintFilters),
    actions: &mut Vec<GuiShellAction>,
) {
    let apply = GuiShellAction::SetConstraintFilters(staged);
    if ui.push_button("OK") {
        close_with(ui, actions, Some(apply.clone()));
    }
    ui.same_line();
    if ui.push_button("Cancel") {
        close_with(ui, actions, None);
    }
    ui.same_line();
    let _gray = ui.begin_disabled(staged == current);
    if ui.push_button("Apply") {
        actions.push(apply);
    }
}

fn close_with(ui: &Ui, actions: &mut Vec<GuiShellAction>, extra: Option<GuiShellAction>) {
    ui.close_current_popup();
    actions.extend(extra);
    actions.push(GuiShellAction::CloseConstraintFilters);
}

#[cfg(test)]
#[path = "constraint_visibility_tests.rs"]
mod tests;
