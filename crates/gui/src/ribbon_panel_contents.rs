// SPDX-License-Identifier: GPL-2.0-only
//! Panel contents have one command path in the ribbon and its flyouts (#3849).
use crate::declarative::ribbon::free_move_button;
use crate::ribbon_panels::{RibbonPanel, RibbonPanelOwners};
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use muted::muted_icon_commands;
#[path = "ribbon_panel_contents/appearance_other.rs"]
mod appearance_other;
pub(crate) use appearance_other::{PanelEnv, cell_command_button};
#[path = "ribbon_panel_contents/appearance_sketch.rs"]
mod appearance_sketch;
#[path = "ribbon_panel_contents/appearance_tools.rs"]
mod appearance_tools;
pub(super) use appearance_tools::highlight_new;
#[path = "ribbon_panel_contents/appearance_view.rs"]
mod appearance_view;
#[path = "ribbon_panel_contents/factory_scope.rs"]
mod factory_scope;
#[path = "ribbon_panel_contents/muted.rs"]
mod muted;
pub(crate) use muted::{
    FLOATING_NOTES_HEIGHT, FLOATING_NOTES_WIDTH, compact_modify_commands, compact_modify_width,
    floating_notes, muted_command_position,
};
#[path = "ribbon_panel_contents/part_dispatch.rs"]
mod part_dispatch;
#[path = "ribbon_panel_contents_repair.rs"]
mod repair_panels;
#[path = "ribbon_panel_contents/sketch.rs"]
mod sketch;
#[path = "ribbon_panel_contents/sketch3d.rs"]
mod sketch3d;
#[path = "ribbon_panel_contents/view_visibility.rs"]
pub(crate) mod view_visibility;

/// Commands a document kind will offer: shown muted with the reason, never as a working button.
pub(super) const NOT_PORTED: &str = "This command is not available in this build.";

pub(super) struct PanelDraw<'a, 'b> {
    pub(super) ui: &'a Ui,
    pub(super) origin: [f32; 2],
    pub(super) state: &'a GuiCommandState,
    pub(super) owners: &'a mut RibbonPanelOwners<'b>,
    pub(super) actions: &'a mut Vec<GuiShellAction>,
}

pub(crate) fn draw_panel_content(
    ui: &Ui,
    panel: RibbonPanel,
    origin: [f32; 2],
    state: &GuiCommandState,
    owners: &mut RibbonPanelOwners<'_>,
    actions: &mut Vec<GuiShellAction>,
    additional_allowed: bool,
) -> bool {
    crate::widget_abi::cursor_position(ui, origin);
    if appearance_other::draw(ui, panel, origin, state, owners, actions) {
        return false;
    }
    let mut draw = PanelDraw::new(ui, origin, state, owners, actions);
    dispatch_panel(&mut draw, panel, additional_allowed)
}

impl<'a, 'b> PanelDraw<'a, 'b> {
    fn new(
        ui: &'a Ui,
        origin: [f32; 2],
        state: &'a GuiCommandState,
        owners: &'a mut RibbonPanelOwners<'b>,
        actions: &'a mut Vec<GuiShellAction>,
    ) -> Self {
        Self {
            ui,
            origin,
            state,
            owners,
            actions,
        }
    }
}

fn dispatch_panel(d: &mut PanelDraw<'_, '_>, panel: RibbonPanel, additional_allowed: bool) -> bool {
    if let Some(handled) = draw_returning_panel(d, panel) {
        return handled;
    }
    if !draw_sketch_panels(d, panel)
        && !draw_tools_and_view(d, panel, additional_allowed)
        && !part_dispatch::draw_part_and_surface(d, panel)
    {
        single_command(d, panel);
    }
    false
}

fn draw_returning_panel(d: &mut PanelDraw<'_, '_>, panel: RibbonPanel) -> Option<bool> {
    Some(match panel {
        RibbonPanel::Parameters => draw_parameters_panel(d),
        RibbonPanel::ToolOptions => {
            appearance_tools::options(d.ui, d.origin, d.state, d.owners, d.actions)
        }
        RibbonPanel::ToolTeamWeb => d.owners.team_web.ribbon_button(d.ui, d.owners.icons),
        RibbonPanel::Appearance => draw_appearance_panel(d),
        _ => return None,
    })
}

fn draw_parameters_panel(d: &mut PanelDraw<'_, '_>) -> bool {
    let clicked = d.owners.parameters.toolbar(d.ui, d.state, d.owners.icons);
    if clicked {
        d.owners.workspace.tool_visibility.parameters = d.owners.parameters.is_open();
    }
    clicked
}

fn draw_appearance_panel(d: &mut PanelDraw<'_, '_>) -> bool {
    let icons = d.owners.icons;
    if icons.appearance != crate::ribbon_command_layout::RibbonAppearance::Normal {
        return appearance_view::theme(d.ui, d.origin, d.state, d.owners.editor, icons, d.actions);
    }
    view_visibility::appearance_controls(d.ui, d.state, d.owners.editor, icons, d.actions)
}

