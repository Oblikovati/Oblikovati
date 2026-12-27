// SPDX-License-Identifier: GPL-2.0-only
//! Fit ribbon tabs before the display controls and offer the rest in a menu.
use crate::accessible_controls::AccessibleControls;
use crate::application::ribbon_display::{DENSITY_CONTROL_WIDTH, PANEL_SELECTOR_WIDTH};
pub(super) const RIBBON_CONTROL_WIDTH: f32 = DENSITY_CONTROL_WIDTH + PANEL_SELECTOR_WIDTH;
use super::*;
use crate::ribbon::RibbonTab;
use imgui::TabItemFlags;

const MINIMUM_OVERFLOW_WIDTH: f32 = 28.;

/// Draw the fitting tabs and the remaining choices; for example, View at a narrow width (#3856).
pub(super) fn draw(ui: &Ui, ribbon: &mut DocumentRibbon, frame: &RibbonFrame) {
    let (count, tabs_width, overflow_width) = measure_tab_strip(ui, &frame.tabs);
    let (visible, hidden) = frame.tabs.split_at(count);
    let changed = ribbon.tabs_changed(visible) || ribbon.tabs_settling();
    draw_tab_region(ui, ribbon, frame, visible, (tabs_width, changed));
    if !hidden.is_empty() {
        ui.same_line();
        overflow_menu(ui, ribbon, hidden, overflow_width);
    }
}

fn measure_tab_strip(ui: &Ui, tabs: &[RibbonTab]) -> (usize, f32, f32) {
    let style = ui.clone_style();
    let spacing = style.item_spacing[0];
    let overflow =
        (ui.calc_text_size(">>")[0] + 2. * style.frame_padding[0]).max(MINIMUM_OVERFLOW_WIDTH);
    let room = (ui.window_size()[0] - RIBBON_CONTROL_WIDTH - ui.cursor_pos()[0]).max(1.);
    let count = fitting_tabs(&tab_widths(ui, tabs), room, overflow + spacing);
    let tabs_width = if count == tabs.len() {
        room
    } else {
        (room - overflow - spacing).max(1.)
    };
    (count, tabs_width, overflow)
}

fn draw_tab_region(
    ui: &Ui,
    ribbon: &mut DocumentRibbon,
    frame: &RibbonFrame,
    visible: &[RibbonTab],
    (w, changed): (f32, bool),
) {
    let _pad = crate::widget_abi::window_padding(ui, [0., 0.]);
    let flags = WindowFlags::NO_SCROLLBAR | WindowFlags::NO_SCROLL_WITH_MOUSE;
    let size = [w, tab_row_height(ui)];
    let region = crate::widget_abi::child_region(ui, "##ribbon-tab-region", size, 0., flags);
    if region.visible {
        let _pad = crate::widget_abi::frame_padding(ui, tab_item_padding(ui));
        draw_visible(ui, ribbon, frame, visible, changed);
    }
}

fn tab_widths(ui: &Ui, tabs: &[RibbonTab]) -> Vec<f32> {
    let style = ui.clone_style();
    tabs.iter()
        .map(|tab| {
            ui.calc_text_size(tab.label())[0] + 2. * style.frame_padding[0] + style.item_spacing[0]
        })
        .collect()
}

fn fitting_tabs(widths: &[f32], room: f32, reserve: f32) -> usize {
    if widths.iter().sum::<f32>() <= room {
        return widths.len();
    }
    let mut used = 0.;
    widths
        .iter()
        .take_while(|width| {
            used += **width;
            used <= (room - reserve).max(0.)
        })
        .count()
}

fn draw_visible(
    ui: &Ui,
    ribbon: &mut DocumentRibbon,
    frame: &RibbonFrame,
    visible: &[RibbonTab],
    changed: bool,
) {
    use imgui::StyleColor as C;
    let _neutral = (!visible.contains(&ribbon.active)).then(|| {
        [
            crate::widget_abi::push_style_color(ui, C::TabActive, ui.style_color(C::Tab)),
            crate::widget_abi::push_style_color(
                ui,
                C::TabUnfocusedActive,
                ui.style_color(C::TabUnfocused),
            ),
        ]
    });
    ribbon_tabs(ui, ribbon, frame, visible, changed);
}

