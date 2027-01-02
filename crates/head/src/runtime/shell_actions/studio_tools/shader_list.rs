// SPDX-License-Identifier: GPL-2.0-only
//! The Shader Lister: select the appearances of the document and merge them (#4405).

use super::{
    button,
    shader_rows::{self, rows, shader_of},
};
use crate::runtime::{DesktopRuntime, object_looks};
use oblikovati_command_core::{AppearanceRow, PanelValue, PropertyPanelSpec};
use oblikovati_workspace::DocumentFiles;

pub(super) const COMMAND: &str = "View.ShaderLister";
const TITLE: &str = "Shader Lister";
const MERGE: &str = "Merge";

/// The first shader keeps its look, thus the others must be of the same kind.
fn can_merge(shaders: &[AppearanceRow], chosen: &[String]) -> bool {
    let kind = |id: &String| shaders.iter().find(|it| it.id == *id).map(|it| &it.kind);
    let [first, others @ ..] = chosen else {
        return false;
    };
    !others.is_empty() && others.iter().all(|other| kind(other) == kind(first))
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn open_shader_list(&mut self) -> Result<(), String> {
        self.frame.studio_tools.selected_shaders.clear();
        let panel = self.shader_list_panel()?;
        self.open_studio_panel(panel);
        Ok(())
    }

    /// A shader that Undo or another window removed is no longer a part of the selection.
    fn shader_list_panel(&mut self) -> Result<PropertyPanelSpec, String> {
        let shaders = self.part_shaders(TITLE)?;
        let chosen = &mut self.frame.studio_tools.selected_shaders;
        chosen.retain(|id| shaders.iter().any(|it| it.id == *id));
        let merge = button(MERGE, can_merge(&shaders, chosen));
        let controls = rows(&shaders, chosen).chain([merge]).collect();
        Ok(object_looks::options_panel([COMMAND, TITLE], controls))
    }

    pub(super) fn press_shader_list(&mut self, field: &str, value: &PanelValue) -> bool {
        let done = if field == MERGE {
            self.merge_selected_shaders()
        } else if let Some(shader) = shader_of(field) {
            let chosen = &mut self.frame.studio_tools.selected_shaders;
            shader_rows::choose(chosen, shader, *value == PanelValue::Toggle(true));
            Ok(())
        } else {
            return false;
        };
        match done.and_then(|()| self.shader_list_panel()) {
            Ok(panel) => self.shell.update_property_panel(panel),
            Err(cause) => self.status_message = cause,
        }
        true
    }

    fn merge_selected_shaders(&mut self) -> Result<(), String> {
        let chosen = self.frame.studio_tools.selected_shaders.clone();
        let [keep, others @ ..] = &chosen[..] else {
            return Err(format!("{TITLE}: expected two selected shaders, got none"));
        };
        self.workspace.merge_appearances(keep, others)?;
        self.sync_display_from_workspace()?;
        self.status_message = format!("{} shaders are merged", chosen.len());
        Ok(())
    }
}
