// SPDX-License-Identifier: GPL-2.0-only
//! Bring the laser scans of the active part to the view, and find the scan point that a pick
//! hits (#4390).

use super::{DesktopRuntime, shell_panel_apply::spec_text};
use oblikovati_api::wire::{AttachPointCloudArgs, METHOD_POINT_CLOUDS_ATTACH, ViewportPickedEvent};
use oblikovati_command_core::PropertyPanelSpec;
use oblikovati_gui::GuiBrowserScan;
use oblikovati_viewport::ViewportCloudPoint;
use oblikovati_workspace::DocumentFiles;
use std::sync::Arc;

/// The scans and the clipping that the view shows now.
#[derive(Default)]
pub(super) struct DrawnPointClouds {
    shown: Option<(Option<Arc<()>>, u64)>,
}

impl DrawnPointClouds {
    /// Remember the new content; false when the view shows it already.
    fn replace(&mut self, stamp: Option<Arc<()>>, clipping: u64) -> bool {
        let same = self.shown.as_ref().is_some_and(|(shown, clipped)| {
            let same_scan = match (shown, &stamp) {
                (Some(a), Some(b)) => Arc::ptr_eq(a, b),
                (None, None) => true,
                _ => false,
            };
            same_scan && (stamp.is_none() || *clipped == clipping)
        });
        self.shown = Some((stamp, clipping));
        !same
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The points in front of no clipping plane, when they are not the ones that the view shows.
    /// A move of the camera does not build them again, because a scan can have millions.
    pub(super) fn take_point_cloud(&mut self) -> Option<Vec<ViewportCloudPoint>> {
        let stamp = self.workspace.point_cloud_stamp();
        let clipping = self.workspace.live_clipping().1;
        if !self.frame.point_clouds.replace(stamp, clipping) {
            return None;
        }
        let planes = self.live_clip_planes();
        let mut points = Vec::new();
        self.workspace.draw_point_clouds(&mut |at, color| {
            if planes.iter().all(|plane| plane.signed_dist(at) <= 0.0) {
                let at = at.map(|cell| cell as f32);
                points.push(ViewportCloudPoint { at, color });
            }
        });
        Some(points)
    }

    /// The scan points of a window behind the front one.
    pub(super) fn window_points(&self, window: u64) -> Result<Vec<ViewportCloudPoint>, String> {
        let mut points = Vec::new();
        let drawn = self
            .workspace
            .draw_window_point_clouds(window, &mut |at, color| {
                let at = at.map(|cell| cell as f32);
                points.push(ViewportCloudPoint { at, color });
            });
        drawn.map_err(|cause| cause.to_string())?;
        Ok(points)
    }

    /// Attach the scan file that the user typed in the panel.
    pub(super) fn attach_typed_scan(
        &mut self,
        panel: Option<&PropertyPanelSpec>,
    ) -> Result<String, String> {
        let typed = |id| spec_text(panel, id).unwrap_or_default().trim().to_owned();
        let args = AttachPointCloudArgs {
            name: typed("scan_name"),
            full_file_name: typed("scan_file"),
        };
        if args.full_file_name.is_empty() {
            return Err("Attach Point Cloud, File \"\": expected the path of a scan file".into());
        }
        self.run_wire_change(METHOD_POINT_CLOUDS_ATTACH, &args)?;
        Ok(format!("Attached {}", args.full_file_name))
    }

    /// The browser rows of the scans. A scan that cannot be read also goes to `issues`.
    pub(super) fn scan_rows(&self, issues: &mut Vec<String>) -> Vec<GuiBrowserScan> {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let scans = part.map_or_else(Vec::new, |part| part.document().point_cloud_reports());
        let rows = scans.into_iter().map(|(info, issue)| {
            let cause = issue.iter().map(|cause| format!("{}: {cause}", info.name));
            issues.extend(cause);
            GuiBrowserScan {
                name: info.name,
                points: info.total_point_count,
                visible: info.visible,
                issue,
            }
        });
        rows.collect()
    }

    pub(super) fn report_scan_failure(&mut self, cause: &str) {
        self.status_message = format!("Point clouds cannot be shown: {cause}");
    }

    /// The corners of the box around the shown scan points, for the fit of the view.
    pub(super) fn point_cloud_corners(&self) -> Vec<[f64; 3]> {
        let mut extent: Option<[[f64; 3]; 2]> = None;
        self.workspace.draw_point_clouds(&mut |at, _| {
            let [low, high] = extent.unwrap_or([at; 2]);
            let low = std::array::from_fn(|axis| low[axis].min(at[axis]));
            let high = std::array::from_fn(|axis| high[axis].max(at[axis]));
            extent = Some([low, high]);
        });
        let corners = extent.into_iter().flat_map(|sides| {
            (0..8).map(move |corner| std::array::from_fn(|axis| sides[(corner >> axis) & 1][axis]))
        });
        corners.collect()
    }

    /// The scan point at a pixel, its distance on the view line, and the pick radius there.
    pub(super) fn pick_scan_point_at(
        &self,
        position: [i32; 2],
    ) -> Result<Option<(ViewportPickedEvent, [f64; 2])>, String> {
        let (line, spans, aperture) = self.live_sight(position)?;
        let found = self.workspace.pick_point_cloud(line, &spans, aperture);
        Ok(found.map(|(event, distance)| {
            let radius = aperture[0] + aperture[1] * distance;
            (event, [distance, radius])
        }))
    }
}
