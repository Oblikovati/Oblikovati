// SPDX-License-Identifier: GPL-2.0-only
//! Viewport pointer/key interaction helpers for the navigation bar.
use super::*;

impl NavigationBar {
    /// What the running command does with the pointer and keys over the view.
    pub(in super::super) fn follow_view(
        &mut self,
        ui: &Ui,
        request: &GuiFrameRequest,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(mode) = self.mode else {
            if request.commands.authoring != crate::GuiAuthoringContext::Part {
                self.repeat_menu(ui);
            }
            return;
        };
        self.follow_active_mode(ui, mode, request, actions);
    }

    fn follow_active_mode(
        &mut self,
        ui: &Ui,
        mode: GuiNavigationMode,
        request: &GuiFrameRequest,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.view_menu(ui, mode, actions);
        if crate::widget_abi::any_popup_open(ui) {
            return;
        }
        if ui.is_key_pressed_no_repeat(Key::Escape) {
            return self.end(actions);
        }
        self.dispatch_view_pointer(ui, mode, request, actions);
    }

    fn dispatch_view_pointer(
        &mut self,
        ui: &Ui,
        mode: GuiNavigationMode,
        request: &GuiFrameRequest,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let over = ui.is_window_hovered_with_flags(crate::widget_abi::over_any_panel());
        if !over && ui.is_mouse_released(MouseButton::Right) {
            return ui.open_popup(VIEW_MENU);
        }
        match mode {
            GuiNavigationMode::ZoomWindow => self.window_click(ui, request, over, actions),
            GuiNavigationMode::ZoomSelected => self.face_click(ui, request, over, actions),
            _ => self.drag(ui, mode, over, actions),
        }
    }

    /// With nothing running, a right-click on the view offers the wheel that was last up.
    fn repeat_menu(&mut self, ui: &Ui) {
        let over_panel = ui.is_window_hovered_with_flags(crate::widget_abi::over_any_panel());
        if self.wheel.can_repeat()
            && !over_panel
            && !crate::widget_abi::any_popup_open(ui)
            && ui.is_mouse_released(MouseButton::Right)
        {
            ui.open_popup(REPEAT_MENU);
        }
        let Some(_menu) = ui.popup_menu(REPEAT_MENU) else {
            return;
        };
        if ui.menu_row("Repeat Navigation Wheel") {
            self.wheel.request();
        }
    }

    fn drag(
        &mut self,
        ui: &Ui,
        mode: GuiNavigationMode,
        over_panel: bool,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let ptr = ui.io().mouse_pos;
        if !over_panel && ui.is_mouse_clicked(MouseButton::Left) {
            self.press = Some((ptr, false));
        }
        let Some((start, travelled)) = self.press else {
            return;
        };
        let moved = travelled || (ptr[0] - start[0]).hypot(ptr[1] - start[1]) >= CLICK_REACH;
        self.press = Some((start, moved));
        self.apply_drag_delta(ui, mode, moved, actions);
    }

    fn apply_drag_delta(
        &mut self,
        ui: &Ui,
        mode: GuiNavigationMode,
        moved: bool,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let [dx, dy] = ui.io().mouse_delta;
        if (dx, dy) != (0., 0.) && ui.is_mouse_down(MouseButton::Left) {
            actions.push(GuiShellAction::ViewCommand(drag_command(mode, [dx, dy])));
        }
        if ui.is_mouse_released(MouseButton::Left) {
            self.press = None;
            if mode == GuiNavigationMode::Pan && !moved {
                self.end(actions);
            }
        }
    }

    fn window_click(
        &mut self,
        ui: &Ui,
        req: &GuiFrameRequest,
        over: bool,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if over || !ui.is_mouse_clicked(MouseButton::Left) {
            return;
        }
        let pixel = pointer_pixel(ui, req);
        match self.window_corner {
            Some(first) => self.finish_zoom_window([first, pixel], req.extent, actions),
            None => self.window_corner = Some(pixel),
        }
    }

    fn finish_zoom_window(
        &mut self,
        corners: [[i32; 2]; 2],
        extent: [u32; 2],
        actions: &mut Vec<GuiShellAction>,
    ) {
        let cmd = GuiViewCommand::ZoomWindow { corners, extent };
        self.finish_view_command(cmd, actions);
    }

    fn face_click(
        &mut self,
        ui: &Ui,
        request: &GuiFrameRequest,
        over_panel: bool,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if over_panel || !ui.is_mouse_clicked(MouseButton::Left) {
            return;
        }
        let command = GuiViewCommand::ZoomFaceAt {
            pixel: pointer_pixel(ui, request),
            extent: request.extent,
        };
        actions.push(GuiShellAction::ViewCommand(command));
        self.end(actions);
    }
}
