// SPDX-License-Identifier: GPL-2.0-only
//! What the view shows while the user clicks the points of 3D Sketch -> Curve on Face: the clicked
//! points and the smooth curve through them (#4430).

use super::{
    super::DesktopRuntime,
    face_curve::face_curve_parameters,
    pick_strokes::{Path, PickStrokes},
};
use oblikovati_command_core::{SketchLineStyle, SketchOverlaySampler};
use oblikovati_gui::Sketch3DPanelKind;
use oblikovati_workspace::DocumentFiles;
use std::sync::Arc;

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
        let shown = (!fits.is_empty()).then_some(PickStrokes {
            clicked: fits,
            curve,
            curve_style: SketchLineStyle::Solid,
            axis: Path::new(),
        });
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
