// SPDX-License-Identifier: GPL-2.0-only
//! Assembly occurrence viewport context menu, radial shortcut menu, and Select Other control.

use crate::application::document_creation::workspaces::WorkspaceArea;
use crate::{
    GuiAssemblySelectOther, GuiBrowserChoice, GuiCommandState, GuiInspectAction, GuiShellAction,
};
use imgui::{Condition, StyleColor, Ui, WindowFlags};

pub(crate) const OCCURRENCE_POPUP: &str = "##assembly-occurrence-viewport-menu";
pub(crate) const STANDARD_MENU_CHILD: &str = "##assembly-occurrence-standard-menu";
pub(crate) const SELECT_OTHER_WINDOW: &str = "##assembly-select-other";

/// Draw the standard context menu and radial shortcut menu for a viewport-picked occurrence.
pub(crate) fn draw_occurrence_viewport_menu(
    ui: &Ui,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    let document = state.document.unwrap_or(0);
    let can_select_other = state
        .browser
        .as_ref()
        .and_then(|browser| browser.assembly_select_other.as_ref())
        .is_some_and(|so| so.candidates.len() >= 2);
    let selected_occ = state.browser.as_ref().and_then(|browser| {
        let target = browser.selected_occurrence.as_ref()?;
        browser
            .occurrences
            .iter()
            .find(|occ| &occ.path == target)
            .cloned()
    });

    let origin = ui.cursor_pos();
    let standard_size = [196.0, 224.0];
    ui.child_window(STANDARD_MENU_CHILD)
        .size(standard_size)
        .border(true)
        .build(|| {
            if ui
                .menu_item_config("Select Other...")
                .enabled(can_select_other)
                .build()
            {
                actions.push(GuiShellAction::BrowserChoice {
                    document,
                    choice: GuiBrowserChoice::SelectOtherOpen,
                });
                ui.close_current_popup();
            }
            ui.separator();
            let _ = ui.menu_item("Open File Location");
            let _ = ui.menu_item("Copy File Path");
            let _ = ui.menu_item("Delete");
            ui.separator();
            if let Some(occ) = selected_occ.as_ref() {
                let free_move =
                    GuiShellAction::AssemblyPlacement(crate::GuiAssemblyPlacementAction::FreeMove(
                        crate::GuiAssemblyFreeMoveAction::StartForOccurrence(occ.path.clone()),
                    ));
                if ui
                    .menu_item_config("Free Move")
                    .enabled(free_move.enabled(state))
                    .build()
                {
                    actions.push(free_move);
                }
            } else {
                let _ = ui.menu_item("Free Move");
            }
            let _ = ui.menu_item("Free Rotate");
            let _ = ui.menu_item("Representation");
            if let Some(occ) = selected_occ.as_ref() {
                if ui
                    .menu_item_config("Visibility")
                    .selected(!occ.hidden)
                    .build()
                {
                    actions.push(GuiShellAction::BrowserChoice {
                        document,
                        choice: GuiBrowserChoice::SetOccurrenceVisible {
                            path: occ.path.clone(),
                            visible: occ.hidden,
                        },
                    });
                }
                if ui
                    .menu_item_config("Grounded")
                    .selected(occ.grounded)
                    .build()
                {
                    actions.push(GuiShellAction::BrowserChoice {
                        document,
                        choice: GuiBrowserChoice::SetOccurrenceGrounded {
                            path: occ.path.clone(),
                            grounded: !occ.grounded,
                        },
                    });
                }
                if ui
                    .menu_item_config("Enabled")
                    .selected(!occ.disabled)
                    .build()
                {
                    actions.push(GuiShellAction::BrowserChoice {
                        document,
                        choice: GuiBrowserChoice::SetOccurrenceEnabled {
                            path: occ.path.clone(),
                            enabled: occ.disabled,
                        },
                    });
                }
                if ui
                    .menu_item_config("Suppress")
                    .selected(occ.suppressed)
                    .build()
                {
                    actions.push(GuiShellAction::BrowserChoice {
                        document,
                        choice: GuiBrowserChoice::SetOccurrenceSuppressed {
                            path: occ.path.clone(),
                            suppressed: !occ.suppressed,
                        },
                    });
                }
            }
            ui.separator();
            let _ = ui.menu_item("Instance Properties");
            if ui
                .menu_item_config("iProperties")
                .enabled(GuiShellAction::OpenIProperties.enabled(state))
                .build()
            {
                actions.push(GuiShellAction::OpenIProperties);
            }
            let _ = ui.menu_item("AEC Properties");
        });

    let spacing = ui.clone_style().item_spacing[1];
    ui.set_cursor_pos([origin[0], origin[1] + standard_size[1] + spacing]);
    draw_occurrence_radial_ring(ui, state, selected_occ.as_ref(), document, actions);
}

