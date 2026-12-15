// SPDX-License-Identifier: GPL-2.0-only
//! Controls for the Part Modify Copy Object Properties and Redefine panels (#3918).
use super::types::{GuiCopyObjectAction, GuiCopyObjectPickMode};
use crate::declarative::view_models::feature::{CopyObjectMethod, CopyObjectOutput};
use crate::{GuiShellAction, widget_abi};
use imgui::Ui;

const ACTIVE_PILL: [f32; 4] = [0.24, 0.44, 0.78, 1.0];
const INACTIVE_PILL: [f32; 4] = [0.20, 0.22, 0.27, 1.0];

pub(super) struct CopyObjectControlsState<'a> {
    pub(super) source_bodies: &'a mut Vec<Vec<u8>>,
    pub(super) method: &'a mut CopyObjectMethod,
    pub(super) output: &'a mut CopyObjectOutput,
    pub(super) existing_target: &'a mut Option<Vec<u8>>,
    pub(super) delete_original: &'a mut bool,
    pub(super) pick_mode: &'a mut GuiCopyObjectPickMode,
    pub(super) is_redefine: bool,
}

pub(super) fn draw_controls(
    ui: &Ui,
    state: &mut CopyObjectControlsState<'_>,
    actions: &mut Vec<GuiShellAction>,
) {
    draw_body_selector(ui, state, actions);
    if !state.is_redefine {
        ui.separator();
        draw_method_selector(ui, state, actions);
        match *state.method {
            CopyObjectMethod::CreateObject => draw_object_options(ui, state.output),
            CopyObjectMethod::JoinExisting => draw_existing_selector(ui, state, actions),
        }
    }
    ui.separator();
    ui.checkbox("Delete Original", state.delete_original);
}

fn draw_body_selector(
    ui: &Ui,
    state: &mut CopyObjectControlsState<'_>,
    actions: &mut Vec<GuiShellAction>,
) {
    crate::theme::property_label(ui, "Bodies");
    let bodies_active = *state.pick_mode == GuiCopyObjectPickMode::Bodies;
    let caption = match state.source_bodies.len() {
        0 => "Select Bodies##copy-object-bodies".to_string(),
        1 => "1 Body##copy-object-bodies".to_string(),
        n => format!("{n} Bodies##copy-object-bodies"),
    };
    let bg = widget_abi::push_style_color(
        ui,
        imgui::StyleColor::Button,
        if bodies_active {
            ACTIVE_PILL
        } else {
            INACTIVE_PILL
        },
    );
    let width = ui.content_region_avail()[0].max(90.0);
    if widget_abi::button(ui, &caption, [width, 22.0]) {
        *state.pick_mode = GuiCopyObjectPickMode::Bodies;
        actions.push(GuiShellAction::CopyObject(
            GuiCopyObjectAction::SetPickMode(GuiCopyObjectPickMode::Bodies),
        ));
    }
    drop(bg);
}

fn draw_method_selector(
    ui: &Ui,
    state: &mut CopyObjectControlsState<'_>,
    actions: &mut Vec<GuiShellAction>,
) {
    crate::theme::property_label(ui, "Output");
    let avail = ui.content_region_avail()[0].max(160.0);
    let half = ((avail - 6.0) * 0.5).max(75.0);
    for (idx, candidate) in [
        CopyObjectMethod::CreateObject,
        CopyObjectMethod::JoinExisting,
    ]
    .into_iter()
    .enumerate()
    {
        if idx > 0 {
            ui.same_line_with_spacing(0.0, 6.0);
        }
        let selected = *state.method == candidate;
        let bg = widget_abi::push_style_color(
            ui,
            imgui::StyleColor::Button,
            if selected { ACTIVE_PILL } else { INACTIVE_PILL },
        );
        if widget_abi::button(ui, candidate.label(), [half, 22.0]) && !selected {
            *state.method = candidate;
            if candidate == CopyObjectMethod::CreateObject {
                *state.existing_target = None;
                *state.pick_mode = GuiCopyObjectPickMode::Bodies;
                actions.push(GuiShellAction::CopyObject(
                    GuiCopyObjectAction::SetPickMode(GuiCopyObjectPickMode::Bodies),
                ));
            } else {
                *state.pick_mode = GuiCopyObjectPickMode::Existing;
                actions.push(GuiShellAction::CopyObject(
                    GuiCopyObjectAction::SetPickMode(GuiCopyObjectPickMode::Existing),
                ));
            }
        }
        drop(bg);
    }
}

fn draw_object_options(ui: &Ui, output: &mut CopyObjectOutput) {
    crate::theme::property_label(ui, "Object");
    let avail = ui.content_region_avail()[0].max(180.0);
    let each = ((avail - 12.0) / 3.0).max(52.0);
    let labels = [
        (CopyObjectOutput::Surface, "Surface", "Surface"),
        (CopyObjectOutput::Composite, "Composite", "Composite"),
        (
            CopyObjectOutput::RepairedGeometry,
            "Repair",
            "Repaired Geometry",
        ),
    ];
    for (idx, (kind, short, tooltip)) in labels.into_iter().enumerate() {
        if idx > 0 {
            ui.same_line_with_spacing(0.0, 6.0);
        }
        let selected = *output == kind;
        let bg = widget_abi::push_style_color(
            ui,
            imgui::StyleColor::Button,
            if selected { ACTIVE_PILL } else { INACTIVE_PILL },
        );
        let id_label = format!("{short}##copy-object-out-{idx}");
        if widget_abi::button(ui, &id_label, [each, 22.0]) {
            *output = kind;
        }
        drop(bg);
        if ui.is_item_hovered() {
            ui.tooltip_text(tooltip);
        }
    }
}

fn draw_existing_selector(
    ui: &Ui,
    state: &mut CopyObjectControlsState<'_>,
    actions: &mut Vec<GuiShellAction>,
) {
    crate::theme::property_label(ui, "Existing");
    let active = *state.pick_mode == GuiCopyObjectPickMode::Existing;
    let caption = if state.existing_target.is_some() {
        "1 Target##copy-object-existing"
    } else {
        "Select Existing##copy-object-existing"
    };
    let bg = widget_abi::push_style_color(
        ui,
        imgui::StyleColor::Button,
        if active { ACTIVE_PILL } else { INACTIVE_PILL },
    );
    let width = ui.content_region_avail()[0].max(90.0);
    if widget_abi::button(ui, caption, [width, 22.0]) {
        *state.pick_mode = GuiCopyObjectPickMode::Existing;
        actions.push(GuiShellAction::CopyObject(
            GuiCopyObjectAction::SetPickMode(GuiCopyObjectPickMode::Existing),
        ));
    }
    drop(bg);
}
