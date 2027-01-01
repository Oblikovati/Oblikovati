// SPDX-License-Identifier: GPL-2.0-only
//! New Camera: a copy of the view in front that the document lists in its browser (#4405).

use crate::runtime::{DesktopRuntime, shell_actions::requests::WireRequest};
use oblikovati_api::wire::{
    CaptureNamedViewArgs, METHOD_VIEWS_CAPTURE_NAMED, METHOD_VIEWS_DELETE_NAMED,
    METHOD_VIEWS_RESTORE_NAMED, NamedViewRefArgs,
};
use oblikovati_gui::GuiBrowserChoice;
use oblikovati_workspace::DocumentFiles;

pub(super) const COMMAND: &str = "View.NewCamera";

/// The name with the lowest free number.
fn free_name(used: &[String]) -> String {
    let names = (1..=used.len() + 1).map(|number| format!("Camera#{number}"));
    let mut free = names.filter(|name| !used.contains(name));
    free.next().unwrap_or_else(|| "Camera#1".into())
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The window in front keeps its own view.
    pub(super) fn create_camera(&mut self) -> Result<(), String> {
        let name = free_name(&self.workspace.camera_names());
        let args = CaptureNamedViewArgs {
            document: 0,
            name: name.clone(),
        };
        self.run_request(&WireRequest::new(METHOD_VIEWS_CAPTURE_NAMED, &args)?)?;
        self.status_message = format!("New camera ({name}) was created");
        Ok(())
    }

    /// Do the work of a camera row; `None` for each other choice.
    pub(in crate::runtime) fn camera_choice(
        &mut self,
        choice: &GuiBrowserChoice,
    ) -> Option<Result<(), String>> {
        let (method, name) = match choice {
            GuiBrowserChoice::ShowCamera(name) => (METHOD_VIEWS_RESTORE_NAMED, name),
            GuiBrowserChoice::DeleteCamera(name) => (METHOD_VIEWS_DELETE_NAMED, name),
            _ => return None,
        };
        let args = NamedViewRefArgs {
            document: 0,
            name: name.clone(),
        };
        let request = WireRequest::new(method, &args);
        let done = request.and_then(|it| self.run_request(&it));
        self.sync_camera_from_workspace();
        Some(done)
    }
}
