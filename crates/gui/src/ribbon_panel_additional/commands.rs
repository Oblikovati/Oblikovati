// SPDX-License-Identifier: GPL-2.0-only
//! Render additional ribbon commands and their context menus.
use super::*;
use crate::accessible_controls::AccessibleControls;
#[path = "coordinate_restriction.rs"]
mod coordinate_restriction;
use crate::declarative::ribbon::additional_columns::Columns;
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
    let ui = context.ui;
    if builtin::supports(panel) {
        builtin::draw(
            ui,
            panel,
            context.state,
            &mut context.owners,
            context.actions,
            true,
        );
        return;
    }
    let Some(entries) = additional_icon_entries(panel) else {
        return;
    };
    if context.owners.icons.appearance != crate::ribbon_command_layout::RibbonAppearance::Normal {
        additional_icons(context, tab, panel, display, entries, bend_notice);
        return;
    }
    additional_rows(context, tab, panel, display, entries, bend_notice);
}

/// The commands with their text, in columns.
fn additional_rows(
    context: &mut PanelDrawContext<'_>,
    tab: RibbonTab,
    panel: RibbonPanel,
    display: &mut RibbonDisplayState,
    entries: &'static [(&'static str, crate::icons::IconGlyph)],
    bend_notice: &mut super::bend_notice::BendNotice,
) {
    let ui = context.ui;
    let mut shown = entries.to_vec();
    shown.retain(|it| additional_visible(it.0, context.owners.customization));
    let columns = Columns::of(shown.len());
    let gap = ui.clone_style().item_spacing;
    let width = columns.cell_width(ui.content_region_avail()[0], gap[0]);
    let origin = ui.cursor_pos();
    let height = crate::icons::FLYOUT_ROW_HEIGHT;
    let at = |column: usize, row: usize| {
        let x = origin[0] + column as f32 * (width + gap[0]);
        [x, origin[1] + row as f32 * (height + gap[1])]
    };
    for (index, &(label, glyph)) in shown.iter().enumerate() {
        let [column, row] = columns.place(index);
        crate::widget_abi::cursor_position(ui, at(column, row));
        let cell = Cell::Text([width, height]);
        draw_additional_entry(
            context,
            tab,
            panel,
            display,
            label,
            glyph,
            cell,
            bend_notice,
        );
    }
    crate::widget_abi::cursor_position(ui, at(0, Columns::rows(shown.len())));
}

/// How a command looks: an icon with its text, or as the chosen appearance of the ribbon tells.
#[derive(Clone, Copy)]
enum Cell {
    Text([f32; 2]),
    Icon([f32; 2]),
}

