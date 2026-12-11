// SPDX-License-Identifier: GPL-2.0-only
//! Pure `ViewportSketchOverlaySource` and `ViewportSketchPreviewSource` integration tests (#4308).

use super::*;
use oblikovati_api::types::Rgba;
use oblikovati_viewport::{
    ViewportLineStyle, ViewportPlaneFrame, ViewportPointStyle, ViewportSketchOverlay,
    ViewportSketchOverlaySource, ViewportSketchPalette, ViewportSketchPreviewSource,
    ViewportSketchPrimitive, ViewportSketchRenderDecline, ViewportSketchRenderItem,
};

struct FixedOverlaySource {
    revision: u64,
    with_decline: bool,
}

impl ViewportSketchOverlaySource for FixedOverlaySource {
    fn revision(&self) -> u64 {
        self.revision
    }

    fn sample_display(
        &self,
        _deflection: f64,
        palette: &ViewportSketchPalette,
    ) -> Result<ViewportSketchOverlay, String> {
        let mut items = vec![ViewportSketchRenderItem {
            entity_key: Some((1, 10)),
            is_text: true,
            primitive: ViewportSketchPrimitive::Paths2D {
                plane: ViewportPlaneFrame::xy(),
                paths: vec![vec![[-4.0, 0.0], [4.0, 0.0]]],
                color: palette.geometry().clone(),
                line_style: ViewportLineStyle::Solid,
                width: 2.0,
                transient: false,
            },
        }];
        let mut declines = Vec::new();
        if self.with_decline {
            items.push(ViewportSketchRenderItem {
                entity_key: Some((1, 11)),
                is_text: false,
                primitive: ViewportSketchPrimitive::Point2D {
                    plane: ViewportPlaneFrame::xy(),
                    position: [f64::MAX, 0.0],
                    style: ViewportPointStyle::Dot,
                    color: palette.geometry().clone(),
                    transient: false,
                },
            });
            declines.push(ViewportSketchRenderDecline {
                sketch: 1,
                entity: 12,
                cause: "explicit sampler decline".into(),
            });
        }
        Ok(ViewportSketchOverlay { items, declines })
    }

    fn sample_hover(
        &self,
        _deflection: f64,
        palette: &ViewportSketchPalette,
    ) -> Result<Vec<ViewportSketchPrimitive>, String> {
        Ok(vec![ViewportSketchPrimitive::Point2D {
            plane: ViewportPlaneFrame::xy(),
            position: [0.0, 2.0],
            style: ViewportPointStyle::Cross,
            color: palette.candidate().clone(),
            transient: true,
        }])
    }
}

struct FixedPreviewSource {
    revision: u64,
    replaces: Option<(u64, u64)>,
}

impl ViewportSketchPreviewSource for FixedPreviewSource {
    fn revision(&self) -> u64 {
        self.revision
    }

    fn sample_preview(
        &self,
        _deflection: f64,
        color: &Rgba,
    ) -> Result<Vec<ViewportSketchPrimitive>, String> {
        Ok(vec![ViewportSketchPrimitive::Paths2D {
            plane: ViewportPlaneFrame::xy(),
            paths: vec![vec![[0.0, -3.0], [0.0, 3.0]]],
            color: color.clone(),
            line_style: ViewportLineStyle::Dash,
            width: 1.0,
            transient: true,
        }])
    }

    fn replaced_text(&self) -> Option<(u64, u64)> {
        self.replaces
    }
}

#[test]
fn pure_sketch_overlay_and_preview_sources_render_replace_text_and_record_declines() {
    let runtime = ViewportRuntime::new(ViewportOptions::default()).unwrap();
    let mut view = runtime.open_offscreen([160, 120]).unwrap();
    assert!(
        view.set_sketch_overlay_source(Some(Box::new(FixedOverlaySource {
            revision: 1,
            with_decline: true,
        })))
        .unwrap()
    );
    // Same revision with unchanged deflection/palette is a no-op.
    assert!(
        !view
            .set_sketch_overlay_source(Some(Box::new(FixedOverlaySource {
                revision: 1,
                with_decline: true,
            })))
            .unwrap()
    );
    // Both explicit sampler decline and f32-overflow upload decline are recorded locally.
    assert_eq!(view.sketch_overlay_declines().unwrap().len(), 2);
    assert!(
        view.set_sketch_preview_source(Some(Box::new(FixedPreviewSource {
            revision: 1,
            replaces: Some((1, 10)),
        })))
        .unwrap()
    );
    let _frame = complete_surface_frame(&mut view);
    let custom_palette = ViewportSketchPalette::from_tokens(|_| Rgba {
        r: 0.9,
        g: 0.2,
        b: 0.1,
        a: 1.0,
    });
    assert!(view.set_sketch_palette(&custom_palette).unwrap());
    assert!(!view.set_sketch_palette(&custom_palette).unwrap());
    assert!(view.set_sketch_preview_source(None).unwrap());
    assert!(view.set_sketch_overlay_source(None).unwrap());
    assert!(view.sketch_overlay_declines().unwrap().is_empty());
    view.close();
    assert!(runtime.validation_errors().unwrap().is_empty());
}
