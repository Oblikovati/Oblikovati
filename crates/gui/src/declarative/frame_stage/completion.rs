// SPDX-License-Identifier: GPL-2.0-only
//! The end of the frame: the owners follow the actions, and the dialogs and the surfaces of the
//! host come in front of all other windows.

use super::FrameStage;
use crate::GuiShellAction;
use crate::application::document_creation::workspaces::WorkspaceArea;
use crate::declarative::operation_dialogs::viewport_menu::ViewportMenuLook;
use crate::engine::frame_inputs::sketch_activation;

impl FrameStage<'_> {
    /// Return if a click of the ribbon stopped, because no model click followed it.
    pub(super) fn settle_actions(&mut self) -> bool {
        let cancelled_pick = self.ribbon.cancel_unrouted_model_pick(&self.actions);
        self.follow_home();
        self.panels
            .document_tabs
            .tiles
            .take_arrangement(&mut self.actions);
        self.state.workspaces.note_created(&self.actions);
        cancelled_pick
    }

    /// Home is left by actions that put a document in front of it.
    fn follow_home(&mut self) {
        for action in &self.actions {
            match action {
                GuiShellAction::ShowHome => self.panels.home.active = true,
                GuiShellAction::CloseDocumentWindow(_) if self.panels.home.reached_from_home => {
                    self.panels.home.active = true;
                }
                GuiShellAction::ActivateDocument(_)
                | GuiShellAction::ActivateWindow(_)
                | GuiShellAction::OpenDocument(_)
                | GuiShellAction::OpenDeferredDrawing(_)
                | GuiShellAction::CreateDocument(_)
                | GuiShellAction::CreateProjectTemplate(_)
                | GuiShellAction::LayoutComponent(crate::GuiLayoutAnswer::Accept)
                | GuiShellAction::NewPart => self.panels.home.active = false,
                _ => {}
            }
        }
    }

    /// Return if a popup is open, and if a double click in the sketch started an edit.
    pub(super) fn draw_dialogs(&mut self) -> (bool, bool) {
        let (popup_open, doubled) =
            sketch_activation(self.ui, self.request, &mut self.state.popup_was_open);
        if popup_open {
            self.panels.document_tabs.previews.showing = None;
        }
        self.draw_operation_dialogs();
        if self.request.commands.document_pictures_available {
            let previews = &mut self.panels.document_tabs.previews;
            previews.enqueue_picture(&mut self.actions);
        }
        (popup_open, doubled)
    }

    fn draw_operation_dialogs(&mut self) {
        let look = ViewportMenuLook {
            icons: self.icons,
            marking_menu_enabled: self.workspace.marking_menu_enabled,
            can_repeat_wheel: self.orientation.can_repeat_wheel(),
        };
        let is_open = self.surfaces.shows_materials();
        let dialogs = &mut self.surfaces.operation_dialogs;
        dialogs.show_materials(is_open);
        dialogs.keep_beside(self.ui, self.surfaces.property_panel.bounds());
        dialogs.draw(self.ui, self.request, &look, &mut self.actions);
        if self.surfaces.operation_dialogs.take_repeat_wheel_request() {
            self.orientation.repeat_wheel();
        }
    }

    pub(super) fn draw_surfaces(
        &mut self,
        front: WorkspaceArea,
        context: Option<&crate::DeclarativeFrameContext<'_>>,
    ) -> Vec<crate::DeclarativeGuiEvent> {
        let corner = [front.left, front.top];
        self.surfaces.property_panel.set_document_corner(corner);
        let view = [front.left, front.top, front.right, front.bottom];
        self.surfaces.viewport_legends.set_area(view);
        self.surfaces.addin_panels.set_area(view);
        let events = self.surfaces.draw_frame_surfaces(self.ui, context);
        crate::loading_modal::draw(self.ui, self.request);
        events
    }
}
