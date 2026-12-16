// SPDX-License-Identifier: GPL-2.0-only
//! Modal Constraint Visibility filter dialog for 3D Sketch constraint glyphs.
use super::line_types::{GuiConstraintVisibilityFilters, GuiSpatialLineState};
use super::types::{GuiSpatialConstraintFilter, GuiSpatialSketchAction};
use crate::GuiShellAction;
use imgui::{Key, Ui};

pub(crate) const CONSTRAINT_VISIBILITY_TITLE: &str = "Constraint Visibility";

const COL_ONE: &[(&str, Option<GuiSpatialConstraintFilter>)] = &[
    (
        "Perpendicular",
        Some(GuiSpatialConstraintFilter::Perpendicular),
    ),
    ("Tangent", Some(GuiSpatialConstraintFilter::Tangent)),
    ("Coincident", Some(GuiSpatialConstraintFilter::Coincident)),
    ("Collinear", Some(GuiSpatialConstraintFilter::Collinear)),
    ("Horizontal", None),
    ("Parallel", Some(GuiSpatialConstraintFilter::Parallel)),
    ("Smooth (G2)", Some(GuiSpatialConstraintFilter::SmoothG2)),
];

const COL_TWO: &[(&str, Option<GuiSpatialConstraintFilter>)] = &[
    ("Concentric", None),
    ("Equal", Some(GuiSpatialConstraintFilter::Equal)),
    ("Vertical", None),
    ("Symmetric", Some(GuiSpatialConstraintFilter::Symmetric)),
    ("Fix", Some(GuiSpatialConstraintFilter::Fix)),
    ("Reference", Some(GuiSpatialConstraintFilter::Reference)),
    ("Pattern", None),
];

pub(crate) fn draw_constraint_visibility_dialog(
    ui: &Ui,
    line: &GuiSpatialLineState,
    actions: &mut Vec<GuiShellAction>,
) {
    let cv = line.constraint_visibility;
    if cv.open {
        ui.open_popup(CONSTRAINT_VISIBILITY_TITLE);
    }
    let Some(_modal) = ui
        .modal_popup_config(CONSTRAINT_VISIBILITY_TITLE)
        .always_auto_resize(true)
        .begin_popup()
    else {
        return;
    };
    if !cv.open {
        ui.close_current_popup();
        return;
    }
    crate::accessibility::record_dialog(ui, CONSTRAINT_VISIBILITY_TITLE);

    if crate::widget_abi::button(ui, "Select All", [88., 24.]) {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::ConstraintVisibilitySelectAll,
        ));
    }
    ui.same_line();
    if crate::widget_abi::button(ui, "Clear All", [88., 24.]) {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::ConstraintVisibilityClearAll,
        ));
    }

    ui.separator();

    ui.group(|| draw_filter_column(ui, COL_ONE, cv.draft, actions));
    ui.same_line_with_spacing(0.0, 24.0);
    ui.group(|| draw_filter_column(ui, COL_TWO, cv.draft, actions));

    ui.separator();

    if crate::widget_abi::button(ui, "OK", [68., 24.]) {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::AcceptConstraintVisibility,
        ));
        ui.close_current_popup();
    }
    ui.same_line();
    if crate::widget_abi::button(ui, "Cancel", [68., 24.])
        || ui.is_key_pressed_no_repeat(Key::Escape)
    {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::CancelConstraintVisibility,
        ));
        ui.close_current_popup();
    }
    ui.same_line();
    let apply_enabled = cv.apply_enabled();
    let _dis = ui.begin_disabled(!apply_enabled);
    if crate::widget_abi::button(ui, "Apply", [68., 24.]) {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::ApplyConstraintVisibility,
        ));
    }
    drop(_dis);
}

fn draw_filter_column(
    ui: &Ui,
    rows: &[(&str, Option<GuiSpatialConstraintFilter>)],
    draft: GuiConstraintVisibilityFilters,
    actions: &mut Vec<GuiShellAction>,
) {
    for &(label, filter) in rows {
        match filter {
            Some(kind) => {
                let mut checked = draft.is_checked(kind);
                if crate::accessibility::checkbox(ui, label, &mut checked, true) {
                    actions.push(GuiShellAction::SpatialSketch(
                        GuiSpatialSketchAction::ToggleConstraintVisibilityFilter(kind),
                    ));
                }
            }
            None => {
                let _dis = ui.begin_disabled(true);
                let mut off = false;
                let _ = crate::accessibility::checkbox(ui, label, &mut off, false);
                drop(_dis);
            }
        }
    }
}
