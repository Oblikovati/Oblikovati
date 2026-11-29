// SPDX-License-Identifier: GPL-2.0-only
//! Dimension orientation/type context menus and duplicate-dimension warning modal.
use crate::{GuiCommandState, GuiDimensionAction, GuiFrameRequest, GuiShellAction};
use imgui::{Key, Ui};
use oblikovati_api::types::{
    DIM_CONSTRAINT_ARC_LENGTH, DIM_CONSTRAINT_DIAMETER, DIM_CONSTRAINT_RADIUS,
};

const DUPLICATE_LINEAR_TITLE: &str = "Create Linear Dimension";
const DUPLICATE_RADIAL_TITLE: &str = "Create Radial Dimension";
const DUPLICATE_DIAMETER_TITLE: &str = "Create Diameter Dimension";
const ORIENTATION_MENU: &str = "##dimension-orientation-menu";
const TYPE_MENU: &str = "##dimension-type-menu";

fn duplicate_title(kind: &str) -> &'static str {
    if kind == DIM_CONSTRAINT_DIAMETER.0.as_ref() {
        DUPLICATE_DIAMETER_TITLE
    } else if kind == DIM_CONSTRAINT_RADIUS.0.as_ref() {
        DUPLICATE_RADIAL_TITLE
    } else {
        DUPLICATE_LINEAR_TITLE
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
    let title = duplicate_title(&draft.kind);
    *duplicate_open = true;
    if *duplicate_id != Some((draft.id, title)) {
        *duplicate_id = Some((draft.id, title));
        ui.open_popup(title);
    }
    let Some(_popup) = ui.begin_modal_popup(title) else {
        return true;
    };
    ui.text(crate::dimensions::DUPLICATE_DIMENSION_REFUSAL);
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
        ("Horizontal", "horizontal"),
        ("Vertical", "vertical"),
    ] {
        let action = GuiShellAction::Dimension(GuiDimensionAction::SetOrientation(value.into()));
        if ui
            .menu_item_config(label)
            .selected(current == value)
            .enabled(action.enabled(state))
            .build()
        {
            actions.push(action);
        }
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
                .menu_item_config(label)
                .selected(menu.current == kind)
                .enabled(action.enabled(state))
                .build()
            {
                actions.push(action);
            }
        }
    });
}
