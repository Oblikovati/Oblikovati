// SPDX-License-Identifier: GPL-2.0-only
//! Hardware Shade Options: the lights that the shaded view uses (#4405).

use super::choice;
use crate::runtime::{DesktopRuntime, object_looks};
use oblikovati_api::wire::LightInfo;
use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec};
use oblikovati_workspace::DocumentFiles;

pub(super) const COMMAND: &str = "View.HardwareShadeOptions";
const TITLE: &str = "Hardware Shade Options";
const SOURCE: &str = "Light Source";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::runtime) enum LightSource {
    #[default]
    All,
    Selected,
    /// Only the lights of the lighting style, without the lights of the user.
    Default,
}

impl LightSource {
    const ALL: [Self; 3] = [Self::All, Self::Selected, Self::Default];

    const fn name(self) -> &'static str {
        match self {
            Self::All => "All Lights",
            Self::Selected => "Selected Lights",
            Self::Default => "Default Light",
        }
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn open_light_source(&mut self) {
        let panel = self.light_source_panel();
        self.open_studio_panel(panel);
    }

    fn light_source_panel(&self) -> PropertyPanelSpec {
        let names = LightSource::ALL.map(|it| it.name().to_owned()).to_vec();
        let shown = self.frame.studio_tools.source;
        let used = match self.chosen_lights().is_empty() {
            true => LightSource::Default,
            false => shown,
        };
        let text = format!("The shaded view uses: {}", used.name());
        let id = "Lights in Use".into();
        let note = PanelControlSpec::Note { id, text };
        let controls = vec![choice(SOURCE, names, shown.name()), note];
        object_looks::options_panel([COMMAND, TITLE], controls)
    }

    /// The view follows the list at once.
    pub(super) fn choose_light_source(&mut self, field: &str, value: &PanelValue) -> bool {
        let (SOURCE, PanelValue::Choice(wanted)) = (field, value) else {
            return false;
        };
        let Some(source) = LightSource::ALL.into_iter().find(|it| it.name() == wanted) else {
            return false;
        };
        self.frame.studio_tools.source = source;
        let panel = self.light_source_panel();
        self.shell.update_property_panel(panel);
        true
    }

    /// The lights that the user asks for; none gives the lights of the style.
    fn chosen_lights(&self) -> Vec<&LightInfo> {
        let lights = self.workspace.lights();
        let tools = &self.frame.studio_tools;
        match tools.source {
            LightSource::All => lights.iter().collect(),
            LightSource::Selected => {
                let places = tools.selected_lights.iter();
                places.filter_map(|place| lights.get(*place)).collect()
            }
            LightSource::Default => Vec::new(),
        }
    }

    /// The lights that shade the model. Selected Lights without a selected light is the same as
    /// the default light, because a model without light is black.
    pub(in crate::runtime) fn shading_lights(&self) -> Vec<&LightInfo> {
        let chosen = self.chosen_lights();
        if chosen.is_empty() {
            let lights = self.workspace.lights();
            return lights
                .iter()
                .take(self.workspace.style_light_count())
                .collect();
        }
        chosen
    }
}
