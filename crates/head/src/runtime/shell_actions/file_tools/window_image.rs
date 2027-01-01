// SPDX-License-Identifier: GPL-2.0-only
//! Export Current Window: a PNG file of the view, with or without its background (#4405).

use super::{DesktopRuntime, FILE_NAME, choice, choice_of, text_field, with_ending};
use crate::runtime::object_looks;
use oblikovati_command_core::PropertyPanelSpec;
use oblikovati_workspace::DocumentFiles;
use std::path::Path;

pub(super) const COMMAND: &str = "File.ExportWindow";
const TITLE: &str = "Export Current Window";
const BACKGROUND: &str = "Background";
const AS_SHOWN: &str = "As Shown";
const TRANSPARENT: &str = "Transparent";
const ENDING: &str = "png";

/// A picture of the view that the window with the renderer must write.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::runtime) struct WindowImage {
    pub(in crate::runtime) path: String,
    pub(in crate::runtime) transparent: bool,
}

pub(super) fn panel() -> PropertyPanelSpec {
    let options = [AS_SHOWN, TRANSPARENT].map(String::from).to_vec();
    let controls = vec![
        text_field(FILE_NAME, String::new(), true),
        choice(BACKGROUND, options, AS_SHOWN),
    ];
    object_looks::options_panel([COMMAND, TITLE], controls)
}

fn wanted_image(panel: &PropertyPanelSpec) -> Result<WindowImage, String> {
    let name = object_looks::text_of(panel, FILE_NAME)?;
    if name.is_empty() {
        return Err(format!("{FILE_NAME}: expected a name, got {name:?}"));
    }
    let path = with_ending(name, ENDING);
    let ending = Path::new(&path).extension().unwrap_or_default();
    if !ending.eq_ignore_ascii_case(ENDING) {
        return Err(format!("{FILE_NAME} {path:?}: expected a PNG file"));
    }
    Ok(WindowImage {
        path,
        transparent: choice_of(panel, BACKGROUND) == Some(TRANSPARENT),
    })
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Only the native window has a renderer, thus it writes the file after this frame.
    pub(super) fn export_window_image(
        &mut self,
        panel: &PropertyPanelSpec,
    ) -> Result<String, String> {
        let image = wanted_image(panel)?;
        self.document_for_file(TITLE)?;
        if !self.frame.takes_pictures {
            return Err(format!(
                "{TITLE}: expected a window with a renderer, got none"
            ));
        }
        let report = format!("Export of {} started", image.path);
        self.frame.window_images.push(image);
        Ok(report)
    }
}

#[cfg(test)]
#[path = "window_image_tests.rs"]
mod tests;
