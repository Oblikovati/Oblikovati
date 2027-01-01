// SPDX-License-Identifier: GPL-2.0-only
//! Apply Shaders: a click on a surface gives it the chosen appearance (#4405). Each click is one
//! undo step.

use super::{
    choice,
    shader_rows::{self, rows, shader_of},
};
use crate::runtime::{
    DesktopRuntime, object_looks,
    shell_actions::{body_visibility::is_picked, properties::appearance_request},
};
use oblikovati_api::wire::BodyInfo;
use oblikovati_command_core::{AppearanceRow, PanelControlSpec, PanelValue, PropertyPanelSpec};
use oblikovati_workspace::DocumentFiles;
use std::collections::BTreeSet;

pub(super) const COMMAND: &str = "View.ApplyShaders";
const TITLE: &str = "Apply Shaders";
/// The field with the list of shaders that the panel shows.
const LIBRARY: &str = "Library";
/// The category of an appearance of the project library.
const PROJECT: &str = "Project";
/// The shaders of the document and of the project. The other lists are the categories of the
/// supplied library: it has hundreds of shaders, thus the panel shows one category at a time.
const OWN: &str = "Document and Project";
const CHOOSE: &str = "Apply Shaders: select a shader in the panel";
const CLICK: &str = "Apply Shaders: click the surfaces for the shader";

/// The own shaders first, then the categories of the supplied library.
fn lists_of(library: &[AppearanceRow]) -> Vec<String> {
    let supplied = library.iter().filter(|it| it.category != PROJECT);
    let categories: BTreeSet<&String> = supplied.map(|it| &it.category).collect();
    let categories = categories.into_iter().cloned();
    [OWN.to_owned()].into_iter().chain(categories).collect()
}

fn shaders_in(
    list: &str,
    document: Vec<AppearanceRow>,
    library: Vec<AppearanceRow>,
) -> Vec<AppearanceRow> {
    let library = library.into_iter();
    if list != OWN {
        return library.filter(|it| it.category == list).collect();
    }
    let is_new = |it: &AppearanceRow| document.iter().all(|own| own.id != it.id);
    let project = library.filter(|it| it.category == PROJECT && is_new(it));
    let project: Vec<_> = project.collect();
    document.into_iter().chain(project).collect()
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn open_apply_shaders(&mut self) -> Result<(), String> {
        self.frame.studio_tools.active_shader.clear();
        self.frame.studio_tools.shader_category = OWN.into();
        let panel = self.apply_shaders_panel()?;
        self.open_studio_panel(panel);
        self.status_message = CHOOSE.into();
        Ok(())
    }

    fn apply_shaders_panel(&self) -> Result<PropertyPanelSpec, String> {
        let document = self.part_shaders(TITLE)?;
        let library = self.workspace.library_appearances();
        let tools = &self.frame.studio_tools;
        let lists = choice(LIBRARY, lists_of(&library), &tools.shader_category);
        let shaders = shaders_in(&tools.shader_category, document, library);
        let rows = rows(&shaders, &tools.active_shader);
        let controls: Vec<PanelControlSpec> = [lists].into_iter().chain(rows).collect();
        Ok(object_looks::options_panel([COMMAND, TITLE], controls))
    }

    /// Give a field of the panel to the tool; `false` for an unknown field.
    pub(super) fn edit_apply_shaders(&mut self, field: &str, value: &PanelValue) -> bool {
        match value {
            PanelValue::Choice(list) if field == LIBRARY => self.show_shader_list(list),
            _ => return self.choose_shader(field, value),
        }
        true
    }

    /// The active shader is the one that is on in the panel, thus another list starts without one.
    fn show_shader_list(&mut self, list: &str) {
        let tools = &mut self.frame.studio_tools;
        tools.shader_category = list.into();
        tools.active_shader.clear();
        self.status_message = CHOOSE.into();
        self.refresh_apply_shaders();
    }

    fn refresh_apply_shaders(&mut self) {
        match self.apply_shaders_panel() {
            Ok(panel) => self.shell.update_property_panel(panel),
            Err(cause) => self.status_message = cause,
        }
    }

    /// Only one shader is active, thus another choice switches the one before it off.
    fn choose_shader(&mut self, field: &str, value: &PanelValue) -> bool {
        let Some(shader) = shader_of(field) else {
            return false;
        };
        let active = &mut self.frame.studio_tools.active_shader;
        active.clear();
        shader_rows::choose(active, shader, *value == PanelValue::Toggle(true));
        self.status_message = if active.is_empty() { CHOOSE } else { CLICK }.into();
        self.refresh_apply_shaders();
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
