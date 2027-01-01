// SPDX-License-Identifier: GPL-2.0-only
//! The diagnostic color of a surface, and the tool that makes shaders from these colors (#4405).
//! The document keeps the color as an attribute of the body.

use super::text_field;
use crate::runtime::{
    DesktopRuntime,
    body_flags::BodyAttribute,
    object_looks,
    shell_actions::{body_visibility::is_picked, properties::appearance_request},
};
use oblikovati_api::{types::VariantValue, wire::BodyInfo};
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};
use oblikovati_workspace::DocumentFiles;
use std::collections::BTreeMap;

pub(super) const COMMAND: &str = "Analysis.DiagnosticColor";
pub(super) const ASSIGN: &str = "Analysis.AssignDiagnosticColor";
const TITLE: &str = "Diagnostic Color";
const ASSIGN_TITLE: &str = "Assign Diagnostic Color as Hardware Shader";
const COLOR: &str = "Color";
const ONLY_SELECTED: &str = "Selected Objects Only";
const OVERWRITE: &str = "Overwrite Existing Shader";
const ATTRIBUTE: BodyAttribute = ["oblikovati.display", "diagnosticColor"];
const CLICK: &str = "Diagnostic Color: click the surfaces for the color";

fn bytes_of(text: &str) -> Option<[u8; 3]> {
    let parts = text.split_whitespace().map(|part| part.parse().ok());
    let parts: Option<Vec<u8>> = parts.collect();
    parts?.try_into().ok()
}

fn color_in(attribute: &VariantValue) -> Option<[u8; 3]> {
    match attribute {
        VariantValue::String(text) => bytes_of(text),
        _ => None,
    }
}

/// The first free name of `diag_FF0000`, `diag_FF0000_2`, and so on.
fn free_name(names: &[String], [r, g, b]: [u8; 3]) -> String {
    let base = format!("diag_{r:02X}{g:02X}{b:02X}");
    let numbered = (2..).map(|number| format!("{base}_{number}"));
    let mut all = std::iter::once(base.clone()).chain(numbered);
    let free = all.find(|name| !names.contains(name));
    free.unwrap_or(base)
}

fn assign_panel() -> PropertyPanelSpec {
    let switches = [ONLY_SELECTED, OVERWRITE].map(|label| PanelControlSpec::Toggle {
        id: label.into(),
        label: label.into(),
        checked: false,
    });
    object_looks::options_panel([ASSIGN, ASSIGN_TITLE], switches.into())
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn open_diagnostic_color(&mut self) -> Result<(), String> {
        self.part_shaders(TITLE)?;
        let color = text_field(COLOR, "255 0 0".into());
        let panel = object_looks::options_panel([COMMAND, TITLE], vec![color]);
        self.open_studio_panel(panel);
        self.status_message = CLICK.into();
        Ok(())
    }

    /// The surface at the pixel gets the color in the panel.
    pub(super) fn give_diagnostic_color_at(&mut self, at: [i32; 2]) -> Result<(), String> {
        let panel = self.shell.property_panel().active_spec().cloned();
        let panel = panel.ok_or("Diagnostic Color: expected its open panel")?;
        object_looks::color_of(&panel, COLOR)?;
        let color = object_looks::text_of(&panel, COLOR)?.to_owned();
        let body = self.surface_to_paint(TITLE, at)?;
        self.write_body_attribute(ATTRIBUTE, &body.key, Some(VariantValue::String(color)))?;
        self.status_message = CLICK.into();
        Ok(())
    }

    pub(super) fn open_assign_diagnostic_color(&mut self) -> Result<(), String> {
        self.part_shaders(ASSIGN_TITLE)?;
        self.open_studio_panel(assign_panel());
        Ok(())
    }

    /// One shader for each color, as one undo step.
    pub(super) fn accept_diagnostic_shaders(
        &mut self,
        panel: &PropertyPanelSpec,
    ) -> Result<String, String> {
        let is_on = |field| object_looks::is_checked(panel, field);
        let (by_color, skipped) = self.bodies_by_color(is_on(ONLY_SELECTED), is_on(OVERWRITE))?;
        if by_color.is_empty() {
            return Err(format!(
                "{ASSIGN_TITLE}: expected a surface with a diagnostic color, {skipped} skipped"
            ));
        }
        let count = by_color.len();
        self.in_one_step(ASSIGN_TITLE, |rt| rt.make_color_shaders(&by_color))?;
        Ok(format!(
            "{count} shaders are made, {skipped} objects skipped"
        ))
    }

    fn make_color_shaders(&mut self, by_color: &BodiesByColor) -> Result<(), String> {
        for (color, keys) in by_color {
            let shaders = self.workspace.document_appearances()?.into_iter();
            let names: Vec<_> = shaders.map(|it| it.name).collect();
            let name = free_name(&names, *color);
            let shader = self.workspace.create_colored_appearance(&name, *color)?;
            for key in keys {
                self.request_reply(&appearance_request("body", key, &shader)?)?;
            }
        }
        Ok(())
    }

    /// The keys of the shown surfaces for each color, and the number of the other bodies.
    fn bodies_by_color(
        &mut self,
        only_selected: bool,
        overwrites: bool,
    ) -> Result<(BodiesByColor, usize), String> {
        let colors = self.body_attributes(ATTRIBUTE)?;
        let selected = self.selected_model_items().to_vec();
        let mut bodies = self.shown_bodies()?;
        bodies.retain(|body| !only_selected || is_picked(body, &selected));
        let (mut found, mut skipped) = (BodiesByColor::new(), 0);
        for body in bodies {
            let color = colors.get(&body.key).and_then(color_in);
            match color.filter(|_| overwrites || !self.has_own_shader(&body)) {
                Some(color) => found.entry(color).or_default().push(body.key),
                None => skipped += 1,
            }
        }
        Ok((found, skipped))
    }

    fn has_own_shader(&self, body: &BodyInfo) -> bool {
        let [own, _] = self.workspace.body_appearance_ids(&body.key);
        own.is_some()
    }
}

type BodiesByColor = BTreeMap<[u8; 3], Vec<String>>;
