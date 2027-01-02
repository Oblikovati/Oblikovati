// SPDX-License-Identifier: GPL-2.0-only
//! A click on a point or a curve of a visible 3D sketch that is not open (#4429).

use crate::runtime::DesktopRuntime;
use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::DocumentSketchId;
use oblikovati_gui::GuiSketchItemPlace;
use oblikovati_workspace::DocumentFiles;

const POINT: &str = "point:";
const CURVE: &str = "entity:";

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// A point is smaller than the curves that end there, thus it comes first.
    pub(in crate::runtime) fn sketch_item_at(
        &mut self,
        at: [i32; 2],
    ) -> Result<Option<String>, String> {
        if let Some(point) = self.own_spatial_item(SelectorKind::Vertex, POINT, at)? {
            return Ok(Some(format!("{POINT}{point}")));
        }
        self.sketch_curve_at(at)
    }

    /// The curve of a visible sketch at the pixel; a 2D sketch is before a 3D sketch.
    pub(in crate::runtime) fn sketch_curve_at(
        &mut self,
        at: [i32; 2],
    ) -> Result<Option<String>, String> {
        let kind = SelectorKind::SketchEntity;
        if let Some(curve) = self.item_at(kind, at)? {
            return Ok(Some(curve));
        }
        let curve = self.own_spatial_item(kind, CURVE, at)?;
        Ok(curve.map(|id| format!("{CURVE}{id}")))
    }

    /// The name of the last clicked item of a closed 3D sketch, while it is selected.
    pub(in crate::runtime) fn closed_sketch_item_cue(&self) -> Option<([i32; 2], String)> {
        let (word, id, pixel) = self.clicked_sketch_item()?;
        let sketch = self.spatial_sketch_with(id)?;
        let name = self.name_of_spatial_sketch(Some(sketch));
        Some((pixel, format!("1. {word} ({name})")))
    }

    pub(in crate::runtime) fn closed_sketch_item_place(&self) -> Option<GuiSketchItemPlace> {
        let (_, id, pixel) = self.clicked_sketch_item()?;
        let sketch = self.spatial_sketch_with(id)?;
        Some(GuiSketchItemPlace { pixel, sketch })
    }

    fn clicked_sketch_item(&self) -> Option<(&'static str, u64, [i32; 2])> {
        let (item, pixel) = self.frame.last_model_pick.as_ref()?;
        if self.open_spatial_sketch().is_some() || !self.selected_model_items().contains(item) {
            return None;
        }
        let number = |prefix: &str| item.strip_prefix(prefix)?.parse().ok();
        let point = number(POINT).map(|id| ("Point", id, *pixel));
        point.or_else(|| Some(("Curve", number(CURVE)?, *pixel)))
    }

    /// The 3D sketch of the active part that has this point or curve.
    fn spatial_sketch_with(&self, id: u64) -> Option<DocumentSketchId> {
        let part = self.workspace.active_document()?.as_part()?;
        let mut sketches = part.document().sketches().spatial_sketches().iter();
        let owner = sketches.find(|sketch| {
            let is_point = sketch.points().iter().any(|point| point.id.0 == id);
            is_point || sketch.curve_path(id, 1.).is_some()
        });
        owner.map(|sketch| sketch.id())
    }
}
