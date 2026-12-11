// SPDX-License-Identifier: GPL-2.0-only
//! Interpolation-spline context menu rows, tension dialog, and placement overlays.
#[path = "spline_cv.rs"]
mod cv;
use crate::{GuiCommandState, GuiShellAction};
pub use cv::{
    GuiCloseLoopMessagePref, GuiCvSplineCurveContext, GuiCvSplinePointContext, GuiSplineCvState,
};
use imgui::Ui;
use oblikovati_api::types::{
    SPLINE_FIT_CHORD, SPLINE_FIT_SMOOTH, SPLINE_FIT_SWEET, SplineFitMethod,
};
use oblikovati_foundation::SketchLocalEntityId as SketchEntityId;

/// Curve-level interpolation spline properties exposed in the sketch context menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiSplineCurveContext {
    pub closed: bool,
    pub fit_method: SplineFitMethod,
    pub tension: u8,
}

/// Fit-point or handle-level interpolation spline properties exposed in the sketch context menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiSplinePointContext {
    pub parent: SketchEntityId,
    pub fit_index: usize,
    pub handle_active: bool,
    pub curvature: bool,
    pub flat: bool,
    pub has_constraints: bool,
    pub is_handle_selection: bool,
}

/// Spline-specific context state attached to `GuiSketchContext`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GuiSplineContext {
    pub curve: Option<GuiSplineCurveContext>,
    pub point: Option<GuiSplinePointContext>,
    pub cv_curve: Option<GuiCvSplineCurveContext>,
    pub cv_point: Option<GuiCvSplinePointContext>,
    pub cv_polygon_candidate: Option<(SketchEntityId, usize)>,
}

/// Transient Spline Tension dialog state owned by the desktop owner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiSplineTensionDialog {
    pub token: u64,
    pub applied: u8,
    pub preview: u8,
}

/// Transient Spline Interpolation placement overlay (green check mini-toolbar & failure modal).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuiSplinePlacementOverlay {
    pub can_accept: bool,
    pub anchor_pixel: Option<[i32; 2]>,
    pub error_message: Option<String>,
}

/// Actions emitted by spline menus, tension dialog, pick chooser, and placement overlays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSplineAction {
    AcceptPlacement,
    DismissPlacementError,
    ToggleClosed {
        context: u64,
    },
    SetFitMethod {
        context: u64,
        method: SplineFitMethod,
    },
    OpenTension {
        context: u64,
    },
    PreviewTension {
        dialog: u64,
        value: u8,
    },
    DefaultTension {
        dialog: u64,
    },
    AcceptTension {
        dialog: u64,
    },
    CancelTension {
        dialog: u64,
    },
    StartInsertPoint {
        context: u64,
    },
    ConvertToCv {
        context: u64,
    },
    ToggleHandle {
        context: u64,
    },
    SetHandleCurvature {
        context: u64,
    },
    SetHandleFlat {
        context: u64,
    },
    ResetHandle {
        context: u64,
    },
    DeleteHandleConstraints {
        context: u64,
    },
    SelectPickCandidate {
        entity: Option<SketchEntityId>,
        handle: Option<(SketchEntityId, usize)>,
    },
    SelectPolygonPickCandidate {
        parent: SketchEntityId,
        segment_index: usize,
    },
    ConvertToInterpolation {
        context: u64,
    },
    StartInsertVertex {
        context: u64,
    },
    TogglePolygonVisibility {
        context: u64,
    },
    OpenCloseLoop {
        context: u64,
    },
    SetCloseLoopPreference(GuiCloseLoopMessagePref),
    AcceptCloseLoopDialog,
    CancelCloseLoopDialog,
    TogglePlacementAutoproject,
    FinishInsertVertex,
    CancelInsertVertex,
    OpenProperties {
        context: u64,
    },
    CloseProperties,
}

