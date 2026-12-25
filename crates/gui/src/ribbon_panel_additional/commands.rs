// SPDX-License-Identifier: GPL-2.0-only
//! Render additional ribbon commands and their context menus.
use super::*;
use crate::accessible_controls::AccessibleControls;
#[path = "coordinate_restriction.rs"]
mod coordinate_restriction;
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
    for &(label, glyph) in entries {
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
            None,
            bend_notice,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_additional_entry(
    context: &mut PanelDrawContext<'_>,
    tab: RibbonTab,
    panel: RibbonPanel,
    display: &mut RibbonDisplayState,
    label: &'static str,
    glyph: crate::icons::IconGlyph,
    button_size: Option<[f32; 2]>,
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
    let pressed = match button_size {
        Some(size) => context.owners.icons.button(ui, label, glyph, size),
        None => context.owners.icons.flyout_button(ui, label, glyph),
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

pub(super) fn normal_expansion_height(
    ui: &Ui,
    panel: RibbonPanel,
    customization: &crate::application::ribbon_customization::RibbonCustomization,
) -> Option<f32> {
    let rows = if panel == RibbonPanel::ToolOptions {
        2
    } else {
        additional_icon_entries(panel)?
            .iter()
            .filter(|(label, _)| additional_visible(label, customization))
            .count()
    };
    let style = ui.clone_style();
    let footer = ui.text_line_height() + 2. * style.window_padding[1] + 7.;
    Some(rows as f32 * (crate::icons::FLYOUT_ROW_HEIGHT + style.item_spacing[1]) + footer)
}

fn additional_visible(
    label: &str,
    customization: &crate::application::ribbon_customization::RibbonCustomization,
) -> bool {
    match label {
        crate::move_body_ribbon::LABEL => !crate::move_body_ribbon::is_main(customization),
        crate::shell_ribbon::LABEL => crate::shell_ribbon::is_expanded(customization),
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
            Some(size),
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
