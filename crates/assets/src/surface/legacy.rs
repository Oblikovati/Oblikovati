// SPDX-License-Identifier: GPL-2.0-only
//! Settings that older versions saved with one record for each kind of appearance.

use super::{definition::SurfaceDefinition, record, texture::SurfaceTexture, values::Stored};
use oblikovati_api::wire::AppearanceInfo;
use serde_yaml_ng::{Mapping, Value};

type Entries = Vec<(&'static str, Stored)>;

/// The records of the older versions, in the metadata of one appearance.
#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(crate) struct OlderSettings {
    reflectivity: Option<Mapping>,
    transparency: Option<Mapping>,
    generic_effects: Option<Mapping>,
    checker: Option<Mapping>,
    ceramic: Option<Mapping>,
    concrete: Option<Mapping>,
    metal: Option<Mapping>,
}

impl OlderSettings {
    /// The settings in the form of this version; `None` when the record has none.
    pub(crate) fn upgrade(
        &self,
        info: &AppearanceInfo,
    ) -> Result<Option<SurfaceDefinition>, String> {
        let typed = [
            ("Ceramic", &self.ceramic, ceramic as fn(&Mapping) -> Entries),
            ("Concrete", &self.concrete, concrete),
            ("Metal", &self.metal, metal),
        ];
        for (kind, saved, read) in typed {
            if let Some(saved) = saved {
                return upgrade_typed(kind, info, saved, read).map(Some);
            }
        }
        self.upgrade_generic(info)
    }

    fn upgrade_generic(&self, info: &AppearanceInfo) -> Result<Option<SurfaceDefinition>, String> {
        let effects = [
            &self.reflectivity,
            &self.transparency,
            &self.generic_effects,
        ];
        if self.checker.is_none() && effects.iter().all(|it| it.is_none()) {
            return Ok(None);
        }
        let mut definition = record::read(info)?;
        self.apply_generic_effects(&mut definition)?;
        Ok(Some(definition))
    }

    fn apply_generic_effects(&self, definition: &mut SurfaceDefinition) -> Result<(), String> {
        if let Some(saved) = &self.reflectivity {
            definition.put(reflectivity(saved));
        }
        if let Some(saved) = &self.transparency {
            definition.put(transparency(saved));
        }
        if let Some(saved) = &self.generic_effects {
            definition.put(generic_effects(saved));
        }
        if let Some(saved) = &self.checker {
            definition.put(number(saved, "fade", "fade", 1.0));
            definition.textures.insert("image".into(), checker(saved)?);
        }
        Ok(())
    }
}

fn upgrade_typed(
    kind: &str,
    info: &AppearanceInfo,
    saved: &Mapping,
    read: fn(&Mapping) -> Entries,
) -> Result<SurfaceDefinition, String> {
    let mut definition = SurfaceDefinition::new(kind)?;
    definition.values.clear();
    let color = record::read(info)?.read().color("color");
    definition.put(color.map(|it| ("color", Stored::Color(it))));
    definition.put(read(saved));
    definition.put(tint(saved));
    Ok(definition)
}

fn reflectivity(saved: &Mapping) -> Entries {
    [
        switched(saved, "reflectivity"),
        number(saved, "direct", "reflectivity.direct", 1.0),
        number(saved, "oblique", "reflectivity.oblique", 1.0),
    ]
    .into_iter()
    .flatten()
    .collect()
}

fn number(
    saved: &Mapping,
    key: &str,
    id: &'static str,
    divisor: f64,
) -> Option<(&'static str, Stored)> {
    let value = saved.get(key)?.as_f64()?;
    Some((id, Stored::Number(value / divisor)))
}

fn switched(saved: &Mapping, id: &'static str) -> Option<(&'static str, Stored)> {
    Some((id, Stored::Flag(saved.get("enabled")?.as_bool()?)))
}

