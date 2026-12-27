// SPDX-License-Identifier: GPL-2.0-only
//! What a viewer sees of an appearance: one set of optical values for all kinds.

use super::{
    definition::SurfaceDefinition,
    finishes::finish,
    picture::{mix, supplied, unit},
    texture::SurfaceTexture,
    values::Values,
};

/// The optical values of a surface; all shares are from 0 to 1.
#[derive(Clone)]
pub(super) struct Look {
    pub(super) color: [f64; 3],
    /// The tint, which removes light from the color.
    pub(super) filter: [f64; 3],
    pub(super) image: Option<(SurfaceTexture, f64)>,
    pub(super) roughness: f64,
    pub(super) metalness: f64,
    /// The mirrored share for a direct and for an oblique view.
    pub(super) mirrored: [f64; 2],
    pub(super) opacity: f64,
    pub(super) opacity_image: Option<(SurfaceTexture, f64)>,
    pub(super) refraction: f64,
    /// Light that the surface sends, and its luminance in candela for each square meter.
    pub(super) glow: Option<([f64; 3], f64)>,
    pub(super) cutout: Option<SurfaceTexture>,
    pub(super) bumps: Vec<(SurfaceTexture, f64)>,
    /// A second color for an oblique view, with its share.
    pub(super) oblique_color: Option<([f64; 3], f64)>,
    pub(super) flecks: Option<([f64; 3], f64)>,
    pub(super) coat: f64,
}

impl Look {
    pub(super) fn of(definition: &SurfaceDefinition) -> Self {
        let values = definition.read();
        let mut look = Self::plain(definition, &values);
        look.add_transparency(definition, &values);
        look.add_paint(&values);
        look.add_bumps(definition, &values);
        look.tint(&values);
        look
    }

    fn plain(definition: &SurfaceDefinition, values: &Values<'_>) -> Self {
        let surface = finish(definition.family.name, values);
        let fade = values.number("fade").unwrap_or(100.0) / 100.0;
        let mut look = Self::from_finish(surface, values);
        look.image = definition
            .active_texture("image")
            .cloned()
            .map(|it| (it, fade));
        look.cutout = definition.active_texture("cutouts.image").cloned();
        look
    }

    fn from_finish(surface: super::finishes::Finish, values: &Values<'_>) -> Self {
        Self {
            color: surface.color.map(unit),
            filter: [1.0; 3],
            image: None,
            roughness: surface.roughness,
            metalness: surface.metalness,
            mirrored: mirrored(values, surface.mirrored),
            opacity: surface.opacity,
            opacity_image: None,
            refraction: values.number("refraction").unwrap_or(1.5),
            glow: glow(values),
            cutout: None,
            bumps: Vec::new(),
            oblique_color: None,
            flecks: None,
            coat: surface.coat,
        }
    }

    fn add_transparency(&mut self, definition: &SurfaceDefinition, values: &Values<'_>) {
        if !values.is_on("transparency") {
            return;
        }
        let share = |id| values.number(id).unwrap_or_default() / 100.0;
        self.opacity = 1.0 - share("transparency.amount");
        // Light that goes through a cloudy body loses its picture.
        self.roughness = self.roughness.max(share("translucency"));
        let image = definition.active_texture("transparency.image").cloned();
        self.opacity_image = image.map(|it| (it, share("transparency.fade")));
    }

    fn add_paint(&mut self, values: &Values<'_>) {
        let share = |id| values.number(id).unwrap_or_default() / 100.0;
        if values.is_on("flecks") {
            let color = values.color("flecks.color").unwrap_or_default().map(unit);
            self.flecks = Some((color, share("flecks.size")));
        }
        if !values.is_on("pearl") {
            return;
        }
        let amount = share("pearl.amount");
        self.oblique_color = Some(if values.choice("pearl.type") == Some("Second Color") {
            let color = values.color("pearl.color").unwrap_or_default().map(unit);
            (color, amount * (0.5 + 0.5 * share("pearl.blend")))
        } else {
            // A chromatic pearl goes to the next color of the circle.
            let [red, green, blue] = self.color;
            ([blue, red, green], 0.5 * amount)
        });
    }

