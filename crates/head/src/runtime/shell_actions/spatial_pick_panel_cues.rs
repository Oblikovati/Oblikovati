// SPDX-License-Identifier: GPL-2.0-only
//! Panel-owned 3D Sketch pick cues and overlapping 2D/3D start-point candidates (#4431).

use super::SpatialItem;
use crate::runtime::DesktopRuntime;
use oblikovati_gui::Sketch3DPanelKind;
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The cue names the point accepted by an active 3D Sketch tool (e.g. `"1. Point (3D Sketch1)"`).
    pub(in crate::runtime) fn note_panel_point_pick(&mut self, kind: Sketch3DPanelKind) {
        let label = format!("Point ({})", self.spatial_sketch_name());
        let items = vec![(SpatialItem::PanelPick(kind), label)];
        self.store_spatial_pick([400, 300], items, 0);
    }

    /// The cue names the curve or the point that a click gave to the panel.
    pub(in crate::runtime) fn note_panel_geometry_pick(
        &mut self,
        kind: Sketch3DPanelKind,
        pixel: [i32; 2],
        item: &str,
    ) {
        let word = if item.starts_with("point:") {
            "Point"
        } else {
            "Curve"
        };
        let label = format!("{word} ({})", self.spatial_sketch_name());
        self.store_spatial_pick(pixel, vec![(SpatialItem::PanelPick(kind), label)], 0);
    }

    /// Show overlapping 3D/2D point candidates when a 3D Line start point lands on shared geometry.
    pub(in crate::runtime) fn note_overlapping_line_point_candidates(
        &mut self,
        pixel: [i32; 2],
        at: [f64; 3],
    ) {
        let items = self.overlapping_point_labels_at(at);
        if items.len() < 2 {
            return;
        }
        let entries = items
            .into_iter()
            .map(|label| (SpatialItem::PanelPick(Sketch3DPanelKind::Line), label))
            .collect();
        self.store_spatial_pick(pixel, entries, 0);
    }

    fn overlapping_point_labels_at(&self, at: [f64; 3]) -> Vec<String> {
        let Some(part) = self.workspace.active_document().and_then(|d| d.as_part()) else {
            return Vec::new();
        };
        let mut labels = Vec::new();
        let near = |pt: [f64; 3]| point_near_sq(pt, at, 0.04);
        let sketches = part.document().sketches();
        for (idx, s) in sketches.spatial_sketches().iter().enumerate() {
            if s.visible() && s.recipe().points.iter().any(|p| near(p.position).is_some()) {
                let fallback = format!("3D Sketch{}", idx + 1);
                let name = s.name().unwrap_or(&fallback);
                push_unique(&mut labels, format!("Point ({name})"));
            }
        }
        self.append_planar_point_labels(at, &near, &mut labels);
        labels
    }

    fn append_planar_point_labels(
        &self,
        at: [f64; 3],
        near: &impl Fn([f64; 3]) -> Option<f64>,
        labels: &mut Vec<String>,
    ) {
        let Some(part) = self.workspace.active_document().and_then(|d| d.as_part()) else {
            return;
        };
        let sketches = part.document().sketches();
        for (_, name, _, _) in sketches.visible_planar_points_at(&|_| None, near) {
            push_unique(labels, format!("Point ({name})"));
        }
        let all = sketches.sketches();
        for sid in self.frame.sketches.sketch_ids_near(at, 0.04) {
            if let Some(s) = all.iter().find(|s| s.id().0 == sid && s.visible()) {
                push_unique(labels, format!("Point ({})", s.name()));
            }
        }
    }

    pub(super) fn is_spatial_line_item(&self, item: &str) -> bool {
        let Some(id) = item
            .strip_prefix("entity:")
            .and_then(|s| s.parse::<u64>().ok())
        else {
            return false;
        };
        let Some(part) = self.workspace.active_document().and_then(|d| d.as_part()) else {
            return false;
        };
        part.document()
            .sketches()
            .spatial_sketches()
            .iter()
            .find(|s| s.editing())
            .is_some_and(|s| s.recipe().lines.iter().any(|line| line.id.0 == id))
    }

    /// Drop an active panel pick cue for `kind` without closing the tool; false when none is shown.
    pub(in crate::runtime) fn clear_spatial_panel_pick_cue(
        &mut self,
        kind: Sketch3DPanelKind,
    ) -> bool {
        let matches_kind = self
            .shown_spatial_pick()
            .is_some_and(|pick| pick.items[pick.active].0 == SpatialItem::PanelPick(kind));
        if matches_kind {
            self.frame.spatial_pick = None;
        }
        matches_kind
    }
}

fn push_unique(items: &mut Vec<String>, value: String) {
    if !items.contains(&value) {
        items.push(value);
    }
}

fn point_near_sq(a: [f64; 3], b: [f64; 3], tol_sq: f64) -> Option<f64> {
    let d2 = (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>();
    (d2 <= tol_sq).then_some(d2)
}
