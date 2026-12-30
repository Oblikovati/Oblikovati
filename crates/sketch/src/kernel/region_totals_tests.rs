// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::sketch::SketchEntityId;
use oblikovati_command_core::{SketchOverlayPalette, SketchRenderBatch, SketchRenderPrimitive};
use std::f64::consts::PI;

fn near(found: f64, wanted: f64) {
    assert!(
        (found - wanted).abs() < 1.0e-9,
        "{found}: expected {wanted}"
    );
}

/// A rectangle from `low` to `high`; its entities start at the identity `first`.
fn add_rectangle(sketch: &mut Sketch2D, first: u64, low: [f64; 2], high: [f64; 2]) {
    let corners = [low, [high[0], low[1]], high, [low[0], high[1]]];
    for (id, corner) in (first..).zip(corners) {
        sketch.add_point(SketchEntityId(id), corner).unwrap();
    }
    for side in 0..4 {
        let ends = [side, (side + 1) % 4].map(|corner| SketchEntityId(first + corner));
        let line = SketchEntityId(first + 4 + side);
        sketch.add_line(line, ends).unwrap();
    }
}

fn circle() -> Sketch2D {
    let mut sketch = Sketch2D::default();
    sketch.add_point(SketchEntityId(1), [3.0, 1.0]).unwrap();
    sketch
        .add_circle(SketchEntityId(2), SketchEntityId(1), 4.0)
        .unwrap();
    sketch
}

#[test]
fn a_circle_has_equal_principal_moments() {
    let (region, outline) = SketchKernelService::region_at(&circle(), [3.0, 1.0], 0.0).unwrap();
    near(region.area, 16.0 * PI);
    let moments = region.principal_moments.unwrap();
    for moment in moments {
        near((moment / region.area).sqrt(), 2.0);
    }
    let radius = |at: &[f64; 2]| (at[0] - 3.0).hypot(at[1] - 1.0);
    for at in outline.iter().flatten() {
        near(radius(at), 4.0);
    }
}

#[test]
fn two_regions_add_up_to_one_area_about_their_common_centroid() {
    let mut sketch = Sketch2D::default();
    add_rectangle(&mut sketch, 1, [0.0, 0.0], [1.0, 1.0]);
    add_rectangle(&mut sketch, 20, [0.0, 3.0], [1.0, 4.0]);
    let at = |point| {
        SketchKernelService::region_at(&sketch, point, 0.0)
            .unwrap()
            .0
    };
    let total = SketchKernelService::total_of_regions(&[at([0.5, 0.5]), at([0.5, 3.5])]);
    let total = total.unwrap();
    near(total.area, 2.0);
    near(total.perimeter, 8.0);
    assert_eq!(total.centroid.unwrap().len(), 2);
    let moments = total.moments_of_inertia.unwrap();
    // Each square has 1/12 of its own, and its centroid is 1.5 from the common one.
    near(moments[0], 2.0 / 12.0 + 2.0 * 1.5 * 1.5);
    near(moments[1], 2.0 / 12.0);
    near(moments[2], 0.0);
}

/// The strokes that are there before the shade.
#[derive(Debug)]
struct NoStrokes;

impl SketchOverlaySampler for NoStrokes {
    fn sample(&self, _: f64, _: &SketchOverlayPalette) -> Result<SketchRenderBatch, String> {
        Ok(SketchRenderBatch::default())
    }
}

#[test]
fn the_shade_leaves_the_hole_of_a_region_free() {
    let mut sketch = Sketch2D::default();
    add_rectangle(&mut sketch, 1, [0.0, 0.0], [6.0, 6.0]);
    add_rectangle(&mut sketch, 20, [2.0, 2.0], [4.0, 4.0]);
    let (_, outline) = SketchKernelService::region_at(&sketch, [1.0, 1.0], 0.0).unwrap();
    let plane = SketchRenderPlane::XY;
    let shaded = SketchKernelService::shade_regions(Arc::new(NoStrokes), plane, &[&outline]);
    let batch = shaded
        .sample(0.1, &SketchOverlayPalette::default())
        .unwrap();
    let [item] = &batch.items[..] else {
        panic!("expected one shade, got {:?}", batch.items);
    };
    let SketchRenderPrimitive::Paths2D { paths, .. } = &item.primitive else {
        panic!("expected lines, got {:?}", item.primitive);
    };
    let covers = |x: f64, line: &Vec<[f64; 2]>| line[0][0] < x && x < line[1][0];
    let in_middle = paths.iter().filter(|line| (2.1..3.9).contains(&line[0][1]));
    assert!(in_middle.clone().count() > 0);
    assert!(in_middle.clone().all(|line| !covers(3.0, line)));
    assert!(in_middle.into_iter().any(|line| covers(1.0, line)));
}

#[test]
fn no_region_gives_no_shade() {
    let shaded =
        SketchKernelService::shade_regions(Arc::new(NoStrokes), SketchRenderPlane::XY, &[]);
    let batch = shaded
        .sample(0.1, &SketchOverlayPalette::default())
        .unwrap();
    assert!(batch.items.is_empty());
}
