// SPDX-License-Identifier: GPL-2.0-only
//! Additional DrawingDocument view operations for extended wire API parity.
use super::{DrawingBaseViewDefinition, DrawingDocument, DrawingError, break_view::view_index};
use oblikovati_api::types::{DRAWING_VIEW_DRAFT, DRAWING_VIEW_PROJECTED};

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

    /// Let a view and the views that come from it show `reference` in place of the own model of the
    /// drawing. The drawing has no second name for its own model.
    /// Example: `drawing.set_view_model(0, "VIEW1", "bracket.opd")?`.
    pub fn set_view_model(
        &mut self,
        sheet: usize,
        name: &str,
        reference: &str,
    ) -> Result<(), DrawingError> {
        super::validation::require_model_reference(reference)?;
        let named = (reference != self.model_reference()).then(|| reference.to_owned());
        let target = self.sheet_mut(sheet)?;
        let index = view_index(target, name)?;
        target.views[index].model_reference = named.filter(|name| !name.is_empty());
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
        if anchor.is_empty() {
            return self.free_view(sheet, name, justification);
        }
        if anchor == name {
            return Err(DrawingError(format!(
                "drawing: cannot align view {name:?} to itself"
            )));
        }
        let target = self.sheet_mut(sheet)?;
        let index = view_index(target, name)?;
        let anchor_view = &target.views[view_index(target, anchor)?];
        let middle = [anchor_view.center_x_mm, anchor_view.center_y_mm];
        let view = &mut target.views[index];
        move_in_line(view, middle, alignment)?;
        let comes_back = view.kind == DRAWING_VIEW_PROJECTED && view.alignment_broken;
        view.aligned_to = Some(anchor.to_owned());
        view.alignment = Some(alignment.to_owned());
        view.alignment_broken = false;
        if let Some(just) = justification {
            view.justification = Some(just.to_owned());
        }
        if comes_back {
            self.set_projected_view_alignment(sheet, name, false, "", Some(anchor))?;
        }
        Ok(())
    }

    fn free_view(
        &mut self,
        sheet: usize,
        name: &str,
        justification: Option<&str>,
    ) -> Result<(), DrawingError> {
        let target = self.sheet_mut(sheet)?;
        let index = view_index(target, name)?;
        let view = &mut target.views[index];
        view.aligned_to = None;
        view.alignment = None;
        view.alignment_broken = true;
        if let Some(just) = justification {
            view.justification = Some(just.to_owned());
        }
        if view.kind == DRAWING_VIEW_PROJECTED {
            // Away from its parent, a projected view needs a caption that names its direction.
            self.set_projected_view_alignment(sheet, name, true, "", None)?;
        }
        Ok(())
    }
}

fn move_in_line(
    view: &mut DrawingBaseViewDefinition,
    [x, y]: [f64; 2],
    alignment: &str,
) -> Result<(), DrawingError> {
    match alignment {
        "horizontal" => view.center_y_mm = y,
        "vertical" => view.center_x_mm = x,
        "inPosition" => [view.center_x_mm, view.center_y_mm] = [x, y],
        _ => {
            return Err(DrawingError(format!(
                "drawing: unknown alignment {alignment:?} (want horizontal|vertical|inPosition)"
            )));
        }
    }
    Ok(())
}
