// SPDX-License-Identifier: GPL-2.0-only
//! Bundled dockable Freeform dialogs for `CreateFeatureDialogs` (#3918).
use crate::{GuiCommandState, GuiShellAction, icons::GuiRibbonIcons};

#[derive(Default)]
pub(super) struct FreeformCreateDialogs {
    pub(super) box_dialog: crate::freeform_box_dialog::FreeformBoxDialog,
    pub(super) sphere: crate::freeform_sphere_dialog::FreeformSphereDialog,
    pub(super) cylinder: crate::freeform_cylinder_dialog::FreeformCylinderDialog,
    pub(super) torus: crate::freeform_torus_dialog::FreeformTorusDialog,
    pub(super) quadball: crate::freeform_quadball_dialog::FreeformQuadballDialog,
    pub(super) plane: crate::freeform_plane_dialog::FreeformPlaneDialog,
    pub(super) face: crate::freeform_face_dialog::FreeformFaceDialog,
    pub(super) edit_form: crate::freeform_edit_form_dialog::FreeformEditFormDialog,
    pub(super) add_distance: crate::freeform_add_distance_dialog::FreeformAddDistanceDialog,
    pub(super) convert: crate::freeform_convert_dialog::FreeformConvertDialog,
}

impl FreeformCreateDialogs {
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
        self.edit_form.register_dockable(registry)?;
        self.add_distance.register_dockable(registry)?;
        self.convert.register_dockable(registry)
    }

    pub(super) fn status_prompt(&self) -> Option<&'static str> {
        self.face.status_prompt()
    }

    pub(super) fn try_open(
        &mut self,
        state: &GuiCommandState,
        action: &GuiShellAction,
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
            GuiShellAction::Freeform(crate::GuiFreeformAction::OpenEditForm) => {
                self.edit_form.open(state, actions);
            }
            GuiShellAction::Freeform(crate::GuiFreeformAction::AddDistance(
                crate::GuiFreeformAddDistanceAction::Open,
            )) => {
                self.add_distance.open(state, actions);
            }
            GuiShellAction::Freeform(crate::GuiFreeformAction::Convert(
                crate::GuiFreeformConvertAction::Open,
            )) => {
                self.convert.open(state, actions);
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
        self.edit_form.close(actions);
        self.add_distance.close(actions);
        self.convert.close(actions);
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
        self.box_dialog.panel(ui, commands, ctx, selected);
        self.sphere.panel(ui, commands, ctx, selected);
        self.cylinder.panel(ui, commands, ctx, selected);
        self.torus.panel(ui, commands, ctx, selected);
        self.quadball.panel(ui, commands, ctx, selected);
        self.plane.panel(ui, commands, ctx, selected);
        self.face.panel(ui, commands, ctx, selected);
        self.edit_form.panel(ui, commands, ctx, selected);
        self.add_distance.panel(ui, commands, ctx, selected);
        self.convert.panel(ui, commands, ctx, selected);
    }
}
