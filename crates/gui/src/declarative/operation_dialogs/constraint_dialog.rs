// SPDX-License-Identifier: GPL-2.0-only
//! Modal feedback for sketch constraint creation, and the mark at the cursor.
use crate::accessible_controls::AccessibleControls;
use crate::{GuiCommandState, GuiFrameRequest, GuiShellAction, GuiSketchConstraint};
use imgui::Ui;
use oblikovati_command_core::{ApplicationPrompt, PromptFrequency};

const TITLE: &str = "Create Constraint";
const STYLE_TITLE: &str = "Change Style of Multiple Sketch Objects";

/// The kind of dimension that a notice is about; it is in the title of the notice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiNoticedDimension {
    Linear,
    Radial,
    Diameter,
    ArcLength,
    Angular,
}

impl GuiNoticedDimension {
    fn title(self) -> &'static str {
        match self {
            Self::Linear => "Create Linear Dimension",
            Self::Radial => "Create Radial Dimension",
            Self::Diameter => "Create Diameter Dimension",
            Self::ArcLength => "Create Arc Length Dimension",
            Self::Angular => "Create Angular Dimension",
        }
    }
}

/// Which Create Constraint notice is currently open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiConstraintDialogKind {
    FixedOrReference,
    AlreadyExists,
    OverConstrained,
    /// The document setting asks the user about a dimension that over-constrains the sketch.
    OverConstrainedDimension(GuiNoticedDimension),
    DimensionExists(GuiNoticedDimension),
    /// A driven dimension cannot set its size again.
    DimensionStaysDriven,
    FailedToCreate,
}

impl GuiConstraintDialogKind {
    pub(super) fn title(self) -> &'static str {
        match self {
            Self::OverConstrainedDimension(size) | Self::DimensionExists(size) => size.title(),
            Self::DimensionStaysDriven => STYLE_TITLE,
            _ => TITLE,
        }
    }

    fn text(self) -> &'static [&'static str] {
        match self {
            Self::FixedOrReference => {
                &["Cannot constrain or dimension reference or fixed geometry"]
            }
            Self::OverConstrained => &["Adding this constraint will over-constrain the sketch"],
            Self::OverConstrainedDimension(_) => &[
                "Adding this dimension will over-constrain the sketch.",
                "Click Accept to create a Driven Dimension.",
            ],
            Self::AlreadyExists => &["Sketch constraint already exists"],
            Self::DimensionExists(_) => &["Sketch dimension already exists"],
            Self::DimensionStaysDriven => &[],
            Self::FailedToCreate => &["Failed to create constraint"],
        }
    }
}

/// Owner-published state for the Create Constraint modal dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiConstraintDialogState {
    pub kind: GuiConstraintDialogKind,
}

/// Frame-local popup state for the Create Constraint modal.
#[derive(Default)]
pub(crate) struct ConstraintDialogUi {
    open: bool,
    prompts_open: bool,
    pub(super) staged_frequency: PromptFrequency,
}

impl ConstraintDialogUi {
    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        draw_dialog(
            ui,
            state,
            actions,
            &mut self.open,
            &mut self.prompts_open,
            &mut self.staged_frequency,
        );
    }
}

/// Draw the mark of the active constraint tool at the cursor.
pub(crate) fn draw_tool_aids(ui: &Ui, request: &GuiFrameRequest) {
    if let Some(choice) = request.commands.active_sketch_constraint {
        draw_cursor_badge(ui, choice);
    }
}

/// Draw the Create Constraint modal dialog when the owner reports a constraint warning.
pub(crate) fn draw_dialog(
    ui: &Ui,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
    open: &mut bool,
    prompts_open: &mut bool,
    staged_frequency: &mut PromptFrequency,
) {
    let Some(dialog) = state.constraint_dialog else {
        (*open, *prompts_open) = (false, false);
        return;
    };
    let prompt = prompt_for_dialog(dialog.kind);
    let flags = (&mut *open, &mut *prompts_open, &mut *staged_frequency);
    sync_dialog_open(ui, state, dialog.kind, prompt, flags);
    if let Some(_modal) = begin_constraint_modal(ui, dialog.kind.title()) {
        draw_dialog_body(ui, dialog.kind, prompt, prompts_open, staged_frequency);
        draw_dialog_actions(ui, state, dialog.kind, (prompt, *staged_frequency), actions);
    }
}

fn begin_constraint_modal<'ui>(ui: &'ui Ui, title: &str) -> Option<imgui::PopupToken<'ui>> {
    ui.modal_popup_config(title)
        .always_auto_resize(true)
        .begin_popup()
}

fn sync_dialog_open(
    ui: &Ui,
    state: &GuiCommandState,
    kind: GuiConstraintDialogKind,
    prompt: Option<ApplicationPrompt>,
    (open, prompts_open, staged): (&mut bool, &mut bool, &mut PromptFrequency),
) {
    if !*open {
        *staged = prompt.map_or(PromptFrequency::AlwaysShow, |p| state.prompts.frequency(p));
        *prompts_open = false;
        ui.open_popup(kind.title());
        *open = true;
    }
}

fn draw_dialog_body(
    ui: &Ui,
    kind: GuiConstraintDialogKind,
    prompt: Option<ApplicationPrompt>,
    prompts_open: &mut bool,
    staged: &mut PromptFrequency,
) {
    crate::declarative::accessible_values::record_modal(ui, kind.title());
    for line in kind.text() {
        ui.plain_text(line);
    }
    if kind == GuiConstraintDialogKind::DimensionStaysDriven {
        draw_style_errors(ui);
    }
    if prompt.is_some() {
        draw_prompt_frequency_selector(ui, prompts_open, staged);
    }
}

