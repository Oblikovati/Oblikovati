// SPDX-License-Identifier: GPL-2.0-only
//! 2D Sketch Project Geometry actions, active command menu, context menu, and browser forwarding.
use super::project_dwg::{GuiProjectDwgSelectionMode, GuiSketchProjectDwgStatus};
use super::project_to_3d::GuiSketchProjectTo3dStatus;
use crate::{GuiCommandState, GuiOriginPlaneKind, GuiShellAction};
use imgui::Ui;
use oblikovati_model::{
    document_sketch::DocumentSketchId, feature::work_axis::WorkAxisReference,
    sketch::SketchEntityId,
};

/// Active mode of the 2D Sketch Project Geometry / Replace Reference / Project DWG / Flat Pattern / Project to 3D tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSketchProjectGeometryMode {
    Project,
    ReplaceReference,
    ProjectDwg(GuiSketchProjectDwgStatus),
    ProjectFlatPattern,
    ProjectTo3d(GuiSketchProjectTo3dStatus),
}

/// Diagnostic state shown when Project Cut Edges produces no output geometry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiCutEdgesDiagnostic {
    pub title: String,
    pub summary: String,
    pub detail: String,
    pub expanded: bool,
}

/// Interactive 2D Sketch Project Geometry, Project Cut Edges, Project Flat Pattern, and Project DWG actions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSketchProjectGeometryAction {
    Start,
    ProjectCutEdges,
    ProjectFlatPattern,
    ProjectDwgGeometry,
    ProjectTo3dSketch,
    ProjectTo3dSetFacesActive,
    ProjectTo3dPickOriginPlane(GuiOriginPlaneKind),
    ProjectTo3dConfirmOk,
    ProjectTo3dCancel,
    SelectProjected2dChild {
        sketch: DocumentSketchId,
        feature: SketchEntityId,
    },
    BreakProjected2dLink {
        sketch: DocumentSketchId,
        feature: SketchEntityId,
    },
    SetDwgSelectionMode(GuiProjectDwgSelectionMode),
    ToggleDwgOptionsMenu,
    ToggleDwgPin,
    ToggleDwgAutoFade,
    OpenProjectionFlyout,
    CloseProjectionFlyout,
    ToggleCutEdgesDiagnosticDetails,
    DismissCutEdgesDiagnostic,
    ConfirmOk,
    Cancel,
    PickOriginAxis(WorkAxisReference),
    PickOriginCenter,
    BreakLink {
        token: u64,
        entity: SketchEntityId,
    },
    StartReplaceReference {
        token: u64,
        entity: SketchEntityId,
    },
}

impl GuiSketchProjectGeometryAction {
    /// Whether this Project Geometry action can run in the current GUI state.
    pub fn enabled(self, state: &GuiCommandState) -> bool {
        match self {
            Self::Start
            | Self::ProjectCutEdges
            | Self::ProjectDwgGeometry
            | Self::ProjectTo3dSketch
            | Self::OpenProjectionFlyout => state.sketch_at_ready && !state.transaction_open,
            Self::ProjectFlatPattern => {
                state.sketch_at_ready
                    && !state.transaction_open
                    && crate::ribbon::active_sheet_metal(state)
            }
            Self::ProjectTo3dSetFacesActive
            | Self::ProjectTo3dPickOriginPlane(_)
            | Self::ProjectTo3dCancel => matches!(
                state.sketch_project_geometry,
                Some(GuiSketchProjectGeometryMode::ProjectTo3d(_))
            ),
            Self::ProjectTo3dConfirmOk => matches!(
                state.sketch_project_geometry,
                Some(GuiSketchProjectGeometryMode::ProjectTo3d(status)) if status.can_ok()
            ),
            Self::SelectProjected2dChild { .. } | Self::BreakProjected2dLink { .. } => {
                !state.transaction_open
            }
            Self::SetDwgSelectionMode(_)
            | Self::ToggleDwgOptionsMenu
            | Self::ToggleDwgPin
            | Self::ToggleDwgAutoFade => matches!(
                state.sketch_project_geometry,
                Some(GuiSketchProjectGeometryMode::ProjectDwg(_))
            ),
            Self::CloseProjectionFlyout => state.sketch_projection_flyout_open,
            Self::ToggleCutEdgesDiagnosticDetails | Self::DismissCutEdgesDiagnostic => {
                state.sketch_cut_edges_diagnostic.is_some()
            }
            Self::ConfirmOk | Self::Cancel => state.sketch_project_geometry.is_some(),
            Self::PickOriginAxis(_) | Self::PickOriginCenter => {
                state.sketch_project_geometry == Some(GuiSketchProjectGeometryMode::Project)
            }
            Self::BreakLink { token, entity } | Self::StartReplaceReference { token, entity } => {
                state.sketch_at_ready
                    && !state.transaction_open
                    && state.sketch_context.as_ref().is_some_and(|ctx| {
                        ctx.token == token && ctx.projected_entity == Some(entity)
                    })
            }
        }
    }
}