fn draw_occurrence_radial_ring(
    ui: &Ui,
    state: &GuiCommandState,
    selected_occ: Option<&crate::GuiBrowserOccurrence>,
    document: u64,
    actions: &mut Vec<GuiShellAction>,
) {
    let origin = ui.cursor_pos();
    let ring_w = 240.0_f32;
    let ring_h = 148.0_f32;
    let cx = origin[0] + ring_w * 0.5;
    let cy = origin[1] + ring_h * 0.5;
    let rx = 74.0_f32;
    let ry = 48.0_f32;
    let slots: [(&str, f32, f32); 8] = [
        ("Open", 0.0, -1.0),
        ("Measure", 0.75, -0.65),
        ("Constraint", 1.0, 0.0),
        ("Show Relationships", 0.75, 0.65),
        ("Visibility", 0.0, 1.0),
        ("Find in Browser", -0.75, 0.65),
        ("Undo", -1.0, 0.0),
        ("Edit", -0.75, -0.65),
    ];
    for (label, dx, dy) in slots {
        let size = ui.calc_text_size(label);
        let pad = ui.clone_style().frame_padding;
        let bw = size[0] + pad[0] * 2.0;
        let bh = size[1] + pad[1] * 2.0;
        let px = (cx + dx * rx - bw * 0.5).max(origin[0]);
        let py = (cy + dy * ry - bh * 0.5).max(origin[1]);
        ui.set_cursor_pos([px, py]);
        if ui.button(label) {
            match label {
                "Measure" => {
                    actions.push(GuiShellAction::Inspect(GuiInspectAction::StartMeasure));
                    ui.close_current_popup();
                }
                "Undo" if GuiShellAction::Undo.enabled(state) => {
                    actions.push(GuiShellAction::Undo);
                    ui.close_current_popup();
                }
                "Visibility" => {
                    if let Some(occ) = selected_occ {
                        actions.push(GuiShellAction::BrowserChoice {
                            document,
                            choice: GuiBrowserChoice::SetOccurrenceVisible {
                                path: occ.path.clone(),
                                visible: occ.hidden,
                            },
                        });
                    }
                    ui.close_current_popup();
                }
                _ => ui.close_current_popup(),
            }
        }
    }
    ui.set_cursor_pos([origin[0], origin[1] + ring_h]);
}

/// Draw the floating Select Other candidate control when active on an assembly document.
pub(crate) fn draw_select_other_control(
    ui: &Ui,
    state: &GuiCommandState,
    area: WorkspaceArea,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(select_other) = state
        .browser
        .as_ref()
        .and_then(|browser| browser.assembly_select_other.as_ref())
        .filter(|so| so.control_open && !so.candidates.is_empty())
    else {
        return;
    };
    let document = state.document.unwrap_or(0);
    let pos = [
        (area.left + area.right) * 0.5 - 90.0,
        (area.top + area.bottom) * 0.5 - 90.0,
    ];
    let flags = WindowFlags::NO_TITLE_BAR
        | WindowFlags::NO_RESIZE
        | WindowFlags::NO_MOVE
        | WindowFlags::NO_SAVED_SETTINGS
        | WindowFlags::ALWAYS_AUTO_RESIZE;
    let _bg = ui.push_style_color(StyleColor::WindowBg, [0.16, 0.17, 0.20, 0.96]);
    ui.window(SELECT_OTHER_WINDOW)
        .position(pos, Condition::Always)
        .flags(flags)
        .build(|| draw_select_other_body(ui, document, select_other, actions));
}

