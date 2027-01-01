// SPDX-License-Identifier: GPL-2.0-only
//! Apply Shaders: a click on a surface gives it the chosen appearance (#4405). Each click is one
//! undo step.

use super::shader_rows::{self, rows, shader_of};
use crate::runtime::{
    DesktopRuntime, object_looks,
    shell_actions::{body_visibility::is_picked, properties::appearance_request},
};
use oblikovati_api::wire::BodyInfo;
use oblikovati_command_core::{PanelValue, PropertyPanelSpec};
use oblikovati_workspace::DocumentFiles;

pub(super) const COMMAND: &str = "View.ApplyShaders";
const TITLE: &str = "Apply Shaders";
/// The category of an appearance of the project library.
const PROJECT: &str = "Project";
const CHOOSE: &str = "Apply Shaders: select a shader in the panel";
const CLICK: &str = "Apply Shaders: click the surfaces for the shader";

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn open_apply_shaders(&mut self) -> Result<(), String> {
        self.frame.studio_tools.active_shader.clear();
        let panel = self.apply_shaders_panel()?;
        self.open_studio_panel(panel);
        self.status_message = CHOOSE.into();
        Ok(())
    }

    fn apply_shaders_panel(&self) -> Result<PropertyPanelSpec, String> {
        let mut shaders = self.part_shaders(TITLE)?;
        let own = self.workspace.library_appearances().into_iter();
        // The supplied library has hundreds of rows, thus only the Appearance Browser shows it.
        let own = own.filter(|it| it.category == PROJECT && shaders.iter().all(|s| s.id != it.id));
        let own: Vec<_> = own.collect();
        shaders.extend(own);
        let chosen = &self.frame.studio_tools.active_shader;
        let rows = rows(&shaders, chosen).collect();
        Ok(object_looks::options_panel([COMMAND, TITLE], rows))
    }

    /// Only one shader is active, thus another choice switches the one before it off.
    pub(super) fn choose_shader(&mut self, field: &str, value: &PanelValue) -> bool {
        let Some(shader) = shader_of(field) else {
            return false;
        };
        let active = &mut self.frame.studio_tools.active_shader;
        active.clear();
        shader_rows::choose(active, shader, *value == PanelValue::Toggle(true));
        self.status_message = if active.is_empty() { CHOOSE } else { CLICK }.into();
        match self.apply_shaders_panel() {
            Ok(panel) => self.shell.update_property_panel(panel),
            Err(cause) => self.status_message = cause,
        }
        true
    }

    /// The surface at the pixel gets the active shader.
    pub(super) fn apply_shader_at(&mut self, at: [i32; 2]) -> Result<(), String> {
        let active = self.frame.studio_tools.active_shader.first().cloned();
        let shader = active.ok_or(CHOOSE)?;
        let body = self.surface_to_paint(TITLE, at)?;
        self.run_request(&appearance_request("body", &body.key, &shader)?)?;
        self.status_message = CLICK.into();
        Ok(())
    }

    /// The body with faces at the pixel; the refusal tells what `tool` cannot use there.
    pub(super) fn surface_to_paint(
        &mut self,
        tool: &str,
        at: [i32; 2],
    ) -> Result<BodyInfo, String> {
        let item = self.filtered_item_at(at)?;
        let item = item.ok_or_else(|| format!("{tool}: expected a click on a surface"))?;
        let hit = [item];
        let mut bodies = self.listed_bodies()?.into_iter();
        let body = bodies.find(|body| is_picked(body, &hit));
        let body = body.ok_or_else(|| format!("{tool}: {} cannot be shaded", hit[0]))?;
        if body.face_keys.as_ref().is_none_or(Vec::is_empty) {
            return Err(format!("{tool}: curves cannot be shaded"));
        }
        Ok(body)
    }
}
