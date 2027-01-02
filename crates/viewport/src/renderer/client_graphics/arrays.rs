// SPDX-License-Identifier: GPL-2.0-only
//! Vertex arrays and the color of client graphics.

use crate::ViewportCorner;
use martensite_tkernel::{
    ncollection::Vec4,
    quantity::{Color, ColorRgba, ColorSpace},
    standard::Handle,
};
use martensite_tkservice::graphic3d::*;

const WHITE: [f32; 4] = [1.; 4];

/// The kernel calculates with linear channels, and a client gives sRGB channels.
pub(super) fn linear([r, g, b, a]: [f32; 4]) -> Result<ColorRgba, String> {
    let [red, green, blue] = [r, g, b].map(f64::from);
    let color = Color::new(red, green, blue, ColorSpace::Srgb).map_err(|cause| {
        format!(
            "graphic color {:?}: expected channels from 0 to 1: {cause}",
            [r, g, b, a]
        )
    })?;
    Ok(ColorRgba::from_rgb(color, a))
}

/// One color for all vertices, or a color for each. A vertex color has only 8 bits for each
/// channel, thus a graphic with one color does not use it.
pub(super) struct Paint {
    one: Option<[f32; 4]>,
    pub(super) blends: bool,
}

impl Paint {
    pub(super) fn of(corners: &[ViewportCorner]) -> Self {
        let first = corners.first().map_or(WHITE, |corner| corner.color);
        let same = corners.iter().all(|corner| corner.color == first);
        Self {
            one: same.then_some(first),
            blends: corners.iter().any(|corner| corner.color[3] < 1.),
        }
    }

    /// The color of the aspect; the vertex colors go over white.
    pub(super) fn base(&self) -> Result<ColorRgba, String> {
        linear(self.one.unwrap_or(WHITE))
    }

    pub(super) fn flags(&self) -> i32 {
        if self.one.is_some() {
            return GRAPHIC3D_ARRAY_FLAGS_NONE;
        }
        GRAPHIC3D_ARRAY_FLAGS_VERTEX_COLOR
    }

    /// The shading of the solid scene, so that a graphic and a part look alike.
    pub(super) fn shaded_aspect(&self) -> Result<Handle<Graphic3dAspects>, String> {
        let base = self.base()?;
        let rgb = base.rgb();
        let color = [
            rgb.red() as f32,
            rgb.green() as f32,
            rgb.blue() as f32,
            base.alpha(),
        ];
        let aspect = crate::scene::shaded_aspect(color)?;
        if self.blends {
            aspect.set_alpha_mode(Graphic3dAlphaMode::Blend, 0.);
        }
        Ok(aspect)
    }
}

pub(super) fn array(
    kind: Graphic3dTypeOfPrimitiveArray,
    count: usize,
    flags: i32,
) -> Result<Handle<Graphic3dArrayOfPrimitives>, String> {
    let count = i32::try_from(count)
        .map_err(|_| format!("graphic with {count} vertices: expected a 32-bit count"))?;
    let array = Graphic3dArrayOfPrimitives::new(kind, count, 0, 0, flags);
    array.map(Handle::new).map_err(|cause| cause.to_string())
}

pub(super) fn segments(
    all: &[[ViewportCorner; 2]],
    paint: &Paint,
) -> Result<Handle<Graphic3dArrayOfPrimitives>, String> {
    let kind = Graphic3dTypeOfPrimitiveArray::Segments;
    let vertices = array(kind, all.len() * 2, paint.flags())?;
    for corner in all.as_flattened() {
        add_corner(&vertices, corner, None, paint)?;
    }
    Ok(vertices)
}

pub(super) fn triangles(
    all: &[[ViewportCorner; 3]],
    paint: &Paint,
) -> Result<Handle<Graphic3dArrayOfPrimitives>, String> {
    let flags = paint.flags() | GRAPHIC3D_ARRAY_FLAGS_VERTEX_NORMAL;
    let kind = Graphic3dTypeOfPrimitiveArray::Triangles;
    let vertices = array(kind, all.len() * 3, flags)?;
    for corners in all {
        let positions = corners.map(|corner| corner.at.map(|cell| cell as f32));
        let flat = crate::render_normal::triangle_normal(positions);
        for corner in corners {
            let normal = corner.normal.and_then(unit).unwrap_or(flat);
            add_corner(&vertices, corner, Some(normal), paint)?;
        }
    }
    Ok(vertices)
}

pub(super) fn add_corner(
    vertices: &Graphic3dArrayOfPrimitives,
    corner: &ViewportCorner,
    normal: Option<[f32; 3]>,
    paint: &Paint,
) -> Result<(), String> {
    let at = corner.at.map(|cell| cell as f32);
    let added = match normal {
        Some(normal) => vertices.add_vertex_normal(at, normal),
        None => vertices.add_vertex(at[0], at[1], at[2]),
    };
    let index = added.map_err(|cause| cause.to_string())?;
    if paint.one.is_some() {
        return Ok(());
    }
    set_corner_color(vertices, index, corner.color)
}

fn set_corner_color(
    vertices: &Graphic3dArrayOfPrimitives,
    index: i32,
    rgba: [f32; 4],
) -> Result<(), String> {
    let color = linear(rgba)?;
    let rgb = color.rgb();
    let channels = [rgb.red(), rgb.green(), rgb.blue(), f64::from(color.alpha())];
    let [r, g, b, a] = channels.map(|channel| (channel * 255.).round() as u8);
    vertices
        .set_vertex_color4(index, Vec4::new(r, g, b, a))
        .map_err(|cause| cause.to_string())
}

fn unit(normal: [f64; 3]) -> Option<[f32; 3]> {
    let length = normal.iter().map(|cell| cell * cell).sum::<f64>().sqrt();
    length
        .is_normal()
        .then(|| normal.map(|cell| (cell / length) as f32))
}
