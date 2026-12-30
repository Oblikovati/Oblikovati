// SPDX-License-Identifier: GPL-2.0-only
use crate::accessible_controls::AccessibleControls;
use crate::application::ribbon_display::{RibbonDisplay, RibbonPlacement, TemporaryPanel};
use crate::ribbon::{DocumentRibbon, RibbonFrame};
use crate::{GuiCommandState, GuiFrameRequest, GuiShellAction};
use imgui::{Condition, Ui, WindowFlags};
/// Vertical space reserved for application controls and the native frame.
pub(crate) const APPLICATION_BAR_HEIGHT: f32 = 32.;
/// Right side reserved for the platform window controls (#4063).
pub(crate) const APPLICATION_BAR_TRAILING_RESERVED: f32 = 150.;
/// Reserve enough space for the chosen quick-access icon scale.
pub(crate) fn application_bar_height(icons: &crate::icons::GuiRibbonIcons) -> f32 {
    APPLICATION_BAR_HEIGHT.max(icons.cell([24., 24.])[1] + 8.)
}
#[path = "chrome/band_rows.rs"]
mod band_rows;
#[path = "chrome/document_title.rs"]
mod document_title;
#[path = "chrome/key_tips_apply.rs"]
mod key_tips_apply;
#[path = "chrome/model_click.rs"]
mod model_click;
#[path = "chrome/side.rs"]
mod side;
#[path = "chrome/tab_click.rs"]
mod tab_click;
#[path = "chrome/tab_overflow.rs"]
mod tab_overflow;
use band_rows::ribbon_contents;
use key_tips_apply::apply_key_tip;
use model_click::process_ribbon_key_tips;
use side::{reserve_ribbon_margins, side_ribbon};
use tab_overflow::tab_row_height;
pub(crate) struct RibbonDrawOwners<'a> {
    pub home_active: bool,
    pub icons: &'a crate::icons::GuiRibbonIcons,
    pub ribbon: &'a mut DocumentRibbon,
    pub parameters: &'a mut crate::parameters::GuiParameterEditor,
    pub files: &'a mut crate::files::GuiDocumentFiles,
    pub theme_editor: &'a mut crate::theme_editor::GuiThemeEditor,
    pub preferences: &'a mut crate::application_options_ui::GuiScalePreferences,
    pub workspace: &'a mut crate::application::workspace_layout::WorkspaceLayout,
    pub quick_access: &'a mut crate::application::quick_access_toolbar::QuickAccessToolbar,
    pub command_search: &'a mut crate::declarative::CatalogCommandSearch,
    pub catalog: &'a oblikovati_command_core::CommandCatalog,
    pub router: Option<&'a oblikovati_command_core::KeyboardRouter>,
    pub declarative_events: &'a mut Vec<crate::DeclarativeGuiEvent>,
    pub plane_selection_active: bool,
}
pub(crate) fn ribbon_band(
    ui: &Ui,
    request: &GuiFrameRequest,
    mut owners: RibbonDrawOwners<'_>,
    actions: &mut Vec<GuiShellAction>,
) -> f32 {
    owners.ribbon.display.appearance = owners.ribbon.customization.appearance();
    let home_doc = request.commands.document.filter(|_| owners.home_active);
    let home_cmds = home_doc.map(|_| home_ribbon_commands(&request.commands));
    let cmds = home_cmds.as_ref().unwrap_or(&request.commands);
    let mut frame = owners.ribbon.prepare_workspace(cmds, home_doc);
    let h = compute_band_height(ui, &owners);
    let open = run_key_tips(ui, request, cmds, &mut owners, (&mut frame, h), actions);
    finish_ribbon_band(ui, (request, cmds), &mut owners, (&frame, h, open), actions)
}

fn finish_ribbon_band(
    ui: &Ui,
    (req, cmds): (&GuiFrameRequest, &GuiCommandState),
    owners: &mut RibbonDrawOwners<'_>,
    (frame, h, open): (&RibbonFrame, f32, bool),
    actions: &mut Vec<GuiShellAction>,
) -> f32 {
    let [w, total_h] = logical_extent(req);
    draw_band_window(ui, req, cmds, owners, frame, (w, h, open), actions);
    side_ribbon(ui, req, owners, frame, [w, total_h, h], actions);
    reserve_ribbon_margins(owners, w);
    finish_below_ribbon(ui, req, owners, (w, h), actions)
}