    fn add_bumps(&mut self, definition: &SurfaceDefinition, values: &Values<'_>) {
        for slot in ["bump.image", "relief.image"] {
            let amount = bump_share(values, &slot.replace("image", "amount"));
            let texture = definition.active_texture(slot).cloned();
            self.bumps.extend(texture.map(|it| (it, amount)));
        }
        if values.is_on("bump") {
            self.bumps.extend(tooling(values));
        }
        self.add_procedural_bumps(definition, values);
    }

    fn add_procedural_bumps(&mut self, definition: &SurfaceDefinition, values: &Values<'_>) {
        let has_grain = values.choice("relief.type") == Some("Based on Wood Grain");
        if has_grain && values.is_on("relief") {
            let grain = definition.active_texture("image").cloned();
            self.bumps
                .extend(grain.map(|it| (it, bump_share(values, "relief.amount"))));
        }
        if let Some(waves) = values.number("waves").filter(|it| *it > 0.0) {
            self.bumps
                .extend(pattern("Noise").map(|it| (it, 0.4 * waves)));
        }
        if let Some(tool) = values.choice("application").filter(|it| *it != "Spray") {
            let kind = if tool == "Brush" { "Wood" } else { "Speckle" };
            self.bumps.extend(pattern(kind).map(|it| (it, 0.15)));
        }
    }

    fn tint(&mut self, values: &Values<'_>) {
        if !values.is_on("tint") {
            return;
        }
        let tint = values.color("tint.color").unwrap_or([255; 3]).map(unit);
        self.filter = tint;
    }

    /// The color of the surface at a place in millimeters.
    pub(super) fn color_at(&self, at: [f64; 3], facing: [f64; 2]) -> [f64; 3] {
        let image = self.image.as_ref();
        let found = image.and_then(|(it, fade)| Some((it.color(at, facing)?, *fade)));
        let color = found.map_or(self.color, |(found, fade)| mix(self.color, found, fade));
        std::array::from_fn(|part| color[part] * self.filter[part])
    }
}

/// A bump amount is a percentage in a Generic appearance and a share in the other kinds.
fn bump_share(values: &Values<'_>, id: &str) -> f64 {
    let amount = values.number(id).unwrap_or(0.3);
    let is_percent = values.sections.first().is_some_and(|it| it.id == "generic");
    if is_percent { amount / 100.0 } else { amount }
}

fn mirrored(values: &Values<'_>, usual: [f64; 2]) -> [f64; 2] {
    if !values.is_on("reflectivity") {
        return usual;
    }
    ["reflectivity.direct", "reflectivity.oblique"]
        .map(|id| values.number(id).unwrap_or_default() / 100.0)
}

fn glow(values: &Values<'_>) -> Option<([f64; 3], f64)> {
    if !values.is_on("illumination") {
        return None;
    }
    let filter = values.color("illumination.filter")?.map(unit);
    let warmth = super::render::black_body(values.number("temperature")?);
    let color = std::array::from_fn(|part| filter[part] * warmth[part]);
    Some((color, values.number("luminance")?))
}

fn pattern(kind: &str) -> Option<SurfaceTexture> {
    SurfaceTexture::computed(kind).ok()
}

/// The computed height of a surface that a tool made; a custom type has a picture instead.
fn tooling(values: &Values<'_>) -> Option<(SurfaceTexture, f64)> {
    let amount = values.number("bump.amount").unwrap_or(0.3);
    let (texture, strength) = match values.choice("bump.type")? {
        "Wavy" => (pattern("Noise")?, 1.5 * amount),
        "Broom Straight" => (pattern("Wood")?, 0.8),
        "Broom Curved" => (pattern("Waves")?, 0.8),
        "Polished Granite" => (pattern("Speckle")?, 0.5 * amount),
        "Stone Wall" => (supplied("Masonry.png").ok()?, 2.0 * amount),
        "Glossy Marble" => (pattern("Marble")?, 0.3 * amount),
        _ => return None,
    };
    Some((texture, strength))
}
