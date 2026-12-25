// SPDX-License-Identifier: GPL-2.0-only
//! General Table: its panel, the click for its place, and the selected table of the sheet (#4399).
//! OK closes the panel, because the panel can be above the place that the user wants.

use super::{GRIP_MM, base_view, view_panels};
use crate::runtime::DesktopRuntime;
use oblikovati_gui::declarative::view_models::drawing::GuiDrawingGeneralTableDefinition as Table;
use oblikovati_gui::{GuiSelectedTable, GuiSheetMark, GuiSheetMarkShape, GuiSheetNotice};
use oblikovati_workspace::DocumentFiles;
use std::{cell::RefCell, sync::Arc};

const GENERAL_TABLE: &str = "Drawing.GeneralTable";
const PLACE_PROMPT: &str = "Click a location on the sheet to place table";
const VIEW_PROMPT: &str = "Click the drawing view that has the table";
const NOT_A_SOURCE: &str = "The selected file or view lacks valid reference information to create \
a table. Select another file or drawing view.";

/// What the panel of a new table waits for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum PanelStep {
    #[default]
    Values,
    /// The file window is open.
    File,
    View,
    /// The panel is closed, and the next click is the place of the table.
    Place,
}

#[derive(Default)]
pub(super) struct TableTool {
    step: PanelStep,
    selected: Option<GuiSelectedTable>,
    /// The name of the table in the Table Editor.
    pub(super) edited: Option<String>,
    /// The table that the editor shows; it is the same one until the sheet changes.
    pub(super) shown: RefCell<Option<Arc<Table>>>,
}

impl TableTool {
    pub(super) fn select(&mut self, name: Option<String>, is_outdated: bool) {
        self.selected = name.map(|name| GuiSelectedTable { name, is_outdated });
    }

    pub(super) fn selected(&self) -> Option<&GuiSelectedTable> {
        self.selected.as_ref()
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The step of the panel; `None` when the user places no table.
    fn table_step(&self) -> Option<PanelStep> {
        let tool = self.workspace.repl().active_tool()?;
        (tool.command_id() == GENERAL_TABLE).then_some(self.frame.sheet_tool.table.step)
    }

    /// A new panel starts with its values.
    pub(in crate::runtime) fn restart_table_panel(&mut self) {
        self.frame.sheet_tool.table.step = PanelStep::Values;
    }

    pub(super) fn waits_for_table_place(&self) -> bool {
        self.table_step() == Some(PanelStep::Place)
    }

    /// OK closes the panel and asks for the place; `false` when no table needs a place.
    pub(super) fn ask_for_table_place(&mut self) -> bool {
        let tool = self.workspace.repl().active_tool();
        let place = tool.map(|tool| view_panels::points_of(&tool.commit_values(), "location"));
        let has_no_place = place.is_some_and(|place| place.is_empty());
        if self.table_step().is_none() || !has_no_place {
            return false;
        }
        self.frame.sheet_tool.table.step = PanelStep::Place;
        self.shell.close_property_panel();
        self.status_message = PLACE_PROMPT.into();
        true
    }

    /// Give a click on the sheet to the panel of a new table; `false` when none is open.
    pub(super) fn give_table_click(&mut self, at: [f64; 2]) -> bool {
        match self.table_step() {
            None => return false,
            Some(PanelStep::Place) => {
                // A place that the sheet refuses opens the panel again.
                self.restart_table_panel();
                self.place_panel_item(at);
            }
            Some(PanelStep::View) => self.take_table_view(at),
            Some(_) => {
                let tool = self.workspace.repl().active_tool();
                let prompt = tool.map(|tool| tool.prompt().to_owned());
                self.status_message = prompt.unwrap_or_default();
            }
        }
        true
    }

    /// The views of a drawing show models, and a model has no table yet.
    fn take_table_view(&mut self, at: [f64; 2]) {
        let scene = self.active_sheet();
        let mut views = scene.iter().flat_map(|scene| &scene.views);
        if !views.any(|(_, bounds)| base_view::contains(*bounds, at)) {
            self.status_message = VIEW_PROMPT.into();
            return;
        }
        self.restart_table_panel();
        self.tell_table_notice("Table Warning", NOT_A_SOURCE.into());
    }

    /// The buttons beside the source of a new table; `false` for each other field.
    pub(in crate::runtime) fn press_table_button(&mut self, field: &str) -> bool {
        let step = match field {
            "browse" => PanelStep::File,
            "select_view" => PanelStep::View,
            _ => return false,
        };
        if self.table_step().is_none() {
            return false;
        }
        self.frame.sheet_tool.table.step = step;
        if step == PanelStep::View {
            self.status_message = VIEW_PROMPT.into();
        }
        true
    }

    /// The folder where the file window for a source starts; `None` while it is closed.
    pub(in crate::runtime) fn table_source_folder(&self) -> Option<String> {
        let is_open = self.table_step() == Some(PanelStep::File);
        is_open.then(|| self.folder_beside_front())
    }

    /// `None` is Cancel in the file window. A file without rows leaves the source as it is.
    pub(super) fn take_table_source(&mut self, file: Option<&str>) {
        self.restart_table_panel();
        let given = file.map(|file| self.workspace.give_source_to_table(file));
        match given {
            None => {}
            Some(Ok(step)) => self.show_panel_after(step),
            Some(Err(cause)) => {
                self.tell_table_notice("Table Warning", format!("{NOT_A_SOURCE}\n{cause}"));
            }
        }
    }

    pub(super) fn tell_table_notice(&mut self, title: &'static str, text: String) {
        self.frame.sheet_notice = Some(GuiSheetNotice {
            title,
            text,
            answer: "OK",
        });
    }

    /// The lower left and the upper right corner of the table in the editor or of the selected one.
    fn marked_table(&self) -> Option<[[f64; 2]; 2]> {
        let table = &self.frame.sheet_tool.table;
        let selected = table.selected().map(|table| &table.name);
        let name = table.edited.as_ref().or(selected)?;
        self.workspace.sheet_table_bounds(name)
    }

    /// The line around the marked table.
    pub(super) fn table_outline(&self) -> Option<Vec<[f64; 2]>> {
        let [low, high] = self.marked_table()?;
        let corners = [low, [high[0], low[1]], high, [low[0], high[1]], low];
        Some(corners.to_vec())
    }

    /// A handle at each corner of the marked table and at the middle of each side.
    pub(super) fn table_handles(&self) -> Vec<GuiSheetMark> {
        let bounds = self.marked_table();
        bounds.map_or_else(Vec::new, |bounds| handles(bounds).collect())
    }
}

fn handles([low, high]: [[f64; 2]; 2]) -> impl Iterator<Item = GuiSheetMark> {
    let steps = (0..3).flat_map(|column| (0..3).map(move |row| [column, row]));
    let on_edge = steps.filter(|step| *step != [1, 1]);
    on_edge.map(move |step| {
        let at = [0, 1].map(|k| low[k] + 0.5 * f64::from(step[k]) * (high[k] - low[k]));
        GuiSheetMark {
            name: "Table Handle".into(),
            bounds_mm: [at.map(|it| it - GRIP_MM), at.map(|it| it + GRIP_MM)],
            shape: GuiSheetMarkShape::Boundary,
        }
    })
}

#[cfg(test)]
#[path = "table_tests.rs"]
pub(super) mod tests;
