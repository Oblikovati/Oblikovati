// SPDX-License-Identifier: GPL-2.0-only
//! Dimension orientation/type context menus and duplicate-dimension warning modal.
use crate::accessible_controls::AccessibleControls;
use crate::{GuiCommandState, GuiDimensionAction, GuiFrameRequest, GuiShellAction};
use imgui::{Key, Ui};
use oblikovati_api::types::{
    DIM_CONSTRAINT_ANGLE, DIM_CONSTRAINT_ARC_LENGTH, DIM_CONSTRAINT_DIAMETER, DIM_CONSTRAINT_RADIUS,
};
#[cfg(test)]
#[path = "linear_menus_tests.rs"]
mod linear_menus_tests;

const DUPLICATE_LINEAR_TITLE: &str = "Create Linear Dimension";
const DUPLICATE_RADIAL_TITLE: &str = "Create Radial Dimension";
const DUPLICATE_DIAMETER_TITLE: &str = "Create Diameter Dimension";
const DUPLICATE_ANGULAR_TITLE: &str = "Create Angular Dimension";
const DUPLICATE_ARC_LENGTH_TITLE: &str = "Create Arc Length Dimension";
const STYLE_ERROR_TITLE: &str = "Change Style of Multiple Sketch Objects";
const ORIENTATION_MENU: &str = "##dimension-orientation-menu";
const TYPE_MENU: &str = "##dimension-type-menu";
const PRIORITY_MENU: &str = "##sketch-selection-priority-menu";

pub(super) fn modal_title(kind: &str) -> &'static str {
    if kind == DIM_CONSTRAINT_DIAMETER.0.as_ref() {
        DUPLICATE_DIAMETER_TITLE
    } else if kind == DIM_CONSTRAINT_RADIUS.0.as_ref() {
        DUPLICATE_RADIAL_TITLE
    } else if kind == DIM_CONSTRAINT_ANGLE.0.as_ref() {
        DUPLICATE_ANGULAR_TITLE
    } else if kind == DIM_CONSTRAINT_ARC_LENGTH.0.as_ref() {
        DUPLICATE_ARC_LENGTH_TITLE
    } else {
        DUPLICATE_LINEAR_TITLE
    }
}

pub(super) fn style_error_modal(
    ui: &Ui,
    state: &GuiCommandState,
    open: &mut bool,
    was_open: &mut bool,
    actions: &mut Vec<GuiShellAction>,
) -> bool {
    let Some(message) = state.driven_style_error.as_deref() else {
        if std::mem::take(was_open)
            && let Some(_popup) = ui.begin_modal_popup(STYLE_ERROR_TITLE)
        {
            ui.close_current_popup();
        }
        return false;
    };
    *open = true;
    if !*was_open {
        *was_open = true;
        ui.open_popup(STYLE_ERROR_TITLE);
    }
    let Some(_popup) = ui.begin_modal_popup(STYLE_ERROR_TITLE) else {
        return true;
    };
    ui.plain_text_wrapped("Change Style of Multiple Sketch Objects: problems encountered while executing this command.");
    ui.separator();
    let part_name = state
        .browser
        .as_ref()
        .map(|browser| browser.name.as_str())
        .filter(|name| !name.is_empty())
        .unwrap_or("Part1");
    ui.child_window("##style-error-tree")
        .size([420.0, 72.0])
        .border(true)
        .build(|| {
            if let Some(_root) = ui.tree_node_config(part_name).push() {
                ui.plain_text_wrapped(message);
            }
        });
    ui.spacing();
    if crate::widget_abi::button(ui, "Cancel", [0.; 2]) || ui.is_key_pressed_no_repeat(Key::Escape)
    {
        actions.push(GuiShellAction::Dimension(
            GuiDimensionAction::DismissStyleError,
        ));
        ui.close_current_popup();
        *was_open = false;
    }
    true
}

pub(super) fn selection_priority_menu(
    ui: &Ui,
    state: &GuiCommandState,
    seen_token: &mut u64,
    actions: &mut Vec<GuiShellAction>,
) {
    if !state.sketch_at_ready {
        return;
    }
    if state.sketch_selection_priority_menu != 0
        && state.sketch_selection_priority_menu != *seen_token
    {
        *seen_token = state.sketch_selection_priority_menu;
        ui.open_popup(PRIORITY_MENU);
    }
    let Some(_popup) = ui.begin_popup(PRIORITY_MENU) else {
        return;
    };
    for (label, choice) in [
        ("Sketch Priority", crate::GuiSketchSelectionPriority::Sketch),
        (
            "Annotation Priority",
            crate::GuiSketchSelectionPriority::Annotation,
        ),
    ] {
        let action = GuiShellAction::Dimension(GuiDimensionAction::SetSelectionPriority(choice));
        if ui
            .menu_row_config(label)
            .selected(state.sketch_selection_priority == choice)
            .enabled(action.enabled(state))
            .build()
        {
            actions.push(action);
        }
    }
}

