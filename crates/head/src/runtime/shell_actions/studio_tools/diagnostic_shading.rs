// SPDX-License-Identifier: GPL-2.0-only
//! Diagnostic Shading: the colors that show the quality of the surfaces, and three places that
//! keep a state of them in the document (#4405).

use super::button;
use crate::runtime::{DesktopRuntime, body_flags::BodyAttribute, object_looks, surface_shading};
use oblikovati_api::{types::VariantValue, wire::DiagnosticShadingArgs};
use oblikovati_command_core::PropertyPanelSpec;
use oblikovati_workspace::DocumentFiles;

pub(super) const COMMAND: &str = "View.DiagnosticShading";
const TITLE: &str = "Diagnostic Shading";
/// The button and the mode.
const MODES: [(&str, &str); 7] = [
    ("Shading Off", surface_shading::OFF),
    ("Zebra", "zebra"),
    ("Isophotes", "isophotes"),
    ("Gaussian Curvature", "gaussianCurvature"),
    ("Mean Curvature", "meanCurvature"),
    ("Draft Angle", "draft"),
    ("Clay", surface_shading::CLAY),
];
const STORE: &str = "Store ";
/// The name of the button, and the attribute of the document that keeps the state.
const STATES: [(&str, BodyAttribute); 3] = [
    ("Visual State 1", ["oblikovati.shading", "state1"]),
    ("Visual State 2", ["oblikovati.shading", "state2"]),
    ("Visual State 3", ["oblikovati.shading", "state3"]),
];
/// An attribute without a target belongs to the document.
const DOCUMENT: &str = "";

fn state_of(button: &str) -> Option<BodyAttribute> {
    let state = STATES.iter().find(|(name, _)| *name == button);
    state.map(|(_, attribute)| *attribute)
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn open_diagnostic_shading(&mut self) -> Result<(), String> {
        if !self.is_active_part() {
            return Err(format!("{TITLE}: expected an open part"));
        }
        let panel = self.diagnostic_shading_panel()?;
        self.open_studio_panel(panel);
        Ok(())
    }

    fn diagnostic_shading_panel(&mut self) -> Result<PropertyPanelSpec, String> {
        let mut controls = Vec::from(MODES.map(|(name, _)| button(name, true)));
        for (name, attribute) in STATES {
            controls.push(button(name, self.visual_state(attribute)?.is_some()));
            controls.push(button(&format!("{STORE}{name}"), true));
        }
        Ok(object_looks::options_panel([COMMAND, TITLE], controls))
    }

    pub(super) fn press_diagnostic_shading(&mut self, field: &str) -> bool {
        let mode = MODES.iter().find(|(name, _)| *name == field);
        let done = if let Some((_, mode)) = mode {
            self.shade_surfaces(DiagnosticShadingArgs {
                mode: (*mode).into(),
                ..Default::default()
            })
        } else if let Some(state) = field.strip_prefix(STORE).and_then(state_of) {
            self.store_visual_state(state)
        } else if let Some(state) = state_of(field) {
            self.restore_visual_state(state)
        } else {
            return false;
        };
        match done.and_then(|()| self.diagnostic_shading_panel()) {
            Ok(panel) => self.shell.update_property_panel(panel),
            Err(cause) => self.status_message = cause,
        }
        true
    }

    fn visual_state(
        &mut self,
        attribute: BodyAttribute,
    ) -> Result<Option<DiagnosticShadingArgs>, String> {
        let stored = self.body_attributes(attribute)?.remove(DOCUMENT);
        let Some(VariantValue::String(text)) = stored else {
            return Ok(None);
        };
        let state = serde_json::from_str(&text);
        let state = state.map_err(|cause| format!("visual state {text:?}: {cause}"))?;
        Ok(Some(state))
    }

    fn store_visual_state(&mut self, attribute: BodyAttribute) -> Result<(), String> {
        let shown = self.shading_args().ok_or("expected an open part")?;
        let text = serde_json::to_string(&shown).map_err(|cause| cause.to_string())?;
        self.write_body_attribute(attribute, DOCUMENT, Some(VariantValue::String(text)))
    }

    fn restore_visual_state(&mut self, attribute: BodyAttribute) -> Result<(), String> {
        let state = self.visual_state(attribute)?;
        self.shade_surfaces(state.ok_or("expected a visual state that has colors")?)
    }
}

#[cfg(test)]
#[path = "shader_tools_tests.rs"]
mod tests;