#[allow(clippy::too_many_arguments)]
fn draw_additional_entry(
    context: &mut PanelDrawContext<'_>,
    tab: RibbonTab,
    panel: RibbonPanel,
    display: &mut RibbonDisplayState,
    label: &'static str,
    glyph: crate::icons::IconGlyph,
    cell: Cell,
    bend_notice: &mut super::bend_notice::BendNotice,
) {
    let ui = context.ui;
    let action = additional_action(label);
    let coordinate = coordinate_restriction::ready(label, context.state);
    let bend = label == "Bend Part" && super::bend_notice::BendNotice::available(context.state);
    let disabled = ui.begin_disabled(
        !coordinate
            && !bend
            && action
                .as_ref()
                .is_none_or(|action| !action.dispatchable(context.state)),
    );
    let icons = context.owners.icons;
    let pressed = match cell {
        Cell::Icon(size) => icons.button(ui, label, glyph, size),
        Cell::Text(size) => icons.cell_button(ui, label, glyph, size, true),
    };
    let bend_context_click =
        bend && display.context_tab_press(ui) && !has_visible_sketch(context.state);
    let clicked = pressed || bend_context_click;
    if clicked && coordinate {
        coordinate_restriction::open(ui);
    } else if clicked && bend && !has_visible_sketch(context.state) {
        bend_notice.request(context.state);
    } else if clicked && let Some(action) = action.as_ref() {
        context.actions.push(action.clone());
    }
    drop(disabled);
    if label == "Move Bodies" && context.owners.key_tips_active {
        crate::ribbon_key_tips::badge(ui, "OD");
    }
    let available = coordinate
        || bend
        || action
            .as_ref()
            .is_some_and(|action| action.dispatchable(context.state));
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
    tab: RibbonTab,
    panel: RibbonPanel,
    display: &mut RibbonDisplayState,
    entries: &'static [(&'static str, crate::icons::IconGlyph)],
    bend_notice: &mut super::bend_notice::BendNotice,
) {
    let ui = context.ui;
    let icons = context.owners.icons;
    let origin = ui.cursor_pos();
    for (index, &(label, glyph)) in entries.iter().enumerate() {
        let (position, size) = icons.appearance.cell(index);
        icons.cursor(ui, origin, position);
        if !additional_visible(label, context.owners.customization) {
            continue;
        }
        draw_additional_entry(
            context,
            tab,
            panel,
            display,
            label,
            glyph,
            Cell::Icon(size),
            bend_notice,
        );
    }
    icons.cursor(ui, origin, [0., icons.appearance.command_height()]);
}
fn additional_icon_entries(
    panel: RibbonPanel,
) -> Option<&'static [(&'static str, crate::icons::IconGlyph)]> {
    use crate::icons::IconGlyph as Glyph;
    Some(match panel {
        RibbonPanel::PartCreate => &[
            ("Coil", Glyph::Coil),
            ("Emboss", Glyph::Emboss),
            ("Rib", Glyph::Rib),
            ("Decal", Glyph::Decal),
            ("Unwrap", Glyph::Unwrap),
        ],
        RibbonPanel::PartModify => &[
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
        RibbonPanel::PartSimplification => &[
            ("Remove Details", Glyph::Simplify),
            ("Fill Voids", Glyph::FillVoids),
            ("Define Envelopes", Glyph::Envelope),
        ],
        RibbonPanel::Create => &[
            ("Create Block", Glyph::CreateBlock),
            ("Precise Input", Glyph::PreciseInput),
        ],
        RibbonPanel::Constrain => &[
            ("Edit Coordinate System", Glyph::WorkCoordinateSystem),
            ("Constraint Inference Scope", Glyph::ConstraintScope),
        ],
        RibbonPanel::Format => &[
            ("Geometry Format", Glyph::Customize),
            ("Region Properties", Glyph::Measure),
            ("Sketch Doctor", Glyph::Find),
        ],
        _ => return None,
    })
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
    if label == "Shell" {
        ui.tip_text("Shell\nRemove faces to create a hollow solid.");
        return;
    }
    if label == "Move Bodies" {
        ui.tip_text("Move Bodies\nMove a solid body using parameter-driven offsets.");
        return;
    }
    let help = if label == "Edit Coordinate System" {
        "Change the sketch origin and coordinate axes.\n"
    } else {
        ""
    };
    if available {
        ui.tip_text(format!("{label}\n{help}"));
        return;
    }
    ui.tip_text(format!(
        "{label}\n{help}This command is not available in this build."
    ));
}
fn has_visible_sketch(state: &GuiCommandState) -> bool {
    state
        .browser
        .as_ref()
        .is_some_and(|browser| browser.sketches.iter().any(|sketch| sketch.visible))
}

fn additional_action(label: &str) -> Option<GuiShellAction> {
    match label {
        "Coil" => Some(GuiShellAction::Command("Create.Coil")),
        "Emboss" => Some(GuiShellAction::Command("Create.Emboss")),
        "Rib" => Some(GuiShellAction::Command("Create.Rib")),
        "Decal" => Some(GuiShellAction::Command("Create.Decal")),
        "Unwrap" => Some(GuiShellAction::Command("Create.Unwrap")),
        "Move Bodies" => Some(GuiShellAction::OpenMoveBody),
        "Copy Object" => Some(GuiShellAction::Command("Modify.CopyObject")),
        "Bend Part" => Some(GuiShellAction::Command("Modify.BendPart")),
        "Shell" => Some(GuiShellAction::OpenShellFeature),
        "Slot" => Some(GuiShellAction::Command("Modify.Slot")),
        "Combine" => Some(GuiShellAction::Command("Modify.Combine")),
        "Draft" => Some(GuiShellAction::Command("Modify.Draft")),
        "Thread" => Some(GuiShellAction::Command("Modify.Thread")),
        "Delete Face" => Some(GuiShellAction::Command("Modify.DeleteFace")),
        "Thicken/Offset" => Some(GuiShellAction::Command("Modify.Thicken")),
        "Direct Edit" => Some(GuiShellAction::Command("Modify.DirectEdit")),
        "Split" => Some(GuiShellAction::Command("Modify.Split")),
        "Mark" => Some(GuiShellAction::Command("Modify.Mark")),
        "Finish" => Some(GuiShellAction::Command("Modify.Finish")),
        "Create Block" => Some(GuiShellAction::Command("Sketch.CreateBlock")),
        "Precise Input" => Some(GuiShellAction::OpenPreciseInput),
        "Constraint Inference Scope" => Some(GuiShellAction::OpenInferenceScope),
        "Geometry Format" => Some(GuiShellAction::Command("Sketch.Format")),
        "Region Properties" => Some(GuiShellAction::Command("Sketch.RegionProperties")),
        "Sketch Doctor" => Some(GuiShellAction::Command("Sketch.Doctor")),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The additional commands of the sketch panel "Create" were an empty window (#4429).
    #[test]
    fn each_additional_sketch_command_has_an_action() {
        let entries = additional_icon_entries(RibbonPanel::Create).unwrap();
        let labels: Vec<_> = entries.iter().map(|it| it.0).collect();
        assert_eq!(labels, ["Create Block", "Precise Input"]);
        assert!(labels.iter().all(|it| additional_action(it).is_some()));
    }
    #[test]
    fn precise_input_waits_for_a_sketch_tool() {
        let mut state = GuiCommandState {
            document: Some(1),
            active_sketch: Some(oblikovati_foundation::DocumentSketchId(1)),
            sketch_at_ready: true,
            ..Default::default()
        };
        let action = additional_action("Precise Input").unwrap();
        assert!(!action.dispatchable(&state));
        state.sketch_at_ready = false;
        assert!(action.dispatchable(&state));
    }
    #[test]
    fn expanded_commands_keep_their_real_actions() {
        assert_eq!(
            additional_action("Shell"),
            Some(GuiShellAction::OpenShellFeature)
        );
        assert_eq!(
            additional_action("Move Bodies"),
            Some(GuiShellAction::OpenMoveBody)
        );
        assert_eq!(
            additional_action("Constraint Inference Scope"),
            Some(GuiShellAction::OpenInferenceScope)
        );
        assert_eq!(
            additional_action("Bend Part"),
            Some(GuiShellAction::Command("Modify.BendPart"))
        );
    }
}
