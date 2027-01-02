// SPDX-License-Identifier: GPL-2.0-only
//! The cue beside a click in a sketch: it names the selected item, and its list offers the other
//! items at the same place (#4430).

use crate::accessible_controls::AccessibleControls;
use crate::application::document_creation::workspaces::WorkspaceArea;
use crate::{GuiAccessibleRole, GuiFrameRequest, GuiShellAction};
use imgui::{Condition, Ui, WindowFlags};

const WINDOW: &str = "##sketch-pick-cue";
const TITLE: &str = "Select Other";
/// The cue stands above the click, because the relation marks stand below it.
const DISTANCE: f32 = 14.0;
/// The arrow, the space before it, and the borders of the window and of the name.
const BESIDE_NAME: f32 = 72.0;

/// The items at the place of the last click in a sketch.
///
/// # Example
/// ```
/// let cue = oblikovati_gui::GuiSketchPickCue {
///     pixel: [400, 300],
///     candidates: vec!["1. Point (Sketch1)".into(), "2. Curve (Sketch1)".into()],
///     active: 0,
///     list_open: false,
/// };
/// assert_eq!(cue.candidates[cue.active], "1. Point (Sketch1)");
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiSketchPickCue {
    /// The click, in framebuffer pixels.
    pub pixel: [i32; 2],
    pub candidates: Vec<String>,
    /// The selected candidate.
    pub active: usize,
    pub list_open: bool,
}

/// What the user does with the cue; example: `GuiPickCueChoice::Choose(1)` for the second row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiPickCueChoice {
    ShowList(bool),
    Choose(usize),
}

const PICK_CUE_FLAGS: WindowFlags = WindowFlags::NO_TITLE_BAR
    .union(WindowFlags::NO_RESIZE)
    .union(WindowFlags::NO_MOVE)
    .union(WindowFlags::NO_SAVED_SETTINGS)
    .union(WindowFlags::NO_FOCUS_ON_APPEARING)
    .union(WindowFlags::ALWAYS_AUTO_RESIZE);

/// The horizontal place of the cue and its pivot: at the right of the click, or at its left when the
/// view, which ends at `right`, has no space there (equation-curve-21).
fn side_of_click(click: f32, width: f32, right: f32) -> (f32, f32) {
    let has_space = click + DISTANCE + width <= right;
    match has_space {
        true => (click + DISTANCE, 0.0),
        false => (click - DISTANCE, 1.0),
    }
}

/// The widest candidate, with the arrow and the borders beside it.
fn cue_width(ui: &Ui, cue: &GuiSketchPickCue) -> f32 {
    let names = cue.candidates.iter().map(|name| ui.calc_text_size(name)[0]);
    names.fold(0.0, f32::max) + BESIDE_NAME
}

pub(crate) fn draw(
    ui: &Ui,
    request: &GuiFrameRequest,
    view: WorkspaceArea,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(cue) = &request.commands.sketch_pick_cue else {
        return;
    };
    let scale = request.layout_scale();
    let [x, y] = [0, 1].map(|axis| cue.pixel[axis] as f32 / scale[axis]);
    let (x, pivot) = side_of_click(x, cue_width(ui, cue), view.right);
    ui.window(WINDOW)
        .position([x, y - DISTANCE], Condition::Always)
        .position_pivot([pivot, 1.0])
        .flags(PICK_CUE_FLAGS)
        .build(|| actions.extend(draw_content(ui, cue).map(GuiShellAction::SketchPickCue)));
}

fn draw_content(ui: &Ui, cue: &GuiSketchPickCue) -> Option<GuiPickCueChoice> {
    match cue.list_open {
        true => draw_list(ui, cue),
        false => draw_cue(ui, cue),
    }
}

fn draw_cue(ui: &Ui, cue: &GuiSketchPickCue) -> Option<GuiPickCueChoice> {
    let name = cue.candidates.get(cue.active)?;
    let mut opens = ui.small_push_button(name);
    ui.same_line();
    opens |= ui.small_sign_button("▼##sketch-pick-cue-open", "Show candidates");
    opens.then_some(GuiPickCueChoice::ShowList(true))
}

fn draw_list(ui: &Ui, cue: &GuiSketchPickCue) -> Option<GuiPickCueChoice> {
    crate::accessibility::record_dialog(ui, TITLE);
    ui.muted_text(TITLE);
    ui.same_line();
    let closed = ui.small_sign_button("X##sketch-pick-cue-close", "Close candidates");
    let mut choice = closed.then_some(GuiPickCueChoice::ShowList(false));
    for (index, name) in cue.candidates.iter().enumerate() {
        let is_active = index == cue.active;
        let label = format!("{name}##sketch-pick-cue-{index}");
        if ui.choice_row_config(&label).selected(is_active).build() {
            choice = Some(GuiPickCueChoice::Choose(index));
        }
        let role = GuiAccessibleRole::ListItem;
        crate::accessibility::record_last_item_checked(ui, role, name, true, Some(is_active));
    }
    choice
}

#[cfg(test)]
#[path = "sketch_pick_cue_tests.rs"]
mod tests;
