// SPDX-License-Identifier: GPL-2.0-only
//! Panel contents have one command path in the ribbon and its flyouts (#3849).
use crate::ribbon_panels::RibbonPanel;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
#[path = "ribbon_panel_contents/appearance_other.rs"]
mod appearance_other;
#[path = "ribbon_panel_contents/appearance_sketch.rs"]
mod appearance_sketch;
#[path = "ribbon_panel_contents/appearance_tools.rs"]
mod appearance_tools;
pub(super) use appearance_tools::highlight_new;
#[path = "ribbon_panel_contents/appearance_view.rs"]
mod appearance_view;
#[path = "ribbon_panel_contents/factory_scope.rs"]
mod factory_scope;
#[path = "ribbon_panel_contents/free_move_button.rs"]
mod free_move_button;
#[path = "ribbon_panel_contents/freeform.rs"]
mod freeform;
#[path = "ribbon_panel_contents/muted.rs"]
mod muted;
pub(crate) use muted::{
    FLOATING_NOTES_HEIGHT, FLOATING_NOTES_WIDTH, compact_modify_commands, compact_modify_width,
    floating_notes,
};
#[path = "ribbon_panel_contents/part_modify.rs"]
mod part_modify;
#[path = "ribbon_panel_contents/sketch.rs"]
mod sketch;
#[path = "ribbon_panel_contents/sketch3d.rs"]
mod sketch3d;
#[path = "ribbon_panel_contents/view_visibility.rs"]
pub(crate) mod view_visibility;
use muted::muted_icon_commands;
use part_modify::part_modify_controls;

/// Beside the format toggles, which fill the panel's height.
const PRECISE_INPUT_COLUMN: f32 = 116.;

