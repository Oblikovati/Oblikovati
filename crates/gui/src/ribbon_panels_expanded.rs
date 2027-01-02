// SPDX-License-Identifier: GPL-2.0-only
//! Expanded ribbon panels and temporary overlay panels for compact ribbon modes.
use super::measurements::temporary_geometry;
use super::{
    PanelDrawContext, RibbonPanel, RibbonPanelLayout, additional, builtin, draw_row, group_key_tip,
};
use crate::application::ribbon_display::{RibbonDisplay, RibbonDisplayState, TemporaryPanel};
use crate::declarative::ribbon::panel_caption::{place_group_caption, retain_caption_width};
use crate::ribbon::RibbonTab;
use crate::ribbon_list_scroll::wheel_moves_sideways;
use crate::ribbon_panel_contents::highlight_new;
use imgui::Ui;

/// Commands a compact mode hides, over the workspace until the next click elsewhere.
pub(super) fn temporary_panel(
    ctx: &mut PanelDrawContext<'_>,
    tab: RibbonTab,
    layout: &mut RibbonPanelLayout,
    display: &mut RibbonDisplayState,
) {
    let Some(shown) = display.temporary else {
        return;
    };
    let top = ctx.ui.window_size()[1];
    let (pos, size) = temporary_geometry(ctx.ui, tab, layout, display, shown, top, &ctx.owners);
    ctx.ribbon_bottom = pos[1] + size[1];
    crate::widget_abi::window_geometry(ctx.ui, pos, size, imgui::Condition::Always);
    let before = ctx.actions.len();
    let keep = draw_temporary_window(ctx, tab, layout, display, shown);
    finish_temporary_panel(ctx, tab, layout, display, (shown, keep, before));
}

fn draw_temporary_window(
    ctx: &mut PanelDrawContext<'_>,
    tab: RibbonTab,
    layout: &mut RibbonPanelLayout,
    display: &mut RibbonDisplayState,
    shown: TemporaryPanel,
) -> bool {
    let ui = ctx.ui;
    let focus = std::mem::take(&mut display.temporary_focus);
    let keep_click = std::mem::take(&mut display.keep_temporary_on_click)
        || layout.additional.preserves_tab_press();
    let sel_hover = display.selector_open && display.selector_pointer_inside;
    let mut keep = true;
    build_temp_window(ui, focus, || {
        let local = temporary_contents(ctx, tab, layout, shown, display);
        keep = !local && temp_window_kept(ui, layout, keep_click, sel_hover);
    });
    keep
}

fn build_temp_window(ui: &Ui, focus: bool, body: impl FnOnce()) {
    ui.window("##ribbon-temporary-panel")
        // `flags` replaces the flags set so far, so it comes first.
        .flags(imgui::WindowFlags::NO_DOCKING)
        .title_bar(false)
        .movable(false)
        .resizable(false)
        .collapsible(false)
        .focused(focus)
        .build(|| {
            let role = crate::GuiAccessibleRole::Toolbar;
            crate::accessibility::record_current_window(ui, role, "Temporary ribbon panel");
            body();
        });
}

fn temp_window_kept(
    ui: &Ui,
    layout: &RibbonPanelLayout,
    keep_click: bool,
    sel_hover: bool,
) -> bool {
    let flags = imgui::WindowHoveredFlags::CHILD_WINDOWS
        | imgui::WindowHoveredFlags::ALLOW_WHEN_BLOCKED_BY_ACTIVE_ITEM;
    ui.is_window_hovered_with_flags(flags)
        || !ui.is_mouse_clicked(imgui::MouseButton::Left)
        || keep_click
        || sel_hover
        || crate::widget_abi::any_popup_open(ui)
        || layout.additional.contains(ui.io().mouse_pos)
}

fn finish_temporary_panel(
    ctx: &mut PanelDrawContext<'_>,
    tab: RibbonTab,
    layout: &mut RibbonPanelLayout,
    display: &mut RibbonDisplayState,
    (shown, mut keep, before): (TemporaryPanel, bool, usize),
) {
    if ctx.additional_allowed && additional::draw(ctx, tab, layout, display) {
        keep = false;
    }
    let escape = temp_escape_pressed(ctx.ui, ctx.owners.tips.active, display.selector_escape);
    if escape {
        display.temporary_escape_consumed = true;
    }
    let close_group =
        escape && display.side_anchor.is_some() && matches!(shown, TemporaryPanel::Group(_));
    if display.selector_escape || close_group || !keep || ctx.actions.len() > before {
        display.temporary = None;
    }
}

