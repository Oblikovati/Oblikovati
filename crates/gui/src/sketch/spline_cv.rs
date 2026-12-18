// SPDX-License-Identifier: GPL-2.0-only
//! Control-vertex spline context menu rows, Close Loop dialog, creation menu, and Insert Vertex menu.
use super::GuiSplineAction;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_model::sketch::SketchEntityId;

/// Curve- or polygon-segment-level control-vertex spline properties in the sketch context menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiCvSplineCurveContext {
    pub polygon_visible: bool,
    pub is_polygon_segment: bool,
}

/// Control-vertex point properties in the sketch context menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiCvSplinePointContext {
    pub parent: SketchEntityId,
    pub polygon_visible: bool,
}

/// Message-suppression preference shown in the Close Loop instruction dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiCloseLoopMessagePref {
    #[default]
    AlwaysShow,
    OncePerOperation,
    SuppressSession,
    SuppressForever,
}

impl GuiCloseLoopMessagePref {
    pub const ALL: [Self; 4] = [
        Self::AlwaysShow,
        Self::OncePerOperation,
        Self::SuppressSession,
        Self::SuppressForever,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::AlwaysShow => "Always show this message",
            Self::OncePerOperation => "Once per operation",
            Self::SuppressSession => "Suppress this session",
            Self::SuppressForever => "Suppress forever",
        }
    }
}

/// Transient control-vertex spline UI state owned by `DesktopOwner`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GuiSplineCvState {
    pub close_loop_dialog: Option<GuiCloseLoopMessagePref>,
    pub insert_vertex_active: bool,
    pub insert_vertex_chooser_visible: bool,
    pub placement_autoproject: bool,
    pub properties_open: bool,
}

const CLOSE_LOOP_MODAL: &str = "Close Loop";
const CREATION_MENU: &str = "##spline-creation-menu";
const INSERT_VERTEX_MENU: &str = "##spline-insert-vertex-menu";

pub(super) fn select_other_rows(
    ui: &Ui,
    context: &super::super::inspect::GuiSketchContext,
    actions: &mut Vec<GuiShellAction>,
) {
    if let Some((parent, segment_index)) = context.spline.cv_polygon_candidate
        && ui.menu_item("Curve##cv-polygon-candidate")
    {
        actions.push(GuiShellAction::SketchSpline(
            GuiSplineAction::SelectPolygonPickCandidate {
                parent,
                segment_index,
            },
        ));
    }
}

pub(super) fn context_menu(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    let Some(menu) = state.sketch_context.as_ref() else {
        return;
    };
    let context = menu.token;
    if let Some(cv) = menu.spline.cv_curve {
        if ui.menu_item("Insert Vertex") {
            actions.push(GuiShellAction::SketchSpline(
                GuiSplineAction::StartInsertVertex { context },
            ));
        }
        if !cv.is_polygon_segment {
            if ui.menu_item("Convert to Interpolation") {
                actions.push(GuiShellAction::SketchSpline(
                    GuiSplineAction::ConvertToInterpolation { context },
                ));
            }
            if ui.menu_item("Close Loop") {
                actions.push(GuiShellAction::SketchSpline(
                    GuiSplineAction::OpenCloseLoop { context },
                ));
            }
        }
        if ui
            .menu_item_config("Polygon Visibility")
            .selected(cv.polygon_visible)
            .build()
        {
            actions.push(GuiShellAction::SketchSpline(
                GuiSplineAction::TogglePolygonVisibility { context },
            ));
        }
        if ui.menu_item("Properties") {
            actions.push(GuiShellAction::SketchSpline(
                GuiSplineAction::OpenProperties { context },
            ));
        }
    }
    if let Some(pt) = menu.spline.cv_point {
        if ui
            .menu_item_config("Polygon Visibility")
            .selected(pt.polygon_visible)
            .build()
        {
            actions.push(GuiShellAction::SketchSpline(
                GuiSplineAction::TogglePolygonVisibility { context },
            ));
        }
        if ui.menu_item("Properties") {
            actions.push(GuiShellAction::SketchSpline(
                GuiSplineAction::OpenProperties { context },
            ));
        }
    }
}

pub(super) fn draw_overlays(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    draw_close_loop_dialog(ui, state, actions);
    draw_properties_dialog(ui, state, actions);
    draw_creation_menu(ui, state, actions);
    draw_insert_vertex_menu(ui, state, actions);
}

