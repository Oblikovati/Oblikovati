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
            if crate::accessibility::menu_item_enabled(ui, "Select Other...", can_select_other) {
                actions.push(GuiShellAction::BrowserChoice {
                    document,
                    choice: GuiBrowserChoice::SelectOtherOpen,
                });
                ui.close_current_popup();
            }
            ui.separator();
            let _ = crate::accessibility::menu_item(ui, "Open File Location");
            let _ = crate::accessibility::menu_item(ui, "Copy File Path");
            let _ = crate::accessibility::menu_item(ui, "Delete");
            ui.separator();
            if let Some(occ) = selected_occ.as_ref() {
                let free_move =
                    GuiShellAction::AssemblyPlacement(crate::GuiAssemblyPlacementAction::FreeMove(
                        crate::GuiAssemblyFreeMoveAction::StartForOccurrence(occ.path.clone()),
                    ));
                if crate::accessibility::menu_item_enabled(
                    ui,
                    "Free Move",
                    free_move.enabled(state),
                ) {
                    actions.push(free_move);
                }
            } else {
                let _ = crate::accessibility::menu_item(ui, "Free Move");
            }
            let _ = crate::accessibility::menu_item(ui, "Free Rotate");
            let _ = crate::accessibility::menu_item(ui, "Representation");
            if let Some(occ) = selected_occ.as_ref() {
                if crate::accessibility::menu_item_selected(ui, "Visibility", !occ.hidden) {
                    actions.push(GuiShellAction::BrowserChoice {
                        document,
                        choice: GuiBrowserChoice::SetOccurrenceVisible {
                            path: occ.path.clone(),
                            visible: occ.hidden,
                        },
                    });
                }
                if crate::accessibility::menu_item_selected(ui, "Grounded", occ.grounded) {
                    actions.push(GuiShellAction::BrowserChoice {
                        document,
                        choice: GuiBrowserChoice::SetOccurrenceGrounded {
                            path: occ.path.clone(),
                            grounded: !occ.grounded,
                        },
                    });
                }
                if crate::accessibility::menu_item_selected(ui, "Enabled", !occ.disabled) {
                    actions.push(GuiShellAction::BrowserChoice {
                        document,
                        choice: GuiBrowserChoice::SetOccurrenceEnabled {
                            path: occ.path.clone(),
                            enabled: occ.disabled,
                        },
                    });
                }
                if crate::accessibility::menu_item_selected(ui, "Suppress", occ.suppressed) {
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
            let _ = crate::accessibility::menu_item(ui, "Instance Properties");
            if crate::accessibility::menu_item_enabled(
                ui,
                "iProperties",
                GuiShellAction::OpenIProperties.enabled(state),
            ) {
                actions.push(GuiShellAction::OpenIProperties);
            }
            let _ = crate::accessibility::menu_item(ui, "AEC Properties");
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
        let clicked = ui.button(label);
        let enabled = label != "Undo" || GuiShellAction::Undo.enabled(state);
        crate::accessibility::record_button(ui, label, enabled);
        if clicked {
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
    let toggled = ui.button(&toggle_label);
    crate::accessibility::record_button(ui, &toggle_label, true);
    if toggled {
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
            let chosen = ui.selectable_config(&row_label).selected(selected).build();
            crate::accessibility::record_list_item(ui, name, true);
            if chosen {
                actions.push(GuiShellAction::BrowserChoice {
                    document,
                    choice: GuiBrowserChoice::SelectOtherChoose(path.clone()),
                });
            }
        }
    }
}
