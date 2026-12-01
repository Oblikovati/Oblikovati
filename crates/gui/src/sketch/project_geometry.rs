// SPDX-License-Identifier: GPL-2.0-only
//! 2D Sketch Project Geometry actions, active command menu, context menu, and browser forwarding.
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_model::{feature::work_axis::WorkAxisReference, sketch::SketchEntityId};

/// Active mode of the 2D Sketch Project Geometry / Replace Reference tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSketchProjectGeometryMode {
    Project,
    ReplaceReference,
}

/// Interactive 2D Sketch Project Geometry actions dispatched from ribbon, menus, or browser.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSketchProjectGeometryAction {
    Start,
    ConfirmOk,
    Cancel,
    PickOriginAxis(WorkAxisReference),
    PickOriginCenter,
    BreakLink { token: u64, entity: SketchEntityId },
    StartReplaceReference { token: u64, entity: SketchEntityId },
}

impl GuiSketchProjectGeometryAction {
    /// Whether this Project Geometry action can run in the current GUI state.
    pub fn enabled(self, state: &GuiCommandState) -> bool {
        match self {
            Self::Start => state.sketch_at_ready && !state.transaction_open,
            Self::ConfirmOk | Self::Cancel => state.sketch_project_geometry.is_some(),
            Self::PickOriginAxis(_) | Self::PickOriginCenter => {
                state.sketch_project_geometry == Some(GuiSketchProjectGeometryMode::Project)
            }
            Self::BreakLink { token, entity } | Self::StartReplaceReference { token, entity } => {
                state.sketch_at_ready
                    && !state.transaction_open
                    && state.sketch_context.as_ref().is_some_and(|ctx| {
                        ctx.token == token && ctx.projected_entity == Some(entity)
                    })
            }
        }
    }
}

const MENU_ID: &str = "##project-geometry-command-menu";

/// Render the active Project Geometry marking/context menu when right-clicking over the canvas.
pub(crate) fn command_menu(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    if state.sketch_project_geometry.is_none() {
        return;
    }
    let over_panel = ui.is_window_hovered_with_flags(crate::widget_abi::over_any_panel());
    if !over_panel && ui.is_mouse_released(imgui::MouseButton::Right) {
        ui.open_popup(MENU_ID);
    }
    let Some(_popup) = ui.begin_popup(MENU_ID) else {
        return;
    };
    if ui.menu_item("OK") {
        actions.push(GuiShellAction::SketchProjectGeometry(
            GuiSketchProjectGeometryAction::ConfirmOk,
        ));
    }
    if ui.menu_item("Cancel") {
        actions.push(GuiShellAction::SketchProjectGeometry(
            GuiSketchProjectGeometryAction::Cancel,
        ));
    }
}

/// Render Break Link and Replace Reference rows in the sketch entity context menu.
pub(crate) fn context_menu_rows(
    ui: &Ui,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(context) = &state.sketch_context else {
        return;
    };
    let Some(entity) = context.projected_entity else {
        return;
    };
    let break_action =
        GuiShellAction::SketchProjectGeometry(GuiSketchProjectGeometryAction::BreakLink {
            token: context.token,
            entity,
        });
    if ui
        .menu_item_config("Break Link")
        .enabled(break_action.enabled(state))
        .build()
    {
        actions.push(break_action);
    }
    let replace_action = GuiShellAction::SketchProjectGeometry(
        GuiSketchProjectGeometryAction::StartReplaceReference {
            token: context.token,
            entity,
        },
    );
    if ui
        .menu_item_config("Replace Reference")
        .enabled(replace_action.enabled(state))
        .build()
    {
        actions.push(replace_action);
    }
}

/// Forward an Origin browser row click to active 2D Sketch Project Geometry.
pub(crate) fn forward_origin_pick(
    state: &GuiCommandState,
    picked_axis: Option<WorkAxisReference>,
    row: usize,
    actions: &mut Vec<GuiShellAction>,
) {
    if state.sketch_project_geometry != Some(GuiSketchProjectGeometryMode::Project) {
        return;
    }
    if let Some(axis) = picked_axis {
        actions.push(GuiShellAction::SketchProjectGeometry(
            GuiSketchProjectGeometryAction::PickOriginAxis(axis),
        ));
    } else if *crate::browser::ORIGIN_ROWS.get(row).unwrap_or(&"") == "Center Point" {
        actions.push(GuiShellAction::SketchProjectGeometry(
            GuiSketchProjectGeometryAction::PickOriginCenter,
        ));
    }
}
