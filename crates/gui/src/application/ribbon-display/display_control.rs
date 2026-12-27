// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::accessible_controls::AccessibleControls;
use crate::icons::{GuiRibbonIcons, IconGlyph, IconSize};

pub(crate) const DENSITY_CONTROL_WIDTH: f32 = 52.;
const DISPLAY_OPTIONS: &str = "Ribbon Display Options";
/// The room for the longest row with its mark, from the right edge of the ribbon.
const MENU_WIDTH: f32 = 180.;
const DENSITY_BUTTON_SIZE: [f32; 2] = [24., 22.];

impl RibbonDisplayState {
    /// Draw the display control and its menu, for example at `[900., 35.]`.
    pub(crate) fn control(
        &mut self,
        ui: &Ui,
        position: [f32; 2],
        icons: &GuiRibbonIcons,
        tips: &crate::ribbon_key_tips::RibbonKeyTips,
        open_menu: bool,
    ) {
        crate::widget_abi::cursor_position(ui, position);
        self.draw_density_trigger(ui, icons, tips);
        ui.same_line_with_spacing(0., 0.);
        self.display_menu_button(ui, tips, open_menu);
    }

    fn draw_density_trigger(
        &mut self,
        ui: &Ui,
        icons: &GuiRibbonIcons,
        tips: &crate::ribbon_key_tips::RibbonKeyTips,
    ) {
        let clicked = draw_density_button(ui, icons);
        let activate = self.internal.control_press.button(ui, (), clicked);
        if tips.tabs() && tips.matching("X2") {
            crate::ribbon_key_tips::badge(ui, "X2");
        }
        if activate {
            self.advance();
        }
        if ui.is_item_hovered() {
            ui.tip_text(self.control_tooltip());
        }
    }

    fn display_menu_button(
        &mut self,
        ui: &Ui,
        tips: &crate::ribbon_key_tips::RibbonKeyTips,
        open_menu: bool,
    ) {
        let (clicked, bottom) = draw_display_menu_trigger(ui);
        let activate = self.internal.menu_press.button(ui, (), clicked);
        if tips.tabs() && tips.matching("X3") {
            crate::ribbon_key_tips::badge(ui, "X3");
        }
        if activate || open_menu {
            ui.open_popup("##ribbon-display-menu");
        }
        self.keep_temporary_on_click =
            ui.is_item_hovered() && ui.is_mouse_clicked(imgui::MouseButton::Left);
        self.draw_display_menu_popup(ui, bottom);
    }

    fn draw_display_menu_popup(&mut self, ui: &Ui, bottom: f32) {
        // The menu is below the tabs, thus the panel selector beside this button stays free.
        let edge = ui.window_pos()[0] + ui.window_size()[0];
        crate::widget_abi::next_window_position(ui, [edge - MENU_WIDTH, bottom + 6.]);
        if let Some(_menu) = ui.popup_menu("##ribbon-display-menu") {
            self.menu(ui);
        } else {
            self.internal.display_menu_cursor = None;
        }
    }
}

fn draw_density_button(ui: &Ui, icons: &GuiRibbonIcons) -> bool {
    let presentation = crate::widget_abi::IconButtonPresentation {
        texture: icons.key(IconGlyph::RibbonDensity, IconSize::Small),
        size: DENSITY_BUTTON_SIZE,
        icon: [16.; 2],
        large: false,
        show_caption: false,
    };
    crate::widget_abi::icon_button(ui, "Ribbon Display", presentation)
}

fn draw_display_menu_trigger(ui: &Ui) -> (bool, f32) {
    let _name = crate::declarative::accessible_values::name_hidden_caption(DISPLAY_OPTIONS);
    let clicked = crate::widget_abi::button(ui, "##ribbon-display-menu", [20., 22.]);
    drop(_name);
    let ([left, top], [right, bottom]) = (ui.item_rect_min(), ui.item_rect_max());
    let [cx, cy] = [(left + right) / 2., (top + bottom) / 2.];
    let color = ui.style_color(imgui::StyleColor::Text);
    ui.get_window_draw_list()
        .add_triangle([cx - 4., cy - 2.], [cx + 4., cy - 2.], [cx, cy + 3.], color)
        .filled(true)
        .build();
    if ui.is_item_hovered() {
        ui.tip_text(DISPLAY_OPTIONS);
    }
    (clicked, bottom)
}