fn home_ribbon_commands(commands: &GuiCommandState) -> GuiCommandState {
    GuiCommandState {
        ui_scale: commands.ui_scale,
        transaction_open: commands.transaction_open,
        ..Default::default()
    }
}

fn logical_extent(request: &GuiFrameRequest) -> [f32; 2] {
    let scale = request.layout_scale();
    [
        request.extent[0] as f32 / scale[0],
        request.extent[1] as f32 / scale[1],
    ]
}

fn compute_band_height(ui: &Ui, owners: &RibbonDrawOwners<'_>) -> f32 {
    let display = &owners.ribbon.display;
    // A moved ribbon leaves only the menu, quick access and status in the top band.
    let bar_h = application_bar_height(owners.icons);
    let tabs_h = tab_row_height(ui);
    let mode = if display.placement == RibbonPlacement::Top {
        display.mode
    } else {
        RibbonDisplay::Tabs
    };
    if mode == RibbonDisplay::Full {
        bar_h + 1. + tabs_h + display.appearance.full_row_height() * owners.icons.layout_factor()
    } else {
        bar_h - APPLICATION_BAR_HEIGHT + tabs_h - 24. + mode.band_height()
    }
}

fn run_key_tips(
    ui: &Ui,
    request: &GuiFrameRequest,
    commands: &GuiCommandState,
    owners: &mut RibbonDrawOwners<'_>,
    (frame, height): (&mut RibbonFrame, f32),
    actions: &mut Vec<GuiShellAction>,
) -> bool {
    owners.ribbon.display.temporary_escape_consumed = false;
    let (blocked, grouped) = key_tip_flags(ui, &owners.ribbon.display);
    owners
        .ribbon
        .tips
        .set_tools_face_mode(tools_face_mode(owners, request));
    let action = process_ribbon_key_tips(ui, request, owners, frame, blocked, grouped, height);
    apply_key_tip(action, owners, commands, frame, actions)
}

fn key_tip_flags(
    ui: &Ui,
    d: &crate::application::ribbon_display::RibbonDisplayState,
) -> (bool, bool) {
    let blocked = ui.io().want_text_input
        || ui.io().key_ctrl
        || ui.io().key_super
        || crate::widget_abi::any_popup_open(ui);
    let grouped = d.placement != RibbonPlacement::Top
        || matches!(
            d.mode,
            RibbonDisplay::PanelButtons | RibbonDisplay::PanelTitles
        );
    (blocked, grouped)
}

fn tools_face_mode(owners: &RibbonDrawOwners<'_>, request: &GuiFrameRequest) -> bool {
    let r = &owners.ribbon;
    let tool_opts = (
        crate::ribbon::RibbonTab::Tools,
        crate::ribbon_panels::RibbonPanel::ToolOptions,
    );
    r.active == crate::ribbon::RibbonTab::Tools
        && r.display.mode == RibbonDisplay::Full
        && r.display.placement == RibbonPlacement::Top
        && !owners.home_active
        && !r.display.hidden_panels.contains(&tool_opts)
        && request.commands.selected_face_count == 1
}

fn draw_band_window(
    ui: &Ui,
    request: &GuiFrameRequest,
    commands: &GuiCommandState,
    owners: &mut RibbonDrawOwners<'_>,
    frame: &RibbonFrame,
    (width, height, open_menu): (f32, f32, bool),
    actions: &mut Vec<GuiShellAction>,
) {
    owners.quick_access.command_took_right_click = false;
    let Some(_band) = begin_ribbon_band(ui, width, height) else {
        return;
    };
    let name = band_name(owners.ribbon.display.placement);
    crate::accessibility::record_current_window(ui, crate::GuiAccessibleRole::Toolbar, name);
    ribbon_contents(ui, request, commands, owners, (frame, open_menu), actions);
    finish_band_menus(ui, commands, owners);
}

