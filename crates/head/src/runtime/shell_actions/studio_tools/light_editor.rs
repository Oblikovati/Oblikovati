// SPDX-License-Identifier: GPL-2.0-only
//! The Light Editor: the values of the selected lights (#4405).

use super::{
    choice,
    light_list::{KINDS, kind_name},
    text_field,
};
use crate::runtime::{DesktopRuntime, object_looks};
use oblikovati_api::{
    types::{LightDefinitionTypeEnum, SPOT_LIGHT},
    wire::LightInfo,
};
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};
use oblikovati_workspace::DocumentFiles;

pub(super) const COMMAND: &str = "View.LightEditor";
const TITLE: &str = "Light Editor";
const TYPE: &str = "Light Type";
const INTENSITY: &str = "Intensity";
const SPREAD: &str = "Spread Angle";
const DROP_OFF: &str = "Drop-off";
/// The value of a field that is not the same for all selected lights.
const MIXED: &str = "—";
const INTENSITIES: [f32; 2] = [0.0, 1000.0];
const SPREADS: [f32; 2] = [1.0, 179.0];
const DROP_OFFS: [f32; 2] = [0.0, 45.0];
/// The spread and the drop-off of a light that becomes a spot light, in degrees.
const NEW_SPOT: [f64; 2] = [40.0, 0.0];

/// The angle of the full cone, and the width of its soft edge, in degrees.
fn cone_of(light: &LightInfo) -> [f64; 2] {
    let soft = light.spot_outer_angle - light.spot_inner_angle;
    [light.spot_outer_angle * 2.0, soft].map(f64::to_degrees)
}

fn set_cone(light: &mut LightInfo, [spread, drop_off]: [f64; 2]) {
    light.spot_outer_angle = (spread * 0.5).to_radians();
    light.spot_inner_angle = (spread * 0.5 - drop_off).max(0.0).to_radians();
}

/// The text of a value that all lights have, or the sign for different values.
fn common(lights: &[LightInfo], read: impl Fn(&LightInfo) -> String) -> String {
    let mut texts = lights.iter().map(read);
    let first = texts.next().unwrap_or_default();
    match texts.all(|it| it == first) {
        true => first,
        false => MIXED.into(),
    }
}

fn number_text(value: f64) -> String {
    format!("{}", (value * 1000.0).round() / 1000.0)
}

fn panel_of(lights: &[LightInfo]) -> PropertyPanelSpec {
    let kind = common(lights, |it| kind_name(it.light_definition_type).into());
    let mut kinds: Vec<String> = KINDS.map(|it| it.1.to_owned()).to_vec();
    if kind == MIXED {
        kinds.insert(0, kind.clone());
    }
    let mut controls = vec![
        choice(TYPE, kinds, &kind),
        text_field(INTENSITY, common(lights, |it| number_text(it.intensity))),
    ];
    if lights
        .iter()
        .all(|it| it.light_definition_type == SPOT_LIGHT)
    {
        controls.extend([(SPREAD, 0), (DROP_OFF, 1)].map(|(field, part)| {
            text_field(field, common(lights, |it| number_text(cone_of(it)[part])))
        }));
    }
    object_looks::options_panel([COMMAND, TITLE], controls)
}

/// The values that the user wants for all selected lights; `None` leaves each light as it is.
#[derive(Debug, Default, PartialEq)]
struct LightChange {
    kind: Option<LightDefinitionTypeEnum>,
    intensity: Option<f64>,
    cone: [Option<f64>; 2],
}

impl LightChange {
    fn of(panel: &PropertyPanelSpec) -> Result<Self, String> {
        let number = |field: &str, limits: [f32; 2]| match object_looks::text_of(panel, field) {
            Err(_) | Ok(MIXED) => Ok(None),
            Ok(_) => object_looks::number_of(panel, field, limits).map(|it| Some(f64::from(it))),
        };
        Ok(Self {
            kind: wanted_kind(panel),
            intensity: number(INTENSITY, INTENSITIES)?,
            cone: [number(SPREAD, SPREADS)?, number(DROP_OFF, DROP_OFFS)?],
        })
    }

    fn apply(&self, light: &mut LightInfo) {
        let old = light.light_definition_type;
        light.light_definition_type = self.kind.unwrap_or(old);
        light.intensity = self.intensity.unwrap_or(light.intensity);
        if light.light_definition_type != SPOT_LIGHT {
            return;
        }
        let shown = if old == SPOT_LIGHT {
            cone_of(light)
        } else {
            NEW_SPOT
        };
        let wanted = [0, 1].map(|part| self.cone[part].unwrap_or(shown[part]));
        set_cone(light, wanted);
    }
}

fn wanted_kind(panel: &PropertyPanelSpec) -> Option<LightDefinitionTypeEnum> {
    let mut controls = panel.sections.iter().flat_map(|it| &it.controls);
    let shown = controls.find_map(|control| match control {
        PanelControlSpec::EnumChoice { id, selected, .. } if id == TYPE => Some(selected),
        _ => None,
    })?;
    KINDS.iter().find(|it| it.1 == shown).map(|it| it.0)
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    fn selected_lights(&self) -> Result<Vec<LightInfo>, String> {
        let lights = self.workspace.lights();
        let places = self.frame.studio_tools.selected_lights.iter();
        let found: Vec<_> = places.filter_map(|it| lights.get(*it).cloned()).collect();
        if found.is_empty() {
            return Err(format!("{TITLE}: select a light in the Light Lister"));
        }
        Ok(found)
    }

    pub(super) fn open_light_editor(&mut self) -> Result<(), String> {
        let panel = panel_of(&self.selected_lights()?);
        self.open_studio_panel(panel);
        Ok(())
    }

    pub(super) fn accept_light_editor(
        &mut self,
        panel: &PropertyPanelSpec,
    ) -> Result<String, String> {
        let change = LightChange::of(panel)?;
        let lights = self.selected_lights()?;
        let count = lights.len();
        for mut light in lights {
            change.apply(&mut light);
            self.change_light(light)?;
        }
        Ok(format!("Changed {count} lights"))
    }
}