fn temp_escape_pressed(ui: &Ui, tips_active: bool, selector_escape: bool) -> bool {
    selector_escape
        || (!tips_active
            && !crate::widget_abi::any_popup_open(ui)
            && ui.is_key_pressed_no_repeat(imgui::Key::Escape))
}

fn temporary_contents(
    ctx: &mut PanelDrawContext<'_>,
    tab: RibbonTab,
    layout: &mut RibbonPanelLayout,
    shown: TemporaryPanel,
    display: &mut RibbonDisplayState,
) -> bool {
    let ui = ctx.ui;
    let [avail, height] = ui.content_region_avail().map(|length| length.max(1.));
    let floating = is_floating_notes(display, shown);
    // Each panel has its own list, thus the place of one list does not hide the start of the next.
    let identity = format!("##temporary-contents-{shown:?}");
    let region = crate::widget_abi::scroll_region(ui, &identity, [avail, height]);
    if !region.visible {
        return false;
    }
    let local = draw_temporary_body(ctx, tab, layout, shown, display, (floating, avail));
    layout.pending_layout |= wheel_moves_sideways(ui, ctx.owners.icons.layout_factor());
    local
}

fn draw_temporary_body(
    ctx: &mut PanelDrawContext<'_>,
    tab: RibbonTab,
    layout: &mut RibbonPanelLayout,
    shown: TemporaryPanel,
    display: &mut RibbonDisplayState,
    (floating, avail): (bool, f32),
) -> bool {
    if floating {
        crate::ribbon_panel_contents::floating_notes(ctx.ui, ctx.owners.icons);
        return false;
    }
    match shown {
        TemporaryPanel::Group(panel) => draw_temporary_group(ctx, (tab, panel), layout, display),
        TemporaryPanel::WholeTab => draw_row(ctx, tab, layout, display, avail),
    }
}

fn is_floating_notes(display: &RibbonDisplayState, shown: TemporaryPanel) -> bool {
    display.placement == crate::application::ribbon_display::RibbonPlacement::Floating
        && shown == TemporaryPanel::Group(RibbonPanel::PartNotes)
}

fn draw_temporary_group(
    ctx: &mut PanelDrawContext<'_>,
    (tab, panel): (RibbonTab, RibbonPanel),
    layout: &mut RibbonPanelLayout,
    display: &mut RibbonDisplayState,
) -> bool {
    let combines = panel == RibbonPanel::ToolOptions && ctx.additional_allowed;
    let is_full = display.mode == RibbonDisplay::Full;
    let opt = combines.then_some(display);
    let (width, local) = draw_expanded(ctx, (tab, panel), [0.; 2], layout, opt);
    // Work Features stays a button after its Plane choices are grouped again; a new
    // width of the ribbon measures the group again.
    let known = layout.panel_width(tab, panel).unwrap_or(0.);
    let keeps = is_full && panel.has_plane_group() && width < known;
    if !(combines || keeps || (ctx.side_groups && panel == RibbonPanel::PartModify)) {
        layout.record_width(tab, panel, width);
    }
    local
}

pub(super) fn draw_expanded(
    ctx: &mut PanelDrawContext<'_>,
    (tab, panel): (RibbonTab, RibbonPanel),
    origin: [f32; 2],
    layout: &mut RibbonPanelLayout,
    compact_options: Option<&mut RibbonDisplayState>,
) -> (f32, bool) {
    let ui = ctx.ui;
    crate::widget_abi::cursor_position(ui, origin);
    let anchor = ui.cursor_screen_pos();
    let mut local = false;
    ui.group(|| {
        let combines = compact_options.is_some();
        ui.group(|| local = draw_expanded_body(ctx, panel, origin, compact_options));
        let width = ui.item_rect_size()[0];
        let exp = is_panel_expandable(ctx, tab, panel, combines);
        local |= draw_expanded_footer(ctx, (tab, panel), (origin, anchor, width), exp, layout);
    });
    (ui.item_rect_size()[0], local)
}

