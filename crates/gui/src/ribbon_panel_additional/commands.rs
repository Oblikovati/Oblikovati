// SPDX-License-Identifier: GPL-2.0-only
//! Render additional ribbon commands and their context menus.
use super::*;
use crate::accessible_controls::AccessibleControls;
#[path = "coordinate_restriction.rs"]
mod coordinate_restriction;
#[path = "housekeeping.rs"]
mod housekeeping;
#[path = "layer_commands.rs"]
mod layer_commands;
#[path = "navigate_tools.rs"]
mod navigate_tools;
#[path = "object_looks.rs"]
mod object_looks;
#[path = "selection_groups.rs"]
mod selection_groups;
use crate::declarative::ribbon::additional_columns::{Columns, TextRows};
pub(super) fn options_flyout(
    ui: &Ui,
    display: &mut RibbonDisplayState,
    icons: &crate::icons::GuiRibbonIcons,
) -> bool {
    use crate::icons::IconGlyph;
    let reset = icons.flyout_button(ui, "Reset UI Layout", IconGlyph::UserInterface);
    if reset {
        display.request_reset();
    }
    let _disabled = ui.begin_disabled(true);
    icons.flyout_button(ui, "iLogic Configuration", IconGlyph::Preferences);
    reset
}

pub(in super::super) fn tool_options(ui: &Ui, display: &mut RibbonDisplayState) -> bool {
    let left = ui.cursor_pos()[0];
    let reset = ui.push_button("Reset UI Layout");
    if reset {
        display.request_reset();
    }
    let _disabled = ui.begin_disabled(true);
    crate::widget_abi::cursor_position(ui, [left, ui.cursor_pos()[1]]);
    ui.push_button("iLogic Configuration");
    reset
}

pub(super) fn draw(
    context: &mut PanelDrawContext<'_>,
    tab: RibbonTab,
    panel: RibbonPanel,
    display: &mut RibbonDisplayState,
    bend_notice: &mut super::bend_notice::BendNotice,
) {
    if builtin::supports(panel) {
        return draw_builtin(context, panel);
    }
    let Some(entries) = additional_icon_entries(panel) else {
        return;
    };
    let app = context.owners.icons.appearance;
    if app == crate::ribbon_command_layout::RibbonAppearance::Normal {
        additional_rows(context, (tab, panel), display, entries, bend_notice);
    } else {
        additional_icons(context, (tab, panel), display, entries, bend_notice);
    }
}

fn draw_builtin(context: &mut PanelDrawContext<'_>, panel: RibbonPanel) {
    let owners = &mut context.owners;
    builtin::draw(
        context.ui,
        panel,
        context.state,
        owners,
        context.actions,
        true,
    );
}

/// The commands with their text, in columns.
fn additional_rows(
    context: &mut PanelDrawContext<'_>,
    place: (RibbonTab, RibbonPanel),
    display: &mut RibbonDisplayState,
    entries: &'static [(&'static str, crate::icons::IconGlyph)],
    bend_notice: &mut super::bend_notice::BendNotice,
) {
    let mut shown = entries.to_vec();
    shown.retain(|it| additional_visible(it.0, context.owners.customization));
    let rows = TextRows::of(context.ui, shown.len());
    for (index, &(label, glyph)) in shown.iter().enumerate() {
        crate::widget_abi::cursor_position(context.ui, rows.place(index));
        let item = (label, glyph, Cell::Text(rows.cell));
        draw_additional_entry(context, place, display, item, bend_notice);
    }
    crate::widget_abi::cursor_position(context.ui, rows.end(shown.len()));
}

/// How a command looks: an icon with its text, or as the chosen appearance of the ribbon tells.
#[derive(Clone, Copy)]
enum Cell {
    Text([f32; 2]),
    Icon([f32; 2]),
}

