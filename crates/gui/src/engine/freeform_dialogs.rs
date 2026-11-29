// SPDX-License-Identifier: GPL-2.0-only
//! Bundled dockable dialogs for Part Freeform commands (#3918).
use crate::{GuiCommandState, GuiShellAction, icons::GuiRibbonIcons};

#[derive(Default)]
pub(super) struct FreeformDialogs {
    pub(super) freeform_box: crate::freeform_box_dialog::FreeformBoxDialog,
    pub(super) freeform_sphere: crate::freeform_sphere_dialog::FreeformSphereDialog,
    pub(super) freeform_cylinder: crate::freeform_cylinder_dialog::FreeformCylinderDialog,
    pub(super) freeform_torus: crate::freeform_torus_dialog::FreeformTorusDialog,
    pub(super) freeform_quadball: crate::freeform_quadball_dialog::FreeformQuadballDialog,
    pub(super) freeform_plane: crate::freeform_plane_dialog::FreeformPlaneDialog,
    pub(super) freeform_face: crate::freeform_face_dialog::FreeformFaceDialog,
    pub(super) freeform_edit_form: crate::freeform_edit_form_dialog::FreeformEditFormDialog,
    pub(super) freeform_symmetry: crate::freeform_symmetry_dialog::FreeformSymmetryDialog,
}

impl FreeformDialogs {
    pub(super) fn register_dockables(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        self.freeform_box.register_dockable(registry)?;
        self.freeform_sphere.register_dockable(registry)?;
        self.freeform_cylinder.register_dockable(registry)?;
        self.freeform_torus.register_dockable(registry)?;
        self.freeform_quadball.register_dockable(registry)?;
        self.freeform_plane.register_dockable(registry)?;
        self.freeform_face.register_dockable(registry)?;
        self.freeform_edit_form.register_dockable(registry)?;
        self.freeform_symmetry.register_dockable(registry)
    }

    pub(super) fn synchronize(
        &mut self,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.freeform_symmetry.synchronize(state, actions);
    }

    pub(super) fn status_prompt(&self) -> Option<&'static str> {
        self.freeform_face
            .status_prompt()
            .or_else(|| self.freeform_symmetry.status_prompt())
    }

    pub(super) fn open(
        &mut self,
        state: &GuiCommandState,
        action: &GuiShellAction,
        actions: &mut Vec<GuiShellAction>,
    ) -> bool {
        match action {
            GuiShellAction::FreeformBox(crate::GuiFreeformBoxAction::Open) => {
                self.freeform_sphere.close(actions);
                self.freeform_box.open(state, actions);
            }
            GuiShellAction::FreeformSphere(crate::GuiFreeformSphereAction::Open) => {
                self.freeform_box.close(actions);
                self.freeform_sphere.open(state, actions);
            }
            GuiShellAction::FreeformCylinder(crate::GuiFreeformCylinderAction::Open) => {
                self.freeform_cylinder.open(state, actions);
            }
            GuiShellAction::FreeformTorus(crate::GuiFreeformTorusAction::Open) => {
                self.freeform_torus.open(state, actions);
            }
            GuiShellAction::FreeformQuadball(crate::GuiFreeformQuadballAction::Open) => {
                self.freeform_quadball.open(state, actions);
            }
            GuiShellAction::FreeformPlane(crate::GuiFreeformPlaneAction::Open) => {
                self.freeform_plane.open(state, actions);
            }
            GuiShellAction::FreeformFace(crate::GuiFreeformFaceAction::Open) => {
                self.freeform_face.open(state);
            }
            GuiShellAction::Freeform(crate::GuiFreeformAction::OpenEditForm) => {
                self.freeform_edit_form.open(state, actions);
            }
            GuiShellAction::Freeform(crate::GuiFreeformAction::OpenSymmetry) => {
                self.freeform_symmetry.open(state, actions);
            }
            _ => return false,
        }
        true
    }

    pub(super) fn close_all(&mut self, actions: &mut Vec<GuiShellAction>) {
        self.freeform_box.close(actions);
        self.freeform_sphere.close(actions);
        self.freeform_cylinder.close(actions);
        self.freeform_torus.close(actions);
        self.freeform_quadball.close(actions);
        self.freeform_plane.close(actions);
        self.freeform_face.close(actions);
        self.freeform_edit_form.close(actions);
        self.freeform_symmetry.close(actions);
    }

    pub(super) fn draw(
        &mut self,
        ui: &imgui::Ui,
        commands: &GuiCommandState,
        ctx: (
            crate::application::document_creation::workspaces::WorkspaceArea,
            &GuiRibbonIcons,
        ),
        selected: &mut Vec<GuiShellAction>,
    ) {
        self.freeform_box.panel(ui, commands, ctx, selected);
        self.freeform_sphere.panel(ui, commands, ctx, selected);
        self.freeform_cylinder.panel(ui, commands, ctx, selected);
        self.freeform_torus.panel(ui, commands, ctx, selected);
        self.freeform_quadball.panel(ui, commands, ctx, selected);
        self.freeform_plane.panel(ui, commands, ctx, selected);
        self.freeform_face.panel(ui, commands, ctx, selected);
        self.freeform_edit_form.panel(ui, commands, ctx, selected);
        self.freeform_symmetry.panel(ui, commands, ctx, selected);
    }
}
