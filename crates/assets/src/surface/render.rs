// SPDX-License-Identifier: GPL-2.0-only
//! A small picture of a body with an appearance, for the Appearance Editor and the browser.

use super::{
    look::Look,
    noise::smooth,
    picture::{mix, paint},
    scene::{Point, UNIT, along, dot, flat_place, meet, normal, unit_length, view},
};
use oblikovati_command_core::{PreviewLight, PreviewScene, SurfacePicture};

/// The light of one environment.
struct Light {
    sky: Point,
    ground: Point,
    sun: f64,
    has_grid: bool,
}

impl Light {
    fn of(light: PreviewLight) -> Self {
        let (sky, ground, sun, has_grid) = match light {
            PreviewLight::GridLight => ([0.95, 0.96, 1.0], [0.35, 0.35, 0.37], 0.75, true),
            PreviewLight::Plaza => ([0.62, 0.78, 1.0], [0.52, 0.47, 0.42], 0.95, false),
            PreviewLight::Snowfield => ([0.8, 0.88, 1.0], [0.92, 0.94, 0.98], 0.6, false),
            PreviewLight::WarmLight => ([1.0, 0.86, 0.66], [0.42, 0.3, 0.2], 0.8, false),
        };
        Self {
            sky,
            ground,
            sun,
            has_grid,
        }
    }

    /// The light from a direction; a rough surface sees the mean of a large part of the sky.
    fn from(&self, direction: Point, roughness: f64) -> Point {
        let height = (0.5 + 0.5 * direction[1] * (3.0 - 2.0 * roughness)).clamp(0.0, 1.0);
        let color = mix(self.ground, self.sky, height);
        if !self.has_grid || roughness > 0.6 {
            return color;
        }
        let is_line = |part: f64| (part * 3.0).rem_euclid(1.0) < 0.15;
        let line = is_line(direction[0]) || is_line(direction[1]);
        let shade = if line {
            1.0 - 0.6 * (1.0 - roughness / 0.6)
        } else {
            1.0
        };
        color.map(|it| it * shade)
    }
}

const TO_SUN: Point = [-0.45, 0.7, 0.55];

/// The appearance on a body; `side` is the number of pixels of the picture in both directions.
pub(super) fn picture(
    look: &Look,
    scene: PreviewScene,
    light: PreviewLight,
    side: u32,
) -> SurfacePicture {
    let light = Light::of(light);
    paint([side; 2], |[u, v]| {
        let place = [2.0 * u - 1.0, 1.0 - 2.0 * v];
        pixel(look, scene, &light, place)
    })
}

fn pixel(look: &Look, scene: PreviewScene, light: &Light, place: [f64; 2]) -> Point {
    let (from, direction) = view(scene, place);
    let Some(at) = meet(scene, from, direction) else {
        return backdrop(place);
    };
    if scene == PreviewScene::GlassCurtainWall && is_frame(at) {
        return [0.25, 0.26, 0.28];
    }
    let hit = Hit::new(at, normal(scene, at), direction);
    if is_open(look, hit.spot, hit.facing) {
        return backdrop(place);
    }
    body_color(look, light, &hit, place)
}

/// The place where a ray of the camera meets the body.
struct Hit {
    spot: Point,
    flat_normal: Point,
    direction: Point,
    /// How much the surface faces the sun and the camera.
    facing: [f64; 2],
}

impl Hit {
    fn new(at: Point, flat_normal: Point, direction: Point) -> Self {
        let to_sun = dot(flat_normal, unit_length(TO_SUN)).max(0.0);
        Self {
            spot: flat_place(at, flat_normal),
            flat_normal,
            direction,
            facing: [to_sun, -dot(flat_normal, direction)],
        }
    }
}

fn body_color(look: &Look, light: &Light, hit: &Hit, place: [f64; 2]) -> Point {
    let bumped = with_bumps(look, hit.spot, hit.flat_normal);
    let color = surface_color(look, hit.spot, hit.facing);
    let lit = shade(look, light, color, bumped, hit.direction);
    let opacity = opacity_at(look, hit.spot, hit.facing);
    let seen = mix(seen_through(look, color, bumped, place), lit, opacity);
    let mirror = share_mirrored(look, hit.facing[1]) * (1.0 - opacity);
    let sky = light.from(mirrored(hit.direction, bumped), look.roughness);
    mix(seen, sky, mirror)
}

/// The backdrop in the color of the body; the refraction moves it.
fn seen_through(look: &Look, color: Point, bumped: Point, place: [f64; 2]) -> Point {
    let bend = 0.4 * (look.refraction - 1.0);
    let behind = backdrop([place[0] - bend * bumped[0], place[1] - bend * bumped[1]]);
    std::array::from_fn(|part| behind[part] * color[part])
}

/// The wall behind the body has squares, thus a user sees that a body is transparent.
fn backdrop([x, y]: [f64; 2]) -> Point {
    let is_dark = ((x * 4.0).floor() + (y * 4.0).floor()).rem_euclid(2.0) == 0.0;
    if is_dark { [0.80; 3] } else { [0.93; 3] }
}

