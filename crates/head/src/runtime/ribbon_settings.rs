// SPDX-License-Identifier: GPL-2.0-only
//! The ribbon settings of the person in the options file (#4405).

use super::{DesktopRuntime, prompt_preferences};
use oblikovati_gui::GuiRibbonSettingsStore;
use oblikovati_workspace::DocumentFiles;
use std::path::{Path, PathBuf};

/// The key in `options.yaml`. Its value is the same text that Export writes from Customize.
const SECTION: &str = "ribbon";

struct RibbonOptionsFile(PathBuf);

impl GuiRibbonSettingsStore for RibbonOptionsFile {
    fn load(&mut self) -> Result<Option<Vec<u8>>, String> {
        let saved: Option<String> = prompt_preferences::load_section(&self.0, SECTION)?;
        Ok(saved.map(String::into_bytes))
    }

    fn save(&mut self, bytes: &[u8]) -> Result<(), String> {
        let text = std::str::from_utf8(bytes)
            .map_err(|cause| format!("ribbon settings: expected UTF-8 text ({cause})"))?;
        prompt_preferences::save_section(&self.0, SECTION, &text)
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// A wrong section must not stop the application: the usual ribbon stays, and the status line
    /// tells the person why.
    pub(super) fn load_ribbon_settings(&mut self, path: &Path) {
        let store = Box::new(RibbonOptionsFile(path.to_path_buf()));
        if let Err(cause) = self.shell.set_ribbon_settings_store(store) {
            self.status_message = format!("Ribbon settings: {cause}");
        }
    }
}