fn draw_additional_entry(
    context: &mut PanelDrawContext<'_>,
    (tab, panel): (RibbonTab, RibbonPanel),
    display: &mut RibbonDisplayState,
    (label, glyph, cell): (&'static str, crate::icons::IconGlyph, Cell),
    bend_notice: &mut super::bend_notice::BendNotice,
) {
    let action = additional_action(label);
    let coordinate = coordinate_restriction::ready(label, context.state);
    let bend = label == "Bend Part" && super::bend_notice::BendNotice::available(context.state);
    let ready = action
        .as_ref()
        .is_some_and(|a| a.dispatchable(context.state));
    let available = coordinate || bend || ready;
    let item = (label, glyph, cell);
    if draw_additional_button(context, display, item, bend, !available) {
        dispatch_additional_click(context, (coordinate, bend), action.as_ref(), bend_notice);
    }
    finish_additional_entry(context, (tab, panel, label), display, available);
}

fn draw_additional_button(
    context: &PanelDrawContext<'_>,
    display: &RibbonDisplayState,
    (label, glyph, cell): (&'static str, crate::icons::IconGlyph, Cell),
    bend: bool,
    disabled: bool,
) -> bool {
    let ui = context.ui;
    let _disabled = ui.begin_disabled(disabled);
    let icons = context.owners.icons;
    let is_on = label == SHOW_FORMAT && !context.state.sketch_formats.suppress_format_overrides;
    let lit = ui.style_color(imgui::StyleColor::ButtonActive);
    let _highlight = is_on.then(|| ui.push_style_color(imgui::StyleColor::Button, lit));
    let pressed = match cell {
        Cell::Icon(size) => icons.button(ui, label, glyph, size),
        Cell::Text(size) => icons.cell_button(ui, label, glyph, size, true),
    };
    let bend_ctx = bend && display.context_tab_press(ui) && !has_visible_sketch(context.state);
    pressed || bend_ctx
}

fn dispatch_additional_click(
    context: &mut PanelDrawContext<'_>,
    (coordinate, bend): (bool, bool),
    action: Option<&GuiShellAction>,
    bend_notice: &mut super::bend_notice::BendNotice,
) {
    if coordinate {
        coordinate_restriction::open(context.ui);
    } else if bend && !has_visible_sketch(context.state) {
        bend_notice.request(context.state);
    } else if let Some(action) = action {
        context.actions.push(action.clone());
    }
}

fn finish_additional_entry(
    context: &PanelDrawContext<'_>,
    (tab, panel, label): (RibbonTab, RibbonPanel, &'static str),
    display: &mut RibbonDisplayState,
    available: bool,
) {
    let ui = context.ui;
    if label == "Move Bodies" && context.owners.tips.active {
        crate::ribbon_key_tips::badge(ui, "OD");
    }
    unavailable_tooltip(ui, tab, panel, label, display, available);
    if label == coordinate_restriction::LABEL {
        coordinate_restriction::dialog(ui);
    }
}

/// The width and the height of the window, when the commands have their text.
pub(super) fn normal_expansion_size(
    ui: &Ui,
    panel: RibbonPanel,
    customization: &crate::application::ribbon_customization::RibbonCustomization,
) -> Option<[f32; 2]> {
    let commands = if panel == RibbonPanel::ToolOptions {
        2
    } else {
        additional_icon_entries(panel)?
            .iter()
            .filter(|(label, _)| additional_visible(label, customization))
            .count()
    };
    let rows = Columns::rows(commands);
    let style = ui.clone_style();
    let footer = ui.text_line_height() + 2. * style.window_padding[1] + 7.;
    let height = rows as f32 * (crate::icons::FLYOUT_ROW_HEIGHT + style.item_spacing[1]) + footer;
    Some([Columns::of(commands).width(), height])
}

fn additional_visible(
    label: &str,
    customization: &crate::application::ribbon_customization::RibbonCustomization,
) -> bool {
    match label {
        crate::declarative::ribbon::move_body::LABEL => {
            !crate::declarative::ribbon::move_body::is_main(customization)
        }
        crate::declarative::ribbon::shell::LABEL => {
            crate::declarative::ribbon::shell::is_expanded(customization)
        }
        _ => true,
    }
}
fn additional_icons(
    context: &mut PanelDrawContext<'_>,
    place: (RibbonTab, RibbonPanel),
    display: &mut RibbonDisplayState,
    entries: &'static [(&'static str, crate::icons::IconGlyph)],
    bend_notice: &mut super::bend_notice::BendNotice,
) {
    let origin = context.ui.cursor_pos();
    for (index, &(label, glyph)) in entries.iter().enumerate() {
        let icons = context.owners.icons;
        let (position, size) = icons.appearance.cell(index);
        icons.cursor(context.ui, origin, position);
        if additional_visible(label, context.owners.customization) {
            let item = (label, glyph, Cell::Icon(size));
            draw_additional_entry(context, place, display, item, bend_notice);
        }
    }
    let icons = context.owners.icons;
    icons.cursor(context.ui, origin, [0., icons.appearance.command_height()]);
}

use crate::icons::IconGlyph as Glyph;
const ADDITIONAL_PANEL_ENTRIES: &[(RibbonPanel, &[(&str, Glyph)])] = &[
    (RibbonPanel::Navigate, navigate_tools::ENTRIES),
    (
        RibbonPanel::PartCreate,
        &[
            ("Coil", Glyph::Coil),
            ("Emboss", Glyph::Emboss),
            ("Rib", Glyph::Rib),
            ("Decal", Glyph::Decal),
            ("Unwrap", Glyph::Unwrap),
        ],
    ),
    (
        RibbonPanel::PartModify,
        &[
            ("Move Bodies", Glyph::MoveBodies),
            ("Bend Part", Glyph::BendPart),
            ("Copy Object", Glyph::CopyObject),
            ("Shell", Glyph::Shell),
            ("Slot", Glyph::Hole),
            ("Combine", Glyph::ExtrudeJoin),
            ("Draft", Glyph::Chamfer),
            ("Thread", Glyph::Thread),
            ("Delete Face", Glyph::DeleteFace),
            ("Thicken/Offset", Glyph::Shell),
            ("Direct Edit", Glyph::DirectEdit),
            ("Split", Glyph::Split),
            ("Mark", Glyph::Mark),
            ("Finish", Glyph::Finish),
        ],
    ),
    (
        RibbonPanel::PartSimplification,
        &[
            ("Remove Details", Glyph::Simplify),
            ("Fill Voids", Glyph::FillVoids),
            ("Define Envelopes", Glyph::Envelope),
        ],
    ),
    (
        RibbonPanel::Create,
        &[
            ("Create Block", Glyph::CreateBlock),
            ("Precise Input", Glyph::PreciseInput),
        ],
    ),
    (
        RibbonPanel::Constrain,
        &[
            ("Edit Coordinate System", Glyph::WorkCoordinateSystem),
            ("Constraint Inference Scope", Glyph::ConstraintScope),
        ],
    ),
    (
        RibbonPanel::Format,
        &[
            (SHOW_FORMAT, Glyph::SketchVisibility),
            ("Geometry Format", Glyph::Customize),
            ("Region Properties", Glyph::Measure),
            ("Sketch Doctor", Glyph::Find),
        ],
    ),
    // In the panel itself they made it wider than the ribbon, and the panel was always a button
    // (#4429).
    (
        RibbonPanel::Visibility,
        &[
            ("Sketch Visibility", Glyph::SketchVisibility),
            ("Visible", Glyph::Extrude),
            ("Invisible", Glyph::DeleteFace),
            ("Hide Unselected", Glyph::Select),
            ("Toggle Visibility", Glyph::DirectionFlipped),
            ("Bounding Box", Glyph::Envelope),
            ("Template", Glyph::TemplateDocument),
            ("Pick Template", Glyph::Select),
            ("Pick Object", Glyph::Select),
            ("Pick Chain", Glyph::Select),
            ("Pick Component", Glyph::Select),
            ("Pick Reference", Glyph::Select),
            ("Pick Curve on Surface", Glyph::Select),
            ("Pick Edit Point", Glyph::Select),
            ("Pick Visible", Glyph::Select),
            ("Pick by Layer", Glyph::Select),
            ("Pick Selection Set", Glyph::Select),
            ("Create Selection Set", Glyph::Select),
            ("Selection Sets", Glyph::Select),
            ("Pick Subdiv", Glyph::Select),
            ("Pick CV", Glyph::Select),
            ("Pick Edge", Glyph::Select),
            ("Pick Face", Glyph::Select),
            ("Pick Hull", Glyph::Select),
            ("Pick Face Loop", Glyph::Select),
            ("Pick Subdiv Edge Loop", Glyph::Select),
            ("Pick Subdiv Edge Loop From Edge", Glyph::Select),
            ("Pick Locator", Glyph::Select),
            ("Pick All Objects", Glyph::Select),
            ("Pick Nothing", Glyph::Select),
            ("Grow Current Selection", Glyph::Select),
            ("Shrink Current Selection", Glyph::Select),
            ("Transparency", Glyph::AppearanceBrowser),
            ("Draw Style", Glyph::Line),
            ("Draw Precision", Glyph::Line),
            ("Toggles", Glyph::SketchVisibility),
            ("Show", Glyph::SketchVisibility),
            ("Shaded Anti-Alias", Glyph::AppearanceBrowser),
            ("Wireframe Anti-Alias", Glyph::Line),
            ("Display Control", Glyph::Select),
            ("Xray", Glyph::Envelope),
            ("View Flip", Glyph::Mirror),
            ("View Both", Glyph::DirectionSymmetric),
            ("Delete Model", Glyph::Delete),
            ("Delete Null Nodes", Glyph::Delete),
            ("Clean Up", Glyph::Delete),
            ("Import Canvas", Glyph::InsertImage),
            ("Increment and Save", Glyph::Save),
            ("Checkpoint", Glyph::Save),
            ("Auto Checkpoint", Glyph::Save),
            ("Export Active As", Glyph::Save),
            ("Export Rapid Prototype", Glyph::Save),
            ("Export Sliced Contours", Glyph::Save),
            ("Import Cloud", Glyph::InsertImage),
            ("Categories Lister", Glyph::Save),
            ("System Diagnostics", Glyph::Save),
            ("Reset All Tool Options", Glyph::Delete),
            ("Tool Resets", Glyph::Delete),
            ("Export Active as Subdiv", Glyph::Save),
            ("Export Illustrator", Glyph::Save),
            ("Canvas Lister", Glyph::InsertImage),
            ("Delete Canvases from Construction Plane", Glyph::Delete),
            ("New Layer Folder", Glyph::TemplateDocument),
            ("Layer Set Colors", Glyph::AppearanceBrowser),
            ("Select Layers", Glyph::Select),
            ("Layer Range", Glyph::Select),
            ("Pick Layer Objects", Glyph::Select),
            ("Duplicate Layers and Contents", Glyph::TemplateDocument),
            ("Merge Duplicate Layers", Glyph::TemplateDocument),
            ("Delete Unused Layers and Folders", Glyph::Delete),
            ("Delete Layers Folders and Contents", Glyph::Delete),
            ("Toggle Unused Layers in Layer Bar", Glyph::Select),
            ("Layer Bar", Glyph::Select),
        ],
    ),
];
/// The number of additional commands of this panel.
pub(super) fn entry_count(panel: RibbonPanel) -> Option<usize> {
    additional_icon_entries(panel).map(<[_]>::len)
}
fn additional_icon_entries(panel: RibbonPanel) -> Option<&'static [(&'static str, Glyph)]> {
    ADDITIONAL_PANEL_ENTRIES
        .iter()
        .find_map(|&(kind, entries)| (kind == panel).then_some(entries))
}
fn unavailable_tooltip(
    ui: &Ui,
    tab: RibbonTab,
    panel: RibbonPanel,
    label: &'static str,
    display: &mut RibbonDisplayState,
    available: bool,
) {
    if !crate::widget_abi::disabled_item_mouse_hovered(ui) {
        return;
    }
    if ui.is_mouse_clicked(imgui::MouseButton::Right) {
        display.request_expansion_command_context(tab, panel, label);
    }
    ui.tip_text(additional_tooltip_text(label, available));
}
fn additional_tooltip_text(label: &'static str, available: bool) -> String {
    match label {
        "Shell" => "Shell\nRemove faces to create a hollow solid.".into(),
        "Move Bodies" => "Move Bodies\nMove a solid body using parameter-driven offsets.".into(),
        _ => {
            let help = match label {
                "Edit Coordinate System" => "Change the sketch origin and coordinate axes.\n",
                SHOW_FORMAT => "Show the assigned formats of the curves, or the default look.\n",
                _ => "",
            };
            if available {
                format!("{label}\n{help}")
            } else {
                format!("{label}\n{help}This command is not available in this build.")
            }
        }
    }
}
fn has_visible_sketch(state: &GuiCommandState) -> bool {
    state
        .browser
        .as_ref()
        .is_some_and(|browser| browser.sketches.iter().any(|sketch| sketch.visible))
}

