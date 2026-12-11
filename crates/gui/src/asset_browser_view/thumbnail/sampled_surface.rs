// SPDX-License-Identifier: GPL-2.0-only
//! Sample textured and transmissive surfaces for the browser and editor previews.
use super::height_shading::{HeightShading, height_at};
use super::{PreviewLight, concrete_shading};
use crate::GuiAssetChoice;
use crate::appearance_editor::CheckerSampler;
use crate::declarative::view_models::assets::{
    GuiAppearanceHeightMap as AppearanceHeightMap, GuiConcreteAppearance as ConcreteAppearance,
    GuiGenericAppearanceEffects as GenericAppearanceEffects,
};
use imgui::DrawListMut;

pub(super) fn paint(
    draw: &DrawListMut<'_>,
    center: [f32; 2],
    radius: f32,
    material: &PreviewSurface<'_>,
    light: PreviewLight,
) {
    let cells = if radius > 40. { 36 } else { 20 };
    let step = 2. / cells as f32;
    for y in 0..cells {
        for x in 0..cells {
            let left = x as f32 * step - 1.;
            let top = y as f32 * step - 1.;
            let color = material.sphere([left + step * 0.5, top + step * 0.5], light);
            let min = [center[0] + radius * left, center[1] + radius * top];
            let max = [min[0] + radius * step, min[1] + radius * step];
            draw.add_rect(min, max, color).filled(true).build();
        }
    }
}

pub(super) struct PreviewSurface<'a> {
    base: [f32; 3],
    transmission: f32,
    scatter: f32,
    reflectivity: Option<(u8, u8)>,
    bend: f32,
    checker: Option<(CheckerSampler, f32)>,
    effects: Option<&'a GenericAppearanceEffects>,
    height_shading: HeightShading<'a>,
    rough_diffuse: f32,
    concrete: Option<&'a ConcreteAppearance>,
    cutout: Option<&'a AppearanceHeightMap>,
}

impl<'a> PreviewSurface<'a> {
    pub(super) fn from_asset(asset: &'a GuiAssetChoice) -> Self {
        let base = asset
            .swatch
            .unwrap_or([128; 3])
            .map(|v| f32::from(v) / 255.);
        let metadata = asset.appearance_metadata.as_ref();
        let ceramic = metadata.and_then(|metadata| metadata.ceramic.as_ref());
        let concrete = metadata.and_then(|metadata| metadata.concrete.as_ref());
        let metal = metadata.and_then(|metadata| metadata.metal.as_ref());
        let tint = ceramic
            .map(|value| value.tint)
            .or_else(|| concrete.map(|value| value.tint))
            .or_else(|| metal.map(|value| value.tint));
        let base = tint.filter(|tint| tint.enabled).map_or(base, |tint| {
            std::array::from_fn(|index| base[index] * f32::from(tint.color[index]) / 255.)
        });
        let reflectivity = metadata
            .and_then(|metadata| metadata.reflectivity)
            .filter(|effect| effect.enabled)
            .map(|effect| (effect.direct, effect.oblique));
        let effects = metadata.and_then(|metadata| metadata.generic_effects.as_ref());
        let concrete =
            concrete.or_else(|| effects.and_then(|effect| effect.concrete_surface.as_deref()));
        let transparency = metadata
            .and_then(|metadata| metadata.transparency)
            .filter(|effect| effect.enabled);
        let checker = metadata
            .and_then(|metadata| metadata.checker)
            .filter(|texture| texture.fade > 0);
        let rough_surface =
            ceramic.is_some() || effects.is_some_and(|effect| effect.rough_surface.is_some());
        let converted = effects.and_then(|effect| {
            effect
                .metal_surface
                .as_deref()
                .map(|metal| (metal, effect.bump, effect.cutouts_enabled))
        });
        let metal_surface = metal
            .map(|metal| (metal, metal.relief, metal.cutouts))
            .or(converted);
        Self {
            base,
            effects,
            concrete,
            height_shading: metal_surface.map_or_else(
                || HeightShading::new(ceramic, effects),
                |(metal, relief, _)| {
                    HeightShading::metal_relief(
                        metal.relief_image.as_ref(),
                        (relief.enabled, relief.amount),
                    )
                },
            ),
            cutout: metal_surface
                .filter(|(_, _, enabled)| *enabled)
                .and_then(|(metal, _, _)| metal.cutout_image.as_ref()),
            rough_diffuse: asset
                .appearance_preview
                .filter(|_| rough_surface)
                .map_or(0., |finish| 0.48 * f32::from(finish.roughness) / 255.),
            reflectivity,
            transmission: transparency.map_or(0., |effect| f32::from(effect.amount) / 100.),
            scatter: transparency.map_or(0., |effect| f32::from(effect.translucency) / 100.),
            bend: transparency.map_or(0., |effect| {
                (effect.index_of_refraction() - 1.).clamp(-0.9, 3.)
            }),
            checker: checker
                .map(|texture| (CheckerSampler::new(texture), f32::from(texture.fade) / 100.)),
        }
    }

