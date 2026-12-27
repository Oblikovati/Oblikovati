// SPDX-License-Identifier: GPL-2.0-only
//! The Import panel puts the bodies of a file into the active part (#4395, #4424).

use super::spec_text;
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::{ImportRequest, ImportResponse, METHOD_DOCUMENTS_IMPORT};
use oblikovati_command_core::PropertyPanelSpec;
use oblikovati_workspace::DocumentFiles;
use std::path::Path;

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
        let reply = self.call_workspace_json(METHOD_DOCUMENTS_IMPORT, &request)?;
        let made: ImportResponse = serde_json::from_slice(&reply)
            .map_err(|cause| format!("{METHOD_DOCUMENTS_IMPORT} reply: {cause}"))?;
        self.sync_display_after_panel("Import")?;
        Ok(import_summary(path, &made))
    }
}

fn import_summary(path: &str, made: &ImportResponse) -> String {
    let warnings = made.warnings.as_deref().unwrap_or_default();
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