fn draw_properties_dialog(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    if !state.spline_cv.properties_open {
        return;
    }
    let [width, height] = ui.io().display_size;
    let mut open = true;
    ui.window("Geometry Properties")
        .position(
            [width * 0.5 - 160., height * 0.25],
            imgui::Condition::Appearing,
        )
        .size([320., 210.], imgui::Condition::Appearing)
        .collapsible(false)
        .opened(&mut open)
        .build(|| {
            ui.text("Line Color: Default");
            ui.text("Line Type: Default");
            ui.text("Line Weight: Default");
            let mut scale = false;
            let _ = crate::accessibility::checkbox(ui, "Scale", &mut scale, true);
            ui.same_line();
            let _dis = ui.begin_disabled(true);
            let mut val = "1.00".to_owned();
            ui.set_next_item_width(80.);
            ui.input_text("##scale-val", &mut val).build();
            crate::accessibility::record_input(ui, "Scale value", false);
            drop(_dis);
            ui.separator();
            if crate::widget_abi::button(ui, "OK", [64., 24.])
                || crate::widget_abi::button(ui, "Cancel", [64., 24.])
            {
                actions.push(GuiShellAction::SketchSpline(
                    GuiSplineAction::CloseProperties,
                ));
            }
            ui.same_line();
            let _dis_apply = ui.begin_disabled(true);
            let _ = crate::widget_abi::button(ui, "Apply", [64., 24.]);
        });
    if !open {
        actions.push(GuiShellAction::SketchSpline(
            GuiSplineAction::CloseProperties,
        ));
    }
}

fn draw_close_loop_dialog(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    let Some(pref) = state.spline_cv.close_loop_dialog else {
        return;
    };
    let [width, height] = ui.io().display_size;
    ui.window(CLOSE_LOOP_MODAL)
        .position(
            [width * 0.5 - 210., height * 0.3],
            imgui::Condition::Appearing,
        )
        .size([420., 175.], imgui::Condition::Appearing)
        .collapsible(false)
        .build(|| {
            ui.text_wrapped(
                "Select connected curves until the loop is closed. Use Ctrl-click to clear selections.",
            );
            ui.spacing();
            ui.set_next_item_width(260.);
            if let Some(_combo) = ui.begin_combo("##close-loop-pref", pref.label()) {
                for option in GuiCloseLoopMessagePref::ALL {
                    if ui
                        .selectable_config(option.label())
                        .selected(option == pref)
                        .build()
                    {
                        actions.push(GuiShellAction::SketchSpline(
                            GuiSplineAction::SetCloseLoopPreference(option),
                        ));
                    }
                }
            }
            ui.separator();
            if ui.button("OK") {
                actions.push(GuiShellAction::SketchSpline(
                    GuiSplineAction::AcceptCloseLoopDialog,
                ));
            }
            ui.same_line();
            if ui.button("Cancel") {
                actions.push(GuiShellAction::SketchSpline(
                    GuiSplineAction::CancelCloseLoopDialog,
                ));
            }
        });
}

fn draw_creation_menu(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    let Some(overlay) = state.spline_placement.as_ref() else {
        return;
    };
    if overlay.error_message.is_some() {
        return;
    }
    let over_panel = ui.is_window_hovered_with_flags(crate::widget_abi::over_any_panel());
    if !over_panel && ui.is_mouse_released(imgui::MouseButton::Right) {
        ui.open_popup(CREATION_MENU);
    }
    let Some(_popup) = ui.begin_popup(CREATION_MENU) else {
        return;
    };
    if ui.is_key_pressed(imgui::Key::Escape) {
        ui.close_current_popup();
        return;
    }
    if let Some(_snaps) = ui.begin_menu("Point Snaps")
        && ui
            .menu_item_config("Autoproject")
            .selected(state.spline_cv.placement_autoproject)
            .build()
    {
        actions.push(GuiShellAction::SketchSpline(
            GuiSplineAction::TogglePlacementAutoproject,
        ));
        ui.close_current_popup();
    }
    if ui
        .menu_item_config("Autoproject")
        .selected(state.spline_cv.placement_autoproject)
        .build()
    {
        actions.push(GuiShellAction::SketchSpline(
            GuiSplineAction::TogglePlacementAutoproject,
        ));
        ui.close_current_popup();
    }
}

fn draw_insert_vertex_menu(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    if !state.spline_cv.insert_vertex_active {
        return;
    }
    if state.spline_cv.insert_vertex_chooser_visible {
        let [width, height] = ui.io().display_size;
        ui.window("##insert-vertex-chooser")
            .position(
                [width * 0.5 + 30., height * 0.5],
                imgui::Condition::Appearing,
            )
            .always_auto_resize(true)
            .title_bar(false)
            .build(|| {
                ui.text("Curve (Sketch1)");
            });
    }
    let over_panel = ui.is_window_hovered_with_flags(crate::widget_abi::over_any_panel());
    if !over_panel && ui.is_mouse_released(imgui::MouseButton::Right) {
        ui.open_popup(INSERT_VERTEX_MENU);
    }
    let Some(_popup) = ui.begin_popup(INSERT_VERTEX_MENU) else {
        return;
    };
    if ui.is_key_pressed(imgui::Key::Escape) {
        ui.close_current_popup();
        return;
    }
    if ui.menu_item("OK") {
        actions.push(GuiShellAction::SketchSpline(
            GuiSplineAction::FinishInsertVertex,
        ));
        ui.close_current_popup();
    }
    if ui.menu_item("Cancel Esc") {
        actions.push(GuiShellAction::SketchSpline(
            GuiSplineAction::CancelInsertVertex,
        ));
        ui.close_current_popup();
    }
}
