// SPDX-License-Identifier: GPL-2.0-only
//! The physical values of a material in the units of the Material Editor (#4429).
//!
//! The document stores J/(kg K) and 1/K; the editor shows J/(g C) and micrometers for each meter
//! and degree. A value that the user did not change stays bit for bit as the document has it.

use oblikovati_api::{
    types::{AnisotropicElastic, ISOTROPIC, IsotropyClass, ORTHOTROPIC, TRANSVERSELY_ISOTROPIC},
    wire::MaterialInfo,
};
use oblikovati_gui::{GuiMaterialBehavior as Behavior, GuiMaterialPhysics};

const JOULES_PER_KG_IN_GRAM: f64 = 1e3;
const MICROMETERS_IN_METER: f64 = 1e6;

/// The physical values that the document stores beside the record of the material.
pub(super) struct ExtendedPhysics<'a> {
    pub(super) shear_modulus: &'a mut f64,
    pub(super) damping_coefficient: &'a mut f64,
    pub(super) thermally_treated: &'a mut bool,
    /// Along X, Y and Z; zero when the material has one conductivity.
    pub(super) conductivity: &'a mut [f64; 3],
}

pub(super) fn read(info: &MaterialInfo, more: &ExtendedPhysics<'_>) -> GuiMaterialPhysics {
    let (own, solid) = (&info.anisotropic, &info.mechanical);
    let behavior = behavior(&info.isotropy_class);
    let pick = |axes: [f64; 3], one: f64| directional(behavior, axes, one);
    let expansions = [own.alpha1, own.alpha2, own.alpha3];
    let expansion = pick(expansions, info.thermal.expansion_coeff);
    let shear = shear_modulus(info, *more.shear_modulus);
    GuiMaterialPhysics {
        thermal_conductivity: pick(*more.conductivity, info.thermal.conductivity),
        thermal_expansion: expansion.map(|it| it * MICROMETERS_IN_METER),
        youngs_modulus: pick([own.e1, own.e2, own.e3], solid.youngs_modulus),
        poissons_ratio: pick([own.nu12, own.nu23, own.nu13], solid.poissons_ratio),
        shear_modulus: pick([own.g12, own.g23, own.g13], shear),
        damping_coefficient: *more.damping_coefficient,
        thermally_treated: *more.thermally_treated,
        ..read_common(info, behavior)
    }
}

/// The values that do not depend on a direction.
fn read_common(info: &MaterialInfo, behavior: Behavior) -> GuiMaterialPhysics {
    GuiMaterialPhysics {
        behavior,
        specific_heat: info.thermal.specific_heat / JOULES_PER_KG_IN_GRAM,
        density: info.density,
        yield_strength: info.mechanical.yield_strength,
        tensile_strength: info.mechanical.ultimate_tensile_strength,
        ..Default::default()
    }
}

/// The values along the axes. A material with one value has it along each axis, and thus a change
/// to a directional behavior starts from it.
fn directional(behavior: Behavior, axes: [f64; 3], one: f64) -> [f64; 3] {
    let is_known = behavior != Behavior::Isotropic && axes != [0.; 3];
    if is_known { axes } else { [one; 3] }
}

/// An isotropic material without its own shear modulus has E / (2 (1 + v)).
fn shear_modulus(info: &MaterialInfo, stored: f64) -> f64 {
    let solid = &info.mechanical;
    if stored == 0. {
        return solid.youngs_modulus / (2. * (1. + solid.poissons_ratio));
    }
    stored
}

fn behavior(class: &str) -> Behavior {
    match class {
        it if it == ORTHOTROPIC.0 => Behavior::Orthotropic,
        it if it == TRANSVERSELY_ISOTROPIC.0 => Behavior::TransverseIsotropic,
        _ => Behavior::Isotropic,
    }
}

fn class(behavior: Behavior) -> IsotropyClass {
    match behavior {
        Behavior::Isotropic => ISOTROPIC,
        Behavior::Orthotropic => ORTHOTROPIC,
        Behavior::TransverseIsotropic => TRANSVERSELY_ISOTROPIC,
    }
}

/// Write the values that are different from `was`. A new behavior writes each of its values.
pub(super) fn store(
    info: &mut MaterialInfo,
    more: ExtendedPhysics<'_>,
    was: &GuiMaterialPhysics,
    now: &GuiMaterialPhysics,
) {
    store_common(info, was, now);
    let dampings = [was, now].map(|it| it.damping_coefficient);
    put(more.damping_coefficient, dampings[0], dampings[1], 1.);
    *more.thermally_treated = now.thermally_treated;
    let was = known_values(was, now.behavior);
    info.isotropy_class = class_after(&info.isotropy_class, now.behavior);
    if now.behavior == Behavior::Isotropic {
        return store_scalars(info, more.shear_modulus, &was, now);
    }
    let conductivity = along_axes(now, now.thermal_conductivity);
    let stored = more.conductivity.each_mut();
    put_axes(stored, &was.thermal_conductivity, &conductivity, 1.);
    store_axes(&mut info.anisotropic, &was, now);
}

