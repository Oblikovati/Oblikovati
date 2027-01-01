// SPDX-License-Identifier: GPL-2.0-only
//! The browser rows of the curves on faces, and the commands of the menu of a curve: Break Link,
//! Close Spline, and the change of the kind of a spline (#4430).

use crate::runtime::{DesktopRuntime, model_selection::ClickMode};
use oblikovati_foundation::SketchLocalEntityId;
use oblikovati_gui::{GuiBrowserCurveOnFace, GuiBrowserProjected2dSketch, GuiModelBrowser};
use oblikovati_workspace::DocumentFiles;

pub(super) const BREAK_LINK: &str = "Sketch3D.BreakLink";
pub(super) const CLOSE_SPLINE: &str = "Sketch3D.CloseSpline";
/// The rows of the menu of a spline that change its kind.
pub(super) const TO_CV: &str = "Sketch3D.SplineConvertToCV";
pub(super) const TO_INTERPOLATION: &str = "Sketch3D.SplineConvertToInterpolation";

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The curves on faces of each 3D sketch of the active part.
    pub(in crate::runtime) fn read_face_curve_rows(&self, browser: &mut GuiModelBrowser) {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let sketches = part.map(|part| part.document().sketches().spatial_sketches());
        let rows = sketches.into_iter().flatten().flat_map(|sketch| {
            let curves = sketch.curves_on_face().iter();
            curves.map(|curve| GuiBrowserCurveOnFace {
                sketch: sketch.id(),
                id: SketchLocalEntityId(curve.id.0),
                ordinal: curve.ordinal,
                closed: curve.closed,
                link_broken: curve.link_broken,
                selected: false,
            })
        });
        browser.curves_on_face = rows.collect();
        browser.projected_2d_sketches = self.projected_sketch_rows();
    }

    /// The links of the 3D sketches to the 2D sketches that they come from.
    fn projected_sketch_rows(&self) -> Vec<GuiBrowserProjected2dSketch> {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let sketches = part.map(|part| part.document().sketches().spatial_sketches());
        let rows = sketches.into_iter().flatten().flat_map(|sketch| {
            let links = sketch.projected_from_2d().iter();
            links.map(|link| GuiBrowserProjected2dSketch {
                sketch: sketch.id(),
                id: SketchLocalEntityId(link.id.0),
                label: link.display_name(),
                selected: false,
            })
        });
        rows.collect()
    }

    /// The sketch and the number of each curve of a projected 2D sketch. Its row can be selected
    /// also while the 3D sketch is closed.
    pub(in crate::runtime) fn projection_strokes(&self, item: &str) -> Vec<(u64, u64)> {
        let id = item
            .strip_prefix("entity:")
            .and_then(|id| id.parse::<u64>().ok());
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let (Some(id), Some(part)) = (id, part) else {
            return Vec::new();
        };
        let sketches = part.document().sketches().spatial_sketches().iter();
        let strokes = sketches.flat_map(|sketch| {
            let links = sketch.projected_from_2d().iter();
            let link = links.filter(move |link| link.id.0 == id);
            link.flat_map(|link| link.entity_ids())
                .map(|entity| (sketch.id().0, entity.0))
        });
        strokes.collect()
    }

    /// What a click in the view gave to a 3D sketch or to its panel has a chosen row too.
    pub(in crate::runtime) fn mark_spatial_rows(&self, browser: &mut GuiModelBrowser) {
        self.mark_mirror_plane_row(browser);
        self.mark_related_plane_row(browser);
        let selected = self.selected_model_items();
        for row in &mut browser.curves_on_face {
            let item = format!("entity:{}", row.id.0);
            row.selected = selected.contains(&item);
        }
        for row in &mut browser.projected_2d_sketches {
            row.selected = selected.contains(&format!("entity:{}", row.id.0));
        }
    }

    /// The menu of the row has the same commands as the menu of the curve in the view, and they
    /// work on the selection.
    pub(super) fn select_spatial_curve(&mut self, id: SketchLocalEntityId) -> Result<(), String> {
        let item = format!("entity:{}", id.0);
        if self.open_spatial_sketch().is_none() && self.projection_strokes(&item).is_empty() {
            return Err(format!("curve {}: expected an open 3D sketch", id.0));
        }
        self.select_model_item(item, [0; 2], ClickMode::Replace)
    }

    /// Run a command of the curve menu on the selected curve; false for each other command.
    pub(super) fn try_linked_curve_command(&mut self, command: &str) -> Result<bool, String> {
        if ![BREAK_LINK, CLOSE_SPLINE, TO_CV, TO_INTERPOLATION].contains(&command) {
            return Ok(false);
        }
        let mut items = self.selected_model_items().iter();
        let curve = items.find_map(|item| item.strip_prefix("entity:")?.parse().ok());
        let curve = curve.ok_or("expected a selected curve of the 3D sketch")?;
        let changed = match command {
            BREAK_LINK => self.workspace.break_spatial_link(curve),
            TO_CV => (self.workspace.convert_spatial_spline(curve, false)).map(|_| ()),
            TO_INTERPOLATION => (self.workspace.convert_spatial_spline(curve, true)).map(|_| ()),
            _ => self.workspace.switch_spatial_ring(curve),
        };
        changed.map_err(|cause| cause.to_string())?;
        self.sync_display_from_workspace()?;
        self.status_message = "Ready".into();
        Ok(true)
    }
}