impl GuiSplineAction {
    pub(crate) fn enabled(self, state: &GuiCommandState) -> bool {
        match self {
            Self::AcceptPlacement => state
                .spline_placement
                .as_ref()
                .is_some_and(|overlay| overlay.can_accept),
            Self::DismissPlacementError => state
                .spline_placement
                .as_ref()
                .is_some_and(|overlay| overlay.error_message.is_some()),
            Self::ToggleClosed { context }
            | Self::SetFitMethod { context, .. }
            | Self::OpenTension { context }
            | Self::StartInsertPoint { context }
            | Self::ConvertToCv { context } => state
                .sketch_context
                .as_ref()
                .is_some_and(|menu| menu.token == context && menu.spline.curve.is_some()),
            Self::ToggleHandle { context }
            | Self::SetHandleCurvature { context }
            | Self::SetHandleFlat { context } => state
                .sketch_context
                .as_ref()
                .is_some_and(|menu| menu.token == context && menu.spline.point.is_some()),
            Self::ResetHandle { context } => state.sketch_context.as_ref().is_some_and(|menu| {
                menu.token == context && menu.spline.point.is_some_and(|point| point.handle_active)
            }),
            Self::DeleteHandleConstraints { context } => {
                state.sketch_context.as_ref().is_some_and(|menu| {
                    menu.token == context
                        && menu.spline.point.is_some_and(|point| point.has_constraints)
                })
            }
            Self::PreviewTension { dialog, .. }
            | Self::DefaultTension { dialog }
            | Self::AcceptTension { dialog }
            | Self::CancelTension { dialog } => state
                .spline_tension
                .is_some_and(|view| view.token == dialog),
            Self::SelectPickCandidate { .. } | Self::SelectPolygonPickCandidate { .. } => {
                state.sketch_at_ready
            }
            Self::ConvertToInterpolation { context } | Self::OpenCloseLoop { context } => {
                state.sketch_context.as_ref().is_some_and(|menu| {
                    menu.token == context
                        && menu
                            .spline
                            .cv_curve
                            .is_some_and(|cv| !cv.is_polygon_segment)
                })
            }
            Self::StartInsertVertex { context } => state
                .sketch_context
                .as_ref()
                .is_some_and(|menu| menu.token == context && menu.spline.cv_curve.is_some()),
            Self::TogglePolygonVisibility { context } => {
                state.sketch_context.as_ref().is_some_and(|menu| {
                    menu.token == context
                        && (menu.spline.cv_curve.is_some() || menu.spline.cv_point.is_some())
                })
            }
            Self::SetCloseLoopPreference(_)
            | Self::AcceptCloseLoopDialog
            | Self::CancelCloseLoopDialog => state.spline_cv.close_loop_dialog.is_some(),
            Self::TogglePlacementAutoproject => state.spline_placement.is_some(),
            Self::FinishInsertVertex | Self::CancelInsertVertex => {
                state.spline_cv.insert_vertex_active
            }
            Self::OpenProperties { context } => state.sketch_context.as_ref().is_some_and(|menu| {
                menu.token == context
                    && (menu.spline.cv_curve.is_some() || menu.spline.cv_point.is_some())
            }),
            Self::CloseProperties => state.spline_cv.properties_open,
        }
    }
}

pub(super) fn cv_select_other_rows(
    ui: &Ui,
    context: &super::inspect::GuiSketchContext,
    actions: &mut Vec<GuiShellAction>,
) {
    cv::select_other_rows(ui, context, actions);
}

pub(super) fn context_menu(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    let Some(menu) = state.sketch_context.as_ref() else {
        return;
    };
    let context = menu.token;
    if let Some(curve) = menu.spline.curve {
        if ui.menu_item("Convert to CV Spline") {
            actions.push(GuiShellAction::SketchSpline(GuiSplineAction::ConvertToCv {
                context,
            }));
        }
        ui.menu("Fit Method", || {
            let options = [
                ("Standard", SPLINE_FIT_SMOOTH),
                ("Chord Length", SPLINE_FIT_CHORD),
                ("Minimum Energy", SPLINE_FIT_SWEET),
            ];
            for (label, method) in options {
                if ui
                    .menu_item_config(label)
                    .selected(curve.fit_method == method)
                    .build()
                {
                    actions.push(GuiShellAction::SketchSpline(
                        GuiSplineAction::SetFitMethod { context, method },
                    ));
                }
            }
        });
        if ui.menu_item("Insert Point") {
            actions.push(GuiShellAction::SketchSpline(
                GuiSplineAction::StartInsertPoint { context },
            ));
        }
        if ui
            .menu_item_config("Close Spline")
            .selected(curve.closed)
            .build()
        {
            actions.push(GuiShellAction::SketchSpline(
                GuiSplineAction::ToggleClosed { context },
            ));
        }
        if ui.menu_item("Spline Tension") {
            actions.push(GuiShellAction::SketchSpline(GuiSplineAction::OpenTension {
                context,
            }));
        }
        let _ = ui.menu_item("Reset All Handles");
    }
    if let Some(point) = menu.spline.point {
        if ui
            .menu_item_config("Activate Handle")
            .selected(point.handle_active)
            .build()
        {
            actions.push(GuiShellAction::SketchSpline(
                GuiSplineAction::ToggleHandle { context },
            ));
        }
        if point.handle_active && ui.menu_item("Reset Handle") {
            actions.push(GuiShellAction::SketchSpline(GuiSplineAction::ResetHandle {
                context,
            }));
        }
        if ui
            .menu_item_config("Curvature")
            .selected(point.curvature)
            .build()
        {
            actions.push(GuiShellAction::SketchSpline(
                GuiSplineAction::SetHandleCurvature { context },
            ));
        }
        if ui.menu_item_config("Flat").selected(point.flat).build() {
            actions.push(GuiShellAction::SketchSpline(
                GuiSplineAction::SetHandleFlat { context },
            ));
        }
        if point.has_constraints && ui.menu_item("Delete Constraints") {
            actions.push(GuiShellAction::SketchSpline(
                GuiSplineAction::DeleteHandleConstraints { context },
            ));
        }
    }
    cv::context_menu(ui, state, actions);
}