fn color(saved: &Mapping, key: &str) -> Option<[u8; 3]> {
    let parts = saved.get(key)?.as_sequence()?;
    let parts: Vec<u8> = parts
        .iter()
        .filter_map(|part| u8::try_from(part.as_u64()?).ok())
        .collect();
    parts.try_into().ok()
}

fn part<'a>(saved: &'a Mapping, key: &str) -> Option<&'a Mapping> {
    saved.get(key)?.as_mapping()
}

/// `semiPolished` was the saved form of `Semi-polished`.
fn option(saved: &Mapping, key: &str, id: &'static str, names: &[(&str, &str)]) -> Entries {
    let found = saved.get(key).and_then(Value::as_str);
    let name = names.iter().find(|(old, _)| Some(*old) == found);
    let entry = name.map(|(_, new)| (id, Stored::Text((*new).into())));
    entry.into_iter().collect()
}

fn tint(saved: &Mapping) -> Entries {
    let Some(saved) = part(saved, "tint") else {
        return Entries::new();
    };
    let color = color(saved, "color").map(|it| ("tint.color", Stored::Color(it)));
    switched(saved, "tint").into_iter().chain(color).collect()
}

fn strength(saved: &Mapping, key: &str, ids: [&'static str; 2], divisor: f64) -> Entries {
    let Some(saved) = part(saved, key) else {
        return Entries::new();
    };
    let amount = number(saved, "amount", ids[1], divisor);
    switched(saved, ids[0]).into_iter().chain(amount).collect()
}

fn ceramic(saved: &Mapping) -> Entries {
    let kinds = [("ceramic", "Ceramic"), ("porcelain", "Porcelain")];
    let finishes = [
        ("glazed", "High Gloss / Glazed"),
        ("satin", "Satin"),
        ("matte", "Matte"),
    ];
    [
        option(saved, "kind", "type", &kinds),
        option(saved, "finish", "finish", &finishes),
        strength(saved, "finishBumps", ["bump", "bump.amount"], 100.0),
        strength(saved, "relief", ["relief", "relief.amount"], 100.0),
    ]
    .concat()
}

fn concrete(saved: &Mapping) -> Entries {
    let sealants = [("none", "None"), ("epoxy", "Epoxy"), ("acrylic", "Acrylic")];
    let finishes = [
        ("broomStraight", "Broom Straight"),
        ("broomCurved", "Broom Curved"),
        ("smooth", "Smooth"),
        ("polished", "Polished"),
    ];
    let weathering = saved.get("weathering").and_then(Value::as_bool);
    let mut entries = option(saved, "sealant", "sealant", &sealants);
    entries.extend(option(saved, "finish", "bump.type", &finishes));
    entries.extend(weathering.map(|it| ("weathering", Stored::Flag(it))));
    entries
}

const METAL_KINDS: &[(&str, &str)] = &[
    ("aluminum", "Aluminum"),
    ("anodizedAluminum", "Anodized Aluminum"),
    ("chrome", "Chrome"),
    ("copper", "Copper"),
    ("brass", "Brass"),
    ("bronze", "Bronze"),
    ("stainlessSteel", "Stainless Steel"),
    ("zinc", "Zinc"),
];

const METAL_FINISHES: &[(&str, &str)] = &[
    ("polished", "Polished"),
    ("semiPolished", "Semi-polished"),
    ("satin", "Satin"),
    ("brushed", "Brushed"),
];

fn metal(saved: &Mapping) -> Entries {
    [
        option(saved, "kind", "type", METAL_KINDS),
        option(saved, "finish", "finish", METAL_FINISHES),
        strength(saved, "relief", ["relief", "relief.amount"], 100.0),
    ]
    .concat()
}

fn transparency(saved: &Mapping) -> Entries {
    let mut entries: Entries = switched(saved, "transparency").into_iter().collect();
    entries.extend(number(saved, "amount", "transparency.amount", 1.0));
    entries.extend(number(saved, "translucency", "translucency", 1.0));
    entries.extend(number(saved, "customIndexMilli", "refraction", 1000.0));
    entries.extend(refraction_preset(saved));
    entries
}

fn refraction_preset(saved: &Mapping) -> Entries {
    let names = [
        "Air", "Water", "Alcohol", "Quartz", "Glass", "Diamond", "Custom",
    ];
    let numbers = [1.0, 1.33, 1.36, 1.46, 1.52, 2.3];
    let chosen = saved.get("refraction").and_then(Value::as_str);
    let Some(index) = names
        .iter()
        .position(|it| Some(it.to_lowercase().as_str()) == chosen)
    else {
        return Entries::new();
    };
    let mut entries: Entries = numbers
        .get(index)
        .map(|it| ("refraction", Stored::Number(*it)))
        .into_iter()
        .collect();
    entries.push(("refraction/name", Stored::Text(names[index].into())));
    entries
}

fn generic_effects(saved: &Mapping) -> Entries {
    let mut entries = strength(saved, "bump", ["bump", "bump.amount"], 1.0);
    entries.extend(tint(saved));
    let cutouts = saved.get("cutoutsEnabled").and_then(Value::as_bool);
    entries.extend(cutouts.map(|it| ("cutouts", Stored::Flag(it))));
    let Some(light) = part(saved, "illumination") else {
        return entries;
    };
    entries.extend(switched(light, "illumination"));
    entries.extend(color(light, "color").map(|it| ("illumination.filter", Stored::Color(it))));
    entries.extend(number(light, "luminance", "luminance", 1.0));
    entries.push(("luminance/name", Stored::Text("Custom".into())));
    entries.extend(number(light, "temperature", "temperature", 1.0));
    entries
}

fn checker(saved: &Mapping) -> Result<SurfaceTexture, String> {
    let mut texture = checker_layout(saved, SurfaceTexture::computed("Checker")?);
    for (index, id) in ["color1", "color2"].into_iter().enumerate() {
        let parts = part_of_list(saved, "colors", index);
        let parts = parts.map(|it| Mapping::from_iter([("c".into(), it)]));
        if let Some(found) = parts.and_then(|it| color(&it, "c")) {
            texture = texture.with(id, Stored::Color(found));
        }
    }
    for (index, id) in ["repeat-x", "repeat-y"].into_iter().enumerate() {
        let repeat = part_of_list(saved, "repeat", index);
        let tiles = repeat.is_none_or(|it| it.as_str() != Some("clamp"));
        let name = if tiles { "Tile" } else { "None" };
        texture = texture.with(id, Stored::Text(name.into()));
    }
    Ok(texture)
}

fn part_of_list(saved: &Mapping, key: &str, index: usize) -> Option<Value> {
    saved.get(key)?.as_sequence()?.get(index).cloned()
}

/// The place, the size, and the edge of the squares.
fn checker_layout(saved: &Mapping, mut texture: SurfaceTexture) -> SurfaceTexture {
    let read = |key: &str, index: usize| part_of_list(saved, key, index);
    let numbers = [
        ("x", read("offsetMm", 0), 1.0),
        ("y", read("offsetMm", 1), 1.0),
        ("width", read("sizeMm", 0), 1.0),
        ("height", read("sizeMm", 1), 1.0),
        ("rotation", saved.get("rotationDegrees").cloned(), 1.0),
        ("soften", saved.get("soften").cloned(), 100.0),
    ];
    for (id, value, divisor) in numbers {
        if let Some(value) = value.and_then(|it| it.as_f64()) {
            texture = texture.with(id, Stored::Number(value / divisor));
        }
    }
    let linked = saved.get("linkScale").and_then(Value::as_bool);
    texture.with("size-linked", Stored::Flag(linked.unwrap_or(true)))
}

#[cfg(test)]
#[path = "legacy_tests.rs"]
mod tests;
