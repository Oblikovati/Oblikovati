// SPDX-License-Identifier: GPL-2.0-only
use crate::{
    kernel::SketchKernelService,
    sketch::{Sketch2D, SketchEntityId as Id, SketchSpline2D, SketchSplineKind},
};
use oblikovati_api::types::SPLINE_FIT_SMOOTH;
use oblikovati_command_core::{SketchOverlayPalette, SketchRenderPlane, SketchRenderPrimitive};

const SPLINE: Id = Id(1);

fn arch(kind: SketchSplineKind) -> Sketch2D {
    let mut sketch = Sketch2D::default();
    for (id, at) in [(10, [0.0, 0.0]), (11, [2.0, 2.0]), (12, [4.0, 0.0])] {
        sketch.add_defining_point(Id(id), at).unwrap();
    }
    let spline = SketchSpline2D::new(SPLINE, vec![Id(10), Id(11), Id(12)], false, kind);
    sketch.add_spline(spline.unwrap()).unwrap();
    sketch
}

/// The number of curves in the color of a preview, and in the color of the selection.
fn curves(tension: u8) -> [usize; 2] {
    let kind = SketchSplineKind::Fit {
        method: SPLINE_FIT_SMOOTH,
    };
    let sketch = arch(kind);
    let strokes = SketchKernelService::preview_spline_tension(
        (&sketch, SketchRenderPlane::XY),
        SPLINE,
        tension,
    );
    let mut palette = SketchOverlayPalette::default();
    (palette.preview.r, palette.selected.r) = (0.25, 0.75);
    let batch = strokes.unwrap().sample(0.01, &palette).unwrap();
    [&palette.preview, &palette.selected].map(|wanted| {
        let is_wanted = |primitive: &SketchRenderPrimitive| {
            matches!(primitive, SketchRenderPrimitive::Paths2D { color, .. } if color == wanted)
        };
        let items = batch.items.iter();
        items.filter(|item| is_wanted(&item.primitive)).count()
    })
}

#[test]
fn a_different_tension_shows_a_second_curve() {
    assert_eq!(curves(0), [0, 1]);
    assert_eq!(curves(60), [1, 1]);
}

#[test]
fn a_control_spline_has_no_tension() {
    let mut sketch = arch(SketchSplineKind::Control);
    let refused = sketch.set_spline_tension(SPLINE, 10).unwrap_err();
    assert!(refused.to_string().contains("tension 10"), "{refused}");
}
