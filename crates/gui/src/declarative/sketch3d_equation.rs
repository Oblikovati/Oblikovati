// SPDX-License-Identifier: GPL-2.0-only
//! The fields of the 3D equation curve. Their names follow the coordinate system (#4430).

use super::sketch3d_panels::{enum_choice, text_input};
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec};

/// The control that selects the coordinate system.
pub const EQUATION_SYSTEM: &str = "coordinateSystem";
const SYSTEMS: [&str; 3] = ["Cartesian", "Cylindrical", "Spherical"];
const FIELDS: [&str; 3] = ["xExpr", "yExpr", "zExpr"];

/// The names of the three coordinates in `system`; an unknown system has the Cartesian names.
fn names(system: &str) -> [&'static str; 3] {
    match system {
        "Cylindrical" => ["r(t)", "\u{3B8}(t)", "z(t)"],
        "Spherical" => ["r(t)", "\u{3C6}(t)", "\u{3B8}(t)"],
        _ => ["x(t)", "y(t)", "z(t)"],
    }
}

pub(super) fn controls() -> Vec<PanelControlSpec> {
    let mut controls = vec![enum_choice(EQUATION_SYSTEM, "Coordinate System", &SYSTEMS)];
    let coordinates = FIELDS.into_iter().zip(names(SYSTEMS[0]));
    controls.extend(coordinates.map(|(id, name)| text_input(id, name, "0")));
    controls.push(text_input("t0", "tmin", "0"));
    controls.push(text_input("t1", "tmax", "1"));
    controls
}

/// Select `system` in the panel of the equation curve and give the three equations its names.
/// The equations and the range keep their values.
///
/// # Example
/// ```
/// use oblikovati_command_core::ToolLaunchMode;
/// use oblikovati_gui::{Sketch3DPanelKind, equation_in_system};
/// let spec = Sketch3DPanelKind::EquationCurve.panel_spec(ToolLaunchMode::Create);
/// let polar = equation_in_system(spec.clone(), "Cylindrical");
/// assert_ne!(polar, spec);
/// ```
#[must_use]
pub fn equation_in_system(mut spec: PropertyPanelSpec, system: &str) -> PropertyPanelSpec {
    let controls = spec.sections.iter_mut().flat_map(|part| &mut part.controls);
    for control in controls {
        match control {
            PanelControlSpec::EnumChoice { id, selected, .. } if id == EQUATION_SYSTEM => {
                system.clone_into(selected);
            }
            PanelControlSpec::TextInput { id, label, .. } => rename(id, label, system),
            _ => {}
        }
    }
    spec
}

fn rename(id: &str, label: &mut String, system: &str) {
    if let Some(at) = FIELDS.iter().position(|field| *field == id) {
        names(system)[at].clone_into(label);
    }
}
