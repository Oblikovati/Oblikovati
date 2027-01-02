// SPDX-License-Identifier: GPL-2.0-only
//! The first panel of Mass Properties: the wanted values and how they are found (#4405).

use super::{AREA, CENTROID, COMMAND, NAME, VOLUME, section};
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};
use oblikovati_foundation::Dimension;

const WANTED: [&str; 3] = [AREA, VOLUME, CENTROID];
const TYPE: &str = "Type";
const SOLID: &str = "Solid";
const INTERIOR: &str = "Shell Interior";
const POINT: &str = "Create Centroid Point";
const TOLERANCE: &str = "Tolerance";
/// The same tolerance in percent. It follows the first field, thus the user cannot change it.
const PERCENT: &str = "tolerancePercent";
pub(super) const RESET: &str = "Reset";
/// The usual relative tolerance, and the limits of the tolerance.
const USUAL: f64 = 0.01;
const LIMITS: [f64; 2] = [1e-5, 0.1];

/// What the user wants to know.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct MassOptions {
    wanted: Vec<String>,
    /// Only the space inside the shells.
    pub(super) interior: bool,
    /// The model gets a point at the centroid.
    pub(super) makes_point: bool,
    /// The largest error of a value, as a part of it.
    pub(super) tolerance: f64,
}

impl MassOptions {
    pub(super) fn wants(&self, name: &str) -> bool {
        self.wanted.iter().any(|wanted| wanted == name)
    }

    /// The accuracy of the API that is not worse than the tolerance.
    pub(super) fn accuracy(&self) -> &'static str {
        match self.tolerance {
            fine if fine < 1e-3 => "high",
            usual if usual <= USUAL => "medium",
            _ => "low",
        }
    }

    /// Read the open panel. The error tells which field has no correct value.
    pub(super) fn of(panel: &PropertyPanelSpec) -> Result<Self, String> {
        let mut options = Self {
            wanted: Vec::new(),
            interior: false,
            makes_point: false,
            tolerance: USUAL,
        };
        for control in panel.sections.iter().flat_map(|it| &it.controls) {
            options.take(control)?;
        }
        Ok(options)
    }

    fn take(&mut self, control: &PanelControlSpec) -> Result<(), String> {
        match control {
            PanelControlSpec::Toggle {
                id, checked: true, ..
            } if id == POINT => self.makes_point = true,
            PanelControlSpec::Toggle {
                id, checked: true, ..
            } => self.wanted.push(id.clone()),
            PanelControlSpec::EnumChoice { selected, .. } => self.interior = selected == INTERIOR,
            PanelControlSpec::QuantityInput { id, expression, .. } if id == TOLERANCE => {
                self.tolerance = read_tolerance(expression)?;
            }
            _ => {}
        }
        Ok(())
    }
}

fn read_tolerance(text: &str) -> Result<f64, String> {
    let [least, most] = LIMITS;
    let value = text.trim().parse().ok();
    let value = value.filter(|value| (least..=most).contains(value));
    value.ok_or_else(|| {
        format!("{NAME}: {TOLERANCE} {text:?}: expected a number from {least} to {most}")
    })
}

fn switch(name: &str, checked: bool) -> PanelControlSpec {
    PanelControlSpec::Toggle {
        id: name.into(),
        label: name.into(),
        checked,
    }
}

fn number(id: &str, text: String) -> PanelControlSpec {
    PanelControlSpec::QuantityInput {
        id: id.into(),
        label: TOLERANCE.into(),
        dimension: Dimension::Unitless,
        expression: text,
        parameter_menu: false,
    }
}

fn percent_text(tolerance: f64) -> String {
    format!("{} %", tolerance * 100.0)
}

fn type_choice() -> PanelControlSpec {
    PanelControlSpec::EnumChoice {
        id: TYPE.into(),
        label: TYPE.into(),
        options: [SOLID, INTERIOR].map(String::from).into(),
        selected: SOLID.into(),
        radio: false,
    }
}

pub(super) fn options_panel() -> PropertyPanelSpec {
    let mut controls = WANTED.map(|name| switch(name, true)).to_vec();
    controls.push(type_choice());
    controls.push(switch(POINT, false));
    controls.push(number(TOLERANCE, format!("{USUAL:.5}")));
    controls.push(number(PERCENT, percent_text(USUAL)));
    controls.push(PanelControlSpec::Button {
        id: RESET.into(),
        label: RESET.into(),
        enabled: true,
    });
    let mut panel = section(COMMAND, format!("{NAME} Options"), controls);
    panel.sliders.insert(TOLERANCE.into(), LIMITS);
    panel.disabled_fields.insert(PERCENT.into());
    panel
}

/// Write the tolerance of the first field into the second one. A text that is not complete leaves
/// the second field as it is.
pub(super) fn with_percent(mut panel: PropertyPanelSpec) -> PropertyPanelSpec {
    let Ok(options) = MassOptions::of(&panel) else {
        return panel;
    };
    let controls = panel.sections.iter_mut().flat_map(|it| &mut it.controls);
    for control in controls.filter(|it| it.id() == PERCENT) {
        if let PanelControlSpec::QuantityInput { expression, .. } = control {
            *expression = percent_text(options.tolerance);
        }
    }
    panel
}
