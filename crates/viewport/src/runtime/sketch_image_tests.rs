// SPDX-License-Identifier: GPL-2.0-only
//! The images of a sketch on a real device: place, turn, colors, and transparency (#4430).

use super::client_graphics_tests::{assert_clean, floor, hue, view};
use super::sketch_grid_tests::red_grid;
use crate::ViewportSketchOverlaySource;
use oblikovati_api::types::Rgba;
use oblikovati_command_core::{
    SketchLineStyle, SketchOverlayPalette, SketchRenderBatch, SketchRenderItem, SketchRenderPlane,
    SketchRenderPrimitive,
};
use std::sync::Arc;

/// Red and green above blue and an invisible pixel.
fn picture(alpha: u8) -> Arc<[u8]> {
    let [red, green, blue] = [[255, 0, 0, alpha], [0, 255, 0, alpha], [0, 0, 255, alpha]];
    let pixels = [red, green, blue, [255, 0, 0, 0]];
    let wide = |pair: &[[u8; 4]]| [[pair[0]; 8], [pair[1]; 8]].concat();
    let rows = pixels.chunks(2).flat_map(|pair| vec![wide(pair); 8]);
    rows.flatten().flatten().collect()
}

/// The image is two units wide and high; one unit has 16 pixels.
fn image(alpha: u8, turned: usize) -> SketchRenderPrimitive {
    let mut corners = [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]];
    corners.rotate_left(turned);
    SketchRenderPrimitive::Image2D {
        plane: SketchRenderPlane::XY,
        corners,
        extent: [16, 16],
        rgba: picture(alpha),
    }
}

struct Shown(u64, Vec<SketchRenderPrimitive>);

impl ViewportSketchOverlaySource for Shown {
    fn revision(&self) -> u64 {
        self.0
    }

    fn sample_display(
        &self,
        _: f64,
        _: &SketchOverlayPalette,
    ) -> Result<SketchRenderBatch, String> {
        let items = self.1.iter().map(|primitive| SketchRenderItem {
            entity_key: Some((1, 1)),
            is_text: false,
            primitive: primitive.clone(),
        });
        Ok(SketchRenderBatch {
            items: items.collect(),
            declines: Vec::new(),
        })
    }

    fn sample_hover(
        &self,
        _: f64,
        _: &SketchOverlayPalette,
    ) -> Result<Vec<SketchRenderPrimitive>, String> {
        Ok(Vec::new())
    }
}

/// The hues of the upper left, upper right, lower left, and lower right quarter.
fn quarters(view: &mut crate::Viewport) -> String {
    let places = [[24, 24], [40, 24], [24, 40], [40, 40]];
    places.into_iter().map(|at| hue(view, at)).collect()
}

fn green_lines() -> SketchRenderPrimitive {
    let paths = (-20..=20).map(|step| {
        let y = f64::from(step) * 0.05;
        vec![[-0.7, y], [-0.3, y]]
    });
    let [r, g, b, a] = [0., 1., 0., 1.];
    SketchRenderPrimitive::Paths2D {
        plane: SketchRenderPlane::XY,
        paths: paths.collect(),
        color: Rgba { r, g, b, a },
        line_style: SketchLineStyle::Solid,
        width: 3.,
        transient: false,
    }
}

/// How much blue is in the red quarter over a gray floor.
fn blue_in_red(view: &mut crate::Viewport, alpha: u8) -> u8 {
    let source = Box::new(Shown(alpha.into(), vec![image(alpha, 0)]));
    view.set_sketch_overlay_source(Some(source)).unwrap();
    let shot = view.redraw().unwrap();
    shot.rgba[(24 * shot.extent[0] as usize + 24) * 4 + 2]
}

#[test]
fn the_alpha_mixes_the_image_with_the_floor() {
    let (runtime, mut view) = view();
    view.submit(&floor(0.)).unwrap();
    let [clear, half, full] = [0, 128, 255].map(|alpha| blue_in_red(&mut view, alpha));
    assert!(
        clear > half + 20 && half > full + 20,
        "{clear}, {half}, {full}"
    );
    assert_clean(&runtime);
}

#[test]
fn an_image_is_over_the_solid_and_the_grid_and_below_the_curves() {
    let (runtime, mut view) = view();
    view.submit(&floor(1.)).unwrap();
    assert!(view.set_sketch_grid(red_grid(0.)).unwrap());
    let mut show = |revision, items| {
        let source = Box::new(Shown(revision, items));
        view.set_sketch_overlay_source(Some(source)).unwrap();
        quarters(&mut view)
    };
    assert_eq!(
        show(1, vec![image(255, 0)]),
        "rgbr",
        "the grid is behind the invisible pixel"
    );
    // A quarter turn to the left puts the right side of the picture at the top.
    assert_eq!(show(2, vec![image(255, 1)]), "grrb");
    assert_eq!(show(3, vec![image(0, 0)]), "rrrr", "a transparent image");
    assert_eq!(show(4, vec![image(255, 0), green_lines()]), "gggr");
    assert_clean(&runtime);
}