const MENU_ID: &str = "##project-geometry-command-menu";
const FLYOUT_ID: &str = "##project-geometry-flyout";

/// Render the Project Geometry / Project Cut Edges split flyout button in the sketch ribbon.
pub(crate) fn projection_flyout(
    ui: &Ui,
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    size: [f32; 2],
    actions: &mut Vec<GuiShellAction>,
) {
    let primary_action =
        GuiShellAction::SketchProjectGeometry(GuiSketchProjectGeometryAction::Start);
    let primary_size = crate::ribbon_split::primary_size(size);
    icons.command_button(
        ui,
        "Project Geometry",
        primary_action.clone(),
        state,
        primary_size,
        actions,
    );
    let enabled = primary_action.dispatchable(state);
    let disabled = ui.begin_disabled(!enabled);
    if crate::ribbon_split::trigger(ui, icons, FLYOUT_ID, size[1]) && enabled {
        ui.open_popup(FLYOUT_ID);
        actions.push(GuiShellAction::SketchProjectGeometry(
            GuiSketchProjectGeometryAction::OpenProjectionFlyout,
        ));
    }
    drop(disabled);
    if state.sketch_projection_flyout_open {
        ui.open_popup(FLYOUT_ID);
    }
    let Some(_popup) = ui.begin_popup(FLYOUT_ID) else {
        return;
    };
    if !state.sketch_projection_flyout_open {
        ui.close_current_popup();
        return;
    }
    if ui.is_key_pressed(imgui::Key::Escape) {
        actions.push(GuiShellAction::SketchProjectGeometry(
            GuiSketchProjectGeometryAction::CloseProjectionFlyout,
        ));
        ui.close_current_popup();
        return;
    }
    if ui.menu_item("Project Geometry") {
        actions.push(GuiShellAction::SketchProjectGeometry(
            GuiSketchProjectGeometryAction::CloseProjectionFlyout,
        ));
        actions.push(primary_action);
        ui.close_current_popup();
    }
    if ui.menu_item("Project Cut Edges") {
        actions.push(GuiShellAction::SketchProjectGeometry(
            GuiSketchProjectGeometryAction::CloseProjectionFlyout,
        ));
        actions.push(GuiShellAction::SketchProjectGeometry(
            GuiSketchProjectGeometryAction::ProjectCutEdges,
        ));
        ui.close_current_popup();
    }
    let flat_enabled = GuiSketchProjectGeometryAction::ProjectFlatPattern.enabled(state);
    if ui
        .menu_item_config("Project Flat Pattern")
        .enabled(flat_enabled)
        .build()
    {
        actions.push(GuiShellAction::SketchProjectGeometry(
            GuiSketchProjectGeometryAction::CloseProjectionFlyout,
        ));
        actions.push(GuiShellAction::SketchProjectGeometry(
            GuiSketchProjectGeometryAction::ProjectFlatPattern,
        ));
        ui.close_current_popup();
    }
    if ui.menu_item("Project DWG Geometry") {
        actions.push(GuiShellAction::SketchProjectGeometry(
            GuiSketchProjectGeometryAction::CloseProjectionFlyout,
        ));
        actions.push(GuiShellAction::SketchProjectGeometry(
            GuiSketchProjectGeometryAction::ProjectDwgGeometry,
        ));
        ui.close_current_popup();
    }
    if ui.menu_item("Project to 3D Sketch") {
        actions.push(GuiShellAction::SketchProjectGeometry(
            GuiSketchProjectGeometryAction::CloseProjectionFlyout,
        ));
        actions.push(GuiShellAction::SketchProjectGeometry(
            GuiSketchProjectGeometryAction::ProjectTo3dSketch,
        ));
        ui.close_current_popup();
    }
}

