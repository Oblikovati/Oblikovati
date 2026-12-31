// SPDX-License-Identifier: GPL-2.0-only
//! Geometry Format: the color, the line type, and the weight of the selected sketch curves, and of
//! the next ones (#4430). Each choice changes the curves immediately, thus there is no OK.

mod line_types;
#[cfg(test)]
mod tests;

use crate::accessible_controls::AccessibleControls;
use crate::application::model_browser::line_style_lists::{
    ColorPick, ListEscape, StyleLists, type_row_with_other, weight_row,
};
use crate::{
    GuiCommandState, GuiShellAction, GuiSketchLineStyle, GuiStyleVaries,
    dockable_lifecycle::{DockRegistry, DockableState},
    dockable_window::DockableWindow,
};
use imgui::Ui;
use line_types::LineTypeDialogs;

const WINDOW: &str = "Geometry Format";
/// Beside the browser, thus the window does not cover the curves in the middle of the view.
const POSITION: [f32; 2] = [300., 200.];
const SIZE: [f32; 2] = [340., 170.];

/// What the user does in the Geometry Format window.
///
/// # Example
/// ```
/// use oblikovati_gui::{GuiCurveFormatAction, GuiShellAction};
/// let red = GuiCurveFormatAction::SetColor(Some([255, 0, 0]));
/// assert_ne!(red, GuiCurveFormatAction::SetColor(None));
/// let _ = GuiShellAction::CurveFormat(red);
/// ```
#[derive(Clone, Debug, PartialEq)]
pub enum GuiCurveFormatAction {
    SetColor(Option<[u8; 3]>),
    /// A name of the list, or a name that a file gave.
    SetLineType(Option<String>),
    /// In millimeters.
    SetWeight(Option<f32>),
    ShowFormats(bool),
    /// Read the names of the line types in this file.
    ReadLineTypes(String),
    /// Add a type of the file that was read to the types that the user can select.
    LoadLineType(String),
    Close,
}

/// The name of a line type and the text that shows its pattern.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiLineTypeRow {
    pub name: String,
    pub description: String,
}

/// The open Geometry Format window.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GuiCurveFormatWindow {
    pub style: GuiSketchLineStyle,
    pub varies: GuiStyleVaries,
    pub shows_formats: bool,
    /// The types that the user loaded in this session, and those of the sketch.
    pub loaded: Vec<GuiLineTypeRow>,
    /// The name of the definition file.
    pub file: String,
    /// The types in the definition file.
    pub available: Vec<GuiLineTypeRow>,
}

/// The lists show the format that the host gives in each frame.
#[derive(Default)]
pub(crate) struct CurveFormatUi {
    dock: DockableState,
    lists: StyleLists,
    colors: ColorPick,
    line_types: LineTypeDialogs,
    escape: ListEscape,
}

impl DockableWindow for CurveFormatUi {}

impl CurveFormatUi {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(WINDOW, &self.dock)
    }

    pub(crate) fn sync_before_docking(&self, state: &GuiCommandState) {
        self.dock.set_open(state.curve_format.is_some());
    }

    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(shown) = &state.curve_format else {
            return;
        };
        Self::fit_dockable(ui, WINDOW, POSITION, SIZE);
        let (mut open, mut escaped, mut asked) = (true, false, Vec::new());
        Self::dockable_window(ui, WINDOW, &mut open).build(|| {
            self.contents(ui, shown, &mut asked);
            escaped = self.escape.closes_window(ui);
        });
        if escaped || !open {
            asked.push(GuiCurveFormatAction::Close);
        }
        actions.extend(asked.into_iter().map(GuiShellAction::CurveFormat));
    }

    fn contents(
        &mut self,
        ui: &Ui,
        shown: &GuiCurveFormatWindow,
        asked: &mut Vec<GuiCurveFormatAction>,
    ) {
        self.lists.style.clone_from(&shown.style);
        self.lists.varies = shown.varies;
        self.colors.row(ui, &mut self.lists);
        if type_row_with_other(ui, &mut self.lists) {
            self.line_types.open();
        }
        weight_row(ui, &mut self.lists);
        self.colors.dialog(ui, &mut self.lists);
        asked.extend(changes(shown, &self.lists));
        asked.extend(show_row(ui, shown.shows_formats));
        self.line_types.draw(ui, shown, asked);
    }
}

fn show_row(ui: &Ui, mut shows: bool) -> Option<GuiCurveFormatAction> {
    let changed = ui.check_row("Show Format", &mut shows);
    changed.then_some(GuiCurveFormatAction::ShowFormats(shows))
}

/// The choices that the user made in this frame.
fn changes(shown: &GuiCurveFormatWindow, lists: &StyleLists) -> Vec<GuiCurveFormatAction> {
    use GuiCurveFormatAction as Ask;
    let (old, new) = (&shown.style, &lists.style);
    let color = (old.color, shown.varies.color) != (new.color, lists.varies.color);
    let line_type =
        (&old.line_type, shown.varies.line_type) != (&new.line_type, lists.varies.line_type);
    let weight = (old.weight, shown.varies.weight) != (new.weight, lists.varies.weight);
    [
        color.then_some(Ask::SetColor(new.color)),
        line_type.then(|| Ask::SetLineType(new.line_type.clone())),
        weight.then_some(Ask::SetWeight(new.weight)),
    ]
    .into_iter()
    .flatten()
    .collect()
}
