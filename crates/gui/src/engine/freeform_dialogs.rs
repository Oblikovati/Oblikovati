// SPDX-License-Identifier: GPL-2.0-only
//! Bundled Freeform creation and editing dialogs inside `CreateFeatureDialogs` (#3918).
use crate::{GuiCommandState, GuiFreeformAction, GuiFreeformSubdivideAction, GuiShellAction};
use crate::{application::document_creation::workspaces::WorkspaceArea, icons::GuiRibbonIcons};

#[derive(Default)]
pub(super) struct FreeformDialogs {
    pub(super) box_dialog: crate::freeform_box_dialog::FreeformBoxDialog,
    pub(super) sphere: crate::freeform_sphere_dialog::FreeformSphereDialog,
    pub(super) cylinder: crate::freeform_cylinder_dialog::FreeformCylinderDialog,
    pub(super) torus: crate::freeform_torus_dialog::FreeformTorusDialog,
    pub(super) quadball: crate::freeform_quadball_dialog::FreeformQuadballDialog,
    pub(super) plane: crate::freeform_plane_dialog::FreeformPlaneDialog,
    pub(super) face: crate::freeform_face_dialog::FreeformFaceDialog,
    pub(super) subdivide: crate::freeform_subdivide_dialog::FreeformSubdivideDialog,
}

impl FreeformDialogs {
    pub(super) fn register_dockables(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        self.box_dialog.register_dockable(registry)?;
        self.sphere.register_dockable(registry)?;
        self.cylinder.register_dockable(registry)?;
        self.torus.register_dockable(registry)?;
        self.quadball.register_dockable(registry)?;
        self.plane.register_dockable(registry)?;
        self.face.register_dockable(registry)?;
        self.subdivide.register_dockable(registry)
    }

    pub(super) fn status_prompt(&self) -> Option<&'static str> {
        self.face
            .status_prompt()
            .or_else(|| self.subdivide.status_prompt())
    }

    pub(super) fn open(
        &mut self,
        state: &GuiCommandState,
        action: GuiShellAction,
        actions: &mut Vec<GuiShellAction>,
    ) -> bool {
        match action {
            GuiShellAction::FreeformBox(crate::GuiFreeformBoxAction::Open) => {
                self.sphere.close(actions);
                self.box_dialog.open(state, actions);
            }
            GuiShellAction::FreeformSphere(crate::GuiFreeformSphereAction::Open) => {
                self.box_dialog.close(actions);
                self.sphere.open(state, actions);
            }
            GuiShellAction::FreeformCylinder(crate::GuiFreeformCylinderAction::Open) => {
                self.cylinder.open(state, actions);
            }
            GuiShellAction::FreeformTorus(crate::GuiFreeformTorusAction::Open) => {
                self.torus.open(state, actions);
            }
            GuiShellAction::FreeformQuadball(crate::GuiFreeformQuadballAction::Open) => {
                self.quadball.open(state, actions);
            }
            GuiShellAction::FreeformPlane(crate::GuiFreeformPlaneAction::Open) => {
                self.plane.open(state, actions);
            }
            GuiShellAction::FreeformFace(crate::GuiFreeformFaceAction::Open) => {
                self.face.open(state);
            }
            GuiShellAction::Freeform(GuiFreeformAction::Subdivide(
                GuiFreeformSubdivideAction::Open,
            )) => {
                self.subdivide.open(state, actions);
            }
            _ => return false,
        }
        true
    }

    pub(super) fn close_all(&mut self, actions: &mut Vec<GuiShellAction>) {
        self.box_dialog.close(actions);
        self.sphere.close(actions);
        self.cylinder.close(actions);
        self.torus.close(actions);
        self.quadball.close(actions);
        self.plane.close(actions);
        self.face.close(actions);
        self.subdivide.close(actions);
    }

    pub(super) fn draw(
        &mut self,
        ui: &imgui::Ui,
        commands: &GuiCommandState,
        (area, icons): (WorkspaceArea, &GuiRibbonIcons),
        selected: &mut Vec<GuiShellAction>,
    ) {
        self.box_dialog.panel(ui, commands, (area, icons), selected);
        self.sphere.panel(ui, commands, (area, icons), selected);
        self.cylinder.panel(ui, commands, (area, icons), selected);
        self.torus.panel(ui, commands, (area, icons), selected);
        self.quadball.panel(ui, commands, (area, icons), selected);
        self.plane.panel(ui, commands, (area, icons), selected);
        self.face.panel(ui, commands, (area, icons), selected);
        self.subdivide.panel(ui, commands, (area, icons), selected);
    }
}