fn finish_band_menus(ui: &Ui, commands: &GuiCommandState, owners: &mut RibbonDrawOwners<'_>) {
    if !owners.quick_access.command_took_right_click {
        tab_click::request_context_menu_when_clicked(ui, owners.ribbon);
    }
    let ribbon = &mut *owners.ribbon;
    let (tab, place) = (ribbon.active, ribbon.display.placement);
    let custom = crate::ribbon_panels::supports_custom_panel(tab, commands);
    let panels =
        crate::ribbon_panels::panels_for_placement(tab, commands, &ribbon.customization, place);
    let toolbar = (commands, &mut *owners.quick_access);
    ribbon
        .display
        .context_menu(ui, tab, &panels, custom, &mut ribbon.customization, toolbar);
    ribbon.apply_context_actions(tab);
    ribbon.reset_confirmation(ui, commands);
}

fn finish_below_ribbon(
    ui: &Ui,
    request: &GuiFrameRequest,
    owners: &mut RibbonDrawOwners<'_>,
    (width, height): (f32, f32),
    actions: &mut Vec<GuiShellAction>,
) -> f32 {
    if !owners.quick_access.below_ribbon {
        return height;
    }
    owners.quick_access.band_below(
        ui,
        ([0., height], width),
        (owners.icons, owners.catalog),
        &request.commands,
        actions,
        &owners.ribbon.tips,
    );
    height + owners.quick_access.below_height(owners.icons)
}

/// The band at the top keeps the File button when the ribbon is at a side (#4404).
fn band_name(placement: RibbonPlacement) -> &'static str {
    if placement == RibbonPlacement::Top {
        "Ribbon"
    } else {
        "Application bar"
    }
}

fn begin_ribbon_band(ui: &Ui, width: f32, height: f32) -> Option<imgui::WindowToken<'_>> {
    // #3798: chrome owns a fixed band; wheel input must never move its commands.
    crate::widget_abi::window_geometry(ui, [0., 0.], [width, height], Condition::Always);
    // Keep focused ribbon commands below the window controls in the shared bar (#4063).
    ui.window("##application-ribbon")
        .flags(imgui::WindowFlags::NO_NAV_FOCUS)
        .bring_to_front_on_focus(false)
        .title_bar(false)
        .movable(false)
        .resizable(false)
        .collapsible(false)
        .scroll_bar(false)
        .scrollable(false)
        .begin()
}

pub(crate) fn command_button(
    ui: &Ui,
    label: &str,
    action: GuiShellAction,
    state: &GuiCommandState,
    size: [f32; 2],
    actions: &mut Vec<GuiShellAction>,
) {
    command_control(ui, label, action, state, actions, || {
        crate::widget_abi::button(ui, label, size)
    });
}

pub(crate) fn command_control(
    ui: &Ui,
    label: &str,
    action: GuiShellAction,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
    draw: impl FnOnce() -> bool,
) {
    let enabled = action.enabled(state);
    let disabled = ui.begin_disabled(!enabled);
    let clicked = draw();
    crate::accessibility::record_last_item(ui, crate::GuiAccessibleRole::Button, label, enabled);
    drop(disabled);
    finish_command_control(ui, label, action, state, clicked, actions);
}

pub(crate) fn command_toggle_control(
    ui: &Ui,
    label: &str,
    action: GuiShellAction,
    (state, checked): (&GuiCommandState, bool),
    actions: &mut Vec<GuiShellAction>,
    draw: impl FnOnce() -> bool,
) {
    let enabled = action.enabled(state);
    let disabled = ui.begin_disabled(!enabled);
    let clicked = draw();
    let role = crate::GuiAccessibleRole::Button;
    crate::accessibility::record_last_item_checked(ui, role, label, enabled, Some(checked));
    drop(disabled);
    finish_command_control(ui, label, action, state, clicked, actions);
}

fn finish_command_control(
    ui: &Ui,
    label: &str,
    action: GuiShellAction,
    state: &GuiCommandState,
    clicked: bool,
    actions: &mut Vec<GuiShellAction>,
) {
    crate::declarative::disabled_reason::explain(ui, &action, state);
    if ui.is_item_hovered()
        && let Some(next) = action.next_label(state)
    {
        ui.tip_text(format!("{label} {next}"));
    }
    if clicked && action.dispatchable(state) {
        actions.push(action);
    }
}