fn draw_sketch_panels(d: &mut PanelDraw<'_, '_>, panel: RibbonPanel) -> bool {
    let (ui, o, s, ic, a) = (d.ui, d.origin, d.state, d.owners.icons, &mut *d.actions);
    match panel {
        RibbonPanel::Modify => appearance_sketch::modify(ui, o, s, ic, a),
        RibbonPanel::SketchPattern => draw_sketch_pattern(d),
        RibbonPanel::Insert => muted::sketch_insert_commands(ui, o, s, ic, a),
        RibbonPanel::ManageInsert => muted::manage_insert_commands(ui, o, s, ic, a),
        RibbonPanel::Create => sketch::sketch_create_controls(ui, o, s, ic, a),
        RibbonPanel::Constrain => sketch::sketch_constraint_controls(ui, o, s, ic, a),
        RibbonPanel::Layout => draw_layout_panel(d),
        RibbonPanel::Format => crate::sketch_formats::sketch_format_controls(ui, o, s, ic, a),
        RibbonPanel::Sketch => start_sketch_command(d),
        _ => return false,
    }
    true
}

fn draw_tools_and_view(d: &mut PanelDraw<'_, '_>, panel: RibbonPanel, add: bool) -> bool {
    let (ui, o, s, ow, a) = (d.ui, d.origin, d.state, &mut *d.owners, &mut *d.actions);
    match panel {
        RibbonPanel::InPlaceReturn => {
            crate::declarative::in_place_return::draw_panel(ui, s, ow.icons, a)
        }
        RibbonPanel::UserCommands => draw_user_commands(d, add),
        RibbonPanel::ToolClipboard | RibbonPanel::ToolMeasure => {
            crate::ribbon_panels::builtin::draw(ui, panel, s, ow, a, false)
        }
        RibbonPanel::ToolTutorials => {}
        RibbonPanel::ToolFind => appearance_tools::find(ui, s, ow),
        other => return draw_view_panels(ui, other, o, s, ow, a),
    }
    true
}

fn draw_view_panels(
    ui: &Ui,
    panel: RibbonPanel,
    o: [f32; 2],
    s: &GuiCommandState,
    ow: &mut RibbonPanelOwners<'_>,
    a: &mut Vec<GuiShellAction>,
) -> bool {
    match panel {
        RibbonPanel::Visibility => view_visibility::draw_visibility_panel(ui, o, s, ow, a),
        RibbonPanel::InspectAnalysis => {
            view_visibility::draw_inspect_analysis_panel(ui, o, s, ow, a)
        }
        RibbonPanel::Windows => appearance_view::windows(ui, o, s, ow, a),
        _ => return false,
    }
    true
}

fn draw_sketch_pattern(d: &mut PanelDraw<'_, '_>) {
    part_dispatch::draw_command_cells(
        d,
        &[
            ("Rectangular", "Sketch.RectangularPattern"),
            ("Circular", "Sketch.CircularPattern"),
            ("Mirror", "Sketch.Mirror"),
        ],
    );
}

fn draw_layout_panel(d: &mut PanelDraw<'_, '_>) {
    let entries = [
        ("Make Part", Some(crate::icons::IconGlyph::NewPart)),
        (
            "Make Components",
            Some(crate::icons::IconGlyph::NewAssembly),
        ),
    ];
    muted::muted_icon_commands(d.ui, d.origin, d.owners.icons, &entries, false);
    let (pos, size) = d.owners.icons.appearance.cell(2);
    d.owners.icons.cursor(d.ui, d.origin, pos);
    let action = GuiShellAction::Command("Sketch.CreateBlock");
    d.owners
        .icons
        .command_button(d.ui, "Create Block", action, d.state, size, d.actions);
}

fn draw_user_commands(d: &mut PanelDraw<'_, '_>, additional_allowed: bool) {
    let tab = d.owners.active_tab;
    let right = d.owners.customization.draw_panel(
        d.ui,
        (tab, additional_allowed.then_some(false)),
        (d.state, d.owners.icons),
        d.actions,
    );
    d.owners.quick_access.command_took_right_click |= right;
}

/// Stays lit while the origin planes wait for a choice.
fn start_sketch_command(d: &mut PanelDraw<'_, '_>) {
    let lit = d.ui.style_color(imgui::StyleColor::ButtonActive);
    let _highlight = d
        .owners
        .plane_selection_active
        .then(|| d.ui.push_style_color(imgui::StyleColor::Button, lit));
    sketch::draw_start_sketch_split(
        d.ui,
        d.state,
        d.owners.icons,
        d.owners.tips.sketch,
        d.actions,
    );
}

/// The exit button first leaves the open block, and then the sketch (#4430).
fn exit_label(panel: RibbonPanel, state: &GuiCommandState) -> Option<&'static str> {
    (panel == RibbonPanel::Exit && state.edits_sketch_block).then_some("Finish Edit Block")
}

fn single_command(d: &mut PanelDraw<'_, '_>, panel: RibbonPanel) {
    if let Some((label, action)) = panel.command() {
        let label = exit_label(panel, d.state).unwrap_or(label);
        let size = d.owners.icons.appearance.single_cell();
        d.owners
            .icons
            .command_button(d.ui, label, action, d.state, size, d.actions);
    }
}
