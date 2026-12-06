// SPDX-License-Identifier: GPL-2.0-only
//! Additional DrawingDocument view operations for extended wire API parity.
use super::{DrawingBaseViewDefinition, DrawingDocument, DrawingError, break_view::view_index};
use oblikovati_api::types::DRAWING_VIEW_DRAFT;

impl DrawingDocument {
    /// Append an authored derived or draft view definition to a sheet.
    pub fn add_view_definition(
        &mut self,
        sheet: usize,
        view: DrawingBaseViewDefinition,
    ) -> Result<(), DrawingError> {
        view.validate()?;
        if view.kind != DRAWING_VIEW_DRAFT && self.model_reference().is_empty() {
            return Err(DrawingError(
                "model reference \"\": expected a referenced document before adding model-dependent drawing views"
                    .into(),
            ));
        }
        let target = self.sheet_mut(sheet)?;
        if target
            .views
            .iter()
            .any(|existing| existing.name == view.name)
        {
            return Err(DrawingError(format!(
                "view {:?}: expected a unique name within sheet {sheet}",
                view.name
            )));
        }
        target.views.push(view);
        Ok(())
    }

    /// Toggle whether smooth tangent edges are displayed on a named view.
    pub fn set_view_display_tangent_edges(
        &mut self,
        sheet: usize,
        name: &str,
        display: bool,
    ) -> Result<(), DrawingError> {
        let target = self.sheet_mut(sheet)?;
        let index = view_index(target, name)?;
        target.views[index].display_tangent_edges = display;
        Ok(())
    }

    /// Lock a view to an anchor view on a shared axis, or free it when `anchor` is empty.
    pub fn align_view(
        &mut self,
        sheet: usize,
        name: &str,
        anchor: &str,
        alignment: &str,
        justification: Option<&str>,
    ) -> Result<(), DrawingError> {
        let target = self.sheet_mut(sheet)?;
        let index = view_index(target, name)?;
        if anchor.is_empty() {
            target.views[index].aligned_to = None;
            target.views[index].alignment = None;
            target.views[index].alignment_broken = true;
            if let Some(just) = justification {
                target.views[index].justification = Some(just.to_owned());
            }
            return Ok(());
        }
        if anchor == name {
            return Err(DrawingError(format!(
                "drawing: cannot align view {name:?} to itself"
            )));
        }
        let anchor_index = view_index(target, anchor)?;
        let anchor_x = target.views[anchor_index].center_x_mm;
        let anchor_y = target.views[anchor_index].center_y_mm;
        match alignment {
            "horizontal" => target.views[index].center_y_mm = anchor_y,
            "vertical" => target.views[index].center_x_mm = anchor_x,
            "inPosition" => {
                target.views[index].center_x_mm = anchor_x;
                target.views[index].center_y_mm = anchor_y;
            }
            _ => {
                return Err(DrawingError(format!(
                    "drawing: unknown alignment {alignment:?} (want horizontal|vertical|inPosition)"
                )));
            }
        }
        target.views[index].aligned_to = Some(anchor.to_owned());
        target.views[index].alignment = Some(alignment.to_owned());
        target.views[index].alignment_broken = false;
        if let Some(just) = justification {
            target.views[index].justification = Some(just.to_owned());
        }
        Ok(())
    }
}
