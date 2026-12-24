// SPDX-License-Identifier: GPL-2.0-only
//! The cue beside a click in a sketch: it names the selected item, and its list offers the other
//! items at the same place (#4430).

use crate::accessible_controls::AccessibleControls;
use crate::{GuiAccessibleRole, GuiFrameRequest, GuiShellAction};
use imgui::{Condition, Ui, WindowFlags};

const WINDOW: &str = "##sketch-pick-cue";
const TITLE: &str = "Select Other";
/// The cue stands above the click, because the relation marks stand below it.
const DISTANCE: f32 = 14.0;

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

pub(crate) fn draw(ui: &Ui, request: &GuiFrameRequest, actions: &mut Vec<GuiShellAction>) {
    let Some(cue) = &request.commands.sketch_pick_cue else {
        return;
    };
    let scale = request.layout_scale();
    let [x, y] = [0, 1].map(|axis| cue.pixel[axis] as f32 / scale[axis]);
    let flags = WindowFlags::NO_TITLE_BAR
        | WindowFlags::NO_RESIZE
        | WindowFlags::NO_MOVE
        | WindowFlags::NO_SAVED_SETTINGS
        | WindowFlags::NO_FOCUS_ON_APPEARING
        | WindowFlags::ALWAYS_AUTO_RESIZE;
    ui.window(WINDOW)
        .position([x + DISTANCE, y - DISTANCE], Condition::Always)
        .position_pivot([0.0, 1.0])
        .flags(flags)
        .build(|| {
            let choice = match cue.list_open {
                true => draw_list(ui, cue),
                false => draw_cue(ui, cue),
            };
            actions.extend(choice.map(GuiShellAction::SketchPickCue));
        });
}

fn draw_cue(ui: &Ui, cue: &GuiSketchPickCue) -> Option<GuiPickCueChoice> {
    let name = cue.candidates.get(cue.active)?;
    let mut opens = ui.small_button(name);
    crate::accessibility::record_button(ui, name, true);
    ui.same_line();
    opens |= ui.small_button("▼##sketch-pick-cue-open");
    crate::accessibility::record_button(ui, "Show candidates", true);
    opens.then_some(GuiPickCueChoice::ShowList(true))
}

fn draw_list(ui: &Ui, cue: &GuiSketchPickCue) -> Option<GuiPickCueChoice> {
    crate::accessibility::record_dialog(ui, TITLE);
    ui.text_disabled(TITLE);
    ui.same_line();
    let closed = ui.small_button("X##sketch-pick-cue-close");
    crate::accessibility::record_button(ui, "Close candidates", true);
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
