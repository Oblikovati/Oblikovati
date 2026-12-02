// SPDX-License-Identifier: GPL-2.0-only
//! Owner queue draining and asynchronous Express producer coordination (#4083).
use super::*;

fn request_needs_assembly_producer(method: &str, arguments: &[u8]) -> bool {
    if method != "documents.open" {
        return false;
    }
    serde_json::from_slice::<oblikovati_api::wire::OpenDocumentArgs>(arguments).is_ok_and(
        |request| {
            request.express && !request.full_document_name.is_empty() && !request.defer_content
        },
    )
}

impl_desktop_owner! {
    pub(super) fn ensure_assembly_producer_started(&mut self) {
        let caller = self.caller.clone();
        self.part_scenes.assembly_producer_mut().start(move || {
            let _ = caller.wake();
        });
    }

    pub(super) fn complete_gui_open_document(
        &mut self,
        request: &oblikovati_api::wire::OpenDocumentArgs,
    ) -> Result<bool, String> {
        let opened = oblikovati_api::client::Client::new(self.document_host())
            .documents()
            .open(request)
            .map_err(|cause| cause.to_string())?;
        self.begin_document_loading(&request.full_document_name);
        if let Ok(session) = self.files.workspace().session(opened.id) {
            self.sketch_memory.image.resolve_link =
                crate::owner::sketch_tools_gui::sketch_image::props::check_missing_linked_images(
                    session.snapshot(),
                    std::path::Path::new(&request.full_document_name),
                );
        }
        self.note_recent_file(&request.full_document_name);
        self.command_notice = Some(DesktopCommandNotice::DocumentOpened {
            document: opened.id,
            path: request.full_document_name.clone(),
        });
        Ok(true)
    }

    fn advance_pending_express_opens(&mut self) -> bool {
        let newly_ready = self.part_scenes.assembly_producer_mut().poll();
        if !self.part_scenes.assembly_producer_mut().is_ready() {
            return false;
        }
        let mut changed = newly_ready;
        while let Some(request) = self.pending_express_opens.pop_front() {
            if let Err(cause) = self.complete_gui_open_document(&request) {
                self.clear_document_loading_overlay();
                self.command_notice = Some(DesktopCommandNotice::AuthoringFailed { cause });
            }
            changed = true;
        }
        changed
    }

    pub(super) fn finish_owner_poll(
        &mut self,
        serviced: usize,
    ) -> Result<crate::HeadWorkStatus, String> {
        let express_changed = self.advance_pending_express_opens();
        let changed = self.factory.take_changed() || serviced != 0 || express_changed;
        let changed = self.synchronize_sketch_edit() || changed;
        let changed = self.synchronize_model_pick_cue() || changed;
        let changed = self.retire_stale_face_properties() || changed;
        let waiting_for_producer = self.part_scenes.assembly_producer_mut().is_pending();
        let queued = self.dispatch.pending().map_err(|error| error.to_string())?;
        let pending = if waiting_for_producer && serviced == 0 {
            false
        } else {
            queued != 0 || !self.pending_express_opens.is_empty()
        };
        let wake_after = (waiting_for_producer
            && (queued != 0 || !self.pending_express_opens.is_empty()))
        .then_some(std::time::Duration::from_millis(25));
        Ok(crate::HeadWorkStatus {
            changed,
            pending,
            wake_after,
        })
    }

    pub(super) fn drain_calls(
        &mut self,
        budget: usize,
        display: Option<&mut dyn oblikovati_automation::PartViewDisplayAccess>,
    ) -> Result<usize, String> {
        let _ = self.part_scenes.assembly_producer_mut().poll();
        let producer_ready = self.part_scenes.assembly_producer_mut().is_ready();
        let mut start_producer = false;
        let editing = self.sketch_inspection_edit();
        let host = owner_host::borrowed_host(
            &mut self.files,
            &mut self.guids,
            &self.version,
            &mut self.factory,
            &mut self.part_scenes,
            &self.sketch_construction,
            &mut self.window_captures,
        )
        .with_drawing_views(&self.drawing_projection_access)
        .with_sketch_edit(editing)
        .with_marking_menus(&mut self.marking_menus)
        .with_keymap(&mut self.keymap)
        .with_color_schemes(&mut self.color_schemes)
        .with_startup_projection(self.sketch_options.auto_project_origin);
        let host = match self.part_store.as_mut() {
            Some(store) => host.with_part_preferences(store.as_mut()),
            None => host,
        };
        let host = match self.marking_store.as_mut() {
            Some(store) => host.with_marking_store(store.as_mut()),
            None => host,
        };
        let host = match self.keymap_store.as_mut() {
            Some(store) => host.with_keymap_store(store.as_mut()),
            None => host,
        };
        let host = match &self.extrusion_access {
            Some(backend) => host.with_extrusion(backend),
            None => host,
        };
        let host = match &self.fillet_access {
            Some(backend) => host.with_fillet(backend),
            None => host,
        };
        let host = match &self.themes {
            Some(library) => host.with_themes(library),
            None => host,
        };
        let host = match display {
            Some(display) => host.with_part_view_display(display),
            None => host,
        };
        let ran = self
            .dispatch
            .drain_ready(budget, &host, |method, args| {
                if !producer_ready && request_needs_assembly_producer(method, args) {
                    start_producer = true;
                    return false;
                }
                true
            })
            .map_err(|error| error.to_string())?;
        if start_producer {
            self.ensure_assembly_producer_started();
        }
        Ok(ran)
    }
}
