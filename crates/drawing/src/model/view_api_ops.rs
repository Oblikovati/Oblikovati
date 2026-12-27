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
                "model reference \"\": expected a referenced document before adding model-dependent drawing views".into(),
            ));
        }
        let target = self.sheet_mut(sheet)?;
        ensure_unique_view_name(&target.views, sheet, &view.name)?;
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
        ensure_not_self_align(name, anchor)?;
        if self.apply_view_alignment(sheet, name, anchor, alignment, justification)? {
            self.set_projected_view_alignment(sheet, name, false, "", Some(anchor))?;
        }
        Ok(())
    }

    fn apply_view_alignment(
        &mut self,
        sheet: usize,
        name: &str,
        anchor: &str,
        alignment: &str,
        justification: Option<&str>,
    ) -> Result<bool, DrawingError> {
        let target = self.sheet_mut(sheet)?;
        let (index, anchor_idx) = (view_index(target, name)?, view_index(target, anchor)?);
        let middle = [
            target.views[anchor_idx].center_x_mm,
            target.views[anchor_idx].center_y_mm,
        ];
        let view = &mut target.views[index];
        move_in_line(view, middle, alignment)?;
        let comes_back = view.kind == DRAWING_VIEW_PROJECTED && view.alignment_broken;
        set_alignment_fields(view, anchor, alignment, justification);
        Ok(comes_back)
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
        (view.aligned_to, view.alignment, view.alignment_broken) = (None, None, true);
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

fn set_alignment_fields(
    view: &mut DrawingBaseViewDefinition,
    anchor: &str,
    alignment: &str,
    justification: Option<&str>,
) {
    view.aligned_to = Some(anchor.to_owned());
    view.alignment = Some(alignment.to_owned());
    view.alignment_broken = false;
    if let Some(just) = justification {
        view.justification = Some(just.to_owned());
    }
}

fn ensure_unique_view_name(
    views: &[DrawingBaseViewDefinition],
    sheet: usize,
    name: &str,
) -> Result<(), DrawingError> {
    if views.iter().any(|existing| existing.name == name) {
        return Err(DrawingError(format!(
            "view {name:?}: expected a unique name within sheet {sheet}"
        )));
    }
    Ok(())
}

fn ensure_not_self_align(name: &str, anchor: &str) -> Result<(), DrawingError> {
    if anchor == name {
        return Err(DrawingError(format!(
            "drawing: cannot align view {name:?} to itself"
        )));
    }
    Ok(())
}

pub(super) fn commit_base_view_edit(
    sheet: usize,
    target: &mut super::DrawingSheetRecipe,
    index: usize,
    edit: super::DrawingBaseViewEdit<'_>,
    standard: oblikovati_api::types::DraftingStandard,
) -> Result<(), DrawingError> {
    let prev = target.views[index].clone();
    let updated = apply_base_view_edit(sheet, &target.views, index, edit)?;
    target.views[index] = updated.clone();
    cascade_after_base_edit(&mut target.views, &prev, &updated, standard);
    Ok(())
}

fn cascade_after_base_edit(
    views: &mut [DrawingBaseViewDefinition],
    prev: &DrawingBaseViewDefinition,
    updated: &DrawingBaseViewDefinition,
    standard: oblikovati_api::types::DraftingStandard,
) {
    let ctx = CascadeCtx {
        old_name: &prev.name,
        new_name: &updated.name,
        old_ori: prev.orientation,
        new_ori: updated.orientation,
        base_center: [prev.center_x_mm, prev.center_y_mm],
        new_scale: updated.scale,
        standard,
    };
    cascade_base_view_edit(views, ctx);
}

struct CascadeCtx<'a> {
    old_name: &'a str,
    new_name: &'a str,
    old_ori: oblikovati_api::types::BaseViewOrientation,
    new_ori: oblikovati_api::types::BaseViewOrientation,
    base_center: [f64; 2],
    new_scale: f64,
    standard: oblikovati_api::types::DraftingStandard,
}