pub(crate) fn draw_panel_content(
    ui: &Ui,
    panel: RibbonPanel,
    origin: [f32; 2],
    state: &GuiCommandState,
    owners: &mut crate::ribbon_panels::RibbonPanelOwners<'_>,
    actions: &mut Vec<GuiShellAction>,
    additional_allowed: bool,
) -> bool {
    crate::widget_abi::cursor_position(ui, origin);
    if appearance_other::draw(ui, panel, origin, state, owners, actions) {
        return false;
    }
    match panel {
        RibbonPanel::Modify => {
            appearance_sketch::modify(ui, origin, state, owners.icons, actions);
            return false;
        }
        RibbonPanel::SketchPattern => {
            for (idx, (label, cmd)) in [
                ("Rectangular", "Sketch.RectangularPattern"),
                ("Circular", "Sketch.CircularPattern"),
                ("Mirror", "Sketch.Mirror"),
            ]
            .into_iter()
            .enumerate()
            {
                let (position, size) = owners.icons.appearance.cell(idx);
                owners.icons.cursor(ui, origin, position);
                owners.icons.command_button(
                    ui,
                    label,
                    GuiShellAction::Command(cmd),
                    state,
                    size,
                    actions,
                );
            }
            return false;
        }
        RibbonPanel::Insert => {
            muted::sketch_insert_commands(ui, origin, state, owners.icons, actions)
        }
        RibbonPanel::ManageInsert => {
            muted::manage_insert_commands(ui, origin, state, owners.icons, actions)
        }
        RibbonPanel::Create => {
            sketch::sketch_create_controls(ui, origin, state, owners.icons, actions)
        }
        RibbonPanel::Constrain => {
            sketch::sketch_constraint_controls(ui, origin, state, owners.icons, actions)
        }
        RibbonPanel::Layout => {
            muted_icon_commands(
                ui,
                origin,
                owners.icons,
                &[
                    ("Make Part", Some(crate::icons::IconGlyph::NewPart)),
                    (
                        "Make Components",
                        Some(crate::icons::IconGlyph::NewAssembly),
                    ),
                ],
                false,
            );
            let (position, size) = owners.icons.appearance.cell(2);
            owners.icons.cursor(ui, origin, position);
            owners.icons.command_button(
                ui,
                "Create Block",
                GuiShellAction::Command("Sketch.CreateBlock"),
                state,
                size,
                actions,
            );
        }
        RibbonPanel::InPlaceReturn => {
            crate::declarative::in_place_return::draw_panel(ui, state, owners.icons, actions)
        }
        RibbonPanel::UserCommands => {
            let right = owners.customization.draw_panel(
                ui,
                owners.active_tab,
                additional_allowed.then_some(false),
                state,
                owners.icons,
                actions,
            );
            owners.quick_access.command_took_right_click |= right;
        }
        RibbonPanel::Format => {
            crate::sketch_formats::sketch_format_controls(ui, origin, state, owners.icons, actions);
            let (position, size) = if owners.icons.appearance
                == crate::ribbon_command_layout::RibbonAppearance::Normal
            {
                ([PRECISE_INPUT_COLUMN, 0.], [108., 20.])
            } else {
                owners.icons.appearance.cell(3)
            };
            owners.icons.cursor(ui, origin, position);
            owners.icons.command_button(
                ui,
                "Precise Input",
                GuiShellAction::OpenPreciseInput,
                state,
                size,
                actions,
            );
        }
        RibbonPanel::Parameters => {
            let clicked = owners.parameters.toolbar(ui, state, owners.icons);
            if clicked {
                owners.workspace.tool_visibility.parameters = owners.parameters.is_open();
            }
            return clicked;
        }
        RibbonPanel::ToolOptions => {
            return appearance_tools::options(ui, origin, state, owners);
        }
        RibbonPanel::ToolAssets => {}
        RibbonPanel::ToolClipboard | RibbonPanel::ToolMeasure => {
            crate::ribbon_panels::builtin::draw(ui, panel, state, owners, actions, false);
        }
        // The captured Tutorials panel contains no commands. Its title follows Show Panels.
        RibbonPanel::ToolTutorials => {}
        RibbonPanel::ToolTeamWeb => return owners.team_web.ribbon_button(ui, owners.icons),
        RibbonPanel::ToolFind => appearance_tools::find(ui, state, owners),
        RibbonPanel::Appearance => {
            if owners.icons.appearance != crate::ribbon_command_layout::RibbonAppearance::Normal {
                return appearance_view::theme(
                    ui,
                    origin,
                    state,
                    owners.editor,
                    owners.icons,
                    actions,
                );
            }
            return view_visibility::appearance_controls(
                ui,
                state,
                owners.editor,
                owners.icons,
                actions,
            );
        }
        RibbonPanel::Visibility => {
            view_visibility::draw_visibility_panel(ui, origin, state, owners, actions)
        }
        RibbonPanel::InspectAnalysis => {
            view_visibility::draw_inspect_analysis_panel(ui, origin, state, owners, actions)
        }
        RibbonPanel::Windows => appearance_view::windows(ui, origin, state, owners, actions),
        RibbonPanel::PartPrimitives => muted_icon_commands(
            ui,
            origin,
            owners.icons,
            &[
                ("Box", None),
                ("Cylinder", None),
                ("Sphere", None),
                ("Torus", None),
            ],
            false,
        ),
        RibbonPanel::PartCreate => part_create_controls(ui, origin, state, owners, actions),
        RibbonPanel::PartModify => {
            part_modify_controls(ui, origin, state, actions, owners);
        }
        RibbonPanel::PartPattern => {
            for (index, (label, cmd)) in [
                ("Rectangular", "Pattern.Rectangular"),
                ("Circular", "Pattern.Circular"),
                ("Mirror", "Pattern.Mirror"),
                ("Sketch Driven", "Pattern.SketchDriven"),
            ]
            .into_iter()
            .enumerate()
            {
                let (pos, size) = owners.icons.appearance.cell(index);
                owners.icons.cursor(ui, origin, pos);
                owners.icons.command_button(
                    ui,
                    label,
                    GuiShellAction::Command(cmd),
                    state,
                    size,
                    actions,
                );
            }
        }
        RibbonPanel::PartFreeform | RibbonPanel::FreeformCreate => {
            muted::part_freeform_controls(ui, origin, state, owners.icons, actions);
        }
        RibbonPanel::FreeformEdit => {
            freeform::freeform_edit_controls(ui, origin, state, owners.icons, actions);
        }
        RibbonPanel::FreeformModify => {
            freeform::freeform_modify_controls(ui, origin, state, owners.icons, actions);
        }
        RibbonPanel::FreeformTools => {
            freeform::freeform_tools_controls(ui, origin, state, owners.icons, actions);
        }
        RibbonPanel::AdvancedSurfacing(panel) => {
            crate::ribbon_advanced_surfacing::draw_panel_content(
                ui,
                panel,
                origin,
                state,
                owners.icons,
                actions,
            );
        }
        RibbonPanel::PartSurface => {
            repair_panels::part_surface(ui, origin, state, owners.icons, actions);
        }
        RibbonPanel::RepairTools => {
            repair_panels::repair_tools(ui, origin, state, owners.icons, actions);
        }
        RibbonPanel::RepairModify => {
            repair_panels::repair_modify(ui, origin, state, owners.icons, actions);
        }
        RibbonPanel::PartSimplification => {
            owners.icons.command_button(
                ui,
                "Simplify",
                GuiShellAction::Command("Part.Simplify"),
                state,
                owners.icons.appearance.single_cell(),
                actions,
            );
        }
        RibbonPanel::PartSimulation | RibbonPanel::PartPrint => {
            let (label, glyph) = if panel == RibbonPanel::PartSimulation {
                ("Stress Analysis", crate::icons::IconGlyph::Dimension)
            } else {
                ("Export STL", crate::icons::IconGlyph::Print)
            };
            muted::muted_command(
                ui,
                label,
                NOT_PORTED,
                owners.icons,
                Some(glyph),
                false,
                owners.icons.appearance.single_cell(),
            );
        }
        RibbonPanel::PartWorkFeatures => {
            use crate::icons::IconGlyph;
            let (position, _) = owners.icons.appearance.cell(0);
            owners.icons.cursor(ui, origin, position);
            crate::ribbon_panels::builtin::draw(ui, panel, state, owners, actions, false);
            let (axis_pos, axis_size) = crate::ribbon_panels::builtin::plane_neighbor_cell(
                owners.icons,
                state,
                owners.customization,
                0,
            );
            owners.icons.cursor(ui, origin, axis_pos);
            crate::ribbon_axis_group::draw(ui, state, owners.icons, actions, axis_size);
            let (position, size) = crate::ribbon_panels::builtin::plane_neighbor_cell(
                owners.icons,
                state,
                owners.customization,
                1,
            );
            owners.icons.cursor(ui, origin, position);
            owners.icons.command_button(
                ui,
                "Point",
                GuiShellAction::Command("Work.Point"),
                state,
                size,
                actions,
            );
            let (position, size) = crate::ribbon_panels::builtin::plane_neighbor_cell(
                owners.icons,
                state,
                owners.customization,
                2,
            );
            owners.icons.cursor(ui, origin, position);
            let ucs_action = GuiShellAction::Command("Work.UCS");
            let muted = ui.begin_disabled(!ucs_action.enabled(state));
            let glyph = IconGlyph::WorkCoordinateSystem;
            let chosen = owners.icons.button(ui, "UCS", glyph, size);
            drop(muted);
            crate::declarative::disabled_reason::explain(ui, &ucs_action, state);
            if chosen {
                actions.push(ucs_action);
            }
        }
        RibbonPanel::PartExplore => {
            owners.icons.command_button(
                ui,
                "Shape Generator",
                GuiShellAction::Command("Part.ShapeGenerator"),
                state,
                owners.icons.appearance.single_cell(),
                actions,
            );
        }
        RibbonPanel::Sketch => start_sketch_command(ui, state, owners, actions),
        RibbonPanel::Sketch3DDraw => {
            sketch3d::draw_controls(ui, origin, state, owners.icons, actions)
        }
        RibbonPanel::Sketch3DModify => {
            sketch3d::modify_controls(ui, origin, state, owners.icons, actions)
        }
        RibbonPanel::Sketch3DPattern => {
            sketch3d::pattern_controls(ui, origin, state, owners.icons, actions)
        }
        RibbonPanel::Sketch3DConstrain => {
            sketch3d::constrain_controls(ui, origin, state, owners.icons, actions)
        }
        RibbonPanel::Sketch3DInsert => {
            sketch3d::insert_controls(ui, origin, state, owners.icons, actions)
        }
        RibbonPanel::Sketch3DFormat => {
            sketch3d::format_controls(ui, origin, state, owners.icons, actions)
        }
        other => single_command(ui, other, state, owners.icons, actions),
    }
    false
}
/// Commands a document kind will offer: shown muted with the reason, never as a working button.
const NOT_PORTED: &str = "This command is not available in this build.";
/// Extrude starts a sketch when needed, or opens the profile dialog.
fn part_create_controls(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    owners: &mut crate::ribbon_panels::RibbonPanelOwners<'_>,
    actions: &mut Vec<GuiShellAction>,
) {
    use crate::application::quick_access_toolbar::{EXTRUDE, extrude_can_start};
    let (position, size) = owners.icons.appearance.cell(0);
    owners.icons.cursor(ui, origin, position);
    {
        let _muted = ui.begin_disabled(!extrude_can_start(state));
        if owners
            .icons
            .button(ui, EXTRUDE, crate::icons::IconGlyph::Extrude, size)
        {
            actions.push(GuiShellAction::OpenExtrude);
        }
        if owners.extrude_tip {
            crate::ribbon_key_tips::badge(ui, "EX");
        }
    }
    if !extrude_can_start(state) {
        use crate::declarative::disabled_reason::{reason, show};
        show(ui, reason(&GuiShellAction::OpenExtrude, state));
    }
    owners
        .quick_access
        .ribbon_command_menu(ui, EXTRUDE, true, state);
    let (position, size) = owners.icons.appearance.cell(1);
    owners.icons.cursor(ui, origin, position);
    owners.icons.command_button(
        ui,
        "Revolve",
        GuiShellAction::Command("Create.Revolve"),
        state,
        size,
        actions,
    );
    owners
        .quick_access
        .ribbon_command_menu(ui, "Revolve", false, state);
    for (index, label, cmd) in [(2, "Sweep", "Create.Sweep"), (3, "Loft", "Create.Loft")] {
        let (position, size) = owners.icons.appearance.cell(index);
        owners.icons.cursor(ui, origin, position);
        owners.icons.command_button(
            ui,
            label,
            GuiShellAction::Command(cmd),
            state,
            size,
            actions,
        );
    }
}
/// Stays lit while the origin planes wait for a choice.
fn start_sketch_command(
    ui: &Ui,
    state: &GuiCommandState,
    owners: &crate::ribbon_panels::RibbonPanelOwners<'_>,
    actions: &mut Vec<GuiShellAction>,
) {
    let lit = ui.style_color(imgui::StyleColor::ButtonActive);
    let _highlight = owners
        .plane_selection_active
        .then(|| ui.push_style_color(imgui::StyleColor::Button, lit));
    sketch::draw_start_sketch_split(ui, state, owners.icons, owners.sketch_tip, actions);
}
fn single_command(
    ui: &Ui,
    panel: RibbonPanel,
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    if let Some((label, action)) = panel.command() {
        icons.command_button(
            ui,
            label,
            action,
            state,
            icons.appearance.single_cell(),
            actions,
        );
    }
}
#[path = "ribbon_panel_contents_repair.rs"]
mod repair_panels;