fn draw_select_other_body(
    ui: &Ui,
    document: u64,
    select_other: &GuiAssemblySelectOther,
    actions: &mut Vec<GuiShellAction>,
) {
    let active_label = select_other
        .candidates
        .get(select_other.active_index)
        .map(|(name, _)| name.as_str())
        .unwrap_or("");
    ui.text_disabled("Select Other");
    ui.same_line();
    let toggle_label = format!("{active_label} v##select-other-toggle");
    if ui.button(&toggle_label) {
        actions.push(GuiShellAction::BrowserChoice {
            document,
            choice: GuiBrowserChoice::SelectOtherToggleList,
        });
    }
    if select_other.list_open {
        ui.separator();
        for (index, (name, path)) in select_other.candidates.iter().enumerate() {
            let selected = index == select_other.active_index;
            let row_label = format!("{name}##select-other-candidate-{index}");
            if ui.selectable_config(&row_label).selected(selected).build() {
                actions.push(GuiShellAction::BrowserChoice {
                    document,
                    choice: GuiBrowserChoice::SelectOtherChoose(path.clone()),
                });
            }
        }
    }
}

const PART_SELECT_OTHER_WINDOW: &str = "##part-select-other-control";

/// Draw the floating Precision Selection ("Select Other") box when a part click hits overlapping entities (#4364).
pub(crate) fn draw_part_select_other_control(
    ui: &Ui,
    state: &GuiCommandState,
    area: WorkspaceArea,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(select_other) = state
        .browser
        .as_ref()
        .and_then(|browser| browser.part_select_other.as_ref())
        .filter(|so| !so.candidates.is_empty())
    else {
        return;
    };
    let document = state.document.unwrap_or(0);
    let pos = [
        (area.left + area.right) * 0.5 - 100.0,
        (area.top + area.bottom) * 0.5 - 90.0,
    ];
    let flags = WindowFlags::NO_TITLE_BAR
        | WindowFlags::NO_RESIZE
        | WindowFlags::NO_MOVE
        | WindowFlags::NO_SAVED_SETTINGS
        | WindowFlags::ALWAYS_AUTO_RESIZE;
    let _bg = ui.push_style_color(StyleColor::WindowBg, [0.16, 0.17, 0.20, 0.96]);
    ui.window(PART_SELECT_OTHER_WINDOW)
        .position(pos, Condition::Always)
        .flags(flags)
        .build(|| draw_part_select_other_body(ui, document, select_other, actions));
}

fn draw_part_select_other_body(
    ui: &Ui,
    document: u64,
    select_other: &crate::GuiPartSelectOther,
    actions: &mut Vec<GuiShellAction>,
) {
    ui.text_disabled("Select Other");
    ui.same_line();
    if ui.small_button("X##part-select-other-close") {
        actions.push(GuiShellAction::BrowserChoice {
            document,
            choice: GuiBrowserChoice::PartSelectOtherDismiss,
        });
    }
    ui.separator();
    for (index, label) in select_other.candidates.iter().enumerate() {
        let selected = index == select_other.active_index;
        let row_label = format!("{label}##part-select-other-{index}");
        if ui.selectable_config(&row_label).selected(selected).build() {
            actions.push(GuiShellAction::BrowserChoice {
                document,
                choice: GuiBrowserChoice::PartSelectOtherChoose(index),
            });
        }
    }
}
