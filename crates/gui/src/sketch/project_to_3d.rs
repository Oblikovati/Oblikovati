// SPDX-License-Identifier: GPL-2.0-only
//! 2D Sketch Project to 3D Sketch dialog, status types, and Origin plane forwarding.
use crate::{
    GuiCommandState, GuiOriginPlaneKind, GuiShellAction, GuiSketchProjectGeometryAction,
    GuiSketchProjectGeometryMode,
};
use imgui::{Condition, StyleColor, Ui, WindowFlags};

/// Floating dialog title for the 2D Sketch Project to 3D Sketch command.
pub const PROJECT_TO_3D_DIALOG_TITLE: &str = "Project to 3D Sketch";

const ACTIVE_BG: [f32; 4] = [0.22, 0.44, 0.72, 1.0];

/// Selected target in the Project to 3D Sketch dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiProjectTo3dTarget {
    None,
    Face { count: usize },
    OriginPlane(GuiOriginPlaneKind),
}

/// Live state of the 2D Sketch Project to 3D Sketch dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiSketchProjectTo3dStatus {
    pub faces_selector_active: bool,
    pub target: GuiProjectTo3dTarget,
}

impl GuiSketchProjectTo3dStatus {
    /// Whether the OK button is enabled (at least one target face or workplane is selected).
    pub fn can_ok(self) -> bool {
        !matches!(
            self.target,
            GuiProjectTo3dTarget::None | GuiProjectTo3dTarget::Face { count: 0 }
        )
    }

    /// Badge text shown beside the Faces selector, if a target is selected.
    pub fn badge_text(self) -> Option<String> {
        match self.target {
            GuiProjectTo3dTarget::None | GuiProjectTo3dTarget::Face { count: 0 } => None,
            GuiProjectTo3dTarget::Face { count: 1 } => Some("1 Face".into()),
            GuiProjectTo3dTarget::Face { count } => Some(format!("{count} Faces")),
            GuiProjectTo3dTarget::OriginPlane(plane) => Some(plane.label().into()),
        }
    }
}

/// Render the compact Project to 3D Sketch dialog when active.
pub(crate) fn dialog(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    let Some(GuiSketchProjectGeometryMode::ProjectTo3d(status)) = state.sketch_project_geometry
    else {
        return;
    };
    if ui.is_key_pressed(imgui::Key::Escape) {
        actions.push(GuiShellAction::SketchProjectGeometry(
            GuiSketchProjectGeometryAction::ProjectTo3dCancel,
        ));
        return;
    }
    let flags =
        WindowFlags::ALWAYS_AUTO_RESIZE | WindowFlags::NO_COLLAPSE | WindowFlags::NO_SAVED_SETTINGS;
    ui.window(PROJECT_TO_3D_DIALOG_TITLE)
        .position([280.0, 120.0], Condition::FirstUseEver)
        .flags(flags)
        .build(|| {
            let _bg = status
                .faces_selector_active
                .then(|| ui.push_style_color(StyleColor::Button, ACTIVE_BG));
            if ui.button("Faces") {
                actions.push(GuiShellAction::SketchProjectGeometry(
                    GuiSketchProjectGeometryAction::ProjectTo3dSetFacesActive,
                ));
            }
            drop(_bg);
            if let Some(badge) = status.badge_text() {
                ui.same_line();
                ui.text(badge);
            }
            ui.separator();
            let can_ok = status.can_ok();
            let _disabled = ui.begin_disabled(!can_ok);
            if ui.button("OK") && can_ok {
                actions.push(GuiShellAction::SketchProjectGeometry(
                    GuiSketchProjectGeometryAction::ProjectTo3dConfirmOk,
                ));
            }
            drop(_disabled);
            ui.same_line();
            if ui.button("Cancel") {
                actions.push(GuiShellAction::SketchProjectGeometry(
                    GuiSketchProjectGeometryAction::ProjectTo3dCancel,
                ));
            }
        });
}

/// Forward an Origin workplane click from the Model Browser to active Project to 3D Sketch.
pub(crate) fn forward_origin_plane_pick(
    state: &GuiCommandState,
    plane: GuiOriginPlaneKind,
    actions: &mut Vec<GuiShellAction>,
) {
    if matches!(
        state.sketch_project_geometry,
        Some(GuiSketchProjectGeometryMode::ProjectTo3d(_))
    ) {
        actions.push(GuiShellAction::SketchProjectGeometry(
            GuiSketchProjectGeometryAction::ProjectTo3dPickOriginPlane(plane),
        ));
    }
}
