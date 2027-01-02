// SPDX-License-Identifier: GPL-2.0-only
//! The calls of the wire API go through the same runtime as the input of the window.

use super::DesktopRuntime;
use oblikovati_viewport::ViewportCapture;
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Dispatch any canonical wire method via [`DisplayHost`] (complete [`WorkspaceHost`] + viewport methods).
    ///
    /// # Example
    /// ```no_run
    /// let mut rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); let _ = rt.dispatch_wire("documents.list", b"{}", &mut || Err("none".into()));
    /// ```
    pub fn dispatch_wire(
        &mut self,
        method: &str,
        request: &[u8],
        capture: &mut dyn FnMut() -> Result<ViewportCapture, String>,
    ) -> Result<Vec<u8>, oblikovati_api::Error> {
        if method == oblikovati_api::wire::METHOD_SCRIPT_RUN {
            return self.dispatch_script_run(request, capture);
        }
        self.frame.wire_calls += 1;
        let before = self.status_message.clone();
        self.workspace.set_status_text(&before);
        if let Some(reply) = self.try_intercept_wire(method, request) {
            return reply;
        }
        let reply = self.call_wire_backend(method, request, capture)?;
        let reply = self.enrich_workspace_layout_reply(method, reply)?;
        self.finish_wire_call(method, &reply, &before);
        Ok(reply)
    }

    fn finish_wire_call(&mut self, method: &str, reply: &[u8], before: &str) {
        self.follow_sketch_edit(method, reply);
        self.sync_head_contextual_panel_selection(method, reply);
        self.sync_camera_from_workspace();
        self.adopt_workspace_status(before);
        if matches!(
            method,
            "documents.open" | "documents.close" | "documents.create" | "documents.activate"
        ) {
            self.sync_section_view_for_active_document();
        }
        if matches!(method, "documents.open" | "documents.close") {
            self.status_message = "Ready".into();
        } else if matches!(method, "documents.save" | "documents.saveAs") {
            self.status_message = "Saved document".into();
        }
    }

    fn try_intercept_wire(
        &mut self,
        method: &str,
        request: &[u8],
    ) -> Option<Result<Vec<u8>, oblikovati_api::Error>> {
        if let Some(reply) = self.try_pick_wire(method, request) {
            return Some(reply);
        }
        (method == oblikovati_api::wire::METHOD_COMMAND_LINE_SUBMIT)
            .then(|| self.dispatch_wire_command_line_submit(request))
    }

    fn call_wire_backend(
        &mut self,
        method: &str,
        request: &[u8],
        capture: &mut dyn FnMut() -> Result<ViewportCapture, String>,
    ) -> Result<Vec<u8>, oblikovati_api::Error> {
        if method == oblikovati_api::wire::METHOD_COMMANDS_EXECUTE {
            return self.dispatch_wire_command_execute(request, capture);
        }
        self.call_display_host_checked(method, request, capture)
    }

    /// Show a new text of the workspace. Without one, a message of the window itself stays, for
    /// example the prompt of a panel that the call opened.
    fn adopt_workspace_status(&mut self, before: &str) {
        if self.workspace.status_text() == before {
            self.workspace.set_status_text(&self.status_message);
        } else {
            self.status_message = self.workspace.status_text().to_owned();
        }
    }
}
