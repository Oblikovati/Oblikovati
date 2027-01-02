// SPDX-License-Identifier: GPL-2.0-only
//! The direct panel list shares visibility with the context menu but stays open on a change (#3856).
use super::*;
use crate::accessible_controls::AccessibleControls;
#[path = "panel_selector_help.rs"]
mod help;
pub(crate) const PANEL_SELECTOR_WIDTH: f32 = 32.;
/// The context menu has a row "Show Panels" with the same list.
const SELECTOR_NAME: &str = "Ribbon panel selector";
const SELECTOR_POPUP: &str = "##ribbon-panel-selector-list";
impl RibbonDisplayState {
    pub(crate) fn close_temporary_from_tab(&mut self) {
        self.temporary = None;
        self.internal.tab_release_consumed = true;
    }
    /// Toggle panels without reopening the list; example: `display.panel_selector(ui, tab, commands, panels, 47.)`.
    pub(crate) fn panel_selector(
        &mut self,
        ui: &Ui,
        tab: RibbonTab,
        commands: &crate::GuiCommandState,
        panels: &[RibbonPanel],
        row_center: f32,
    ) {
        self.record_selector_escape(ui);
        let Some(temp_tab) = self.top_selector_mode() else {
            return self.clear_selector(ui);
        };
        let (w, o) = (ui.window_size()[0], ui.window_pos());
        let pos = (
            [w - 30., row_center - 12.],
            [o[0] + w - 180., o[1] + row_center + 14.],
        );
        self.draw_selector(ui, pos, temp_tab, (tab, commands, panels));
    }

    fn top_selector_mode(&self) -> Option<bool> {
        let temp_tab =
            self.mode == RibbonDisplay::Tabs && self.temporary == Some(TemporaryPanel::WholeTab);
        ((self.mode == RibbonDisplay::Full || temp_tab) && self.placement == RibbonPlacement::Top)
            .then_some(temp_tab)
    }

    /// Show the same checklist at the bottom of a side ribbon.
    /// Example: `display.side_panel_selector(ui, tab, commands, panels)`.
    pub(crate) fn side_panel_selector(
        &mut self,
        ui: &Ui,
        tab: RibbonTab,
        commands: &crate::GuiCommandState,
        panels: &[RibbonPanel],
    ) {
        self.record_selector_escape(ui);
        let (s, o) = (ui.window_size(), ui.window_pos());
        let pos = [s[0] - 30., s[1] - 32.];
        let x = if self.placement == RibbonPlacement::Right {
            o[0] - 180.
        } else {
            o[0] + s[0]
        };
        self.draw_selector(ui, (pos, [x, o[1] + pos[1]]), true, (tab, commands, panels));
    }

    fn record_selector_escape(&mut self, ui: &Ui) {
        self.selector_escape =
            self.selector_open && ui.is_key_pressed_no_repeat(imgui::Key::Escape);
    }

    fn clear_selector(&mut self, ui: &Ui) {
        self.internal.selector_press.finish_frame(ui);
        self.internal.selector_keyboard_started = false;
        self.internal.selector_focused_panel = None;
        self.selector_open = false;
        self.selector_pointer_inside = false;
        self.selector_trigger = None;
    }

    fn draw_selector(
        &mut self,
        ui: &Ui,
        (button_pos, popup_pos): ([f32; 2], [f32; 2]),
        keep_temp: bool,
        (tab, commands, panels): (RibbonTab, &crate::GuiCommandState, &[RibbonPanel]),
    ) {
        let (clicked, hovered) = self.selector_button(ui, button_pos);
        self.selector_trigger = Some([ui.item_rect_min(), ui.item_rect_max()]);
        if keep_temp && (clicked || self.selector_pointer_press(ui)) {
            self.keep_temporary_on_click = true;
        }
        crate::widget_abi::next_window_position(ui, popup_pos);
        self.selector_choices(ui, tab, commands.authoring, panels);
        help::draw(ui, hovered && !self.selector_open);
    }