const TENSION_WINDOW: &str = "Spline Tension";
const COMPLETION_WINDOW: &str = "##spline-completion";
const ERROR_MODAL: &str = "Create Spline";

/// Draw the transient Spline Tension dialog, completion mini-toolbar, and creation error modal.
pub(crate) fn draw_overlays(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    draw_tension_dialog(ui, state, actions);
    draw_placement_overlays(ui, state, actions);
    cv::draw_overlays(ui, state, actions);
}

fn draw_tension_dialog(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    let Some(view) = state.spline_tension else {
        return;
    };
    let [width, height] = ui.io().display_size;
    let mut open = true;
    ui.window(TENSION_WINDOW)
        .position(
            [width * 0.5 - 160., height * 0.25],
            imgui::Condition::Appearing,
        )
        .size([320., 110.], imgui::Condition::Appearing)
        .collapsible(false)
        .opened(&mut open)
        .build(|| {
            ui.text("0");
            ui.same_line();
            ui.set_next_item_width(210.);
            let mut value = view.preview;
            ui.slider_config("##spline-tension-slider", 0_u8, 100)
                .display_format("")
                .flags(imgui::SliderFlags::NO_INPUT)
                .build(&mut value);
            if value != view.preview {
                actions.push(GuiShellAction::SketchSpline(
                    GuiSplineAction::PreviewTension {
                        dialog: view.token,
                        value,
                    },
                ));
            }
            ui.same_line();
            ui.text("100");
            let green = ui.push_style_color(imgui::StyleColor::Button, [0.16, 0.58, 0.24, 1.0]);
            if ui.button("OK##spline-tension-ok") {
                actions.push(GuiShellAction::SketchSpline(
                    GuiSplineAction::AcceptTension { dialog: view.token },
                ));
            }
            green.pop();
            ui.same_line();
            if ui.button("Default") {
                actions.push(GuiShellAction::SketchSpline(
                    GuiSplineAction::DefaultTension { dialog: view.token },
                ));
            }
            if ui.is_key_pressed_no_repeat(imgui::Key::Escape) {
                actions.push(GuiShellAction::SketchSpline(
                    GuiSplineAction::CancelTension { dialog: view.token },
                ));
            }
        });
    if !open {
        actions.push(GuiShellAction::SketchSpline(
            GuiSplineAction::CancelTension { dialog: view.token },
        ));
    }
}

fn draw_placement_overlays(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    let Some(overlay) = state.spline_placement.as_ref() else {
        return;
    };
    if overlay.can_accept {
        let [width, height] = ui.io().display_size;
        let pos = overlay
            .anchor_pixel
            .map_or([width * 0.5 + 40., height * 0.5 - 40.], |[x, y]| {
                [
                    (x as f32 + 24.).clamp(16., width - 90.),
                    (y as f32 - 36.).clamp(16., height - 50.),
                ]
            });
        ui.window(COMPLETION_WINDOW)
            .position(pos, imgui::Condition::Always)
            .always_auto_resize(true)
            .title_bar(false)
            .no_decoration()
            .build(|| {
                let green = ui.push_style_color(imgui::StyleColor::Button, [0.16, 0.58, 0.24, 1.0]);
                if ui.button("OK##spline-complete") {
                    actions.push(GuiShellAction::SketchSpline(
                        GuiSplineAction::AcceptPlacement,
                    ));
                }
                green.pop();
            });
    }
    if let Some(message) = overlay.error_message.as_ref() {
        ui.open_popup(ERROR_MODAL);
        ui.modal_popup_config(ERROR_MODAL)
            .always_auto_resize(true)
            .build(|| {
                ui.text(message);
                ui.separator();
                if ui.button("Cancel") {
                    actions.push(GuiShellAction::SketchSpline(
                        GuiSplineAction::DismissPlacementError,
                    ));
                    ui.close_current_popup();
                }
            });
    }
}
