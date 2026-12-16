// SPDX-License-Identifier: GPL-2.0-only
//! Assembly viewport context menu, marking menu, and repeat-placement controls.

use super::occurrence_menu::{
    OCCURRENCE_POPUP, draw_occurrence_viewport_menu, draw_select_other_control,
};
use crate::application::document_creation::workspaces::WorkspaceArea;
use crate::{
    GuiAssemblyPlacementAction, GuiAssemblyPlacementState, GuiCommandState, GuiInspectAction,
    GuiShellAction, GuiViewCommand,
};
use imgui::{MouseButton, Ui};
use oblikovati_api::types::DOCUMENT_ASSEMBLY;

const PLACEMENT_POPUP: &str = "##assembly-placement-context";
const NEUTRAL_POPUP: &str = "##assembly-canvas-menu";

pub(crate) struct AssemblyMenuOutcome {
    pub(crate) open: bool,
    pub(crate) request_place: bool,
}

/// Render the assembly viewport right-click context menu, marking menu, and repeat-placement controls.
pub(crate) fn assembly_canvas_menu(
    ui: &Ui,
    state: &GuiCommandState,
    area: WorkspaceArea,
    actions: &mut Vec<GuiShellAction>,
) -> AssemblyMenuOutcome {
    let mut outcome = AssemblyMenuOutcome {
        open: false,
        request_place: false,
    };
    if state.document_type != Some(DOCUMENT_ASSEMBLY) || state.document.is_none() {
        return outcome;
    }
    let has_selected_occurrence = state
        .browser
        .as_ref()
        .is_some_and(|browser| browser.selected_occurrence.is_some());
    if !ui.is_window_hovered_with_flags(crate::widget_abi::over_any_panel())
        && ui.is_mouse_released(MouseButton::Right)
    {
        let mouse = ui.io().mouse_pos;
        if state.assembly_placement.is_some() {
            if in_placement_preview_zone(mouse, area) {
                ui.open_popup(PLACEMENT_POPUP);
            } else {
                actions.push(GuiShellAction::AssemblyPlacement(
                    GuiAssemblyPlacementAction::End,
                ));
                ui.open_popup(NEUTRAL_POPUP);
            }
        } else if has_selected_occurrence {
            ui.open_popup(OCCURRENCE_POPUP);
        } else {
            ui.open_popup(NEUTRAL_POPUP);
        }
    }

    if let Some(placement) = state.assembly_placement.as_ref()
        && let Some(_popup) = ui.begin_popup(PLACEMENT_POPUP)
    {
        outcome.open = true;
        draw_placement_context_menu(ui, placement, actions);
    }

    {
        let _bg = ui.push_style_color(imgui::StyleColor::PopupBg, [0., 0., 0., 0.]);
        if let Some(_popup) = ui.begin_popup(OCCURRENCE_POPUP) {
            outcome.open = true;
            draw_occurrence_viewport_menu(ui, state, actions);
        }
    }

    if let Some(_popup) = ui.begin_popup(NEUTRAL_POPUP) {
        outcome.open = true;
        draw_neutral_assembly_menu(ui, state, actions, &mut outcome.request_place);
    }

    draw_select_other_control(ui, state, area, actions);

    outcome
}

fn in_placement_preview_zone(mouse: [f32; 2], area: WorkspaceArea) -> bool {
    let width = (area.right - area.left).max(1.0);
    let height = (area.bottom - area.top).max(1.0);
    let left = area.left + width * 0.25;
    let right = area.right - width * 0.25;
    let top = area.top + height * 0.25;
    let bottom = area.bottom - height * 0.25;
    mouse[0] >= left && mouse[0] <= right && mouse[1] >= top && mouse[1] <= bottom
}

