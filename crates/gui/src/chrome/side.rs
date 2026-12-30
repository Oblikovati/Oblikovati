// SPDX-License-Identifier: GPL-2.0-only
use super::{RibbonDrawOwners, tab_click::request_context_menu_when_clicked};
use crate::accessible_controls::AccessibleControls;
use crate::application::ribbon_display::{RibbonDisplayState, RibbonPlacement};
use crate::ribbon::{DocumentRibbon, RibbonFrame};
use crate::{GuiFrameRequest, GuiShellAction};
use imgui::{Condition, Ui};

/// The workspace narrows by a docked ribbon; a floating one lies over it.
pub(super) fn reserve_ribbon_margins(owners: &mut RibbonDrawOwners<'_>, _width: f32) {
    let (left, right) = match owners.ribbon.display.placement {
        RibbonPlacement::Left => (SIDE_RIBBON_WIDTH, 0.),
        RibbonPlacement::Right => (0., SIDE_RIBBON_WIDTH),
        RibbonPlacement::Top | RibbonPlacement::Floating => (0., 0.),
    };
    owners.workspace.reserve_for_ribbon(left, right);
}
const SIDE_RIBBON_WIDTH: f32 = 212.;
const MINIMUM_SIDE_TABS_WIDTH: f32 = 84.;
const SIDE_TABS_PADDING: f32 = 16.;
const FLOATING_RIBBON_POSITION: [f32; 2] = [420., 240.];
// Fit five annotation rows while the longer model list still scrolls.
const FLOATING_RIBBON_SIZE: [f32; 2] = [250., 302.];
type SideGeometry = (&'static str, [f32; 2], [f32; 2], (f32, bool));

fn side_ribbon_geometry(
    placement: RibbonPlacement,
    [w, h, band]: [f32; 3],
) -> Option<SideGeometry> {
    let size = [SIDE_RIBBON_WIDTH, h - band];
    let rx = w - SIDE_RIBBON_WIDTH;
    let fx = FLOATING_RIBBON_POSITION[0] + FLOATING_RIBBON_SIZE[0] + 2.;
    let col = "##ribbon-column";
    Some(match placement {
        RibbonPlacement::Top => return None,
        RibbonPlacement::Left => (col, [0., band], size, (SIDE_RIBBON_WIDTH + 2., false)),
        RibbonPlacement::Right => (col, [rx, band], size, (rx - 2., true)),
        RibbonPlacement::Floating => (
            "Ribbon",
            FLOATING_RIBBON_POSITION,
            FLOATING_RIBBON_SIZE,
            (fx, false),
        ),
    })
}

/// The ribbon's tabs and group buttons as a column at a side, or in a floating panel.
pub(super) fn side_ribbon(
    ui: &Ui,
    request: &GuiFrameRequest,
    owners: &mut RibbonDrawOwners<'_>,
    frame: &RibbonFrame,
    area: [f32; 3],
    actions: &mut Vec<GuiShellAction>,
) {
    let placement = owners.ribbon.display.placement;
    let Some((title, pos, size, panel_x)) = side_ribbon_geometry(placement, area) else {
        return;
    };
    owners.ribbon.forget_tab_row();
    crate::widget_abi::window_geometry(ui, pos, size, Condition::Always);
    let floating = placement == RibbonPlacement::Floating;
    let Some(_col) = begin_side_column(ui, title, floating) else {
        return;
    };
    draw_side_column_body(ui, request, owners, frame, (floating, panel_x), actions);
}

fn begin_side_column<'ui>(
    ui: &'ui Ui,
    title: &str,
    floating: bool,
) -> Option<imgui::WindowToken<'ui>> {
    ui.window(title)
        .flags(imgui::WindowFlags::NO_DOCKING | imgui::WindowFlags::NO_SCROLLBAR)
        .title_bar(floating)
        .movable(false)
        .resizable(false)
        .collapsible(false)
        .begin()
}

fn draw_side_column_body(
    ui: &Ui,
    request: &GuiFrameRequest,
    owners: &mut RibbonDrawOwners<'_>,
    frame: &RibbonFrame,
    (floating, panel_x): (bool, (f32, bool)),
    actions: &mut Vec<GuiShellAction>,
) {
    crate::accessibility::record_current_window(ui, crate::GuiAccessibleRole::Toolbar, "Ribbon");
    handle_side_context_menu(ui, floating, owners.ribbon);
    let selector_was_open = draw_side_selector(ui, request, owners.ribbon);
    let tabs_width = side_tabs_width(ui, frame);
    side_tabs(ui, owners.ribbon, frame, selector_was_open, tabs_width);
    ui.same_line_with_pos(tabs_width);
    side_groups(ui, request, owners, panel_x, actions);
}

