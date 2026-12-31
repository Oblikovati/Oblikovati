// SPDX-License-Identifier: GPL-2.0-only
//! What the view shows while the user clicks the points of 3D Sketch -> Curve on Face: the clicked
//! points and the smooth curve through them (#4430).

use super::{super::DesktopRuntime, face_curve::face_curve_parameters};
use oblikovati_command_core::{
    SketchLineStyle, SketchOverlayPalette, SketchOverlaySampler, SketchPointStyle,
    SketchRenderBatch, SketchRenderItem, SketchRenderPrimitive,
};
use oblikovati_gui::Sketch3DPanelKind;
use oblikovati_workspace::DocumentFiles;
use std::sync::Arc;

type Path = Vec<[f64; 3]>;

/// The clicked points and the curve through them, in centimeters.
#[derive(Debug)]
struct FaceCurvePreview {
    fits: Path,
    curve: Path,
}

impl SketchOverlaySampler for FaceCurvePreview {
    fn sample(
        &self,
        _deflection: f64,
        palette: &SketchOverlayPalette,
    ) -> Result<SketchRenderBatch, String> {
        // The marks come last, because the curve goes through them.
        let curve = self.curve_stroke(palette).into_iter();
        let items = curve.chain(self.marks(palette)).map(|it| SketchRenderItem {
            entity_key: None,
            is_text: false,
            primitive: it,
        });
        Ok(SketchRenderBatch {
            items: items.collect(),
            ..Default::default()
        })
    }
}

impl FaceCurvePreview {
    fn marks(&self, palette: &SketchOverlayPalette) -> impl Iterator<Item = SketchRenderPrimitive> {
        let color = palette.construction.clone();
        self.fits
            .iter()
            .map(move |at| SketchRenderPrimitive::Point3D {
                position: *at,
                style: SketchPointStyle::Dot,
                color: color.clone(),
                transient: true,
            })
    }

    /// One point has no curve.
    fn curve_stroke(&self, palette: &SketchOverlayPalette) -> Option<SketchRenderPrimitive> {
        (!self.curve.is_empty()).then(|| SketchRenderPrimitive::Paths3D {
            paths: vec![self.curve.clone()],
            color: palette.preview.clone(),
            line_style: SketchLineStyle::Solid,
            width: 2.0,
            transient: true,
        })
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Show the points that the user clicked since the last frame, or remove them after the
    /// command made or lost its curve.
    pub(in crate::runtime) fn refresh_face_curve_preview(&mut self) {
        let is_open = self.active_sketch3d_panel() == Some(Sketch3DPanelKind::CurveOnFace);
        let picks = self.sketch3d_panels.selector_picks("points").iter();
        let fits: Path = picks.filter(|_| is_open).map(|(at, _)| *at).collect();
        if fits == self.frame.spatial_tools.face_curve_fits {
            return;
        }
        self.frame.spatial_tools.face_curve_fits.clone_from(&fits);
        let curve = self.previewed_face_curve();
        let shown = (!fits.is_empty()).then_some(FaceCurvePreview { fits, curve });
        let shown = shown.map(|it| Arc::new(it) as Arc<dyn SketchOverlaySampler>);
        self.frame.sketch_preview.show(shown);
    }

    /// Empty when the points make no curve; OK or the double-click tells the reason.
    fn previewed_face_curve(&mut self) -> Path {
        let parameters = face_curve_parameters(self.sketch3d_panels.selector_picks("points"));
        let face = self.sketch3d_panels.selector_picks("face").first();
        let (Ok(parameters), Some((_, face))) = (parameters, face) else {
            return Path::new();
        };
        let (pairs, _) = parameters.as_chunks::<2>();
        let curve = self.workspace.face_curve_points(face, pairs);
        curve.unwrap_or_else(|cause| {
            self.report_preview_failure(&cause.to_string());
            Path::new()
        })
    }
}