fn apply_base_view_edit(
    sheet: usize,
    views: &[DrawingBaseViewDefinition],
    index: usize,
    edit: super::DrawingBaseViewEdit<'_>,
) -> Result<DrawingBaseViewDefinition, DrawingError> {
    let mut updated = views[index].clone();
    apply_edited_name(sheet, views, &mut updated, edit.name)?;
    apply_edited_properties(views, &mut updated, &edit)?;
    updated.validate()?;
    Ok(updated)
}

fn apply_edited_properties(
    views: &[DrawingBaseViewDefinition],
    updated: &mut DrawingBaseViewDefinition,
    edit: &super::DrawingBaseViewEdit<'_>,
) -> Result<(), DrawingError> {
    updated.orientation = edit.orientation.unwrap_or(updated.orientation);
    updated.scale = edit.scale.unwrap_or(updated.scale);
    updated.style = edit.style.unwrap_or(updated.style);
    if let Some(linked) = edit.scale_from_base {
        apply_scale_link(views, updated, linked);
    }
    if edit.show_label.is_some() || edit.label_text.is_some() {
        updated.set_label(super::DrawingViewLabelEdit {
            text: edit.label_text,
            show_label: edit.show_label,
            ..Default::default()
        })?;
    }
    Ok(())
}

fn apply_edited_name(
    sheet: usize,
    views: &[DrawingBaseViewDefinition],
    updated: &mut DrawingBaseViewDefinition,
    next_name: Option<&str>,
) -> Result<(), DrawingError> {
    let Some(next_name) = next_name.filter(|n| !n.trim().is_empty()) else {
        return Ok(());
    };
    if let Some(detail) = updated.detail.as_mut() {
        detail.identifier = next_name.trim().into();
    } else if let Some(section) = updated.section.as_mut() {
        section.identifier = next_name.trim().into();
    } else if next_name != updated.name {
        ensure_unique_view_name(views, sheet, next_name)?;
        updated.name = next_name.into();
    }
    Ok(())
}

fn apply_scale_link(
    views: &[DrawingBaseViewDefinition],
    updated: &mut DrawingBaseViewDefinition,
    linked: bool,
) {
    let Some(parent_name) = updated.parent_view.as_deref() else {
        return;
    };
    updated.independent_scale = !linked;
    if let Some(detail) = updated.detail.as_mut() {
        detail.scale_from_base = linked;
    }
    if let Some(section) = updated.section.as_mut() {
        section.scale_from_base = linked;
    }
    if linked && let Some(parent) = views.iter().find(|v| v.name == parent_name) {
        updated.scale = parent.scale;
    }
}

fn cascade_base_view_edit(views: &mut [DrawingBaseViewDefinition], ctx: CascadeCtx<'_>) {
    for child in views
        .iter_mut()
        .filter(|c| c.parent_view.as_deref() == Some(ctx.old_name))
    {
        child.parent_view = Some(ctx.new_name.to_owned());
        if child.scale_from_base() {
            child.scale = ctx.new_scale;
        }
        if ctx.new_ori != ctx.old_ori {
            cascade_child_orientation(child, ctx.new_ori, ctx.base_center, ctx.standard);
        }
    }
}

fn cascade_child_orientation(
    child: &mut DrawingBaseViewDefinition,
    new_ori: oblikovati_api::types::BaseViewOrientation,
    base_center: [f64; 2],
    standard: oblikovati_api::types::DraftingStandard,
) {
    if child.detail.is_some() {
        child.orientation = new_ori;
    } else if child.kind == oblikovati_api::types::DRAWING_VIEW_PROJECTED
        && !child.independent_orientation
    {
        let dir = super::ProjectedDirection::from_offset(
            base_center,
            [child.center_x_mm, child.center_y_mm],
        );
        child.orientation = super::projected_orientation(new_ori, dir, standard);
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
