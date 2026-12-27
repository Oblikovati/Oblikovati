// SPDX-License-Identifier: GPL-2.0-only
//! Icon-only controls for the viewport navigation bar.
use super::*;
use crate::accessible_controls::AccessibleControls;
use crate::icons::{GuiRibbonIcons, IconGlyph};

impl NavigationBar {
    /// The bar's buttons; example: inside its window.
    pub(in super::super) fn buttons(
        &mut self,
        ui: &Ui,
        icons: &GuiRibbonIcons,
        state: &GuiCommandState,
        extent: [u32; 2],
        actions: &mut Vec<GuiShellAction>,
    ) {
        let _spacing = ui.push_style_var(imgui::StyleVar::ItemSpacing([0., 4.]));
        self.draw_wheel_and_pan(ui, icons, actions);
        self.draw_zoom_button(ui, icons, state, extent, actions);
        self.draw_orbit_button(ui, icons, actions);
        self.zoom_menu(ui, state, extent, actions);
        self.orbit_menu(ui, actions);
    }

    fn draw_wheel_and_pan(
        &mut self,
        ui: &Ui,
        icons: &GuiRibbonIcons,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if icons.navigation_button(ui, "Navigation Wheel", IconGlyph::NavWheel, BUTTON) {
            self.wheel.request();
        }
        if self.mode_button(ui, icons, "Pan", IconGlyph::NavPan, GuiNavigationMode::Pan) {
            if self.is_rotating() {
                self.end(actions);
            } else {
                self.start(GuiNavigationMode::Pan, actions);
            }
        }
    }

    fn draw_zoom_button(
        &mut self,
        ui: &Ui,
        icons: &GuiRibbonIcons,
        state: &GuiCommandState,
        extent: [u32; 2],
        actions: &mut Vec<GuiShellAction>,
    ) {
        let _tight = ui.push_style_var(imgui::StyleVar::ItemSpacing([0., 0.]));
        let mode = GuiNavigationMode::Zoom;
        if self.mode_button(ui, icons, "Zoom", IconGlyph::NavZoom, mode) {
            self.run_zoom_action(self.zoom_action, state, extent, actions);
        }
        if menu_button(ui, "##zoom-actions", "Zoom options") {
            ui.open_popup(ZOOM_MENU);
        }
    }

    fn draw_orbit_button(
        &mut self,
        ui: &Ui,
        icons: &GuiRibbonIcons,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let _tight = ui.push_style_var(imgui::StyleVar::ItemSpacing([0., 0.]));
        if self.mode_button(
            ui,
            icons,
            "Orbit",
            IconGlyph::NavOrbit,
            GuiNavigationMode::Orbit,
        ) {
            self.run_orbit_action(actions);
        }
        if menu_button(ui, "##orbit-actions", "Orbit options") {
            ui.open_popup(ORBIT_MENU);
        }
    }
    fn mode_button(
        &self,
        ui: &Ui,
        icons: &GuiRibbonIcons,
        label: &str,
        glyph: IconGlyph,
        mode: GuiNavigationMode,
    ) -> bool {
        let is_active = is_mode_active(self.mode, mode);
        let active = ui.style_color(StyleColor::ButtonActive);
        let _lit = is_active.then(|| ui.push_style_color(StyleColor::Button, active));
        icons.navigation_toggle_button(ui, label, glyph, BUTTON, is_active)
    }
}

fn is_mode_active(current: Option<GuiNavigationMode>, button: GuiNavigationMode) -> bool {
    match (current, button) {
        (Some(cur), btn) if cur == btn => true,
        (
            Some(GuiNavigationMode::ZoomWindow | GuiNavigationMode::ZoomSelected),
            GuiNavigationMode::Zoom,
        ) => true,
        (Some(GuiNavigationMode::ConstrainedOrbit), GuiNavigationMode::Orbit) => true,
        _ => false,
    }
}

fn menu_button(ui: &Ui, id: &str, tooltip: &str) -> bool {
    let _bg = ui.push_style_color(StyleColor::Button, [0.; 4]);
    let _bw = ui.push_style_var(imgui::StyleVar::FrameBorderSize(0.));
    let pressed = crate::widget_abi::button(ui, id, [BUTTON[0], 9.]);
    draw_menu_arrow(ui, tooltip);
    pressed
}

fn draw_menu_arrow(ui: &Ui, tooltip: &str) {
    let ([left, top], [right, bottom]) = (ui.item_rect_min(), ui.item_rect_max());
    let [x, y] = [
        ((left + right) * 0.5).floor(),
        ((top + bottom) * 0.5).floor(),
    ];
    let hovered = ui.is_item_hovered();
    let ink = if hovered {
        ui.style_color(StyleColor::Text)
    } else {
        crate::theme::text_muted(ui)
    };
    ui.get_window_draw_list()
        .add_triangle([x - 3., y - 1.], [x + 3., y - 1.], [x, y + 2.], ink)
        .filled(true)
        .build();
    if hovered {
        ui.tip_text(tooltip);
    }
}