    fn selector_choices(
        &mut self,
        ui: &Ui,
        tab: RibbonTab,
        authoring: crate::GuiAuthoringContext,
        panels: &[RibbonPanel],
    ) {
        let Some(_list) = ui.popup_menu(SELECTOR_POPUP) else {
            return self.reset_selector_popup();
        };
        (self.selector_open, self.selector_pointer_inside) = (true, ui.is_window_hovered());
        let (first_down, preserve) = self.selector_keyboard_state(ui);
        let skip = tab == RibbonTab::Tools && authoring == crate::GuiAuthoringContext::Part;
        for (idx, panel) in visible_selector_panels(panels, skip).enumerate() {
            self.draw_selector_choice(ui, tab, panel, (first_down && idx == 0, preserve));
        }
    }

    fn reset_selector_popup(&mut self) {
        self.internal.selector_keyboard_started = false;
        self.internal.selector_focused_panel = None;
        self.selector_open = false;
        self.selector_pointer_inside = false;
    }

    fn selector_keyboard_state(&mut self, ui: &Ui) -> (bool, Option<RibbonPanel>) {
        let first_down = !self.internal.selector_keyboard_started
            && ui.is_key_pressed_no_repeat(imgui::Key::DownArrow);
        let nav_end = ui.is_key_pressed_no_repeat(imgui::Key::Home)
            || ui.is_key_pressed_no_repeat(imgui::Key::End);
        let preserve = nav_end
            .then_some(self.internal.selector_focused_panel)
            .flatten();
        self.internal.selector_keyboard_started |= first_down
            || ui.is_key_pressed_no_repeat(imgui::Key::UpArrow)
            || ui.is_key_pressed_no_repeat(imgui::Key::Tab);
        (first_down, preserve)
    }

    fn draw_selector_choice(
        &mut self,
        ui: &Ui,
        tab: RibbonTab,
        panel: RibbonPanel,
        (focus_first, preserve): (bool, Option<RibbonPanel>),
    ) {
        if focus_first || preserve == Some(panel) {
            ui.set_keyboard_focus_here();
        }
        let mut shown = !self.hidden_panels.contains(&(tab, panel));
        let clicked = ui.check_row(panel.label(), &mut shown);
        if preserve.is_none() && ui.is_item_focused() {
            self.internal.selector_focused_panel = Some(panel);
        }
        if clicked || selector_enter_pressed(ui) {
            self.internal.selector_keyboard_started = true;
            self.toggle_panel(tab, panel);
        }
    }

    fn selector_button(&mut self, ui: &Ui, position: [f32; 2]) -> (bool, bool) {
        crate::widget_abi::cursor_position(ui, position);
        let name = crate::declarative::accessible_values::name_hidden_caption(SELECTOR_NAME);
        let clicked = crate::widget_abi::button(ui, "##ribbon-panel-selector", [22., 24.]);
        drop(name);
        draw_selector_glyph(ui);
        let press = &mut self.internal.selector_press;
        let activate = if self.selector_open {
            press.finish_frame(ui);
            false
        } else {
            press.button(ui, self.placement, clicked)
        };
        if activate {
            ui.open_popup(SELECTOR_POPUP);
        }
        let pressed = ui.is_item_hovered() && ui.is_mouse_clicked(imgui::MouseButton::Left);
        (activate || pressed, ui.is_item_hovered())
    }
}

fn visible_selector_panels(
    panels: &[RibbonPanel],
    skip_user: bool,
) -> impl Iterator<Item = RibbonPanel> + '_ {
    panels
        .iter()
        .copied()
        .filter(move |p| !skip_user || *p != RibbonPanel::UserCommands)
}

fn selector_enter_pressed(ui: &Ui) -> bool {
    ui.is_item_focused()
        && (ui.is_key_pressed_no_repeat(imgui::Key::Enter)
            || ui.is_key_pressed_no_repeat(imgui::Key::KeypadEnter))
}

fn draw_selector_glyph(ui: &Ui) {
    let [left, top] = ui.item_rect_min();
    let draw = ui.get_window_draw_list();
    let color = ui.style_color(imgui::StyleColor::Text);
    for offset in [7., 11., 15.] {
        draw.add_line([left + 5., top + offset], [left + 16., top + offset], color)
            .build();
    }
}
