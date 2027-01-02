// SPDX-License-Identifier: GPL-2.0-only
//! The Light Lister: make, select, and delete the lights of the view (#4405).

use super::button;
use crate::runtime::{DesktopRuntime, object_looks, shell_actions::requests::WireRequest};
use oblikovati_api::{
    types::{DIRECTIONAL_LIGHT, LightDefinitionTypeEnum, POINT_LIGHT, Point, SPOT_LIGHT, Vector},
    wire::{
        AddLightArgs, LightInfo, METHOD_LIGHTING_ADD_LIGHT, METHOD_LIGHTING_SET_LIGHT, SetLightArgs,
    },
};
use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec};
use oblikovati_gui::{DELETE_LIGHTS_TITLE, GuiSheetNotice};
use oblikovati_workspace::DocumentFiles;

pub(super) const COMMAND: &str = "View.LightLister";
pub(super) const DELETE_ALL: &str = "View.DeleteAllLights";
pub(super) const DELETE_ALL_CONFIRMED: &str = "View.DeleteAllLights.Confirm";
const TITLE: &str = "Light Lister";
const SELECT_ALL: &str = "Select All";
const DEFAULT_LIGHT: &str = "Default Light";
/// The start of the identity of a row; the place of the light follows.
const ROW: &str = "light/";

pub(super) const KINDS: [(LightDefinitionTypeEnum, &str); 3] = [
    (DIRECTIONAL_LIGHT, "Directional Light"),
    (POINT_LIGHT, "Point Light"),
    (SPOT_LIGHT, "Spot Light"),
];

pub(super) fn kind_name(kind: LightDefinitionTypeEnum) -> &'static str {
    let mut kinds = KINDS.iter();
    kinds.find(|it| it.0 == kind).map_or("Light", |it| it.1)
}

/// The names of the lights: the contract has none, thus the kind and a number make them. The
/// first `from_style` lights belong to the lighting style.
fn names(lights: &[LightInfo], from_style: usize) -> Vec<String> {
    let mut given: Vec<&str> = Vec::new();
    let rows = lights.iter().enumerate();
    rows.map(|(place, light)| {
        let base = match place < from_style {
            true => DEFAULT_LIGHT,
            false => kind_name(light.light_definition_type),
        };
        given.push(base);
        match given.iter().filter(|it| **it == base).count() {
            1 => base.to_owned(),
            number => format!("{base} {number}"),
        }
    })
    .collect()
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn open_light_list(&mut self) {
        let panel = self.light_list_panel();
        self.open_studio_panel(panel);
    }

    fn light_list_panel(&self) -> PropertyPanelSpec {
        let lights = self.workspace.lights();
        let names = names(lights, self.workspace.style_light_count());
        let selected = &self.frame.studio_tools.selected_lights;
        let rows = names.into_iter().enumerate();
        let rows = rows.map(|(place, label)| PanelControlSpec::Toggle {
            id: format!("{ROW}{place}"),
            label,
            checked: selected.contains(&place),
        });
        let new = KINDS.map(|(_, name)| button(&format!("New {name}"), true));
        let all = button(SELECT_ALL, !lights.is_empty());
        let controls = new.into_iter().chain([all]).chain(rows).collect();
        object_looks::options_panel([COMMAND, TITLE], controls)
    }

    pub(super) fn press_light_list(&mut self, field: &str, value: &PanelValue) -> bool {
        let kind = field.strip_prefix("New ");
        let kind = kind.and_then(|name| KINDS.iter().find(|it| it.1 == name));
        if let Some((kind, _)) = kind {
            if let Err(cause) = self.add_light_at_eye(*kind) {
                self.status_message = cause;
            }
        } else if field == SELECT_ALL {
            self.frame.studio_tools.selected_lights = (0..self.workspace.lights().len()).collect();
        } else if let Some(place) = field.strip_prefix(ROW).and_then(|it| it.parse().ok()) {
            self.select_light(place, *value == PanelValue::Toggle(true));
        } else {
            return false;
        }
        let panel = self.light_list_panel();
        self.shell.update_property_panel(panel);
        true
    }

    fn select_light(&mut self, place: usize, is_on: bool) {
        let selected = &mut self.frame.studio_tools.selected_lights;
        match is_on {
            true => selected.insert(place),
            false => selected.remove(&place),
        };
    }

    /// A new light is at the eye and shines in the direction of the view.
    fn add_light_at_eye(&mut self, definition_type: LightDefinitionTypeEnum) -> Result<(), String> {
        let mut light = self.new_light(definition_type)?;
        let camera = self.workspace.camera();
        let ([x, y, z], target) = (camera.eye, camera.target);
        light.position = Point { x, y, z };
        light.direction = Vector {
            x: x - target[0],
            y: y - target[1],
            z: z - target[2],
        };
        self.change_light(light)?;
        let place = self.workspace.lights().len() - 1;
        self.frame.studio_tools.selected_lights = [place].into();
        self.status_message = format!("Created a {}", kind_name(definition_type));
        Ok(())
    }

    fn new_light(&mut self, definition_type: LightDefinitionTypeEnum) -> Result<LightInfo, String> {
        let args = AddLightArgs {
            definition_type,
            ..Default::default()
        };
        let request = WireRequest::new(METHOD_LIGHTING_ADD_LIGHT, &args)?;
        let reply = self.request_reply(&request)?;
        serde_json::from_slice(&reply)
            .map_err(|cause| format!("{METHOD_LIGHTING_ADD_LIGHT} reply: {cause}"))
    }

    pub(super) fn change_light(&mut self, light: LightInfo) -> Result<(), String> {
        let index = light.index;
        let args = SetLightArgs {
            index,
            light,
            ..Default::default()
        };
        self.run_request(&WireRequest::new(METHOD_LIGHTING_SET_LIGHT, &args)?)
    }

    pub(super) fn ask_to_delete_lights(&mut self) -> Result<(), String> {
        let lights = self.workspace.lights().len();
        let count = lights.saturating_sub(self.workspace.style_light_count());
        if count == 0 {
            return Err(format!(
                "{DELETE_LIGHTS_TITLE}: expected a light of the user, got none"
            ));
        }
        // The panel can show a light that is about to go away.
        self.shell.close_property_panel();
        self.frame.sheet_notice = Some(GuiSheetNotice {
            title: DELETE_LIGHTS_TITLE,
            text: format!("Delete {count} lights? You cannot undo this."),
            answer: "OK",
        });
        Ok(())
    }

    /// The lights of the style come back, thus the model is never black.
    pub(super) fn delete_all_lights(&mut self) {
        self.workspace.restore_style_lights();
        self.frame.studio_tools.selected_lights.clear();
        self.status_message = format!("All lights are deleted. The view uses the {DEFAULT_LIGHT}.");
    }
}