fn draw_prompt_frequency_selector(ui: &Ui, prompts_open: &mut bool, staged: &mut PromptFrequency) {
    ui.spacing();
    let label = ["Prompts >>", "Prompts <<"][usize::from(*prompts_open)];
    if crate::widget_abi::button(ui, label, [0.0; 2]) {
        *prompts_open = !*prompts_open;
    }
    if *prompts_open {
        ui.spacing();
        for frequency in PromptFrequency::ALL {
            if ui.radio_row(frequency.label(), *staged == frequency) {
                *staged = frequency;
            }
        }
    }
}

fn draw_dialog_actions(
    ui: &Ui,
    state: &GuiCommandState,
    kind: GuiConstraintDialogKind,
    (prompt, staged): (Option<ApplicationPrompt>, PromptFrequency),
    actions: &mut Vec<GuiShellAction>,
) {
    ui.spacing();
    if let Some(prompt) = prompt {
        draw_prompt_ok_button(ui, state, prompt, staged, actions);
        ui.same_line();
    }
    if matches!(kind, GuiConstraintDialogKind::OverConstrainedDimension(_)) {
        draw_accept_driven_button(ui, actions);
    }
    if crate::widget_abi::button(ui, "Cancel", [0.0; 2]) {
        ui.close_current_popup();
        actions.push(GuiShellAction::DismissConstraintDialog);
    }
}

fn draw_accept_driven_button(ui: &Ui, actions: &mut Vec<GuiShellAction>) {
    if crate::widget_abi::button(ui, "Accept", [0.; 2]) {
        ui.close_current_popup();
        actions.push(GuiShellAction::MakeRefusedDimensionDriven);
    }
    ui.same_line();
}

fn draw_prompt_ok_button(
    ui: &Ui,
    state: &GuiCommandState,
    prompt: ApplicationPrompt,
    staged: PromptFrequency,
    actions: &mut Vec<GuiShellAction>,
) {
    if crate::widget_abi::button(ui, "OK", [0.0; 2]) {
        if staged != state.prompts.frequency(prompt) {
            actions.push(GuiShellAction::SetPromptFrequency {
                prompt,
                frequency: staged,
            });
        }
        ui.close_current_popup();
        actions.push(GuiShellAction::DismissConstraintDialog);
    }
}

/// The reason is in a tree, because one change of style can fail for more than one object.
fn draw_style_errors(ui: &Ui) {
    let label = "Errors occurred while the style was changed";
    let node = ui.tree_node(label);
    crate::accessibility::record_tree_item(ui, label, true);
    if let Some(_node) = node {
        ui.plain_text("Changing this dimension to Normal would over-constrain the sketch");
    }
}

fn prompt_for_dialog(kind: GuiConstraintDialogKind) -> Option<ApplicationPrompt> {
    match kind {
        GuiConstraintDialogKind::FixedOrReference
        | GuiConstraintDialogKind::OverConstrainedDimension(_)
        | GuiConstraintDialogKind::DimensionExists(_)
        | GuiConstraintDialogKind::DimensionStaysDriven
        | GuiConstraintDialogKind::FailedToCreate => None,
        GuiConstraintDialogKind::AlreadyExists => {
            Some(ApplicationPrompt::DuplicateSketchConstraint)
        }
        GuiConstraintDialogKind::OverConstrained => Some(ApplicationPrompt::OverConstrainedSketch),
    }
}

fn draw_cursor_badge(ui: &Ui, choice: GuiSketchConstraint) {
    let label = match choice {
        GuiSketchConstraint::Horizontal => "H",
        GuiSketchConstraint::Vertical => "V",
        _ => return,
    };
    let mouse = ui.io().mouse_pos;
    if !mouse[0].is_finite() || !mouse[1].is_finite() || mouse[0] < 0.0 || mouse[1] < 0.0 {
        return;
    }
    let at = [mouse[0] + 14.0, mouse[1] + 14.0];
    let size = ui.calc_text_size(label);
    let list = ui.get_foreground_draw_list();
    draw_badge_frame(&list, at, size);
    draw_badge_glyph(&list, at, size, choice == GuiSketchConstraint::Horizontal);
    list.add_text([at[0] + 13.0, at[1]], [0.95, 0.96, 0.99, 1.0], label);
}

fn draw_badge_frame(list: &imgui::DrawListMut<'_>, at: [f32; 2], size: [f32; 2]) {
    let pad = 3.0;
    let min = [at[0] - pad, at[1] - pad];
    let max = [at[0] + size[0] + pad + 14.0, at[1] + size[1] + pad];
    list.add_rect(min, max, [0.14, 0.16, 0.22, 0.92])
        .filled(true)
        .build();
    list.add_rect(min, max, [0.51, 0.45, 0.98, 1.0]).build();
}

fn draw_badge_glyph(list: &imgui::DrawListMut<'_>, at: [f32; 2], size: [f32; 2], horizontal: bool) {
    let (a, b) = if horizontal {
        let mid_y = at[1] + size[1] * 0.5;
        ([at[0], mid_y], [at[0] + 10.0, mid_y])
    } else {
        (
            [at[0] + 5.0, at[1] + 1.0],
            [at[0] + 5.0, at[1] + size[1] - 1.0],
        )
    };
    list.add_line(a, b, [0.18, 0.83, 0.75, 1.0])
        .thickness(2.0)
        .build();
}