/// This command stays on, thus its button is lit while the formats are visible.
const SHOW_FORMAT: &str = "Show Format";

const ADDITIONAL_COMMANDS: &[(&str, &str)] = &[
    ("Coil", "Create.Coil"),
    ("Emboss", "Create.Emboss"),
    ("Rib", "Create.Rib"),
    ("Decal", "Create.Decal"),
    ("Unwrap", "Create.Unwrap"),
    ("Copy Object", "Modify.CopyObject"),
    ("Bend Part", "Modify.BendPart"),
    ("Slot", "Modify.Slot"),
    ("Combine", "Modify.Combine"),
    ("Draft", "Modify.Draft"),
    ("Thread", "Modify.Thread"),
    ("Delete Face", "Modify.DeleteFace"),
    ("Thicken/Offset", "Modify.Thicken"),
    ("Direct Edit", "Modify.DirectEdit"),
    ("Split", "Modify.Split"),
    ("Mark", "Modify.Mark"),
    ("Finish", "Modify.Finish"),
    ("Create Block", "Sketch.CreateBlock"),
    (SHOW_FORMAT, "Sketch.ShowFormat"),
    ("Geometry Format", "Sketch.Format"),
    ("Region Properties", "Sketch.RegionProperties"),
    ("Sketch Doctor", "Sketch.Doctor"),
    ("Sketch Visibility", "View.SketchVisibility"),
    ("Visible", "View.Visible"),
    ("Invisible", "View.Invisible"),
    ("Hide Unselected", "View.HideUnselected"),
    ("Toggle Visibility", "View.ToggleVisibility"),
    ("Pick Template", "Select.PickTemplate"),
    ("Pick Locator", "Select.PickLocator"),
    ("Pick Object", "Select.PickObject"),
    ("Pick Chain", "Select.PickChain"),
    ("Pick Component", "Select.PickComponent"),
    ("Pick Reference", "Select.PickReference"),
    ("Pick Curve on Surface", "Select.PickCurveOnSurface"),
    ("Pick Edit Point", "Select.PickEditPoint"),
    ("Pick Visible", "Select.PickVisible"),
    ("Pick Subdiv", "Select.PickSubdiv"),
    ("Pick CV", "Select.PickCv"),
    ("Pick Edge", "Select.PickEdge"),
    ("Pick Face", "Select.PickFace"),
    ("Pick Hull", "Select.PickHull"),
    ("Pick Face Loop", "Select.PickFaceLoop"),
    ("Pick Subdiv Edge Loop", "Select.PickSubdivEdgeLoop"),
    (
        "Pick Subdiv Edge Loop From Edge",
        "Select.PickSubdivEdgeLoopFromEdge",
    ),
];
fn additional_action(label: &str) -> Option<GuiShellAction> {
    match label {
        "Move Bodies" => Some(GuiShellAction::OpenMoveBody),
        "Shell" => Some(GuiShellAction::OpenShellFeature),
        "Precise Input" => Some(GuiShellAction::OpenPreciseInput),
        "Constraint Inference Scope" => Some(GuiShellAction::OpenInferenceScope),
        _ => ADDITIONAL_COMMANDS
            .iter()
            .chain(navigate_tools::COMMANDS)
            .chain(housekeeping::COMMANDS)
            .chain(layer_commands::COMMANDS)
            .chain(object_looks::COMMANDS)
            .chain(selection_groups::COMMANDS)
            .find_map(|&(name, cmd)| (name == label).then_some(GuiShellAction::Command(cmd))),
    }
}

#[cfg(test)]
#[path = "commands_tests.rs"]
mod tests;
