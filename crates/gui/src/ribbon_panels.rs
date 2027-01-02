// SPDX-License-Identifier: GPL-2.0-only
//! Per-owner panel measurements keep the Go ribbon's width-dependent collapse behavior.
use crate::accessible_controls::AccessibleControls;
use crate::application::ribbon_display::{RibbonDisplay, RibbonDisplayState, TemporaryPanel};
use crate::ribbon::RibbonTab;
use crate::ribbon_list_scroll::wheel_moves_sideways;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use std::collections::BTreeMap;
#[path = "ribbon_panel_additional.rs"]
pub(crate) mod additional;
#[path = "ribbon_builtin.rs"]
pub(crate) mod builtin;
#[path = "ribbon_panels_expanded.rs"]
mod expanded;
use expanded::{draw_expanded, temporary_panel};

#[path = "ribbon_panel_catalog.rs"]
mod catalog;
pub(crate) use catalog::{
    RibbonPanel, available_panels, panels_for, panels_for_placement, supports_custom_panel,
};
#[path = "ribbon_side_groups.rs"]
mod side_groups;
pub(crate) use side_groups::draw_side_groups;

#[derive(Default)]
pub(crate) struct RibbonPanelLayout {
    widths: BTreeMap<(RibbonTab, RibbonPanel), f32>,
    full_row_available: Option<f32>,
    measured_appearance: Option<crate::ribbon_command_layout::RibbonAppearance>,
    title_press: crate::popup_press::PopupPress<(RibbonTab, RibbonPanel)>,
    pub pending_layout: bool,
    pub context_title: Option<RibbonPanel>,
    pending_additional: Option<(RibbonTab, RibbonPanel)>,
    pending_model_pick: bool,
    /// The place of the panel of the command that runs, from the frame before.
    pub command_panel: Option<[[f32; 2]; 2]>,
    retained_model_face: bool,
    pub(crate) additional: additional::PanelExpansions,
}
#[path = "ribbon_panel_keyboard.rs"]
mod keyboard;
#[path = "ribbon_panel_measurements.rs"]
mod measurements;
use measurements::measure_new_panels;
/// Key-tip highlight flags passed down to ribbon panel drawers.
#[derive(Clone, Copy, Default)]
pub(crate) struct RibbonPanelTips {
    pub hole: bool,
    pub modify_group: bool,
    pub sketch_group: bool,
    pub create_group: bool,
    pub active: bool,
    pub sketch: bool,
    pub extrude: bool,
    pub tools_application: bool,
    pub tools_document: bool,
}
/// Editors and layout a ribbon panel's controls can change.
pub(crate) struct RibbonPanelOwners<'a> {
    pub home_active: bool,
    pub icons: &'a crate::icons::GuiRibbonIcons,
    pub parameters: &'a mut crate::parameters::GuiParameterEditor,
    pub preferences: &'a mut crate::application_options_ui::GuiScalePreferences,
    pub editor: &'a mut crate::theme_editor::GuiThemeEditor,
    pub workspace: &'a mut crate::application::workspace_layout::WorkspaceLayout,
    pub quick_access: &'a mut crate::application::quick_access_toolbar::QuickAccessToolbar,
    pub customization: &'a mut crate::application::ribbon_customization::RibbonCustomization,
    pub team_web: &'a mut crate::ribbon::team_web::TeamWebWindow,
    pub active_tab: RibbonTab,
    pub plane_selection_active: bool,
    pub tips: RibbonPanelTips,
}
struct PanelDrawContext<'a> {
    ui: &'a Ui,
    state: &'a GuiCommandState,
    hidden: std::collections::BTreeSet<(RibbonTab, RibbonPanel)>,
    show_panel_titles: bool,
    additional_allowed: bool,
    side_groups: bool,
    options_menu_hovered: bool,
    ribbon_bottom: f32,
    owners: RibbonPanelOwners<'a>,
    actions: &'a mut Vec<GuiShellAction>,
}
impl PanelDrawContext<'_> {
    fn content(&mut self, panel: RibbonPanel, origin: [f32; 2]) -> bool {
        let acted = crate::ribbon_panel_contents::draw_panel_content(
            self.ui,
            panel,
            origin,
            self.state,
            &mut self.owners,
            self.actions,
            self.additional_allowed,
        );
        if self.side_groups && panel == RibbonPanel::PartModify {
            self.draw_compact_side_modify(origin);
        }
        acted
    }

    fn draw_compact_side_modify(&mut self, origin: [f32; 2]) {
        let large = crate::declarative::ribbon::shell::large_in_main(self.owners.customization);
        let cfg = (self.owners.icons, large);
        crate::ribbon_panel_contents::compact_modify_commands(
            self.ui,
            origin,
            cfg,
            self.state,
            self.actions,
        );
    }
}
/// Draw one measured row; example: `draw_panels(ui, tab, state, owners, layout, actions)`.
pub(crate) fn draw_panels(
    ui: &Ui,
    tab: RibbonTab,
    state: &GuiCommandState,
    owners: RibbonPanelOwners<'_>,
    layout: &mut RibbonPanelLayout,
    display: &mut RibbonDisplayState,
    actions: &mut Vec<GuiShellAction>,
) {
    let shown = prepare_panel_layout(state, &owners, layout, display);
    let mut context = new_panel_draw_context((ui, state), owners, display, actions);
    draw_panel_mode(&mut context, tab, layout, display);
    if display.mode != RibbonDisplay::Full && display.temporary.is_none() {
        layout.additional.clear();
    }
    layout.pending_layout |= display.temporary != shown;
}
fn prepare_panel_layout(
    state: &GuiCommandState,
    owners: &RibbonPanelOwners<'_>,
    layout: &mut RibbonPanelLayout,
    display: &mut RibbonDisplayState,
) -> Option<TemporaryPanel> {
    layout.pending_layout = false;
    layout.context_title = None;
    layout.use_appearance(display.appearance);
    layout.additional.use_document(state.document);
    layout.additional.use_authoring(state.authoring);
    layout.additional.use_mode(display.mode);
    layout
        .additional
        .use_title_visibility(display.show_panel_titles);
    if display.take_docking_selection() || owners.home_active {
        layout.additional.clear();
    }
    display.temporary
}
fn new_panel_draw_context<'a>(
    (ui, state): (&'a Ui, &'a GuiCommandState),
    owners: RibbonPanelOwners<'a>,
    display: &RibbonDisplayState,
    actions: &'a mut Vec<GuiShellAction>,
) -> PanelDrawContext<'a> {
    use crate::application::ribbon_display::RibbonPlacement;
    PanelDrawContext {
        ui,
        state,
        hidden: display.hidden_panels.clone(),
        show_panel_titles: display.show_panel_titles,
        additional_allowed: !owners.home_active && display.placement == RibbonPlacement::Top,
        side_groups: false,
        options_menu_hovered: false,
        ribbon_bottom: ui.window_pos()[1] + ui.window_size()[1],
        owners,
        actions,
    }
}
fn draw_panel_mode(
    context: &mut PanelDrawContext<'_>,
    tab: RibbonTab,
    layout: &mut RibbonPanelLayout,
    display: &mut RibbonDisplayState,
) {
    if display.mode == RibbonDisplay::Full {
        full_row(context, tab, layout, display);
        layout.pending_additional = None;
    } else {
        compact_row(context, tab, display);
    }
    if display.temporary.is_some() {
        temporary_panel(context, tab, layout, display);
    } else if display.mode == RibbonDisplay::Full {
        additional::draw(context, tab, layout, display);
    }
}
fn full_row(
    context: &mut PanelDrawContext<'_>,
    tab: RibbonTab,
    layout: &mut RibbonPanelLayout,
    display: &mut RibbonDisplayState,
) {
    let ui = context.ui;
    let available = ui.content_region_avail()[0].max(1.);
    layout.use_available_width(available);
    let icons = context.owners.icons;
    let height = icons.appearance.full_row_height() * icons.layout_factor();
    // Scrolling remains available below the compact row's minimum width without moving the viewport.
    let flags = imgui::WindowFlags::HORIZONTAL_SCROLLBAR | imgui::WindowFlags::NO_SCROLLBAR;
    let region =
        crate::widget_abi::child_region(ui, "##ribbon-panels", [available, height], 0., flags);
    if region.visible {
        draw_row(context, tab, layout, display, available);
        layout.pending_layout |= wheel_moves_sideways(ui, icons.layout_factor());
    }
}
fn group_key_tip(ui: &Ui, panel: RibbonPanel, owners: &RibbonPanelOwners<'_>) {
    let tip = match panel {
        RibbonPanel::PartModify if owners.tips.modify_group => "Y",
        RibbonPanel::Sketch if owners.tips.sketch_group => "K",
        RibbonPanel::PartCreate if owners.tips.create_group => "C",
        RibbonPanel::Create if owners.tips.create_group => "D",
        _ => return,
    };
    crate::ribbon_key_tips::badge(ui, tip);
}
/// One button per group; a group's commands open in the temporary panel.
fn compact_row(
    context: &mut PanelDrawContext<'_>,
    tab: RibbonTab,
    display: &mut RibbonDisplayState,
) {
    let Some(size) = display.mode.group_button() else {
        return;
    };
    for panel in shown_panels(
        tab,
        context.state,
        &context.hidden,
        context.owners.customization,
    ) {
        draw_compact_group_button(context, panel, size, display);
    }
}
fn draw_compact_group_button(
    context: &PanelDrawContext<'_>,
    panel: RibbonPanel,
    size: [f32; 2],
    display: &mut RibbonDisplayState,
) {
    let ui = context.ui;
    let open = display.temporary == Some(TemporaryPanel::Group(panel));
    let _lit = push_open_button_color(ui, open);
    let clicked = crate::widget_abi::button(ui, panel.label(), size);
    let role = crate::GuiAccessibleRole::Button;
    crate::accessibility::record_last_item_checked(ui, role, &panel_name(panel), true, Some(open));
    group_key_tip(ui, panel, &context.owners);
    if clicked || display.take_keyboard_group(panel) {
        display.open_temporary(TemporaryPanel::Group(panel));
        display.temporary_anchor = ui.item_rect_min()[0];
    }
    ui.same_line();
}
fn push_open_button_color(ui: &Ui, open: bool) -> Option<[imgui::ColorStackToken<'_>; 2]> {
    let lit = ui.style_color(imgui::StyleColor::NavHighlight);
    open.then(|| {
        [
            ui.push_style_color(imgui::StyleColor::Button, lit),
            ui.push_style_color(imgui::StyleColor::ButtonHovered, lit),
        ]
    })
}
/// The panels a user has not hidden, in the tab's order.
fn shown_panels(
    tab: RibbonTab,
    state: &GuiCommandState,
    hidden: &std::collections::BTreeSet<(RibbonTab, RibbonPanel)>,
    customization: &crate::application::ribbon_customization::RibbonCustomization,
) -> Vec<RibbonPanel> {
    let mut panels = available_panels(tab, state, customization);
    panels.retain(|panel| !hidden.contains(&(tab, *panel)));
    panels
}
fn draw_row(
    ctx: &mut PanelDrawContext<'_>,
    tab: RibbonTab,
    layout: &mut RibbonPanelLayout,
    display: &mut RibbonDisplayState,
    available: f32,
) -> bool {
    let panels = shown_panels(tab, ctx.state, &ctx.hidden, ctx.owners.customization);
    measure_new_panels(ctx, tab, &panels, layout);
    let collapsed = max_collapsed_caption(ctx, tab, &panels);
    let (widths, expanded) = collapsed::row_widths(ctx, tab, &panels, layout, available, collapsed);
    let activated = draw_row_panels(ctx, tab, panels, (&widths, &expanded), (layout, display));
    layout.title_press.finish_frame(ctx.ui);
    activated
}
fn max_collapsed_caption(
    ctx: &PanelDrawContext<'_>,
    tab: RibbonTab,
    panels: &[RibbonPanel],
) -> f32 {
    panels
        .iter()
        .map(|p| collapsed::caption_width(ctx, tab, *p))
        .fold(0., f32::max)
}
fn draw_row_panels(
    ctx: &mut PanelDrawContext<'_>,
    tab: RibbonTab,
    panels: Vec<RibbonPanel>,
    (widths, expanded): (&[f32], &[bool]),
    (layout, display): (&mut RibbonPanelLayout, &mut RibbonDisplayState),
) -> bool {
    let (mut x, mut activated) = (0., false);
    for (index, panel) in panels.into_iter().enumerate() {
        let slot = (x, widths[index], expanded[index]);
        let (w, act) = draw_row_panel(ctx, (tab, panel, index), slot, layout, display);
        activated |= act;
        x += w + 8.;
    }
    activated
}
fn draw_row_panel(
    ctx: &mut PanelDrawContext<'_>,
    (tab, panel, index): (RibbonTab, RibbonPanel, usize),
    (x, slot_w, expanded): (f32, f32, bool),
    layout: &mut RibbonPanelLayout,
    display: &mut RibbonDisplayState,
) -> (f32, bool) {
    if index > 0 {
        collapsed::draw_divider(ctx, x - 4.);
    }
    if panel_draws_expanded(ctx, (tab, panel), (slot_w, expanded)) {
        let (width, local) = draw_expanded(ctx, (tab, panel), [x, 0.], layout, None);
        display.close_panel_with_room(panel);
        layout.record_width(tab, panel, width);
        (width, local)
    } else {
        draw_collapsed(ctx, tab, panel, ([x, 0.], slot_w), display);
        (slot_w, false)
    }
}
fn panel_draws_expanded(
    ctx: &PanelDrawContext<'_>,
    (tab, panel): (RibbonTab, RibbonPanel),
    (slot_w, expanded): (f32, bool),
) -> bool {
    let compact = ctx.owners.icons.appearance
        == crate::ribbon_command_layout::RibbonAppearance::Compact
        && panel == RibbonPanel::PartSimplification;
    let user_fit = collapsed::user_commands_fit(ctx, tab, panel, slot_w);
    // Keep Finish directly available when other groups collapse (#3956).
    (expanded || panel.stays_expanded() || user_fit) && !compact
}
/// A panel without room shows its commands in the same window as a minimized ribbon.
fn draw_collapsed(
    context: &mut PanelDrawContext<'_>,
    tab: RibbonTab,
    panel: RibbonPanel,
    (origin, width): ([f32; 2], f32),
    display: &mut RibbonDisplayState,
) {
    let ui = context.ui;
    let identity = format!("##panel-{tab:?}-{panel:?}");
    crate::widget_abi::cursor_position(ui, origin);
    let shown = TemporaryPanel::Group(panel);
    let open = display.temporary == Some(shown);
    if collapsed_button(context, tab, panel, &identity, width, open) {
        display.open_temporary(shown);
        display.temporary_anchor = ui.item_rect_min()[0];
    }
    if ui.is_item_hovered() {
        ui.tip_text(format!("Show {} commands", panel.label()));
    }
}

use crate::declarative::ribbon::panel_caption::panel_name;

#[path = "ribbon_collapsed.rs"]
mod collapsed;
use collapsed::collapsed_button;

#[cfg(test)]
#[path = "ribbon_panels/appearance_tests.rs"]
mod appearance_tests;