fn handle_side_context_menu(ui: &Ui, floating: bool, ribbon: &mut DocumentRibbon) {
    if floating {
        ribbon.display.floating_title_menu(ui);
    }
    let title_bottom = ui.window_pos()[1] + ui.frame_height();
    if !floating || ui.io().mouse_pos[1] >= title_bottom {
        request_context_menu_when_clicked(ui, ribbon);
    }
}

fn draw_side_selector(ui: &Ui, request: &GuiFrameRequest, ribbon: &mut DocumentRibbon) -> bool {
    let cursor = ui.cursor_pos();
    let was_open = ribbon.display.selector_open;
    let panels = crate::ribbon_panels::panels_for_placement(
        ribbon.active,
        &request.commands,
        &ribbon.customization,
        ribbon.display.placement,
    );
    ribbon
        .display
        .side_panel_selector(ui, ribbon.active, &request.commands, &panels);
    crate::widget_abi::cursor_position(ui, cursor);
    was_open
}
fn side_tabs_width(ui: &Ui, frame: &RibbonFrame) -> f32 {
    frame
        .tabs
        .iter()
        .map(|tab| ui.calc_text_size(tab.label())[0] + SIDE_TABS_PADDING)
        .fold(MINIMUM_SIDE_TABS_WIDTH, f32::max)
}
fn side_tabs(
    ui: &Ui,
    ribbon: &mut DocumentRibbon,
    frame: &RibbonFrame,
    selector_was_open: bool,
    width: f32,
) {
    ui.group(|| {
        let mut hovered = false;
        for &tab in &frame.tabs {
            hovered |= draw_side_tab(ui, ribbon, tab, selector_was_open, width);
        }
        if hovered {
            ribbon.scroll_tabs(&frame.tabs, ui.io().mouse_wheel);
        }
    });
}
fn draw_side_tab(
    ui: &Ui,
    ribbon: &mut DocumentRibbon,
    tab: crate::ribbon::RibbonTab,
    selector_was_open: bool,
    width: f32,
) -> bool {
    let chosen = side_tab_row(ui, tab.label(), ribbon.active == tab, width);
    let clicked = chosen
        || ribbon.display.context_tab_press(ui)
        || RibbonDisplayState::selector_pointer_press_when(ui, selector_was_open);
    draw_side_tab_tip(ui, ribbon, tab);
    let hovered = ui.is_item_hovered();
    if clicked {
        ribbon.select_tab(tab);
    }
    hovered
}
fn side_tab_row(ui: &Ui, label: &str, selected: bool, width: f32) -> bool {
    let size = [width - SIDE_TABS_PADDING, 0.];
    ui.choice_row_config(label)
        .selected(selected)
        .size(size)
        .tab_role()
        .build()
}
fn draw_side_tab_tip(ui: &Ui, ribbon: &DocumentRibbon, tab: crate::ribbon::RibbonTab) {
    let tip = crate::ribbon_key_tips::tab_tip(tab).to_string();
    if ribbon.tips.tabs() && ribbon.tips.matching(&tip) {
        crate::ribbon_key_tips::badge(ui, &tip);
    }
}
fn side_groups(
    ui: &Ui,
    request: &GuiFrameRequest,
    owners: &mut RibbonDrawOwners<'_>,
    panel_x: (f32, bool),
    actions: &mut Vec<GuiShellAction>,
) {
    let mut icons = owners.icons.clone();
    icons.appearance = owners.ribbon.display.appearance;
    let _tab = ui.push_id(owners.ribbon.active.label());
    let floating = owners.ribbon.display.placement == RibbonPlacement::Floating;
    let size = [0., if floating { 0. } else { -32. }];
    let flags = imgui::WindowFlags::empty();
    let region = crate::widget_abi::child_region(ui, "##ribbon-groups", size, 0., flags);
    if region.visible {
        draw_side_groups_body(ui, request, owners, &icons, panel_x, actions);
    }
}
fn draw_side_groups_body(
    ui: &Ui,
    request: &GuiFrameRequest,
    owners: &mut RibbonDrawOwners<'_>,
    icons: &crate::icons::GuiRibbonIcons,
    panel_x: (f32, bool),
    actions: &mut Vec<GuiShellAction>,
) {
    let tip = owners.ribbon.tips.model_commands() && owners.ribbon.tips.matching("C");
    let cmds = &request.commands;
    with_ribbon_panel_owners(owners, icons, tip, |active, po, panels, display| {
        crate::ribbon_panels::draw_side_groups(
            ui, active, cmds, po, panels, display, panel_x, actions,
        );
    });
}

