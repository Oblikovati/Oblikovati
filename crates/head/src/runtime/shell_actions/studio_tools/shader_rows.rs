// SPDX-License-Identifier: GPL-2.0-only
//! The appearances of the document as rows with a switch, for the tools that choose one (#4405).

use crate::runtime::DesktopRuntime;
use oblikovati_command_core::{AppearanceRow, PanelControlSpec};
use oblikovati_workspace::DocumentFiles;

/// The start of the identity of a row; the identity of the appearance follows.
const ROW: &str = "shader/";

/// The appearance of a row of the panel; `None` for another field.
pub(super) fn shader_of(field: &str) -> Option<&str> {
    field.strip_prefix(ROW)
}

/// One switch for each appearance, with the `chosen` ones on.
pub(super) fn rows(
    shaders: &[AppearanceRow],
    chosen: &[String],
) -> impl Iterator<Item = PanelControlSpec> {
    shaders.iter().map(|shader| PanelControlSpec::Toggle {
        id: format!("{ROW}{}", shader.id),
        label: shader.name.clone(),
        checked: chosen.contains(&shader.id),
    })
}

/// Keep the sequence of the clicks: Merge keeps the appearance of the first one.
pub(super) fn choose(chosen: &mut Vec<String>, shader: &str, is_on: bool) {
    chosen.retain(|it| it != shader);
    if is_on {
        chosen.push(shader.to_owned());
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The appearances of the open part.
    pub(super) fn part_shaders(&self, tool: &str) -> Result<Vec<AppearanceRow>, String> {
        if !self.is_active_part() {
            return Err(format!("{tool}: expected an open part"));
        }
        self.workspace.document_appearances()
    }
}