fn draw_placement_context_menu(
    ui: &Ui,
    placement: &GuiAssemblyPlacementState,
    actions: &mut Vec<GuiShellAction>,
) {
    ui.text_disabled("Placement Controls");
    if crate::accessibility::button(ui, "OK", [68., 0.], true) {
        actions.push(GuiShellAction::AssemblyPlacement(
            GuiAssemblyPlacementAction::End,
        ));
        ui.close_current_popup();
    }
    ui.same_line();
    if crate::accessibility::button(ui, "Cancel", [68., 0.], true) {
        actions.push(GuiShellAction::AssemblyPlacement(
            GuiAssemblyPlacementAction::End,
        ));
        ui.close_current_popup();
    }
    if crate::accessibility::menu_item(ui, "Rotate X 90") {
        actions.push(GuiShellAction::AssemblyPlacement(
            GuiAssemblyPlacementAction::Rotate90 { axis: 0 },
        ));
    }
    if crate::accessibility::menu_item(ui, "Rotate Y 90") {
        actions.push(GuiShellAction::AssemblyPlacement(
            GuiAssemblyPlacementAction::Rotate90 { axis: 1 },
        ));
    }
    if crate::accessibility::menu_item(ui, "Rotate Z 90") {
        actions.push(GuiShellAction::AssemblyPlacement(
            GuiAssemblyPlacementAction::Rotate90 { axis: 2 },
        ));
    }
    if crate::accessibility::menu_item_selected(ui, "Use iMates", placement.use_imates) {
        actions.push(GuiShellAction::AssemblyPlacement(
            GuiAssemblyPlacementAction::ToggleUseIMates,
        ));
    }
    if crate::accessibility::menu_item(ui, "Place Grounded at Origin") {
        actions.push(GuiShellAction::AssemblyPlacement(
            GuiAssemblyPlacementAction::PlaceGroundedAtOrigin,
        ));
    }
    ui.separator();
    if crate::accessibility::menu_item(ui, "Home View") {
        actions.push(GuiShellAction::Home);
    }
    if crate::accessibility::menu_item(ui, "Previous View") {
        actions.push(GuiShellAction::ViewCommand(GuiViewCommand::Previous));
    }
    let _ = crate::accessibility::menu_item(ui, "How To");
}

fn draw_neutral_assembly_menu(
    ui: &Ui,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
    request_place: &mut bool,
) {
    ui.text_disabled("Marking Menu");
    if crate::accessibility::menu_item(ui, "Place Component") {
        *request_place = true;
    }
    if crate::accessibility::menu_item(ui, "Measure") {
        actions.push(GuiShellAction::Inspect(GuiInspectAction::StartMeasure));
    }
    let _ = crate::accessibility::menu_item(ui, "Constraint");
    let undo_enabled = GuiShellAction::Undo.enabled(state);
    if crate::accessibility::menu_item_enabled(ui, "Undo", undo_enabled) {
        actions.push(GuiShellAction::Undo);
    }
    let _ = crate::accessibility::menu_item(ui, "Pattern Component");
    let _ = crate::accessibility::menu_item(ui, "Free Rotate");
    let free_move = GuiShellAction::AssemblyPlacement(GuiAssemblyPlacementAction::FreeMove(
        crate::GuiAssemblyFreeMoveAction::Start,
    ));
    if crate::accessibility::menu_item_enabled(ui, "Free Move", free_move.enabled(state)) {
        actions.push(free_move);
    }
    let _ = crate::accessibility::menu_item(ui, "Create Component");
    ui.separator();
    if crate::accessibility::menu_item(ui, "Home View") {
        actions.push(GuiShellAction::Home);
    }
    if crate::accessibility::menu_item(ui, "Previous View") {
        actions.push(GuiShellAction::ViewCommand(GuiViewCommand::Previous));
    }
    let _ = crate::accessibility::menu_item(ui, "Help Topics");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_zone_matches_center_and_excludes_margins() {
        let area = WorkspaceArea {
            left: 200.0,
            top: 100.0,
            right: 1000.0,
            bottom: 700.0,
        };
        assert!(in_placement_preview_zone([600.0, 400.0], area));
        assert!(!in_placement_preview_zone([250.0, 400.0], area));
        assert!(!in_placement_preview_zone([950.0, 400.0], area));
        assert!(!in_placement_preview_zone([600.0, 120.0], area));
    }
}
