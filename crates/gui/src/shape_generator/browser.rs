// SPDX-License-Identifier: GPL-2.0-only
//! Shape Generator study browser tree rendered inside the Model panel (#3918).
use super::types::{GuiShapeGeneratorAction, GuiShapeGeneratorState};
use crate::GuiShellAction;
use imgui::{MouseButton, Ui};

/// Draw the Shape Generator study browser tree while in the Analysis environment.
pub(crate) fn study_browser_tree(
    ui: &Ui,
    sg: &GuiShapeGeneratorState,
    actions: &mut Vec<GuiShellAction>,
) {
    let study = &sg.study;
    let Some(_root) = ui.tree_node_config(&study.name).default_open(true).push() else {
        return;
    };

    ui.text_disabled(format!("Solid Bodies ({})", sg.solid_body_count));

    if let Some(_node) = ui
        .tree_node_config("Preserve Regions")
        .default_open(false)
        .push()
    {
        if study.preserve_regions.is_empty() {
            ui.text_disabled("(none)");
        }
        for region in &study.preserve_regions {
            ui.selectable(&region.name);
        }
    }

    if let Some(_node) = ui
        .tree_node_config("Symmetry Planes")
        .default_open(false)
        .push()
    {
        if study.symmetry_planes.is_empty() {
            ui.text_disabled("(none)");
        }
        for plane in &study.symmetry_planes {
            ui.selectable(&plane.name);
        }
    }

    if let Some(_node) = ui.tree_node_config("Constraints").default_open(true).push() {
        if study.constraints.is_empty() {
            ui.text_disabled("(none)");
        }
        for constraint in &study.constraints {
            ui.selectable(&constraint.name);
        }
    }

    if let Some(_node) = ui.tree_node_config("Loads").default_open(true).push() {
        if study.loads.is_empty() {
            ui.text_disabled("(none)");
        }
        for load in &study.loads {
            let _id = ui.push_id(format!("sg-load-{}", load.id));
            ui.selectable(&load.name);
            if ui.is_item_hovered() && ui.is_mouse_double_clicked(MouseButton::Left) {
                actions.push(GuiShellAction::ShapeGenerator(
                    GuiShapeGeneratorAction::OpenEditLoad(load.id),
                ));
            }
        }
    }

    if sg.mesh_visible {
        ui.text("Mesh");
    }

    if let Some(result) = &study.result
        && let Some(_node) = ui
            .tree_node_config("Shape Generator Result")
            .default_open(true)
            .push()
    {
        ui.text_disabled(format!(
            "Mass: {:.4} kg (-{:.1}%)",
            result.new_mass_kg, result.mass_reduction_percent
        ));
    }
}

/// Show promoted Shape Generator mesh entry in the normal 3D Model browser.
pub(crate) fn promoted_part_row(ui: &Ui, sg: &GuiShapeGeneratorState) {
    if let Some(result) = &sg.study.result
        && result.promoted_to_part
    {
        let label = result
            .promoted_name
            .as_deref()
            .unwrap_or("Shape Generator Result");
        ui.selectable(label);
    }
}
