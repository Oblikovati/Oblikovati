// SPDX-License-Identifier: GPL-2.0-only
//! The strokes of an open 3D sketch command: the clicked points, the curve that it makes, and an
//! axis (#4430).

use oblikovati_command_core::{
    SketchLineStyle, SketchOverlayPalette, SketchOverlaySampler, SketchPointStyle,
    SketchRenderBatch, SketchRenderItem, SketchRenderPrimitive,
};

pub(super) type Path = Vec<[f64; 3]>;

/// All positions are in centimeters. A path without points is not drawn.
#[derive(Debug)]
pub(super) struct PickStrokes {
    pub(super) clicked: Path,
    pub(super) curve: Path,
    pub(super) curve_style: SketchLineStyle,
    pub(super) axis: Path,
}

impl SketchOverlaySampler for PickStrokes {
    fn sample(
        &self,
        _deflection: f64,
        palette: &SketchOverlayPalette,
    ) -> Result<SketchRenderBatch, String> {
        let curve = stroke(&self.curve, self.curve_style, &palette.preview);
        let axis = stroke(&self.axis, SketchLineStyle::Dot, &palette.construction);
        // The marks come last, because the curve goes through them.
        let strokes = curve.into_iter().chain(axis).chain(self.marks(palette));
        let items = strokes.map(|primitive| SketchRenderItem {
            entity_key: None,
            is_text: false,
            primitive,
        });
        Ok(SketchRenderBatch {
            items: items.collect(),
            ..Default::default()
        })
    }
}

impl PickStrokes {
    fn marks(&self, palette: &SketchOverlayPalette) -> impl Iterator<Item = SketchRenderPrimitive> {
        let color = palette.construction.clone();
        let mark = move |at: &[f64; 3]| SketchRenderPrimitive::Point3D {
            position: *at,
            style: SketchPointStyle::Dot,
            color: color.clone(),
            transient: true,
        };
        self.clicked.iter().map(mark)
    }
}

fn stroke(
    path: &Path,
    line_style: SketchLineStyle,
    color: &oblikovati_api::types::Rgba,
) -> Option<SketchRenderPrimitive> {
    (!path.is_empty()).then(|| SketchRenderPrimitive::Paths3D {
        paths: vec![path.clone()],
        color: color.clone(),
        line_style,
        width: 2.0,
        transient: true,
    })
}
