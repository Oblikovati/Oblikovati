// SPDX-License-Identifier: GPL-2.0-only
//! The wizard page that gives a new project the libraries of the known projects (#4429).

use super::{keep_open_selectable, record_btn, record_item};
use crate::accessible_controls::AccessibleControls;
use crate::{GuiAccessibleRole as Role, GuiProject};
use imgui::Ui;

const NEW_PROJECT_START: f32 = 320.;
const BUTTONS_START: f32 = 260.;
const LIST_WIDTH: f32 = 230.;

/// The libraries for the new project, and the selected row of each list.
#[derive(Default)]
pub(super) struct LibraryChoice {
    chosen: Vec<String>,
    offered_row: Option<String>,
    chosen_row: Option<String>,
}

impl LibraryChoice {
    pub(super) fn chosen(&self) -> &[String] {
        &self.chosen
    }

    pub(super) fn draw(&mut self, ui: &Ui, projects: &[GuiProject]) {
        let offered = offered_libraries(projects, &self.chosen);
        ui.plain_text("Select Libraries");
        ui.plain_text("All Projects");
        ui.same_line_with_pos(NEW_PROJECT_START);
        ui.plain_text("New Project");
        ui.group(|| library_list(ui, "all", &offered, &mut self.offered_row));
        ui.same_line_with_pos(BUTTONS_START);
        ui.group(|| self.transfer_buttons(ui));
        ui.same_line_with_pos(NEW_PROJECT_START);
        ui.group(|| library_list(ui, "new", &self.chosen, &mut self.chosen_row));
    }

    fn transfer_buttons(&mut self, ui: &Ui) {
        if record_btn(ui, ">>", self.offered_row.is_some()) {
            self.chosen.extend(self.offered_row.take());
        }
        if record_btn(ui, "<<", self.chosen_row.is_some()) {
            let removed = self.chosen_row.take();
            self.chosen.retain(|it| Some(it) != removed.as_ref());
        }
    }
}

/// The libraries of all projects that the new project does not have yet, each one time.
fn offered_libraries(projects: &[GuiProject], chosen: &[String]) -> Vec<String> {
    let known = projects.iter().flat_map(|it| &it.settings.libraries);
    let mut offered: Vec<String> = known.filter(|it| !chosen.contains(it)).cloned().collect();
    offered.sort();
    offered.dedup();
    offered
}

fn library_list(ui: &Ui, list: &str, libraries: &[String], selected: &mut Option<String>) {
    if libraries.is_empty() {
        ui.plain_text("(empty)");
    }
    for library in libraries {
        let shown = super::text_fit::elided(ui, library, LIST_WIDTH);
        let label = format!("{shown}##{list}-{library}");
        let is_selected = selected.as_ref() == Some(library);
        if keep_open_selectable(ui, &label, is_selected, LIST_WIDTH) {
            *selected = Some(library.clone());
        }
        record_item(ui, Role::ListItem, library);
    }
}
