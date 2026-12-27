// SPDX-License-Identifier: GPL-2.0-only
//! The appearance record of the API from the settings of the editor, and the settings from a record.

use super::{
    definition::SurfaceDefinition,
    look::Look,
    picture::{bytes, unit},
    values::Stored,
};
use crate::storage_assets::{display_channel, linear_channel};
use oblikovati_api::{types::Color3, wire::AppearanceInfo};

const WHITE: Color3 = Color3 {
    r: 1.0,
    g: 1.0,
    b: 1.0,
};
/// A pattern has no more detail than this in the mean color.
const SAMPLES: u32 = 16;

fn linear(color: [f64; 3]) -> Color3 {
    let [r, g, b] = bytes(color).map(linear_channel);
    Color3 { r, g, b }
}

/// The mean color: the model view has one color for each appearance.
fn mean_color(look: &Look) -> [f64; 3] {
    let Some((image, _)) = &look.image else {
        return look.color_at([0.0; 3], [1.0; 2]);
    };
    let size = image.sample_size();
    let place =
        |index: u32, axis: usize| size[axis] * (f64::from(index) + 0.5) / f64::from(SAMPLES);
    let mut sum = [0.0; 3];
    for index in 0..SAMPLES * SAMPLES {
        let at = [place(index % SAMPLES, 0), place(index / SAMPLES, 1), 0.0];
        let color = look.color_at(at, [0.5; 2]);
        sum = std::array::from_fn(|part| sum[part] + color[part]);
    }
    sum.map(|it| it / f64::from(SAMPLES * SAMPLES))
}

/// Write the optical values into `record`; its identity and its other groups stay.
pub(super) fn write(definition: &SurfaceDefinition, record: &mut AppearanceInfo) {
    let look = Look::of(definition);
    record.base.weight = 1.0;
    record.base.color = linear(mean_color(&look));
    record.base.metalness = look.metalness as f32;
    record.specular.weight = 1.0;
    record.specular.color = WHITE;
    record.specular.roughness = look.roughness as f32;
    record.specular.ior = look.refraction as f32;
    record.transmission.weight = (1.0 - look.opacity) as f32;
    record.transmission.color = WHITE;
    record.geometry.opacity = look.opacity as f32;
    record.coat.weight = look.coat as f32;
    record.coat.color = WHITE;
    record.coat.ior = 1.5;
    let (glow, luminance) = look.glow.unwrap_or(([1.0; 3], 0.0));
    record.emission.color = linear(glow);
    record.emission.luminance = luminance as f32;
}

/// Generic settings for an appearance that has only a record, for example a library appearance.
pub(super) fn read(record: &AppearanceInfo) -> Result<SurfaceDefinition, String> {
    let color = &record.base.color;
    let color = [color.r, color.g, color.b].map(|it| unit(display_channel(it)));
    let opacity = f64::from(record.geometry.opacity);
    let mut values = vec![
        ("color", Stored::Color(bytes(color))),
        (
            "glossiness",
            percent(1.0 - f64::from(record.specular.roughness)),
        ),
        ("highlights", highlights(f64::from(record.base.metalness))),
    ];
    if opacity < 1.0 {
        values.push(("transparency", Stored::Flag(true)));
        values.push(("transparency.amount", percent(1.0 - opacity)));
    }
    let mut definition = SurfaceDefinition::new("Generic")?;
    definition.put(values);
    Ok(definition)
}

fn percent(share: f64) -> Stored {
    Stored::Number((100.0 * share).round().clamp(0.0, 100.0))
}

fn highlights(metalness: f64) -> Stored {
    let name = if metalness > 0.5 {
        "Metallic"
    } else {
        "Non-Metallic"
    };
    Stored::Text(name.into())
}

fn generic_entries(look: &Look) -> [(&'static str, Stored); 12] {
    [
        ("color", Stored::Color(bytes(look.color))),
        ("glossiness", percent(1.0 - look.roughness)),
        ("highlights", highlights(look.metalness)),
        ("reflectivity", Stored::Flag(true)),
        ("reflectivity.direct", percent(look.mirrored[0])),
        ("reflectivity.oblique", percent(look.mirrored[1])),
        ("tint", Stored::Flag(look.filter != [1.0; 3])),
        ("tint.color", Stored::Color(bytes(look.filter))),
        ("transparency", Stored::Flag(look.opacity < 1.0)),
        ("transparency.amount", percent(1.0 - look.opacity)),
        ("cutouts", Stored::Flag(look.cutout.is_some())),
        ("bump", Stored::Flag(!look.bumps.is_empty())),
    ]
}

/// The Generic appearance that looks like `source`.
pub(super) fn as_generic(source: &SurfaceDefinition) -> Result<SurfaceDefinition, String> {
    let look = Look::of(source);
    let mut copy = SurfaceDefinition::new("Generic")?;
    copy.put(generic_entries(&look));
    if let Some((_, amount)) = look.bumps.first() {
        copy.put([("bump.amount", percent(*amount))]);
    }
    let image = look.image.map(|(it, _)| ("image", it));
    let cutout = look.cutout.map(|it| ("cutouts.image", it));
    let bump = look
        .bumps
        .into_iter()
        .next()
        .map(|(it, _)| ("bump.image", it));
    let slots = [image, cutout, bump].into_iter().flatten();
    copy.textures
        .extend(slots.map(|(slot, it)| (slot.to_owned(), it)));
    Ok(copy)
}
