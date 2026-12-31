// SPDX-License-Identifier: GPL-2.0-only
//! The sketch grid on a real device: over the solids and below the sketch curves (#4429).

use super::client_graphics_tests::{assert_clean, floor, hue, view};
use crate::{ViewportGridLines, ViewportSketchPreviewSource};
use oblikovati_api::types::Rgba;
use oblikovati_command_core::{SketchLineStyle, SketchRenderPlane, SketchRenderPrimitive};

fn color(r: f32, g: f32, b: f32) -> Rgba {
    Rgba { r, g, b, a: 1. }
}

/// Red lines so near to each other that they fill the middle of the view.
pub(super) fn red_grid(z: f64) -> Vec<ViewportGridLines> {
    let lines = (-20..=20).map(|step| {
        let y = f64::from(step) * 0.05;
        [[-1., y, z], [1., y, z]]
    });
    vec![ViewportGridLines {
        color: color(1., 0., 0.),
        lines: lines.collect(),
    }]
}

/// Blue sketch lines in the same places.
struct BlueCurves;

impl ViewportSketchPreviewSource for BlueCurves {
    fn revision(&self) -> u64 {
        1
    }

    fn sample_preview(&self, _: f64, _: &Rgba) -> Result<Vec<SketchRenderPrimitive>, String> {
        Ok(blue_curves())
    }
}

fn blue_curves() -> Vec<SketchRenderPrimitive> {
    let paths = (-20..=20).map(|step| {
        let y = f64::from(step) * 0.05;
        vec![[-0.5, y], [0.5, y]]
    });
    vec![SketchRenderPrimitive::Paths2D {
        plane: SketchRenderPlane::XY,
        paths: paths.collect(),
        color: color(0., 0., 1.),
        line_style: SketchLineStyle::Solid,
        width: 3.,
        transient: true,
    }]
}

#[test]
fn the_grid_is_over_a_solid_and_below_the_curves_of_the_sketch() {
    let (runtime, mut view) = view();
    view.submit(&floor(0.)).unwrap();
    assert!(view.set_sketch_grid(red_grid(-1.)).unwrap());
    assert!(
        !view.set_sketch_grid(red_grid(-1.)).unwrap(),
        "the same grid"
    );
    assert_eq!(hue(&mut view, [32, 32]), 'r', "the floor does not hide it");
    view.set_sketch_preview_source(Some(Box::new(BlueCurves)))
        .unwrap();
    assert_eq!(hue(&mut view, [32, 32]), 'b', "a curve covers the grid");
    assert_eq!(hue(&mut view, [44, 32]), 'r', "beside the curve");
    assert!(view.set_sketch_grid(Vec::new()).unwrap());
    assert_eq!(hue(&mut view, [44, 32]), '-');
    assert_clean(&runtime);
}
