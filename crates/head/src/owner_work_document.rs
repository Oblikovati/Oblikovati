// SPDX-License-Identifier: GPL-2.0-only
//! Document lifecycle methods on the desktop work boundary.
macro_rules! desktop_document_work {
    () => {
        fn project_file_from_gui(
            &mut self,
            action: &oblikovati_gui::GuiProjectAction,
        ) -> Result<bool, String> {
            use oblikovati_gui::GuiProjectAction;
            let (request, result) = match action {
                GuiProjectAction::Create {
                    request,
                    workspace,
                    name,
                    library_roots,
                } => (
                    request,
                    self.files
                        .create_project_with_libraries(workspace, name, library_roots)
                        .map(|project| project.path.display().to_string())
                        .map_err(|cause| cause.to_string()),
                ),
                GuiProjectAction::Open { request, path } => {
                    (request, self.load_desktop_project(path))
                }
                GuiProjectAction::Activate { request, path } => {
                    (request, self.activate_desktop_project(path))
                }
                GuiProjectAction::Save {
                    request,
                    path,
                    name,
                    settings,
                } => (request, self.save_desktop_project(path, name, settings)),
            };
            self.project_file_result = Some((*request, result));
            Ok(true)
        }
        fn drawing_layout_from_gui(
            &mut self,
            request: &oblikovati_gui::GuiDrawingLayoutAction,
        ) -> Result<bool, String> {
            self.drawing_layout_action(request)
        }
        fn load_full_from_gui(&mut self, id: u64) -> Result<bool, String> {
            oblikovati_api::client::Client::new(self.document_host())
                .documents()
                .load_full(&oblikovati_api::wire::LoadFullDocumentArgs { id })
                .map_err(|cause| cause.to_string())?;
            Ok(true)
        }
        fn open_document_from_gui(
            &mut self,
            request: &oblikovati_api::wire::OpenDocumentArgs,
        ) -> Result<bool, String> {
            let _ = self.part_scenes.assembly_producer_mut().poll();
            if request.express
                && !request.full_document_name.is_empty()
                && !request.defer_content
                && !self.part_scenes.assembly_producer_mut().is_ready()
            {
                self.ensure_assembly_producer_started();
                self.pending_express_opens.push_back(request.clone());
                self.begin_document_loading(&request.full_document_name);
                return Ok(true);
            }
            self.complete_gui_open_document(request)
        }
        fn open_deferred_drawing_from_gui(&mut self, path: &str) -> Result<bool, String> {
            let document = self
                .document_host()
                .open_deferred_drawing_path(std::path::Path::new(path))
                .map_err(|cause| cause.to_string())?;
            self.begin_document_loading(path);
            self.note_recent_file(path);
            self.command_notice = Some(DesktopCommandNotice::DocumentOpened {
                document,
                path: path.to_owned(),
            });
            Ok(true)
        }
        fn close_document_from_gui(
            &mut self,
            request: &oblikovati_api::wire::CloseDocumentArgs,
        ) -> Result<bool, String> {
            let result = oblikovati_api::client::Client::new(self.document_host())
                .documents()
                .close(request)
                .map_err(|cause| cause.to_string())?;
            self.forget_document_windows(request.id);
            self.sketch_memory.curvature.forget_document(request.id);
            self.command_notice = Some(match super::commands::warning_details(result.warnings) {
                Some(detail) => DesktopCommandNotice::ClosedWithWarning {
                    document: request.id,
                    detail,
                },
                None => DesktopCommandNotice::DocumentClosed {
                    document: request.id,
                },
            });
            Ok(true)
        }
        fn take_initial_document_camera(
            &mut self,
        ) -> Result<Option<(u64, oblikovati_persistence::package::SavedDocumentCamera)>, String> {
            self.take_initial_document_camera_for_active()
        }
        fn initialized_camera_slots(&self) -> Vec<(u64, u64)> {
            self.initialized_document_camera_slots()
        }
        fn keep_document_cameras(
            &mut self,
            cameras: &[(u64, oblikovati_persistence::package::SavedDocumentCamera)],
        ) {
            self.stage_document_cameras(cameras);
        }
    };
}