/// Render the no-output diagnostic dialog for Project Cut Edges when open.
pub(crate) fn cut_edges_diagnostic_dialog(
    ui: &Ui,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(diag) = state.sketch_cut_edges_diagnostic.as_ref() else {
        return;
    };
    ui.window(&diag.title)
        .always_auto_resize(true)
        .collapsible(false)
        .build(|| {
            ui.text(&diag.summary);
            ui.separator();
            let toggle_label = if diag.expanded {
                "Hide Details <<"
            } else {
                "Details >>"
            };
            if ui.button(toggle_label) {
                actions.push(GuiShellAction::SketchProjectGeometry(
                    GuiSketchProjectGeometryAction::ToggleCutEdgesDiagnosticDetails,
                ));
            }
            ui.same_line();
            if ui.button("Cancel") {
                actions.push(GuiShellAction::SketchProjectGeometry(
                    GuiSketchProjectGeometryAction::DismissCutEdgesDiagnostic,
                ));
            }
            if diag.expanded {
                ui.separator();
                ui.text_wrapped(&diag.detail);
                ui.text_wrapped(&diag.summary);
            }
        });
}

/// Render the active Project Geometry marking/context menu when right-clicking over the canvas.
pub(crate) fn command_menu(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    if state.sketch_project_geometry.is_none()
        || matches!(
            state.sketch_project_geometry,
            Some(GuiSketchProjectGeometryMode::ProjectTo3d(_))
        )
    {
        return;
    }
    let over_panel = ui.is_window_hovered_with_flags(crate::widget_abi::over_any_panel());
    if !over_panel && ui.is_mouse_released(imgui::MouseButton::Right) {
        ui.open_popup(MENU_ID);
    }
    let Some(_popup) = ui.begin_popup(MENU_ID) else {
        return;
    };
    let confirm_label = if state.sketch_project_geometry
        == Some(GuiSketchProjectGeometryMode::ProjectFlatPattern)
    {
        "Done"
    } else {
        "OK"
    };
    if ui.menu_item(confirm_label) {
        actions.push(GuiShellAction::SketchProjectGeometry(
            GuiSketchProjectGeometryAction::ConfirmOk,
        ));
    }
    if ui.menu_item("Cancel") {
        actions.push(GuiShellAction::SketchProjectGeometry(
            GuiSketchProjectGeometryAction::Cancel,
        ));
    }
}

/// Render Break Link and Replace Reference rows in the sketch entity context menu.
pub(crate) fn context_menu_rows(
    ui: &Ui,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(context) = &state.sketch_context else {
        return;
    };
    let Some(entity) = context.projected_entity else {
        return;
    };
    let break_action =
        GuiShellAction::SketchProjectGeometry(GuiSketchProjectGeometryAction::BreakLink {
            token: context.token,
            entity,
        });
    if ui
        .menu_item_config("Break Link")
        .enabled(break_action.enabled(state))
        .build()
    {
        actions.push(break_action);
    }
    let replace_action = GuiShellAction::SketchProjectGeometry(
        GuiSketchProjectGeometryAction::StartReplaceReference {
            token: context.token,
            entity,
        },
    );
    if ui
        .menu_item_config("Replace Reference")
        .enabled(replace_action.enabled(state))
        .build()
    {
        actions.push(replace_action);
    }
}

/// Forward an Origin browser row click to active 2D Sketch Project Geometry.
pub(crate) fn forward_origin_pick(
    state: &GuiCommandState,
    picked_axis: Option<WorkAxisReference>,
    row: usize,
    actions: &mut Vec<GuiShellAction>,
) {
    if state.sketch_project_geometry != Some(GuiSketchProjectGeometryMode::Project) {
        return;
    }
    if let Some(axis) = picked_axis {
        actions.push(GuiShellAction::SketchProjectGeometry(
            GuiSketchProjectGeometryAction::PickOriginAxis(axis),
        ));
    } else if *crate::browser::ORIGIN_ROWS.get(row).unwrap_or(&"") == "Center Point" {
        actions.push(GuiShellAction::SketchProjectGeometry(
            GuiSketchProjectGeometryAction::PickOriginCenter,
        ));
    }
}