type PanelDrawCallback<'a> = dyn FnOnce(
        crate::ribbon::RibbonTab,
        crate::ribbon_panels::RibbonPanelOwners<'_>,
        &mut crate::ribbon_panels::RibbonPanelLayout,
        &mut RibbonDisplayState,
    ) + 'a;

pub(super) fn with_ribbon_panel_owners(
    o: &mut RibbonDrawOwners<'_>,
    icons: &crate::icons::GuiRibbonIcons,
    create_tip: bool,
    draw: impl FnOnce(
        crate::ribbon::RibbonTab,
        crate::ribbon_panels::RibbonPanelOwners<'_>,
        &mut crate::ribbon_panels::RibbonPanelLayout,
        &mut RibbonDisplayState,
    ),
) {
    run_with_panel_owners(o, icons, create_tip, Box::new(draw));
}

fn run_with_panel_owners(
    o: &mut RibbonDrawOwners<'_>,
    icons: &crate::icons::GuiRibbonIcons,
    create_tip: bool,
    draw: Box<PanelDrawCallback<'_>>,
) {
    let (flags, editors, qa, rb) = split_draw_owners(o);
    let active = rb.active;
    let tips = build_panel_tips(&rb.tips, create_tip);
    let s = (flags.0, icons, active, flags.1, tips);
    let r = (qa, &mut rb.customization, &mut rb.team_web);
    draw(
        active,
        build_panel_owners(s, editors, r),
        &mut rb.panels,
        &mut rb.display,
    );
}

type SplitDrawOwners<'a> = (
    (bool, bool),
    OwnerEditors<'a>,
    &'a mut crate::application::quick_access_toolbar::QuickAccessToolbar,
    &'a mut DocumentRibbon,
);

fn split_draw_owners<'a>(o: &'a mut RibbonDrawOwners<'_>) -> SplitDrawOwners<'a> {
    (
        (o.home_active, o.plane_selection_active),
        (o.parameters, o.preferences, o.theme_editor, o.workspace),
        o.quick_access,
        o.ribbon,
    )
}

type OwnerScalars<'a> = (
    bool,
    &'a crate::icons::GuiRibbonIcons,
    crate::ribbon::RibbonTab,
    bool,
    crate::ribbon_panels::RibbonPanelTips,
);
type OwnerEditors<'a> = (
    &'a mut crate::parameters::GuiParameterEditor,
    &'a mut crate::application_options_ui::GuiScalePreferences,
    &'a mut crate::theme_editor::GuiThemeEditor,
    &'a mut crate::application::workspace_layout::WorkspaceLayout,
);
type OwnerRibbon<'a> = (
    &'a mut crate::application::quick_access_toolbar::QuickAccessToolbar,
    &'a mut crate::application::ribbon_customization::RibbonCustomization,
    &'a mut crate::ribbon::team_web::TeamWebWindow,
);

fn build_panel_owners<'a>(
    (home_active, icons, active_tab, plane_selection_active, tips): OwnerScalars<'a>,
    (parameters, preferences, editor, workspace): OwnerEditors<'a>,
    (quick_access, customization, team_web): OwnerRibbon<'a>,
) -> crate::ribbon_panels::RibbonPanelOwners<'a> {
    crate::ribbon_panels::RibbonPanelOwners {
        home_active,
        icons,
        parameters,
        preferences,
        editor,
        workspace,
        quick_access,
        customization,
        team_web,
        active_tab,
        plane_selection_active,
        tips,
    }
}

fn build_panel_tips(
    tips: &crate::ribbon_key_tips::RibbonKeyTips,
    create_group: bool,
) -> crate::ribbon_panels::RibbonPanelTips {
    let tip = |code| tips.model_commands() && tips.matching(code);
    crate::ribbon_panels::RibbonPanelTips {
        hole: tip("HO"),
        modify_group: tip("Y"),
        sketch_group: tip("K"),
        create_group,
        active: tips.active(),
        sketch: tip("SK"),
        extrude: tip("EX"),
        tools_application: tips.tools_face_tip("OA"),
        tools_document: tips.tools_face_tip("OD"),
    }
}