fn is_frame(at: Point) -> bool {
    let near = |part: f64| ((part + 0.4).rem_euclid(0.8) - 0.4).abs() > 0.36;
    near(at[0]) || near(at[1])
}

fn brightness(color: Point) -> f64 {
    0.2126 * color[0] + 0.7152 * color[1] + 0.0722 * color[2]
}

/// Dark parts of the cutout picture are openings.
fn is_open(look: &Look, spot: Point, facing: [f64; 2]) -> bool {
    let cutout = look.cutout.as_ref();
    let color = cutout.and_then(|it| it.color(spot, facing));
    color.is_some_and(|it| brightness(it) < 0.5)
}

fn opacity_at(look: &Look, spot: Point, facing: [f64; 2]) -> f64 {
    let image = look.opacity_image.as_ref();
    let found = image.and_then(|(it, fade)| Some((brightness(it.color(spot, facing)?), *fade)));
    match found {
        Some((bright, fade)) => 1.0 - (1.0 - look.opacity) * (1.0 - fade + fade * bright),
        None => look.opacity,
    }
}

fn surface_color(look: &Look, spot: Point, facing: [f64; 2]) -> Point {
    let mut color = look.color_at(spot, facing);
    if let Some((other, share)) = look.oblique_color {
        color = mix(color, other, share * (1.0 - facing[1].clamp(0.0, 1.0)));
    }
    if let Some((fleck, size)) = look.flecks {
        let grain = smooth(spot.map(|it| it / (4.0 + 20.0 * size)));
        color = mix(color, fleck, if grain > 0.72 { 0.7 } else { 0.0 });
    }
    color
}

/// Turn the normal down the slope of the height pictures.
fn with_bumps(look: &Look, spot: Point, normal: Point) -> Point {
    let step = UNIT / 64.0;
    let mut bent = normal;
    for (texture, amount) in &look.bumps {
        let height = |shift: [f64; 2]| {
            let at = [spot[0] + shift[0], spot[1] + shift[1], spot[2]];
            texture.color(at, [1.0; 2]).map_or(0.0, brightness)
        };
        let here = height([0.0; 2]);
        bent[0] -= amount * (height([step, 0.0]) - here);
        bent[1] += amount * (height([0.0, step]) - here);
    }
    unit_length(bent)
}

fn mirrored(direction: Point, normal: Point) -> Point {
    along(direction, normal, -2.0 * dot(direction, normal))
}

fn share_mirrored(look: &Look, facing: f64) -> f64 {
    let [direct, oblique] = look.mirrored;
    let grazing = (1.0 - facing.clamp(0.0, 1.0)).powi(4);
    (direct + (oblique - direct) * grazing) * (1.0 - 0.7 * look.roughness)
}

fn shade(look: &Look, light: &Light, color: Point, normal: Point, direction: Point) -> Point {
    let sun = unit_length(TO_SUN);
    let around = light.from(normal, 1.0);
    let sunny = light.sun * dot(normal, sun).max(0.0);
    let from = mirrored(direction, normal);
    let seen = light.from(from, look.roughness);
    let share = share_mirrored(look, -dot(normal, direction)).max(0.12 * look.coat);
    let spot = highlight(look, dot(from, sun));
    let glow = glow(look);
    std::array::from_fn(|part| {
        let diffuse = color[part] * (0.45 * around[part] + sunny) * (1.0 - look.metalness);
        let metal = color[part] * (0.85 * seen[part] + 0.2 * sunny) * look.metalness;
        let gloss = (seen[part] - diffuse) * share * (1.0 - look.metalness);
        let shine = spot * (1.0 + (color[part] - 1.0) * look.metalness);
        diffuse + metal + gloss + shine + glow[part]
    })
}

fn highlight(look: &Look, toward_sun: f64) -> f64 {
    let gloss = 1.0 - look.roughness;
    let sharpness = 4.0 + 120.0 * gloss * gloss;
    let strength = 0.65 * gloss + 0.25 * look.coat;
    strength * toward_sun.max(0.0).powf(sharpness)
}

/// Eyes see equal factors of luminance as equal steps, thus the logarithm.
fn glow(look: &Look) -> Point {
    let Some((color, luminance)) = look.glow else {
        return [0.0; 3];
    };
    let strength = (1.0 + luminance).log10() / 5.0;
    color.map(|it| it * strength)
}

/// The color of a body that is so hot, from 0 to 1 (approximation of the Planck locus for
/// displays).
pub(super) fn black_body(kelvin: f64) -> Point {
    let heat = kelvin.clamp(1000.0, 20_000.0) / 100.0;
    let red = if heat <= 66.0 {
        255.0
    } else {
        329.7 * (heat - 60.0).powf(-0.1332)
    };
    let green = if heat <= 66.0 {
        99.47 * heat.ln() - 161.12
    } else {
        288.12 * (heat - 60.0).powf(-0.0755)
    };
    let blue = black_body_blue(heat);
    [red, green, blue].map(|it: f64| (it / 255.0).clamp(0.0, 1.0))
}

fn black_body_blue(heat: f64) -> f64 {
    if heat >= 66.0 {
        255.0
    } else if heat <= 19.0 {
        0.0
    } else {
        138.52 * (heat - 10.0).ln() - 305.04
    }
}
