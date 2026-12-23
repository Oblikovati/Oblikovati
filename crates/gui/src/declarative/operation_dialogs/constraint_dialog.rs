// SPDX-License-Identifier: GPL-2.0-only
//! Modal feedback for sketch constraint creation, cursor badge, and ellipse axis preview.
use super::frequency_label;
use crate::accessible_controls::AccessibleControls;
use crate::{GuiCommandState, GuiFrameRequest, GuiShellAction, GuiSketchConstraint};
use imgui::Ui;
use oblikovati_command_core::{ApplicationPrompt, PromptFrequency};

const TITLE: &str = "Create Constraint";

/// Which Create Constraint notice is currently open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiConstraintDialogKind {
    FixedOrReference,
    AlreadyExists,
    OverConstrained,
    /// The document setting asks the user about a dimension that over-constrains the sketch.
    OverConstrainedDimension,
    FailedToCreate,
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

/// Draw the active constraint cursor badge and ellipse major-axis hover preview.
pub(crate) fn draw_tool_aids(ui: &Ui, request: &GuiFrameRequest) {
    let scale = request.layout_scale();
    if let Some([first, second]) = request.commands.sketch_ellipse_axis_preview {
        draw_dashed_axis(ui, first, second, scale);
    }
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
        *open = false;
        *prompts_open = false;
        return;
    };
    let prompt = prompt_for_dialog(dialog.kind);
    if !*open {
        *staged_frequency = prompt
            .map(|item| state.prompts.frequency(item))
            .unwrap_or(PromptFrequency::AlwaysShow);
        *prompts_open = false;
        ui.open_popup(TITLE);
        *open = true;
    }
    let Some(_modal) = ui
        .modal_popup_config(TITLE)
        .always_auto_resize(true)
        .begin_popup()
    else {
        return;
    };
    match dialog.kind {
        GuiConstraintDialogKind::FixedOrReference => {
            ui.plain_text("Cannot constrain or dimension reference or fixed geometry");
        }
        GuiConstraintDialogKind::OverConstrained => {
            ui.plain_text("Adding this constraint will over-constrain the sketch");
        }
        GuiConstraintDialogKind::OverConstrainedDimension => {
            ui.plain_text("Adding this dimension will over-constrain the sketch.");
            ui.plain_text("Create a driven dimension?");
        }
        GuiConstraintDialogKind::AlreadyExists => {
            ui.plain_text("Sketch constraint already exists");
        }
        GuiConstraintDialogKind::FailedToCreate => {
            ui.plain_text("Failed to create constraint");
        }
    }
    if prompt.is_some() {
        ui.spacing();
        let label = ["Prompts >>", "Prompts <<"][usize::from(*prompts_open)];
        if crate::widget_abi::button(ui, label, [0.0; 2]) {
            *prompts_open = !*prompts_open;
        }
        if *prompts_open {
            ui.spacing();
            for frequency in PromptFrequency::ALL {
                let selected = *staged_frequency == frequency;
                if ui.radio_row(frequency_label(frequency), selected) {
                    *staged_frequency = frequency;
                }
            }
        }
    }
    ui.spacing();
    if let Some(prompt) = prompt {
        if crate::widget_abi::button(ui, "OK", [0.0; 2]) {
            let current = state.prompts.frequency(prompt);
            if *staged_frequency != current {
                actions.push(GuiShellAction::SetPromptFrequency {
                    prompt,
                    frequency: *staged_frequency,
                });
            }
            ui.close_current_popup();
            actions.push(GuiShellAction::DismissConstraintDialog);
        }
        ui.same_line();
    }
    if dialog.kind == GuiConstraintDialogKind::OverConstrainedDimension {
        if crate::widget_abi::button(ui, "Create Driven Dimension", [0.; 2]) {
            ui.close_current_popup();
            actions.push(GuiShellAction::MakeRefusedDimensionDriven);
        }
        ui.same_line();
    }
    if crate::widget_abi::button(ui, "Cancel", [0.0; 2]) {
        ui.close_current_popup();
        actions.push(GuiShellAction::DismissConstraintDialog);
    }
}

fn prompt_for_dialog(kind: GuiConstraintDialogKind) -> Option<ApplicationPrompt> {
    match kind {
        GuiConstraintDialogKind::FixedOrReference
        | GuiConstraintDialogKind::OverConstrainedDimension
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
    let pad = 3.0;
    let list = ui.get_foreground_draw_list();
    list.add_rect(
        [at[0] - pad, at[1] - pad],
        [at[0] + size[0] + pad + 14.0, at[1] + size[1] + pad],
        [0.14, 0.16, 0.22, 0.92],
    )
    .filled(true)
    .build();
    list.add_rect(
        [at[0] - pad, at[1] - pad],
        [at[0] + size[0] + pad + 14.0, at[1] + size[1] + pad],
        [0.51, 0.45, 0.98, 1.0],
    )
    .build();
    let mid_y = at[1] + size[1] * 0.5;
    if choice == GuiSketchConstraint::Horizontal {
        list.add_line(
            [at[0], mid_y],
            [at[0] + 10.0, mid_y],
            [0.18, 0.83, 0.75, 1.0],
        )
        .thickness(2.0)
        .build();
    } else {
        list.add_line(
            [at[0] + 5.0, at[1] + 1.0],
            [at[0] + 5.0, at[1] + size[1] - 1.0],
            [0.18, 0.83, 0.75, 1.0],
        )
        .thickness(2.0)
        .build();
    }
    list.add_text([at[0] + 13.0, at[1]], [0.95, 0.96, 0.99, 1.0], label);
}

fn draw_dashed_axis(ui: &Ui, first: [i32; 2], second: [i32; 2], scale: [f32; 2]) {
    let a = [first[0] as f32 / scale[0], first[1] as f32 / scale[1]];
    let b = [second[0] as f32 / scale[0], second[1] as f32 / scale[1]];
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let total = dx.hypot(dy);
    if total < 1.0 {
        return;
    }
    let ux = dx / total;
    let uy = dy / total;
    let dash = 8.0_f32;
    let gap = 5.0_f32;
    let list = ui.get_background_draw_list();
    let color = [0.20, 0.88, 0.35, 1.0];
    let mut dist = 0.0_f32;
    while dist < total {
        let end = (dist + dash).min(total);
        list.add_line(
            [a[0] + ux * dist, a[1] + uy * dist],
            [a[0] + ux * end, a[1] + uy * end],
            color,
        )
        .thickness(2.0)
        .build();
        dist += dash + gap;
    }
}
