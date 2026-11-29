// SPDX-License-Identifier: GPL-2.0-only
//! Bundled Freeform dockable dialogs owned by `CreateFeatureDialogs` (#3918).
use crate::{GuiCommandState, GuiShellAction, icons::GuiRibbonIcons};

#[derive(Default)]
pub(super) struct FreeformDialogs {
    pub(super) r#box: crate::freeform_box_dialog::FreeformBoxDialog,
    pub(super) sphere: crate::freeform_sphere_dialog::FreeformSphereDialog,
    pub(super) cylinder: crate::freeform_cylinder_dialog::FreeformCylinderDialog,
    pub(super) torus: crate::freeform_torus_dialog::FreeformTorusDialog,
    pub(super) quadball: crate::freeform_quadball_dialog::FreeformQuadballDialog,
    pub(super) plane: crate::freeform_plane_dialog::FreeformPlaneDialog,
    pub(super) face: crate::freeform_face_dialog::FreeformFaceDialog,
    pub(super) edit_form: crate::freeform_edit_form_dialog::FreeformEditFormDialog,
    pub(super) add_distance: crate::freeform_add_distance_dialog::FreeformAddDistanceDialog,
    pub(super) insert_edge: crate::freeform_insert_edge_dialog::FreeformInsertEdgeDialog,
}

impl FreeformDialogs {
    pub(super) fn register_dockables(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        self.r#box.register_dockable(registry)?;
        self.sphere.register_dockable(registry)?;
        self.cylinder.register_dockable(registry)?;
        self.torus.register_dockable(registry)?;
        self.quadball.register_dockable(registry)?;
        self.plane.register_dockable(registry)?;
        self.face.register_dockable(registry)?;
        self.edit_form.register_dockable(registry)?;
        self.add_distance.register_dockable(registry)?;
        self.insert_edge.register_dockable(registry)
    }

    pub(super) fn open(
        &mut self,
        state: &GuiCommandState,
        action: &GuiShellAction,
        actions: &mut Vec<GuiShellAction>,
    ) -> bool {
        match action {
            GuiShellAction::FreeformBox(crate::GuiFreeformBoxAction::Open) => {
                self.sphere.close(actions);
                self.r#box.open(state, actions);
            }
            GuiShellAction::FreeformSphere(crate::GuiFreeformSphereAction::Open) => {
                self.r#box.close(actions);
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
            GuiShellAction::Freeform(crate::GuiFreeformAction::InsertEdge(
                crate::GuiFreeformInsertEdgeAction::Open,
            )) => {
                self.insert_edge.open(state, actions);
            }
            _ => return false,
        }
        true
    }

    pub(super) fn close_all(&mut self, actions: &mut Vec<GuiShellAction>) {
        self.r#box.close(actions);
        self.sphere.close(actions);
        self.cylinder.close(actions);
        self.torus.close(actions);
        self.quadball.close(actions);
        self.plane.close(actions);
        self.face.close(actions);
        self.edit_form.close(actions);
        self.add_distance.close(actions);
        self.insert_edge.close(actions);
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
        self.r#box.panel(ui, commands, ctx, selected);
        self.sphere.panel(ui, commands, ctx, selected);
        self.cylinder.panel(ui, commands, ctx, selected);
        self.torus.panel(ui, commands, ctx, selected);
        self.quadball.panel(ui, commands, ctx, selected);
        self.plane.panel(ui, commands, ctx, selected);
        self.face.panel(ui, commands, ctx, selected);
        self.edit_form.panel(ui, commands, ctx, selected);
        self.add_distance.panel(ui, commands, ctx, selected);
        self.insert_edge.panel(ui, commands, ctx, selected);
    }
}
