// SPDX-License-Identifier: GPL-2.0-only
//! The side and floating ribbon group column.
use super::*;
use crate::application::ribbon_display::{RibbonPlacement, SideAnchor};

/// A side or floating ribbon's groups: one stacked button each, opening beside the ribbon.
/// Example: `draw_side_groups(ui, tab, state, owners, layout, display, panel_x, actions)`.
// Each is a distinct owner of what a side ribbon draws or changes.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_side_groups(
    ui: &Ui,
    tab: RibbonTab,
    state: &GuiCommandState,
    owners: RibbonPanelOwners<'_>,
    layout: &mut RibbonPanelLayout,
    display: &mut RibbonDisplayState,
    panel_x: (f32, bool),
    actions: &mut Vec<GuiShellAction>,
) {
    let shown = display.temporary;
    prepare_side_layout(layout, state, display, owners.home_active);
    let mut ctx = side_draw_context(ui, state, owners, display, actions);
    draw_visible_side_groups(&mut ctx, tab, layout, display, panel_x);
    finish_side_groups(&mut ctx, tab, layout, display, shown);
}

fn draw_visible_side_groups(
    ctx: &mut PanelDrawContext<'_>,
    tab: RibbonTab,
    layout: &mut RibbonPanelLayout,
    display: &mut RibbonDisplayState,
    panel_x: (f32, bool),
) {
    let panels = panels_for_placement(tab, ctx.state, ctx.owners.customization, display.placement);
    for panel in panels {
        if !display.hidden_panels.contains(&(tab, panel)) {
            draw_side_group(ctx, tab, layout, display, panel_x, panel);
        }
    }
}

fn prepare_side_layout(
    layout: &mut RibbonPanelLayout,
    state: &GuiCommandState,
    display: &mut RibbonDisplayState,
    home_active: bool,
) {
    layout.pending_layout = false;
    layout.use_appearance(display.appearance);
    layout.additional.use_document(state.document);
    layout.additional.use_authoring(state.authoring);
    layout.additional.use_mode(display.mode);
    layout
        .additional
        .use_title_visibility(display.show_panel_titles);
    if display.take_docking_selection() || home_active {
        layout.additional.clear();
    }
}

fn side_draw_context<'a>(
    ui: &'a Ui,
    state: &'a GuiCommandState,
    owners: RibbonPanelOwners<'a>,
    display: &RibbonDisplayState,
    actions: &'a mut Vec<GuiShellAction>,
) -> PanelDrawContext<'a> {
    PanelDrawContext {
        ui,
        state,
        hidden: display.hidden_panels.clone(),
        show_panel_titles: display.show_panel_titles,
        additional_allowed: !owners.home_active,
        side_groups: true,
        options_menu_hovered: false,
        ribbon_bottom: ui.window_pos()[1] + ui.window_size()[1],
        owners,
        actions,
    }
}

fn finish_side_groups(
    context: &mut PanelDrawContext<'_>,
    tab: RibbonTab,
    layout: &mut RibbonPanelLayout,
    display: &mut RibbonDisplayState,
    shown: Option<TemporaryPanel>,
) {
    let temporary_open = display.temporary.is_some();
    temporary_panel(context, tab, layout, display);
    if !temporary_open && layout.additional.has_open() {
        context.ribbon_bottom = layout.additional.last_ribbon_bottom();
        additional::draw(context, tab, layout, display);
    }
    // The button of the open panel is lit only in the next frame.
    layout.pending_layout |= display.temporary != shown;
}

fn draw_side_group(
    context: &mut PanelDrawContext<'_>,
    tab: RibbonTab,
    layout: &mut RibbonPanelLayout,
    display: &mut RibbonDisplayState,
    panel_x: (f32, bool),
    panel: RibbonPanel,
) {
    let ui = context.ui;
    if panel == RibbonPanel::Exit {
        draw_expanded(context, (tab, panel), ui.cursor_pos(), layout, None);
        return;
    }
    if is_inline_floating_sketch(display.placement, tab, panel) {
        context.content(panel, ui.cursor_pos());
    } else if side_group_pressed(context, display, panel) || display.take_keyboard_group(panel) {
        open_side_group(ui, display, panel, panel_x);
    }
}

fn is_inline_floating_sketch(
    placement: RibbonPlacement,
    tab: RibbonTab,
    panel: RibbonPanel,
) -> bool {
    placement == RibbonPlacement::Floating
        && panel == RibbonPanel::Sketch
        && tab == RibbonTab::Model
}

fn open_side_group(
    ui: &Ui,
    display: &mut RibbonDisplayState,
    panel: RibbonPanel,
    (x, ends_at_x): (f32, bool),
) {
    display.open_temporary(TemporaryPanel::Group(panel));
    display.side_anchor = Some(SideAnchor {
        x,
        y: ui.item_rect_min()[1],
        ends_at_x,
    });
}

fn side_group_pressed(
    context: &PanelDrawContext<'_>,
    display: &RibbonDisplayState,
    panel: RibbonPanel,
) -> bool {
    let ui = context.ui;
    let open = display.temporary == Some(TemporaryPanel::Group(panel));
    let lit = ui.style_color(imgui::StyleColor::NavHighlight);
    let _lit = open.then(|| ui.push_style_color(imgui::StyleColor::Button, lit));
    let _hovered = open.then(|| ui.push_style_color(imgui::StyleColor::ButtonHovered, lit));
    let _disabled = ui.begin_disabled(group_is_unavailable(panel));
    let clicked = crate::widget_abi::button(ui, panel.label(), side_group_size(ui, display));
    let role = crate::GuiAccessibleRole::Button;
    crate::accessibility::record_last_item_checked(ui, role, &panel_name(panel), true, Some(open));
    group_key_tip(ui, panel, &context.owners);
    clicked
}

fn side_group_size(ui: &Ui, display: &RibbonDisplayState) -> [f32; 2] {
    if display.placement == RibbonPlacement::Floating {
        [ui.content_region_avail()[0].max(112.), 42.]
    } else {
        [112., 48.]
    }
}

fn group_is_unavailable(panel: RibbonPanel) -> bool {
    use RibbonPanel::*;
    matches!(
        panel,
        PartShapeGenerator
            | PartFreeform
            | PartPlastic
            | PartHarness
            | PartFactory
            | PartConvert
            | PartGeometricAnnotation
            | PartGeneralAnnotation
            | PartAnnotationManage
            | PartToleranceAnalysis
    )
}