/// The stored name of the class stays when the behavior stays.
fn class_after(stored: &str, now: Behavior) -> String {
    match behavior(stored) == now {
        true => stored.to_owned(),
        false => class(now).0.into_owned(),
    }
}

/// NaN is different from each value, thus the values of a new behavior are all written.
fn known_values(was: &GuiMaterialPhysics, now: Behavior) -> GuiMaterialPhysics {
    if was.behavior == now {
        return was.clone();
    }
    let unknown = [f64::NAN; 3];
    GuiMaterialPhysics {
        thermal_conductivity: unknown,
        thermal_expansion: unknown,
        youngs_modulus: unknown,
        poissons_ratio: unknown,
        shear_modulus: unknown,
        ..was.clone()
    }
}

fn store_common(info: &mut MaterialInfo, was: &GuiMaterialPhysics, now: &GuiMaterialPhysics) {
    let heat = &mut info.thermal.specific_heat;
    put(
        heat,
        was.specific_heat,
        now.specific_heat,
        JOULES_PER_KG_IN_GRAM,
    );
    put(&mut info.density, was.density, now.density, 1.);
    let solid = &mut info.mechanical;
    put(
        &mut solid.yield_strength,
        was.yield_strength,
        now.yield_strength,
        1.,
    );
    let tensile = &mut solid.ultimate_tensile_strength;
    put(tensile, was.tensile_strength, now.tensile_strength, 1.);
}

fn store_scalars(
    info: &mut MaterialInfo,
    shear: &mut f64,
    was: &GuiMaterialPhysics,
    now: &GuiMaterialPhysics,
) {
    let (heat, solid) = (&mut info.thermal, &mut info.mechanical);
    let micro = MICROMETERS_IN_METER.recip();
    let [was_expansion, expansion] = [was, now].map(|it| it.thermal_expansion[0]);
    put(&mut heat.expansion_coeff, was_expansion, expansion, micro);
    let put_first = |target: &mut f64, of: fn(&GuiMaterialPhysics) -> [f64; 3]| {
        put(target, of(was)[0], of(now)[0], 1.);
    };
    put_first(&mut heat.conductivity, |it| it.thermal_conductivity);
    put_first(&mut solid.youngs_modulus, |it| it.youngs_modulus);
    put_first(&mut solid.poissons_ratio, |it| it.poissons_ratio);
    put_first(shear, |it| it.shear_modulus);
}

fn store_axes(own: &mut AnisotropicElastic, was: &GuiMaterialPhysics, now: &GuiMaterialPhysics) {
    let micro = MICROMETERS_IN_METER.recip();
    let expansion = along_axes(now, now.thermal_expansion);
    let targets = [&mut own.alpha1, &mut own.alpha2, &mut own.alpha3];
    put_axes(targets, &was.thermal_expansion, &expansion, micro);
    let young = along_axes(now, now.youngs_modulus);
    let targets = [&mut own.e1, &mut own.e2, &mut own.e3];
    put_axes(targets, &was.youngs_modulus, &young, 1.);
    let targets = [&mut own.g12, &mut own.g23, &mut own.g13];
    put_axes(targets, &was.shear_modulus, &now.shear_modulus, 1.);
    let targets = [&mut own.nu12, &mut own.nu23, &mut own.nu13];
    put_axes(targets, &was.poissons_ratio, &now.poissons_ratio, 1.);
}

/// The plane of the axes 1 and 2 of a transversely isotropic material has one value, and the
/// editor shows that value only.
fn along_axes(now: &GuiMaterialPhysics, values: [f64; 3]) -> [f64; 3] {
    match now.behavior {
        Behavior::TransverseIsotropic => [values[0], values[0], values[2]],
        _ => values,
    }
}

fn put_axes(targets: [&mut f64; 3], was: &[f64; 3], now: &[f64; 3], scale: f64) {
    for ((target, was), now) in targets.into_iter().zip(was).zip(now) {
        put(target, *was, *now, scale);
    }
}

fn put(target: &mut f64, was: f64, now: f64, scale: f64) {
    if was != now {
        *target = now * scale;
    }
}

#[cfg(test)]
#[path = "physics_tests.rs"]
mod tests;