    pub(super) fn needs_samples(&self) -> bool {
        self.transmission > 0.
            || self.checker.is_some()
            || self.height_shading.enabled()
            || self.concrete.is_some()
            || self.has_cutout()
    }

    pub(super) fn has_cutout(&self) -> bool {
        self.cutout.is_some()
    }

    pub(super) fn opacity(&self, at: [f32; 2]) -> f32 {
        self.cutout
            .map_or(1., |map| f32::from(u8::from(height_at(map, at) >= 0.5)))
    }

    fn sphere(&self, [x, y]: [f32; 2], light: PreviewLight) -> [f32; 4] {
        let squared_radius = x * x + y * y;
        if squared_radius >= 1. {
            return if self.transmission > 0. {
                checker(x, y).map_or([0.; 4], |shade| [shade, shade, shade, 1.])
            } else {
                [0.; 4]
            };
        }
        let normal_z = (1. - squared_radius).sqrt();
        let lateral = [
            light.offset[0] - PreviewLight::GRID.offset[0] - 0.23,
            light.offset[1] - PreviewLight::GRID.offset[1] - 0.28,
        ];
        let diffuse = (0.56 * normal_z + lateral[0] * x + lateral[1] * y).max(0.) + 0.27;
        let [r, g, b] = light.illuminate(self.color([x, y], diffuse, normal_z));
        [r, g, b, self.opacity([x, y])]
    }

    pub(super) fn color(&self, [x, y]: [f32; 2], diffuse: f32, facing: f32) -> [f32; 3] {
        let base = self.checker.as_ref().map_or(self.base, |(sampler, fade)| {
            let texture = sampler.color([(x + 1.) * 50., (y + 1.) * 50.]);
            std::array::from_fn(|channel| {
                self.base[channel] + (texture[channel] - self.base[channel]) * fade
            })
        });
        let base = self
            .effects
            .map_or(base, |effects| super::preview_effect_color(base, effects));
        let diffuse = self.height_shading.apply([x, y], diffuse);
        let diffuse = self.concrete.map_or(diffuse, |concrete| {
            concrete_shading::shade(concrete, [x, y], diffuse)
        });
        // A rough surface scatters the directional light into a broader, softer lobe.
        let diffuse = diffuse + (0.65 - diffuse) * self.rough_diffuse;
        let surface = super::surface_color(base, diffuse, facing, self.reflectivity);
        if self.transmission == 0. {
            return surface;
        }
        let scale = 1. + self.bend * facing * 0.8;
        let through = checker(x * scale, y * scale).unwrap_or(0.40);
        let through = through + (0.40 - through) * self.scatter;
        surface.map(|channel| channel + (through - channel) * self.transmission)
    }
}

fn checker(x: f32, y: f32) -> Option<f32> {
    if x.abs() > 1. || y.abs() > 1. {
        return None;
    }
    let parity = ((x * 3.).floor() as i32 + (y * 3.).floor() as i32).rem_euclid(2);
    Some(if parity == 0 { 0.23 } else { 0.57 })
}