fn ribbon_tabs(
    ui: &Ui,
    ribbon: &mut DocumentRibbon,
    frame: &RibbonFrame,
    visible: &[RibbonTab],
    changed: bool,
) {
    let Some(_tabs) = ui.tab_bar("##document-ribbon-tabs") else {
        return;
    };
    let hidden_active = !visible.contains(&ribbon.active);
    let context_click = tab_click::context_button_event(ui);
    let fallback = (changed || context_click).then_some(ribbon.active);
    let requested = frame.select.or(fallback);
    let (hovered, sel, bounds) = collect_ribbon_tabs(ui, ribbon, visible, requested, hidden_active);
    let state = (hovered, sel, context_click);
    finish_ribbon_tabs(ui, ribbon, &frame.tabs, &bounds, state);
}

type TabBounds = Vec<(RibbonTab, [f32; 2], [f32; 2])>;

fn collect_ribbon_tabs(
    ui: &Ui,
    ribbon: &mut DocumentRibbon,
    visible: &[RibbonTab],
    requested: Option<RibbonTab>,
    hidden_active: bool,
) -> (bool, Option<RibbonTab>, TabBounds) {
    let (mut hovered, mut sel, mut bounds) = (false, None, Vec::with_capacity(visible.len()));
    for &tab in visible {
        let (h, s, (min, max)) = draw_ribbon_tab(ui, ribbon, tab, requested, hidden_active);
        hovered |= h;
        sel = sel.or(s);
        bounds.push((tab, min, max));
    }
    (hovered, sel, bounds)
}

fn draw_ribbon_tab(
    ui: &Ui,
    ribbon: &mut DocumentRibbon,
    tab: RibbonTab,
    requested: Option<RibbonTab>,
    hidden_active: bool,
) -> (bool, Option<RibbonTab>, ([f32; 2], [f32; 2])) {
    let selected = requested == Some(tab);
    let is_open = render_tab_item(ui, ribbon, tab, selected);
    let rect = (ui.item_rect_min(), ui.item_rect_max());
    let sel = (ribbon.display.selector_pointer_press(ui) || ribbon.display.context_tab_press(ui))
        .then_some(tab);
    draw_tab_key_tip(ui, ribbon, tab);
    let state = (requested, hidden_active, selected);
    let hovered = handle_tab_pointer(ui, ribbon, tab, is_open, state);
    (hovered, sel, rect)
}

fn render_tab_item(ui: &Ui, ribbon: &DocumentRibbon, tab: RibbonTab, selected: bool) -> bool {
    let flags = if selected {
        TabItemFlags::SET_SELECTED
    } else {
        TabItemFlags::empty()
    };
    let _weight = (ribbon.active == tab).then(|| crate::ui_scale::ui_medium_font(ui));
    let item = ui.tab_item_with_flags(tab.label(), None, flags);
    let is_open = item.is_some();
    drop((_weight, item));
    let role = crate::GuiAccessibleRole::Tab;
    crate::accessibility::record_last_item_checked(
        ui,
        role,
        tab.label(),
        true,
        Some(ribbon.active == tab),
    );
    is_open
}

fn draw_tab_key_tip(ui: &Ui, ribbon: &DocumentRibbon, tab: RibbonTab) {
    let tip = crate::ribbon_key_tips::tab_tip(tab).to_string();
    if ribbon.tips.tabs() && ribbon.tips.matching(&tip) {
        crate::ribbon_key_tips::badge(ui, &tip);
    }
}

