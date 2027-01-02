// SPDX-License-Identifier: GPL-2.0-only
//! Keep expanded panels open while their context menus receive pointer input.
use super::{RibbonDisplayState, RibbonPanel, RibbonTab};
use crate::accessible_controls::AccessibleControls;
use crate::application::quick_access_toolbar::QuickAccessToolbar;
use crate::application::ribbon_customization::RibbonCustomization;
use crate::declarative::ribbon::{move_body, shell};
use imgui::Ui;

const ADD_SHORTCUT: &str = "Add to Quick Access Toolbar";
const TO_MAIN: &str = "Move to Main Panel";

pub(super) fn submenu_row_pressed(ui: &Ui, label: &str, submenu_open: bool) -> bool {
    let selected = crate::widget_abi::dialog_selectable(ui, label, false);
    // ImGui consumes the first click to dismiss a child popup before its parent row activates.
    let hovered =
        ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_BLOCKED_BY_POPUP);
    selected || submenu_open && hovered && ui.is_mouse_clicked(imgui::MouseButton::Left)
}

impl RibbonDisplayState {
    /// Open the ribbon menu at a title or elsewhere, for example `request_context_menu(None)`.
    pub(crate) fn request_context_menu(&mut self, title: Option<RibbonPanel>) {
        self.internal.context_title = title;
        self.internal.context_expansion = None;
        self.internal.context_command = None;
        self.internal.context_had_submenu = false;
        self.internal.context_requested = true;
    }
    pub(crate) fn request_expansion_context(&mut self, tab: RibbonTab, panel: RibbonPanel) {
        self.internal.context_expansion = Some((tab, panel));
        self.internal.context_title = None;
        self.internal.context_command = None;
        self.internal.context_had_submenu = false;
        self.internal.context_requested = true;
    }
    pub(crate) fn request_expansion_command_context(
        &mut self,
        tab: RibbonTab,
        panel: RibbonPanel,
        command: &'static str,
    ) {
        self.request_expansion_context(tab, panel);
        self.internal.context_command = Some(command);
    }
    pub(crate) fn take_context_relocated(&mut self) -> Option<(RibbonTab, RibbonPanel)> {
        self.internal.context_relocated.take()
    }
    pub(super) fn finish_title_context_selection(&mut self) {
        self.internal.close_context_menu = true;
        self.internal.close_unpinned_expansion =
            self.internal.context_expansion.is_some() && self.internal.context_command.is_none();
    }
    pub(crate) fn take_context_expansion_close(&mut self) -> bool {
        std::mem::take(&mut self.internal.close_unpinned_expansion)
    }
    /// The menu of a command in the expanded part of its panel.
    pub(super) fn expanded_command_menu(
        &mut self,
        ui: &Ui,
        customization: &mut RibbonCustomization,
        (state, toolbar): (&crate::GuiCommandState, &mut QuickAccessToolbar),
    ) {
        let Some(label) = self.internal.context_command else {
            return;
        };
        if label != move_body::LABEL && label != shell::LABEL {
            muted_context_item(ui, ADD_SHORTCUT);
            return muted_context_item(ui, TO_MAIN);
        }
        if move_body::menu_item(ui, ADD_SHORTCUT, !toolbar.has_ribbon_command(state, label)) {
            toolbar.add_ribbon_command(state, label);
        }
        if move_body::menu_item(ui, TO_MAIN, true) {
            self.relocate_expanded_to_main(customization, label);
        }
    }
    fn relocate_expanded_to_main(&mut self, customization: &mut RibbonCustomization, label: &str) {
        match move_to_main(customization, label) {
            Ok(()) => self.internal.context_relocated = self.internal.context_expansion,
            Err(error) => customization.report_command_error(error),
        }
    }
    pub(crate) fn expansion_context_escape(
        &self,
        ui: &Ui,
        tab: RibbonTab,
        panel: RibbonPanel,
    ) -> bool {
        self.internal.context_expansion == Some((tab, panel))
            && self.internal.context_bounds.is_some()
            && self.internal.submenu_bounds.is_none()
            && self.internal.context_had_submenu
            && ui.is_key_pressed_no_repeat(imgui::Key::Escape)
    }
    pub(super) fn capture_context_bounds(&mut self, ui: &Ui) {
        self.internal.context_bounds = Some(crate::widget_abi::window_bounds(ui));
        self.internal.submenu_bounds = None;
    }
    pub(super) fn capture_submenu_bounds(&mut self, ui: &Ui) {
        self.internal.submenu_bounds = Some(crate::widget_abi::window_bounds(ui));
        self.internal.context_had_submenu = true;
    }
    pub(crate) fn context_contains(&self, point: [f32; 2]) -> bool {
        [self.internal.context_bounds, self.internal.submenu_bounds]
            .into_iter()
            .flatten()
            .any(|bounds| {
                (0..2).all(|axis| point[axis] >= bounds[0][axis] && point[axis] < bounds[1][axis])
            })
    }
    pub(crate) fn context_menu_open(&self) -> bool {
        self.internal.context_bounds.is_some()
    }
    /// Forward a tab press that dismisses its context menu, if the menu does not cover the tab.
    pub(crate) fn context_tab_press(&self, ui: &Ui) -> bool {
        if self.internal.context_bounds.is_none() || !ui.is_mouse_clicked(imgui::MouseButton::Left)
        {
            return false;
        }
        let point = ui.io().mouse_pos;
        let min = ui.item_rect_min();
        let max = ui.item_rect_max();
        !self.context_contains(point)
            && (0..2).all(|axis| point[axis] >= min[axis] && point[axis] <= max[axis])
    }
    pub(crate) fn take_docking_selection(&mut self) -> bool {
        std::mem::take(&mut self.internal.docking_selected)
    }
}

fn move_to_main(customization: &mut RibbonCustomization, label: &str) -> Result<(), String> {
    if label == shell::LABEL {
        return customization.relocate_builtin(shell::ID, false);
    }
    move_body::set_main(customization, true)
}

fn muted_context_item(ui: &Ui, label: &str) {
    ui.menu_row_config(label).enabled(false).build();
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tip_text("This command is not available in this build.");
    }
}
