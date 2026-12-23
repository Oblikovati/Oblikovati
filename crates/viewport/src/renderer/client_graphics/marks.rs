// SPDX-License-Identifier: GPL-2.0-only
//! The marks that show the points of a client graphic. Their size on the screen is constant.

use super::arrays::{Paint, add_corner, array};
use crate::{ViewportCorner, ViewportPointMark as Mark};
use martensite_tkernel::{
    quantity::{Color, ColorRgba, NamedColor},
    standard::Handle,
};
use martensite_tkservice::{
    aspect::AspectTypeOfMarker,
    graphic3d::*,
    image::{ImageFormat, ImagePixMap},
};

/// Half the width of the largest mark, in pixels.
const MAX_REACH: f64 = 64.;
/// Half the width of a stroke, in pixels.
const HALF_STROKE: f64 = 0.75;

/// `size` is half the width of a mark, in pixels.
pub(super) fn add_points(
    group: &Handle<dyn Graphic3dGroup>,
    points: &[ViewportCorner],
    mark: Mark,
    size: f64,
) -> Result<(), String> {
    let paint = Paint::of(points);
    let color = paint.base()?;
    let style = Graphic3dAspectMarker3d::new(AspectTypeOfMarker::Userdefined, *color.rgb(), 1.)
        .map_err(|cause| cause.to_string())?;
    style.set_marker_image(sprite(mark, size.clamp(1., MAX_REACH).round(), color)?);
    style.set_interior_color_rgba(color);
    style.set_alpha_mode(Graphic3dAlphaMode::MaskBlend, 0.);
    group.set_group_primitives_aspect(&Handle::new(style).cast());
    let kind = Graphic3dTypeOfPrimitiveArray::Points;
    let vertices = array(kind, points.len(), paint.flags())?;
    for point in points {
        add_corner(&vertices, point, None, &paint)?;
    }
    group.add_primitive_array(&vertices.cast(), true);
    Ok(())
}

fn sprite(
    mark: Mark,
    reach: f64,
    color: ColorRgba,
) -> Result<Handle<Graphic3dMarkerImage>, String> {
    let extent = reach as usize * 2 + 1;
    let image = ImagePixMap::default();
    if !image.init_zero(ImageFormat::Rgbaf, extent, extent, 0, 0) {
        return Err(format!(
            "point mark of {extent} pixels: expected allocated RGBA pixels"
        ));
    }
    let clear = ColorRgba::from_rgb(Color::named(NamedColor::BLACK), 0.);
    for y in 0..extent {
        for x in 0..extent {
            let inside = covers(mark, [x as f64 - reach, y as f64 - reach], reach);
            let pixel = if inside { &color } else { &clear };
            image.set_pixel_color_rgba(x as i32, y as i32, pixel, false);
        }
    }
    Graphic3dMarkerImage::from_images(Handle::new(image).into_upcast(), Handle::default())
        .map(Handle::new)
        .map_err(|cause| cause.to_string())
}

/// True when the mark covers the pixel at `offset` from its center.
fn covers(mark: Mark, offset: [f64; 2], reach: f64) -> bool {
    let [x, y] = offset.map(f64::abs);
    let from_center = x.hypot(y);
    match mark {
        Mark::Dot => from_center <= reach,
        Mark::Circle => (from_center - reach + HALF_STROKE).abs() <= HALF_STROKE,
        Mark::Square => x.max(y) > reach - 2. * HALF_STROKE,
        Mark::Plus => x.min(y) <= HALF_STROKE,
        Mark::Cross => (x - y).abs() <= HALF_STROKE,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drawn(mark: Mark) -> Vec<String> {
        let row = |y: i32| {
            let cell = |x: i32| covers(mark, [f64::from(x), f64::from(y)], 3.);
            (-3..=3).map(|x| if cell(x) { '#' } else { '.' }).collect()
        };
        (-3..=3).map(row).collect()
    }

    #[test]
    fn each_mark_has_its_own_picture() {
        assert_eq!(
            drawn(Mark::Plus)[..4],
            ["...#...", "...#...", "...#...", "#######"]
        );
        assert_eq!(
            drawn(Mark::Cross)[..4],
            ["#.....#", ".#...#.", "..#.#..", "...#..."]
        );
        assert_eq!(drawn(Mark::Square)[1..3], ["#######", "##...##"]);
        assert_eq!(
            drawn(Mark::Dot)[..4],
            ["...#...", ".#####.", ".#####.", "#######"]
        );
        let circle = drawn(Mark::Circle);
        assert_eq!(
            (circle[0].as_str(), circle[3].as_str()),
            ("...#...", "##...##")
        );
    }
}