fn draw_expanded_body(
    ctx: &mut PanelDrawContext<'_>,
    panel: RibbonPanel,
    origin: [f32; 2],
    compact_options: Option<&mut RibbonDisplayState>,
) -> bool {
    let ui = ctx.ui;
    let mut local = ctx.content(panel, origin);
    ctx.options_menu_hovered |= panel == RibbonPanel::ToolOptions
        && highlight_new(ui, origin, ctx.owners.icons, ctx.ribbon_bottom);
    if let Some(display) = compact_options {
        ctx.owners.icons.cursor(ui, origin, [270., 0.]);
        local |= additional::tool_options(ui, display);
    }
    pad_create_panel(ui, panel, origin, ctx.owners.icons);
    local
}

fn pad_create_panel(
    ui: &Ui,
    panel: RibbonPanel,
    origin: [f32; 2],
    icons: &crate::icons::GuiRibbonIcons,
) {
    if panel == RibbonPanel::Create
        && icons.appearance == crate::ribbon_command_layout::RibbonAppearance::Normal
    {
        // Keep the existing Create grid's trailing space.
        crate::widget_abi::cursor_position(ui, origin);
        crate::widget_abi::dummy(ui, icons.cell([364., 0.]));
    }
}

fn is_panel_expandable(
    ctx: &PanelDrawContext<'_>,
    tab: RibbonTab,
    panel: RibbonPanel,
    combines: bool,
) -> bool {
    !combines
        && ctx.additional_allowed
        && (additional::available(tab, panel)
            || builtin::is_expanded(panel, ctx.state, ctx.owners.customization)
            || (panel == RibbonPanel::UserCommands && ctx.owners.customization.has_expanded(tab)))
}

fn draw_expanded_footer(
    ctx: &PanelDrawContext<'_>,
    tp: (RibbonTab, RibbonPanel),
    geom: ([f32; 2], [f32; 2], f32),
    expandable: bool,
    layout: &mut RibbonPanelLayout,
) -> bool {
    let title_y = ctx.owners.icons.appearance.command_height() + 6.;
    ctx.owners.icons.cursor(ctx.ui, geom.0, [0., title_y]);
    if ctx.show_panel_titles {
        draw_titled_footer(ctx, tp, geom, expandable, layout)
    } else if expandable {
        draw_untitled_expandable(ctx.ui, tp, geom, layout);
        false
    } else {
        false
    }
}

fn draw_untitled_expandable(
    ui: &Ui,
    (tab, panel): (RibbonTab, RibbonPanel),
    (origin, anchor, width): ([f32; 2], [f32; 2], f32),
    layout: &mut RibbonPanelLayout,
) {
    let cap_w = place_group_caption(ui, panel, width, true, false);
    crate::widget_abi::dummy(ui, [0., ui.text_line_height()]);
    additional::trigger(ui, tab, panel, anchor, false, layout);
    retain_caption_width(ui, origin, width, cap_w);
}

fn draw_titled_footer(
    ctx: &PanelDrawContext<'_>,
    (tab, panel): (RibbonTab, RibbonPanel),
    (origin, anchor, width): ([f32; 2], [f32; 2], f32),
    expandable: bool,
    layout: &mut RibbonPanelLayout,
) -> bool {
    let ui = ctx.ui;
    let cap_w = place_group_caption(ui, panel, width, expandable, true);
    if ui.is_item_clicked_with_button(imgui::MouseButton::Right) {
        layout.context_title = Some(panel);
    }
    let clicked =
        ui.is_item_clicked() || (expandable && layout.title_press.released(ui, (tab, panel)));
    if expandable {
        trigger_titled_additional(ctx, (tab, panel), anchor, clicked, layout);
    }
    retain_caption_width(ui, origin, width, cap_w);
    clicked && !expandable
}

fn trigger_titled_additional(
    ctx: &PanelDrawContext<'_>,
    (tab, panel): (RibbonTab, RibbonPanel),
    anchor: [f32; 2],
    clicked: bool,
    layout: &mut RibbonPanelLayout,
) {
    let req = layout.take_additional(tab, panel);
    additional::trigger(ctx.ui, tab, panel, anchor, clicked || req, layout);
    if matches!(panel, RibbonPanel::PartModify | RibbonPanel::Create) {
        group_key_tip(ctx.ui, panel, &ctx.owners);
    }
}
