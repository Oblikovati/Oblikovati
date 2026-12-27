// SPDX-License-Identifier: GPL-2.0-only
//! The lights of the view as kernel lights.

use crate::{ViewportLight, ViewportLightKind as Kind, ViewportLightRig};
use martensite_tkernel::{
    quantity::{Color, ColorSpace, NamedColor},
    standard::{Failure, Handle},
};
use martensite_tkmath::gp::{Direction3, Point3};
use martensite_tkservice::graphic3d::{Graphic3dCLightSource, Graphic3dShaderProgram};
use martensite_tkv3d::v3d::{
    V3dAmbientLight, V3dDirectionalLight, V3dPositionalLight, V3dSpotLight, V3dViewer,
};

type LightHandle = Handle<dyn Graphic3dCLightSource>;

/// The lights that the viewer has now.
#[derive(Default)]
pub(super) struct LightOverlay(Vec<LightHandle>);

impl LightOverlay {
    /// Replace all lights. A light that cannot be built leaves the view as it was.
    pub(super) fn replace(
        &mut self,
        viewer: &V3dViewer,
        rig: &ViewportLightRig,
    ) -> Result<(), String> {
        let next = kernel_lights(rig)?;
        for old in self.0.drain(..) {
            viewer.del_light(&old).map_err(|cause| cause.to_string())?;
        }
        for light in &next {
            viewer.add_light(light);
            viewer
                .set_light_on_one(light)
                .map_err(|cause| cause.to_string())?;
        }
        self.0 = next;
        Ok(())
    }
}

fn kernel_lights(rig: &ViewportLightRig) -> Result<Vec<LightHandle>, String> {
    let mut all = Vec::new();
    for light in &rig.lights {
        append_directional_light(light, &mut all)?;
    }
    if rig.ambient > 0. {
        let ambient = V3dAmbientLight::new(Color::named(NamedColor::WHITE));
        ambient
            .set_intensity(rig.ambient as f32)
            .map_err(|c| c.to_string())?;
        all.push(Handle::new(ambient).into_upcast());
    }
    Ok(all)
}

fn append_directional_light(
    light: &ViewportLight,
    all: &mut Vec<LightHandle>,
) -> Result<(), String> {
    // The kernel has full shadows only, thus the part of the light that a shadow keeps
    // is a second light without shadows.
    for (part, shadows) in [(light.shadow, true), (1. - light.shadow, false)] {
        for strength in full_parts(light.intensity * part) {
            let built = kernel_light(light, strength, shadows);
            all.push(built.map_err(|cause| format!("light {light:?}: {cause}"))?);
            require_place(all.len())?;
        }
    }
    Ok(())
}

/// The shading of the kernel ignores the intensity of a light, thus the color carries it. A color
/// stops at one, and a stronger light is more than one light at the same place.
fn full_parts(strength: f64) -> impl Iterator<Item = f64> {
    let left = std::iter::successors(Some(strength), |left| Some(left - 1.));
    left.take_while(|left| *left > 0.).map(|left| left.min(1.))
}

/// The kernel drops a light above its limit without a message.
fn require_place(count: usize) -> Result<(), String> {
    let limit = Graphic3dShaderProgram::THE_MAX_LIGHTS_DEFAULT as usize;
    if count <= limit {
        return Ok(());
    }
    Err(format!(
        "expected lights and shadows that need at most {limit} lights of the kernel"
    ))
}

fn kernel_light(
    light: &ViewportLight,
    strength: f64,
    shadows: bool,
) -> Result<LightHandle, String> {
    let handle = unlit_light(light, strength)?;
    let source = handle.get().ok_or("expected a kernel light")?;
    let set = || -> Result<(), Failure> {
        source.set_headlight(light.follows_camera)?;
        if shadows {
            source.set_cast_shadows(true)?;
        }
        Ok(())
    };
    set().map_err(|cause| cause.to_string())?;
    Ok(handle)
}

fn unlit_light(light: &ViewportLight, strength: f64) -> Result<LightHandle, String> {
    let [r, g, b] = light.color.map(|channel| channel * strength);
    let color = Color::new(r, g, b, ColorSpace::Rgb).map_err(|cause| cause.to_string())?;
    let built = match light.kind {
        Kind::Directional { direction } => directional(direction, color),
        Kind::Point {
            position,
            attenuation,
        } => positional(position, attenuation, color),
        Kind::Spot {
            position,
            direction,
            half_angles,
            attenuation,
        } => spot((position, direction), half_angles, attenuation, color),
    };
    built.map_err(|cause| cause.to_string())
}

fn directional(direction: [f64; 3], color: Color) -> Result<LightHandle, Failure> {
    let light = V3dDirectionalLight::with_direction(&unit(direction)?, color, false)?;
    Ok(Handle::new(light).into_upcast())
}

fn positional(
    position: [f64; 3],
    [constant, linear]: [f64; 2],
    color: Color,
) -> Result<LightHandle, Failure> {
    let light = V3dPositionalLight::new(&at(position), color)?;
    light.set_attenuation(constant as f32, linear as f32)?;
    Ok(Handle::new(light).into_upcast())
}

/// The light is full inside the first half angle and ends at the second one.
fn spot(
    (position, direction): ([f64; 3], [f64; 3]),
    [full, last]: [f64; 2],
    [constant, linear]: [f64; 2],
    color: Color,
) -> Result<LightHandle, Failure> {
    let light = V3dSpotLight::with_direction(&at(position), &unit(direction)?, color)?;
    light.set_angle((last * 2.) as f32)?;
    light.set_concentration((1. - full / last) as f32)?;
    light.set_attenuation(constant as f32, linear as f32)?;
    Ok(Handle::new(light).into_upcast())
}

fn unit([x, y, z]: [f64; 3]) -> Result<Direction3, Failure> {
    Direction3::new(x, y, z)
}

fn at([x, y, z]: [f64; 3]) -> Point3 {
    Point3::new(x, y, z)
}
