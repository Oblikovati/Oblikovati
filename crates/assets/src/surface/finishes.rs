// SPDX-License-Identifier: GPL-2.0-only
//! The optical values that belong to the names in the lists of each kind.

use super::{schema::CUSTOM, values::Values};

/// The first optical values, before the optional effects.
pub(super) struct Finish {
    pub(super) color: [u8; 3],
    pub(super) roughness: f64,
    pub(super) metalness: f64,
    pub(super) mirrored: [f64; 2],
    pub(super) opacity: f64,
    pub(super) coat: f64,
}

const CLEAR: f64 = 0.25;
/// A surface that does not conduct: 4 % of the light for a direct view, all for a grazing view.
const DIELECTRIC: [f64; 2] = [0.04, 0.6];

fn matte(color: [u8; 3], roughness: f64) -> Finish {
    Finish {
        color,
        roughness,
        metalness: 0.0,
        mirrored: DIELECTRIC,
        opacity: 1.0,
        coat: 0.0,
    }
}

/// Read the values of one kind of appearance.
pub(super) fn finish(family: &str, values: &Values<'_>) -> Finish {
    let color = values.color("color").unwrap_or([128; 3]);
    let named = roughness(values.choice("finish").unwrap_or_default());
    match family {
        "Generic" => generic(color, values),
        "Concrete" => concrete(color, values),
        "Glazing" | "Solid Glass" => glass(values),
        "Metal" => metal(color, named, values),
        "Metallic Paint" => paint(color, values),
        "Mirror" => mirror(color),
        "Plastic" => plastic(color, named, values),
        "Water" => water(values),
        "Wood" => matte(stain(values), named),
        _ => matte(color, named),
    }
}

fn mirror(color: [u8; 3]) -> Finish {
    Finish {
        metalness: 1.0,
        mirrored: [0.95, 1.0],
        ..matte(color, 0.0)
    }
}

fn plastic(color: [u8; 3], named: f64, values: &Values<'_>) -> Finish {
    let opacity = if values.choice("type") == Some("Plastic (Transparent)") {
        0.45
    } else {
        1.0
    };
    Finish {
        opacity,
        ..matte(color, named)
    }
}

/// The roughness of a finish; the names mean the same in all lists.
fn roughness(name: &str) -> f64 {
    match name {
        "Polished" | "High Gloss / Glazed" | "Glossy Varnish" | "Gloss" => 0.08,
        "Glossy" | "Semi-gloss" | "Semi-gloss Varnish" | "Semi-polished" => 0.25,
        "Pearl" | "Satin" | "Satin Varnish" | "Brushed" => 0.45,
        "Platinum" | "Eggshell" => 0.65,
        "Matte" => 0.8,
        _ => 0.95,
    }
}

fn generic(color: [u8; 3], values: &Values<'_>) -> Finish {
    let is_metal = values.choice("highlights") == Some("Metallic");
    Finish {
        metalness: if is_metal { 1.0 } else { 0.0 },
        ..matte(
            color,
            1.0 - values.number("glossiness").unwrap_or(50.0) / 100.0,
        )
    }
}

fn concrete(color: [u8; 3], values: &Values<'_>) -> Finish {
    let bare = match values.choice("bump.type") {
        Some("Polished") => 0.4,
        Some("Smooth") => 0.7,
        _ => 0.95,
    };
    let (share, coat) = concrete_sealant(values.choice("sealant"));
    let weathered = if values.is_on("weathering") {
        0.92
    } else {
        1.0
    };
    let tinted = color.map(|it| (f64::from(it) * weathered) as u8);
    Finish {
        coat,
        ..matte(tinted, bare * share)
    }
}

fn concrete_sealant(sealant: Option<&str>) -> (f64, f64) {
    match sealant {
        Some("Epoxy") => (0.2, 0.9),
        Some("Acrylic") => (0.55, 0.4),
        _ => (1.0, 0.0),
    }
}

fn metal(custom: [u8; 3], roughness: f64, values: &Values<'_>) -> Finish {
    let color = match values.choice("type").unwrap_or_default() {
        "Anodized Aluminum" => custom,
        "Chrome" => [222, 226, 231],
        "Copper" => [215, 121, 77],
        "Brass" => [215, 172, 78],
        "Bronze" => [171, 116, 69],
        "Stainless Steel" => [169, 179, 190],
        "Zinc" => [163, 171, 179],
        _ => [195, 202, 211],
    };
    Finish {
        metalness: 1.0,
        ..matte(color, roughness)
    }
}

fn glass(values: &Values<'_>) -> Finish {
    let color = match values.choice("glass").unwrap_or_default() {
        "Green" => [150, 215, 165],
        "Gray" => [140, 145, 150],
        "Blue" => [110, 160, 235],
        "Blue Green" => [110, 205, 205],
        "Bronze" => [185, 140, 95],
        CUSTOM => values.color("color").unwrap_or([255; 3]),
        _ => [245, 250, 250],
    };
    let direct = values.number("reflectance").unwrap_or_default() / 100.0;
    // Each sheet takes some light away.
    let sheets = values.number("sheets").unwrap_or(1.0);
    Finish {
        mirrored: [direct, 1.0],
        opacity: 1.0 - (1.0 - CLEAR).powf(sheets.max(1.0)),
        ..matte(color, values.number("roughness").unwrap_or(0.0))
    }
}

fn paint(color: [u8; 3], values: &Values<'_>) -> Finish {
    let share = |id| values.number(id).unwrap_or_default() / 100.0;
    let (roughness, coat) = match values.choice("coat.type") {
        Some("Chrome") => (0.02, 1.0),
        Some("Matte") => (0.75, 0.1),
        Some(CUSTOM) => (1.0 - share("coat.glossiness"), 1.0 - share("coat.falloff")),
        _ => (0.12, 0.7),
    };
    let peel = values.choice("coat.finish") == Some("Orange Peel");
    Finish {
        roughness: (roughness + 0.2 * share("spread") + if peel { 0.15 } else { 0.0 }).min(1.0),
        metalness: 0.35,
        coat,
        ..matte(color, roughness)
    }
}

fn water(values: &Values<'_>) -> Finish {
    let kind = values.choice("type").unwrap_or_default();
    let has_color = !matches!(kind, "Swimming Pool" | "Generic Reflecting Pool");
    let name = if has_color {
        values.choice("water").unwrap_or_default()
    } else {
        kind
    };
    Finish {
        mirrored: [0.06, 1.0],
        opacity: 0.75,
        ..matte(water_color(name, values), 0.05)
    }
}

fn water_color(name: &str, values: &Values<'_>) -> [u8; 3] {
    match name {
        "Swimming Pool" => [90, 190, 215],
        "Tropical" => [40, 170, 180],
        "Algae/Green" => [70, 110, 60],
        "Murky/Brown" => [110, 90, 60],
        "Generic Reflecting Pool" => [40, 55, 65],
        "Generic Stream/River" => [70, 100, 95],
        "Generic Pond/Lake" => [55, 85, 85],
        "Generic Sea/Ocean" => [25, 65, 100],
        _ => values.color("color").unwrap_or([40, 110, 140]),
    }
}

/// The color below a wood picture, which is the stain while the user wants one.
fn stain(values: &Values<'_>) -> [u8; 3] {
    if values.flag("stained") {
        return values.color("stain").unwrap_or([255; 3]);
    }
    [170, 120, 70]
}
