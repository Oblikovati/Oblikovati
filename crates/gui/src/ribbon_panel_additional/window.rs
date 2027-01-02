// SPDX-License-Identifier: GPL-2.0-only
//! Layout, content, footer, and dismissal helpers for additional ribbon panels.
use super::*;
use crate::accessible_controls::AccessibleControls;

pub(super) fn compute_window_rect(
    context: &PanelDrawContext<'_>,
    key: (RibbonTab, RibbonPanel),
    expansion: &Expansion,
    display: &RibbonDisplayState,
    command_panel: placement::PanelBounds,
) -> ([f32; 2], [f32; 2]) {
    let [viewport_w, viewport_h] = context.ui.io().display_size;
    let right = viewport_w.max(1.);
    let [pref_w, pref_h] = preferred_window_size(context, key);
    let scale = context.owners.icons.layout_factor();
    let width = (pref_w * scale).min((right - VIEWPORT_MARGIN).max(1.));
    let top = anchor_top(context, display).min((viewport_h - 1.).max(0.));
    let height = (pref_h * scale).min((viewport_h - top).max(1.));
    let x = expansion.anchor[0].clamp(0., (right - width).max(0.));
    let x = placement::beside_command_panel([x, top], [width, height], right, command_panel);
    ([x, top], [width, height])
}

fn preferred_window_size(
    context: &PanelDrawContext<'_>,
    (tab, panel): (RibbonTab, RibbonPanel),
) -> [f32; 2] {
    let appearance = context.owners.icons.appearance;
    let normal_rows = appearance == crate::ribbon_command_layout::RibbonAppearance::Normal
        || panel == RibbonPanel::ToolOptions;
    if normal_rows {
        let custom = &*context.owners.customization;
        return commands::normal_expansion_size(context.ui, panel, custom)
            .unwrap_or(ADDITIONAL_SIZE);
    }
    let count = compact_command_count(context, tab, panel);
    let (pos, size) = appearance.cell(count.saturating_sub(1));
    [
        (pos[0] + size[0] + 28.).max(88.),
        appearance.command_height() + 50.,
    ]
}

fn compact_command_count(
    context: &PanelDrawContext<'_>,
    tab: RibbonTab,
    panel: RibbonPanel,
) -> usize {
    if panel == RibbonPanel::UserCommands {
        context.owners.customization.expanded_command_count(tab)
    } else {
        commands::entry_count(panel).unwrap_or(3)
    }
}

fn anchor_top(context: &PanelDrawContext<'_>, display: &RibbonDisplayState) -> f32 {
    let area = context
        .owners
        .workspace
        .document_area(context.ui.io().display_size, context.ribbon_bottom);
    if display.placement == crate::application::ribbon_display::RibbonPlacement::Top {
        area.top.max(context.ribbon_bottom)
    } else {
        area.top
    }
}

pub(super) fn draw_window_body(
    context: &mut PanelDrawContext<'_>,
    key: (RibbonTab, RibbonPanel),
    expansion: &mut Expansion,
    display: &mut RibbonDisplayState,
    preserve: bool,
) -> bool {
    tell_window(context.ui, key.1, "additional commands");
    let mut close = expansion.bend_notice.draw(context.ui);
    close |= draw_window_commands(context, key, expansion, display);
    context.ui.separator();
    close |= draw_window_footer(context.ui, key, expansion, display);
    close || should_close_window(context, key, expansion, display, preserve)
}

fn draw_window_commands(
    context: &mut PanelDrawContext<'_>,
    key: (RibbonTab, RibbonPanel),
    expansion: &mut Expansion,
    display: &mut RibbonDisplayState,
) -> bool {
    match key.1 {
        RibbonPanel::UserCommands => draw_user_expansion(context, key.0),
        RibbonPanel::ToolOptions => {
            commands::options_flyout(context.ui, display, context.owners.icons)
        }
        _ => draw_standard_commands(context, key, expansion, display),
    }
}

fn draw_user_expansion(context: &mut PanelDrawContext<'_>, tab: RibbonTab) -> bool {
    let right = context.owners.customization.draw_panel(
        context.ui,
        (tab, Some(true)),
        (context.state, context.owners.icons),
        context.actions,
    );
    context.owners.quick_access.command_took_right_click |= right;
    !context.owners.customization.has_expanded(tab)
}

fn draw_standard_commands(
    context: &mut PanelDrawContext<'_>,
    (tab, panel): (RibbonTab, RibbonPanel),
    expansion: &mut Expansion,
    display: &mut RibbonDisplayState,
) -> bool {
    let before = context.actions.len();
    commands::draw(context, tab, panel, display, &mut expansion.bend_notice);
    let move_body =
        !expansion.pinned && context.actions[before..].contains(&GuiShellAction::OpenMoveBody);
    let collapsed = builtin::supports(panel)
        && !builtin::is_expanded(panel, context.state, context.owners.customization);
    move_body || collapsed
}

fn draw_window_footer(
    ui: &Ui,
    (tab, panel): (RibbonTab, RibbonPanel),
    expansion: &mut Expansion,
    display: &mut RibbonDisplayState,
) -> bool {
    if shows_pin(display) {
        draw_pin_toggle(ui, &mut expansion.pinned);
        ui.same_line();
    }
    let title_clicked = ui.small_push_button(panel.label());
    if ui.is_item_hovered() && ui.is_mouse_clicked(imgui::MouseButton::Right) {
        display.request_expansion_context(tab, panel);
    }
    title_clicked && !expansion.pinned
}

fn draw_pin_toggle(ui: &Ui, pinned: &mut bool) {
    let active = pinned.then(|| {
        let color = ui.style_color(imgui::StyleColor::ButtonActive);
        ui.push_style_color(imgui::StyleColor::Button, color)
    });
    let clicked = ui.small_toggle_button("   Pin##additional-pin", *pinned);
    draw_pin(ui);
    if clicked {
        *pinned = !*pinned;
    }
    drop(active);
}

fn should_close_window(
    context: &PanelDrawContext<'_>,
    key: (RibbonTab, RibbonPanel),
    expansion: &Expansion,
    display: &mut RibbonDisplayState,
    preserve: bool,
) -> bool {
    if expansion.pinned {
        return false;
    }
    if clicked_outside(context, key.1, expansion, display, preserve) {
        return true;
    }
    escape_closes_window(context, key, display)
}

fn escape_closes_window(
    context: &PanelDrawContext<'_>,
    (tab, panel): (RibbonTab, RibbonPanel),
    display: &mut RibbonDisplayState,
) -> bool {
    let part_esc = context.owners.workspace.part_context_open
        && context.ui.is_key_pressed_no_repeat(imgui::Key::Escape);
    if display.expansion_context_escape(context.ui, tab, panel) || part_esc {
        display.temporary_escape_consumed = true;
        return true;
    }
    display.selector_escape
}

fn clicked_outside(
    context: &PanelDrawContext<'_>,
    panel: RibbonPanel,
    expansion: &Expansion,
    display: &RibbonDisplayState,
    preserve_tab_press: bool,
) -> bool {
    let ui = context.ui;
    let pos = ui.io().mouse_pos;
    !expansion.bend_notice.active()
        && !preserve_tab_press
        && ui.is_mouse_clicked(imgui::MouseButton::Left)
        && !press_is_in_window(ui)
        && !inside(pos, expansion.trigger)
        && !over_command_row(context, display)
        && !(panel == RibbonPanel::ToolOptions && context.options_menu_hovered)
        && !display.context_contains(pos)
        && !display.selector_open
        && !display.selector_trigger.is_some_and(|b| inside(pos, b))
}
