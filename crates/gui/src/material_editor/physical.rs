// SPDX-License-Identifier: GPL-2.0-only
//! Physical tab for the Material Editor (Isotropic, Orthotropic, Transverse Isotropic).
use super::{MaterialDraft, normalize_isotropy};
use imgui::{Condition, Ui};

#[derive(Default)]
pub(super) struct PhysicalState {
    expand_mechanical: bool,
}

const BEHAVIORS: [(&str, &str); 3] = [
    ("isotropic", "Isotropic"),
    ("orthotropic", "Orthotropic"),
    ("transversely-isotropic", "Transverse Isotropic"),
];

pub(super) fn draw(
    ui: &Ui,
    body_height: f32,
    draft: &mut MaterialDraft,
    state: &mut PhysicalState,
) {
    let current = normalize_isotropy(&draft.isotropy_class);
    let preview = BEHAVIORS
        .iter()
        .find(|(key, _)| *key == current)
        .map_or("Isotropic", |(_, label)| *label);
    if let Some(_combo) = ui.begin_combo("Behavior", preview) {
        for (key, label) in BEHAVIORS {
            if ui.selectable_config(label).selected(current == key).build() {
                if current == "isotropic" && key != "isotropic" {
                    state.expand_mechanical = true;
                }
                draft.isotropy_class = key.into();
            }
        }
    }
    let directional = normalize_isotropy(&draft.isotropy_class) != "isotropic";
    let list_height = (body_height - ui.frame_height_with_spacing() - 4.).max(64.);
    ui.child_window("##material-physical-properties")
        .size([0., list_height])
        .build(|| {
            draw_basic_thermal(ui, draft, directional);
            draw_mechanical(ui, draft, directional, state);
            draw_strength(ui, draft);
        });
}

fn draw_basic_thermal(ui: &Ui, draft: &mut MaterialDraft, directional: bool) {
    let Some(_section) = ui
        .tree_node_config("Basic Thermal")
        .default_open(true)
        .push()
    else {
        return;
    };
    if directional {
        scalar_field(
            ui,
            "Thermal Conductivity X",
            &mut draft.metadata.thermal_conductivity_xyz[0],
            1.0,
            "%.3f W/(m*K)",
        );
        scalar_field(
            ui,
            "Thermal Conductivity Y",
            &mut draft.metadata.thermal_conductivity_xyz[1],
            1.0,
            "%.3f W/(m*K)",
        );
        scalar_field(
            ui,
            "Thermal Conductivity Z",
            &mut draft.metadata.thermal_conductivity_xyz[2],
            1.0,
            "%.3f W/(m*K)",
        );
        scalar_field(
            ui,
            "Specific Heat",
            &mut draft.thermal.specific_heat,
            10.0,
            "%.3f J/(kg*K)",
        );
        scalar_field(
            ui,
            "Thermal Expansion X",
            &mut draft.anisotropic.alpha1,
            1e-6,
            "%.3e 1/K",
        );
        scalar_field(
            ui,
            "Thermal Expansion Y",
            &mut draft.anisotropic.alpha2,
            1e-6,
            "%.3e 1/K",
        );
        scalar_field(
            ui,
            "Thermal Expansion Z",
            &mut draft.anisotropic.alpha3,
            1e-6,
            "%.3e 1/K",
        );
    } else {
        scalar_field(
            ui,
            "Thermal Conductivity",
            &mut draft.thermal.conductivity,
            1.0,
            "%.3f W/(m*K)",
        );
        scalar_field(
            ui,
            "Specific Heat",
            &mut draft.thermal.specific_heat,
            10.0,
            "%.3f J/(kg*K)",
        );
        scalar_field(
            ui,
            "Thermal Expansion Coefficient",
            &mut draft.thermal.expansion_coeff,
            1e-6,
            "%.3e 1/K",
        );
    }
}

fn draw_mechanical(
    ui: &Ui,
    draft: &mut MaterialDraft,
    directional: bool,
    state: &mut PhysicalState,
) {
    let mut node = ui.tree_node_config("Mechanical");
    if state.expand_mechanical {
        node = node.opened(true, Condition::Always);
        state.expand_mechanical = false;
    }
    let Some(_section) = node.push() else {
        return;
    };
    if directional {
        scalar_field(
            ui,
            "Young's Modulus X",
            &mut draft.anisotropic.e1,
            1.0,
            "%.3f GPa",
        );
        scalar_field(
            ui,
            "Young's Modulus Y",
            &mut draft.anisotropic.e2,
            1.0,
            "%.3f GPa",
        );
        scalar_field(
            ui,
            "Young's Modulus Z",
            &mut draft.anisotropic.e3,
            1.0,
            "%.3f GPa",
        );
        scalar_field(
            ui,
            "Poisson's Ratio XY",
            &mut draft.anisotropic.nu12,
            0.01,
            "%.3f",
        );
        scalar_field(
            ui,
            "Poisson's Ratio YZ",
            &mut draft.anisotropic.nu23,
            0.01,
            "%.3f",
        );
        scalar_field(
            ui,
            "Poisson's Ratio XZ",
            &mut draft.anisotropic.nu13,
            0.01,
            "%.3f",
        );
        scalar_field(
            ui,
            "Shear Modulus XY",
            &mut draft.anisotropic.g12,
            1.0,
            "%.3f GPa",
        );
        scalar_field(
            ui,
            "Shear Modulus YZ",
            &mut draft.anisotropic.g23,
            1.0,
            "%.3f GPa",
        );
        scalar_field(
            ui,
            "Shear Modulus XZ",
            &mut draft.anisotropic.g13,
            1.0,
            "%.3f GPa",
        );
    } else {
        scalar_field(
            ui,
            "Young's Modulus",
            &mut draft.mechanical.youngs_modulus,
            1.0,
            "%.3f GPa",
        );
        scalar_field(
            ui,
            "Poisson's Ratio",
            &mut draft.mechanical.poissons_ratio,
            0.01,
            "%.3f",
        );
        scalar_field(
            ui,
            "Shear Modulus",
            &mut draft.metadata.shear_modulus,
            1.0,
            "%.3f GPa",
        );
    }
    scalar_field(ui, "Density", &mut draft.density, 0.1, "%.3f g/cm3");
    scalar_field(
        ui,
        "Damping Coefficient",
        &mut draft.metadata.damping_coefficient,
        0.01,
        "%.3f",
    );
}

fn draw_strength(ui: &Ui, draft: &mut MaterialDraft) {
    let Some(_section) = ui.tree_node_config("Strength").push() else {
        return;
    };
    scalar_field(
        ui,
        "Yield Strength",
        &mut draft.mechanical.yield_strength,
        1.0,
        "%.3f MPa",
    );
    scalar_field(
        ui,
        "Tensile Strength",
        &mut draft.mechanical.ultimate_tensile_strength,
        1.0,
        "%.3f MPa",
    );
    ui.checkbox("Thermally Treated", &mut draft.metadata.thermally_treated);
}

fn scalar_field(ui: &Ui, label: &str, value: &mut f64, step: f64, format: &str) {
    ui.set_next_item_width(180.);
    if ui
        .input_scalar(label, value)
        .step(step)
        .display_format(format)
        .build()
        && (!value.is_finite() || *value < 0.)
    {
        *value = 0.;
    }
}
