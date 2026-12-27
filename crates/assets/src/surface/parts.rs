// SPDX-License-Identifier: GPL-2.0-only
//! Colors, presets and sections that more than one kind of appearance has.

use super::schema::{
    CUSTOM, Field,
    Kind::{Color, Image},
    Section, Switch, field, preset, section, share,
};

pub(super) const WHITE: [u8; 3] = [255; 3];
pub(super) const GRAY: [u8; 3] = [80; 3];
pub(super) const STONE_GRAY: [u8; 3] = [120; 3];
pub(super) const GLASS_COLORS: &[&str] = &[
    "Clear",
    "Green",
    "Gray",
    "Blue",
    "Blue Green",
    "Bronze",
    CUSTOM,
];
pub(super) const REFRACTION: &[(&str, f64)] = &[
    ("Air", 1.0),
    ("Water", 1.33),
    ("Alcohol", 1.36),
    ("Quartz", 1.46),
    ("Glass", 1.52),
    ("Diamond", 2.3),
];
pub(super) const LUMINANCE: &[(&str, f64)] = &[
    ("Dim Glow", 10.0),
    ("LED Panel", 100.0),
    ("LED Screen", 140.0),
    ("Cell Phone Screen", 200.0),
    ("CRT Television", 250.0),
    ("Lamp Shade Exterior", 1300.0),
    ("Lamp Shade Interior", 2500.0),
    ("Desk Lamp Lens", 10_000.0),
    ("Halogen Lamp Lens", 10_000.0),
    ("Frosted Bulb", 210_000.0),
];
pub(super) const TEMPERATURE: &[(&str, f64)] = &[
    ("Candle", 1850.0),
    ("Incandescent Bulb", 2800.0),
    ("Floodlight", 3400.0),
    ("Moonlight", 4100.0),
    ("Daylight Warm", 5000.0),
    ("Daylight Cool", 6000.0),
    ("Xenon Arc Lamp", 6420.0),
    ("TV Screen", 9320.0),
];

pub(super) const fn refraction() -> Field {
    let kind = preset(REFRACTION, "Glass", 1.52, [0.01, 5.0]);
    field("refraction", "Refraction", kind)
}

const TINT: &[Field] = &[field("tint.color", "Tint Color", Color(GRAY))];

pub(super) const fn tint() -> Section {
    section("tint", "Tint", Switch::Off, TINT)
}

pub(super) const fn relief(switch: Switch, fields: &'static [Field]) -> Section {
    section("relief", "Relief Pattern", switch, fields)
}

pub(super) const PLAIN_RELIEF: &[Field] = &[
    field("relief.image", "Image", Image(None)),
    field("relief.amount", "Amount", share(0.3)),
];
