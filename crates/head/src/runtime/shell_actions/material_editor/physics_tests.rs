// SPDX-License-Identifier: GPL-2.0-only
use super::*;

/// A material and the values that the document stores beside it.
#[derive(Default)]
struct Stored {
    info: MaterialInfo,
    shear: f64,
    damping: f64,
    is_treated: bool,
    conductivity: [f64; 3],
}

impl Stored {
    fn steel() -> Self {
        let mut stored = Self::default();
        stored.info.density = 7850.;
        stored.info.thermal.specific_heat = 460.;
        stored.info.thermal.conductivity = 50.;
        stored.info.thermal.expansion_coeff = 1.2e-5;
        stored.info.mechanical.youngs_modulus = 210.;
        stored.info.mechanical.poissons_ratio = 0.25;
        stored
    }

    fn more(&mut self) -> (&mut MaterialInfo, ExtendedPhysics<'_>) {
        let more = ExtendedPhysics {
            shear_modulus: &mut self.shear,
            damping_coefficient: &mut self.damping,
            thermally_treated: &mut self.is_treated,
            conductivity: &mut self.conductivity,
        };
        (&mut self.info, more)
    }

    fn read(&mut self) -> GuiMaterialPhysics {
        let (info, more) = self.more();
        read(info, &more)
    }

    fn change(&mut self, change: impl FnOnce(&mut GuiMaterialPhysics)) {
        let was = self.read();
        let mut now = was.clone();
        change(&mut now);
        let (info, more) = self.more();
        store(info, more, &was, &now);
    }
}

fn assert_near(actual: f64, expected: f64) {
    let error = (actual - expected).abs();
    assert!(error <= expected.abs() * 1e-12, "{actual} != {expected}");
}

#[test]
fn the_editor_shows_its_own_units_and_the_derived_shear_modulus() {
    let shown = Stored::steel().read();
    assert_near(shown.specific_heat, 0.46);
    assert_near(shown.thermal_expansion[0], 12.);
    assert_near(shown.shear_modulus[0], 84.);
    assert_eq!(shown.behavior, Behavior::Isotropic);
}

#[test]
fn a_changed_value_goes_back_in_the_units_of_the_document() {
    let mut stored = Stored::steel();
    stored.change(|now| {
        now.specific_heat = 0.5;
        now.thermal_expansion = [11.; 3];
        now.thermally_treated = true;
        now.damping_coefficient = 0.02;
    });
    assert_near(stored.info.thermal.specific_heat, 500.);
    assert_near(stored.info.thermal.expansion_coeff, 1.1e-5);
    assert!(stored.is_treated);
    assert_eq!(stored.damping, 0.02);
}

#[test]
fn a_value_that_the_user_did_not_change_stays_bit_for_bit() {
    let mut stored = Stored::steel();
    stored.info.thermal.expansion_coeff = 1.0e-5 / 3.;
    let before = stored.info.thermal.expansion_coeff.to_bits();
    stored.change(|now| now.density = 7900.);
    assert_eq!(stored.info.thermal.expansion_coeff.to_bits(), before);
    assert_eq!(stored.info.density, 7900.);
    assert_eq!(stored.shear, 0., "the shear modulus stays derived");
}

#[test]
fn a_directional_material_has_its_planes_in_the_order_of_the_editor() {
    let mut stored = Stored::steel();
    stored.change(|now| {
        now.behavior = Behavior::Orthotropic;
        now.youngs_modulus = [1., 2., 3.];
        now.shear_modulus = [12., 23., 13.];
        now.poissons_ratio = [0.12, 0.23, 0.13];
        now.thermal_conductivity = [5., 6., 7.];
    });
    let own = &stored.info.anisotropic;
    assert_eq!([own.e1, own.e2, own.e3], [1., 2., 3.]);
    assert_eq!([own.g12, own.g23, own.g13], [12., 23., 13.]);
    assert_eq!([own.nu12, own.nu23, own.nu13], [0.12, 0.23, 0.13]);
    assert_near(own.alpha2, 1.2e-5);
    assert_eq!(stored.conductivity, [5., 6., 7.]);
    assert_eq!(stored.info.isotropy_class, ORTHOTROPIC.0);
    assert_eq!(stored.read().shear_modulus, [12., 23., 13.]);
}

#[test]
fn the_plane_of_a_transversely_isotropic_material_has_one_value() {
    let mut stored = Stored::steel();
    stored.change(|now| {
        now.behavior = Behavior::TransverseIsotropic;
        now.youngs_modulus = [1., 2., 3.];
    });
    let own = &stored.info.anisotropic;
    assert_eq!([own.e1, own.e2, own.e3], [1., 1., 3.]);
}

#[test]
fn a_material_can_become_isotropic_again() {
    let mut stored = Stored::steel();
    stored.change(|now| {
        now.behavior = Behavior::Orthotropic;
        now.youngs_modulus = [1., 2., 3.];
    });
    stored.change(|now| now.behavior = Behavior::Isotropic);
    assert_eq!(stored.info.mechanical.youngs_modulus, 1.);
    assert_eq!(stored.info.isotropy_class, ISOTROPIC.0);
}
