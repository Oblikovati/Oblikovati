// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_api::types::Color3;

fn upgraded(saved: &str) -> SurfaceDefinition {
    let older: OlderSettings = serde_yaml_ng::from_str(saved).unwrap();
    let mut info = AppearanceInfo::default();
    info.base.color = Color3 {
        r: 1.0,
        g: 0.0,
        b: 0.0,
    };
    info.geometry.opacity = 1.0;
    older.upgrade(&info).unwrap().unwrap()
}

#[test]
fn an_older_ceramic_keeps_its_values() {
    let saved = "{ceramic: {kind: ceramic, finish: satin, finishBumps: {enabled: true, amount: 35}, tint: {enabled: true, color: [1, 2, 3]}}}";
    let definition = upgraded(saved);
    let values = definition.read();
    assert_eq!(definition.kind(), "Ceramic");
    assert_eq!(values.choice("type"), Some("Ceramic"));
    assert_eq!(values.choice("finish"), Some("Satin"));
    assert!(values.is_on("bump") && values.is_on("tint"));
    assert_eq!(values.number("bump.amount"), Some(0.35));
    assert_eq!(values.color("tint.color"), Some([1, 2, 3]));
    assert_eq!(values.color("color"), Some([255, 0, 0]));
}

#[test]
fn an_older_concrete_and_metal_keep_their_lists() {
    let concrete = upgraded("{concrete: {sealant: epoxy, finish: broomCurved, weathering: false}}");
    assert_eq!(concrete.read().choice("sealant"), Some("Epoxy"));
    assert_eq!(concrete.read().choice("bump.type"), Some("Broom Curved"));
    assert!(!concrete.read().is_on("weathering"));
    let metal = upgraded("{metal: {kind: stainlessSteel, finish: semiPolished}}");
    assert_eq!(metal.read().choice("type"), Some("Stainless Steel"));
    assert_eq!(metal.read().choice("finish"), Some("Semi-polished"));
}

#[test]
fn older_generic_effects_become_sections() {
    let saved = "{reflectivity: {enabled: true, direct: 60, oblique: 80}, \
        transparency: {enabled: true, amount: 10, refraction: water}, \
        genericEffects: {illumination: {enabled: true, color: [9, 8, 7], temperature: 3000}}, \
        checker: {colors: [[1, 1, 1], [2, 2, 2]], sizeMm: [20, 40], linkScale: false, soften: 50, repeat: [tile, clamp]}}";
    let definition = upgraded(saved);
    let values = definition.read();
    assert_eq!(values.number("reflectivity.oblique"), Some(80.0));
    assert_eq!(values.choice("refraction"), Some("Water"));
    assert_eq!(values.number("temperature"), Some(3000.0));
    let checker = &definition.textures["image"];
    assert_eq!(checker.sample_size(), [20.0, 40.0]);
    assert_eq!(checker.values().number("soften"), Some(0.5));
    assert_eq!(checker.values().color("color2"), Some([2, 2, 2]));
    assert_eq!(checker.values().choice("repeat-y"), Some("None"));
}

#[test]
fn a_record_without_older_settings_has_nothing_to_upgrade() {
    let older = OlderSettings::default();
    assert_eq!(older.upgrade(&AppearanceInfo::default()), Ok(None));
}