fn handle_tab_pointer(
    ui: &Ui,
    ribbon: &mut DocumentRibbon,
    tab: RibbonTab,
    is_open: bool,
    state: (Option<RibbonTab>, bool, bool),
) -> bool {
    let hovered = ui.is_item_hovered();
    let clicked = hovered && ui.is_mouse_clicked(imgui::MouseButton::Left);
    let dbl = clicked && ui.is_mouse_double_clicked(imgui::MouseButton::Left);
    let through = ribbon.tab_popup_press.released(ui, tab);
    tab_click::temporary_expansion_press(ribbon, tab, clicked, dbl);
    update_tab_activation(ribbon, tab, is_open, (clicked, dbl, through), state);
    let released = hovered && ui.is_mouse_released(imgui::MouseButton::Left);
    if released && ribbon.display.take_tab_release() {
        ribbon.display.open_temporary(TemporaryPanel::WholeTab);
    }
    hovered
}

fn update_tab_activation(
    ribbon: &mut DocumentRibbon,
    tab: RibbonTab,
    is_open: bool,
    (clicked, dbl, through): (bool, bool, bool),
    (req, hidden, selected): (Option<RibbonTab>, bool, bool),
) {
    if clicked && ribbon.active != tab {
        ribbon.display.switch_from_open_compact_panel();
    }
    let doubled = update_double_click_tab(ribbon, tab, clicked, dbl);
    if (hidden && clicked) || through {
        ribbon.select_tab(tab);
    }
    let keep = is_open && (!hidden || clicked || selected);
    if keep && (req.is_none() || clicked || selected) {
        ribbon.active = tab;
    }
    if doubled {
        ribbon.display.advance_from_tab();
    }
}

fn update_double_click_tab(
    ribbon: &mut DocumentRibbon,
    tab: RibbonTab,
    clicked: bool,
    dbl: bool,
) -> bool {
    let doubled = dbl && ribbon.double_click_tab == Some(tab);
    if clicked && !dbl {
        ribbon.double_click_tab = (ribbon.active == tab).then_some(tab);
    } else if dbl {
        ribbon.double_click_tab = None;
    }
    doubled
}

fn finish_ribbon_tabs(
    ui: &Ui,
    ribbon: &mut DocumentRibbon,
    tabs: &[RibbonTab],
    bounds: &[(RibbonTab, [f32; 2], [f32; 2])],
    (hovered, selector_tab, context_click): (bool, Option<RibbonTab>, bool),
) {
    ribbon.tab_popup_press.finish_frame(ui);
    if let Some(tab) = selector_tab.or(context_click.then_some(ribbon.active)) {
        ribbon.select_tab(tab);
    }
    if hovered {
        ribbon.scroll_tabs(tabs, ui.io().mouse_wheel);
    }
    if let Some((_, min, max)) = bounds.iter().find(|(tab, _, _)| *tab == ribbon.active) {
        crate::theme::tab_underline_at(ui, *min, *max);
    }
}

fn overflow_menu(ui: &Ui, ribbon: &mut DocumentRibbon, hidden: &[RibbonTab], width: f32) {
    if crate::widget_abi::button(ui, ">>##ribbon-tab-overflow", [width, 0.]) {
        ui.open_popup("##ribbon-tab-overflow-menu");
    }
    if let Some(_menu) = ui.popup_menu("##ribbon-tab-overflow-menu") {
        for tab in hidden {
            if ui.menu_row(tab.label()) {
                ribbon.select_tab(*tab);
            }
        }
    }
}

pub(super) fn tab_row_height(ui: &Ui) -> f32 {
    (ui.frame_height() + 2.).ceil().max(28.)
}

pub(super) fn tab_item_padding(ui: &Ui) -> [f32; 2] {
    let style = ui.clone_style();
    let height = tab_row_height(ui) - 2.;
    [
        style.frame_padding[0],
        ((height - ui.current_font_size()) * 0.5).floor(),
    ]
}

#[cfg(test)]
mod tests {
    use super::fitting_tabs;

    #[test]
    fn reserves_menu_only_when_tabs_do_not_fit() {
        assert_eq!(fitting_tabs(&[40., 50., 60.], 150., 20.), 3);
        assert_eq!(fitting_tabs(&[40., 50., 60.], 149., 20.), 2);
        assert_eq!(fitting_tabs(&[40., 50., 60.], 59., 20.), 0);
        assert_eq!(fitting_tabs(&[], 0., 20.), 0);
    }
}