pub(super) fn duplicate_warning(
    ui: &Ui,
    request: &GuiFrameRequest,
    duplicate_open: &mut bool,
    duplicate_id: &mut Option<(u64, &'static str)>,
    actions: &mut Vec<GuiShellAction>,
) -> bool {
    let Some(draft) = request.commands.dimension_draft.as_ref().filter(|d| {
        d.committed.is_none()
            && !d.choice_required
            && d.refusal.as_deref() == Some(crate::dimensions::DUPLICATE_DIMENSION_REFUSAL)
    }) else {
        if let Some((_, title)) = duplicate_id.take()
            && let Some(_popup) = ui.begin_modal_popup(title)
        {
            ui.close_current_popup();
        }
        return false;
    };
    let title = modal_title(&draft.kind);
    *duplicate_open = true;
    if *duplicate_id != Some((draft.id, title)) {
        *duplicate_id = Some((draft.id, title));
        ui.open_popup(title);
    }
    let Some(_popup) = ui.begin_modal_popup(title) else {
        return true;
    };
    ui.plain_text(crate::dimensions::DUPLICATE_DIMENSION_REFUSAL);
    if crate::widget_abi::button(ui, "Cancel", [0.; 2]) || ui.is_key_pressed_no_repeat(Key::Escape)
    {
        actions.push(GuiShellAction::Dimension(GuiDimensionAction::Cancel {
            id: draft.id,
        }));
        ui.close_current_popup();
        *duplicate_id = None;
    }
    true
}

pub(crate) fn orientation_menu(
    ui: &Ui,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(current) = state.dimension_orientation.as_deref() else {
        return;
    };
    let over_panel = ui.is_window_hovered_with_flags(crate::widget_abi::over_any_panel());
    if !over_panel && ui.is_mouse_released(imgui::MouseButton::Right) {
        ui.open_popup(ORIENTATION_MENU);
    }
    let Some(_popup) = ui.begin_popup(ORIENTATION_MENU) else {
        return;
    };
    for (label, value) in [
        ("Aligned", "aligned"),
        ("Vertical", "vertical"),
        ("Horizontal", "horizontal"),
    ] {
        let action = GuiShellAction::Dimension(GuiDimensionAction::SetOrientation(value.into()));
        if ui
            .menu_row_config(label)
            .selected(current == value)
            .enabled(action.enabled(state))
            .build()
        {
            actions.push(action);
        }
    }
    ui.separator();
    let edit_checked = state
        .document_sketch_settings
        .as_ref()
        .is_none_or(|settings| settings.edit_dimensions_when_created);
    if ui
        .menu_row_config("Edit Dimension")
        .selected(edit_checked)
        .enabled(state.document.is_some() && state.document_sketch_settings.is_some())
        .build()
        && let (Some(document), Some(expected)) =
            (state.document, state.document_sketch_settings.clone())
    {
        let mut settings = expected.clone();
        settings.edit_dimensions_when_created = !edit_checked;
        actions.push(GuiShellAction::SetDocumentSketchSettings {
            request_id: 0,
            document,
            expected,
            settings,
        });
    }
}

pub(crate) fn dimension_type_menu(
    ui: &Ui,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(menu) = state.dimension_type.as_ref() else {
        return;
    };
    let over_panel = ui.is_window_hovered_with_flags(crate::widget_abi::over_any_panel());
    if !over_panel && ui.is_mouse_released(imgui::MouseButton::Right) {
        ui.open_popup(TYPE_MENU);
    }
    let Some(_popup) = ui.begin_popup(TYPE_MENU) else {
        return;
    };
    ui.menu("Dimension Type", || {
        let entries: &[(&str, &str)] = if menu.offers_arc_length {
            &[
                ("Radius", DIM_CONSTRAINT_RADIUS.0.as_ref()),
                ("Diameter", DIM_CONSTRAINT_DIAMETER.0.as_ref()),
                ("Arc Length", DIM_CONSTRAINT_ARC_LENGTH.0.as_ref()),
            ]
        } else {
            &[
                ("Diameter", DIM_CONSTRAINT_DIAMETER.0.as_ref()),
                ("Radius", DIM_CONSTRAINT_RADIUS.0.as_ref()),
            ]
        };
        for &(label, kind) in entries {
            let action = GuiShellAction::Dimension(GuiDimensionAction::SetType(kind.into()));
            if ui
                .menu_row_config(label)
                .selected(menu.current == kind)
                .enabled(action.enabled(state))
                .build()
            {
                actions.push(action);
            }
        }
    });
}
