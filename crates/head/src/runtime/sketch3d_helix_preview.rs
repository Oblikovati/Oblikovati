// SPDX-License-Identifier: GPL-2.0-only
//! What the view shows while Helical Curve is open: the clicked points, the dashed curve, and its
//! dotted axis (#4430).

use super::{
    super::DesktopRuntime,
    pick_strokes::{Path, PickStrokes},
};
use crate::runtime::{
    sketch3d_helix_request::build_helix_entity_args, sketch3d_panels_helpers::Sketch3DPicks,
};
use oblikovati_api::wire::AddSketch3DEntityArgs;
use oblikovati_command_core::{SketchLineStyle, SketchOverlaySampler};
use oblikovati_gui::Sketch3DPanelKind;
use oblikovati_workspace::DocumentFiles;
use std::sync::Arc;

/// Two points give the axis; the third one gives the side on which the curve starts.
const AXIS_POINTS: usize = 2;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Draw the helix again after a new point or a new size, or remove it with its command.
    pub(in crate::runtime) fn refresh_helix_preview(&mut self) {
        let request = self.previewed_helix();
        if request == self.frame.spatial_tools.helix_request {
            return;
        }
        let shown = request.as_ref().map(|it| self.helix_strokes(it));
        self.frame.spatial_tools.helix_request = request;
        let shown = shown.map(|it| Arc::new(it) as Arc<dyn SketchOverlaySampler>);
        self.frame.sketch_preview.show(shown);
    }

    /// The request that OK would send. A size that is not valid yet has no curve.
    fn previewed_helix(&self) -> Option<AddSketch3DEntityArgs> {
        let is_open = self.active_sketch3d_panel() == Some(Sketch3DPanelKind::HelicalCurve);
        let picks = Sketch3DPicks::new(self.sketch3d_panels.all_selector_picks());
        if !is_open || picks.for_selector("points").len() < AXIS_POINTS {
            return None;
        }
        let spec = self.shell.property_panel().active_spec()?;
        build_helix_entity_args(0, spec, &picks).ok()
    }

    fn helix_strokes(&mut self, request: &AddSketch3DEntityArgs) -> PickStrokes {
        let picks = self.sketch3d_panels.selector_picks("points").iter();
        let clicked: Path = picks.map(|(at, _)| *at).collect();
        let [curve, axis] = self
            .workspace
            .helix_preview(request)
            .unwrap_or_else(|cause| {
                self.report_preview_failure(&cause.to_string());
                [Path::new(), Path::new()]
            });
        PickStrokes {
            clicked,
            curve,
            curve_style: SketchLineStyle::Dash,
            axis,
        }
    }
}
