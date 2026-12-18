// SPDX-License-Identifier: GPL-2.0-only
//! Floating Create Silhouette Curve definition dialog and update-error modal.
use super::line_types::GuiSpatialLineState;
use super::silhouette_types::GuiSpatialSilhouettePickMode;
use super::types::GuiSpatialSketchAction;
use crate::{GuiShellAction, application::document_creation::workspaces::WorkspaceArea};
use imgui::{StyleColor, Ui, WindowFlags};

pub(crate) const SILHOUETTE_DIALOG_TITLE: &str = "Create Silhouette Curve";
pub(crate) const SILHOUETTE_ERROR_TITLE: &str = "Silhouette Curve Update Error";

pub(crate) fn draw_silhouette_dialog(
    ui: &Ui,
    line: &GuiSpatialLineState,
    area: WorkspaceArea,
    actions: &mut Vec<GuiShellAction>,
) {
    let sil = &line.silhouette;
    if let Some(message) = &sil.update_error {
        draw_update_error_modal(ui, message, actions);
        return;
    }
    if !sil.active {
        return;
    }
    let pos = [area.left + 210.0, area.top + 84.0];
    crate::widget_abi::window_position(ui, pos, imgui::Condition::FirstUseEver);
    let flags =
        WindowFlags::ALWAYS_AUTO_RESIZE | WindowFlags::NO_SAVED_SETTINGS | WindowFlags::NO_COLLAPSE;
    let mut open = true;
    ui.window(SILHOUETTE_DIALOG_TITLE)
        .opened(&mut open)
        .flags(flags)
        .build(|| {
            crate::accessibility::record_dialog(ui, SILHOUETTE_DIALOG_TITLE);
            ui.text("Selection");
            draw_selector_row(
                ui,
                "Body",
                "##spatial-silhouette-body",
                sil.pick_mode == GuiSpatialSilhouettePickMode::Body,
                sil.body_name.as_deref().unwrap_or("Select Body"),
                GuiSpatialSilhouettePickMode::Body,
                actions,
            );
            draw_selector_row(
                ui,
                "Direction",
                "##spatial-silhouette-direction",
                sil.pick_mode == GuiSpatialSilhouettePickMode::Direction,
                sil.direction_label.as_deref().unwrap_or("Select Direction"),
                GuiSpatialSilhouettePickMode::Direction,
                actions,
            );
            ui.separator();
            ui.text("Exclusion");
            let faces_summary = match sil.excluded_face_count {
                0 => "Select Faces".to_owned(),
                1 => "1. Face".to_owned(),
                n => format!("{n} Faces"),
            };
            draw_selector_row(
                ui,
                "Faces",
                "##spatial-silhouette-faces",
                sil.pick_mode == GuiSpatialSilhouettePickMode::Faces,
                &faces_summary,
                GuiSpatialSilhouettePickMode::Faces,
                actions,
            );
            let mut straight = sil.exclude_straight_faces;
            if crate::accessibility::checkbox(ui, "Exclude straight faces", &mut straight, true) {
                actions.push(GuiShellAction::SpatialSketch(
                    GuiSpatialSketchAction::ToggleSilhouetteExcludeStraight,
                ));
            }
            let mut internal = sil.exclude_internal_faces;
            if crate::accessibility::checkbox(ui, "Exclude internal faces", &mut internal, true) {
                actions.push(GuiShellAction::SpatialSketch(
                    GuiSpatialSketchAction::ToggleSilhouetteExcludeInternal,
                ));
            }
            ui.separator();
            let _ok_disabled = ui.begin_disabled(!sil.can_ok);
            if crate::widget_abi::button(ui, "OK##spatial-silhouette-ok", [64., 24.]) {
                actions.push(GuiShellAction::SpatialSketch(
                    GuiSpatialSketchAction::CommitSilhouetteCurve { keep_open: false },
                ));
            }
            drop(_ok_disabled);
            ui.same_line();
            let _apply_disabled = ui.begin_disabled(!sil.can_apply);
            if crate::widget_abi::button(ui, "Apply##spatial-silhouette-apply", [64., 24.]) {
                actions.push(GuiShellAction::SpatialSketch(
                    GuiSpatialSketchAction::CommitSilhouetteCurve { keep_open: true },
                ));
            }
            drop(_apply_disabled);
            ui.same_line();
            if crate::widget_abi::button(ui, "Cancel##spatial-silhouette-cancel", [64., 24.]) {
                actions.push(GuiShellAction::SpatialSketch(
                    GuiSpatialSketchAction::CancelSilhouetteCurve,
                ));
            }
            ui.same_line();
            let _ = crate::widget_abi::button(ui, "?##spatial-silhouette-help", [24., 24.]);
        });
    if !open {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::CancelSilhouetteCurve,
        ));
    }
}

fn draw_selector_row(
    ui: &Ui,
    label: &str,
    id: &str,
    active: bool,
    summary: &str,
    mode: GuiSpatialSilhouettePickMode,
    actions: &mut Vec<GuiShellAction>,
) {
    let _active_color = active.then(|| {
        let color = ui.style_color(StyleColor::ButtonActive);
        crate::widget_abi::push_style_color(ui, StyleColor::Button, color)
    });
    let button_label = format!("{label}{id}");
    if crate::widget_abi::button(ui, &button_label, [84., 24.]) {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::SetSilhouettePickMode(mode),
        ));
    }
    drop(_active_color);
    ui.same_line();
    ui.text(summary);
    crate::accessibility::record_last_item(ui, crate::GuiAccessibleRole::StaticText, summary, true);
}

fn draw_update_error_modal(ui: &Ui, message: &str, actions: &mut Vec<GuiShellAction>) {
    ui.open_popup(SILHOUETTE_ERROR_TITLE);
    let Some(_modal) = ui
        .modal_popup_config(SILHOUETTE_ERROR_TITLE)
        .always_auto_resize(true)
        .begin_popup()
    else {
        return;
    };
    crate::accessibility::record_dialog(ui, SILHOUETTE_ERROR_TITLE);
    ui.text(message);
    crate::accessibility::record_last_item(ui, crate::GuiAccessibleRole::StaticText, message, true);
    ui.separator();
    if crate::widget_abi::button(ui, "Edit##spatial-silhouette-err-edit", [72., 26.]) {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::EditSilhouetteAfterError,
        ));
        ui.close_current_popup();
    }
    ui.same_line();
    if crate::widget_abi::button(ui, "Cancel##spatial-silhouette-err-cancel", [72., 26.]) {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::CancelSilhouetteCurve,
        ));
        ui.close_current_popup();
    }
}
