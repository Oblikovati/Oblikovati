// SPDX-License-Identifier: GPL-2.0-only
//! The Import panel puts the bodies of a file into the active part (#4395, #4424).

use super::spec_text;
use crate::runtime::DesktopRuntime;
use oblikovati_api::{
    types::{MessageSeverity, SEVERITY_ERROR, SEVERITY_WARNING},
    wire::{ImportRequest, ImportResponse, METHOD_DOCUMENTS_IMPORT},
};
use oblikovati_command_core::PropertyPanelSpec;
use oblikovati_workspace::DocumentFiles;
use std::path::Path;

const OPEN_BODY: &str = "the first body is open, thus it is a surface and not a solid";

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(in crate::runtime) fn import_typed_file(
        &mut self,
        panel: Option<&PropertyPanelSpec>,
    ) -> Result<String, String> {
        let path = spec_text(panel, "import_file").unwrap_or_default().trim();
        let request = ImportRequest {
            path: path.to_owned(),
            format: format_of(path)?.into(),
            options: None,
        };
        let made = self.imported(&request);
        match &made {
            Ok(made) => self.log_import(path, SEVERITY_WARNING, &warnings_of(made))?,
            Err(cause) => self.log_import(path, SEVERITY_ERROR, std::slice::from_ref(cause))?,
        }
        let made = made?;
        self.sync_display_after_panel("Import")?;
        Ok(import_summary(path, &made))
    }

    fn imported(&mut self, request: &ImportRequest) -> Result<ImportResponse, String> {
        let reply = self.call_workspace_json(METHOD_DOCUMENTS_IMPORT, request)?;
        serde_json::from_slice(&reply)
            .map_err(|cause| format!("{METHOD_DOCUMENTS_IMPORT} reply: {cause}"))
    }

    fn log_import(
        &mut self,
        path: &str,
        severity: MessageSeverity,
        messages: &[String],
    ) -> Result<(), String> {
        self.log_file_messages(&format!("Import {path}"), severity, messages)
    }
}

/// The notes of the import, and a note about a body that has no volume.
fn warnings_of(made: &ImportResponse) -> Vec<String> {
    let mut warnings = made.warnings.clone().unwrap_or_default();
    if made.body_count > 0 && !made.solid {
        warnings.push(OPEN_BODY.into());
    }
    warnings
}

fn import_summary(path: &str, made: &ImportResponse) -> String {
    let warnings = warnings_of(made);
    let notes: String = warnings.iter().map(|note| format!("; {note}")).collect();
    let bodies = if made.body_count == 1 {
        "body"
    } else {
        "bodies"
    };
    format!("Imported {} {bodies} from {path}{notes}", made.body_count)
}

fn format_of(path: &str) -> Result<&'static str, String> {
    let extension = Path::new(path).extension().and_then(|it| it.to_str());
    match extension.unwrap_or_default().to_ascii_lowercase().as_str() {
        "step" | "stp" => Ok("step"),
        "stl" => Ok("stl"),
        _ => Err(format!(
            "Import, File {path:?}: expected the path of a .step, .stp, or .stl file"
        )),
    }
}
