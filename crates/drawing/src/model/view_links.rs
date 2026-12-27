// SPDX-License-Identifier: GPL-2.0-only
//! How a view depends on its base view and on the size of its model: its line, its direction, its
//! definition beside the base view, and the point of the model that stays in place (#4434).

use super::{
    DrawingBaseViewDefinition, DrawingDocument, DrawingError, DrawingViewLabelEdit,
    ProjectedDirection, break_view::view_index, projected_orientation,
};
use oblikovati_api::types::DRAWING_VIEW_PROJECTED;

const FIXED: &str = "fixed";

/// The links of a projected view to its base view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct BaseLinks {
    /// The view stays in line with the base view.
    pub align: bool,
    /// The view turns when the user turns the base view.
    pub orientation: bool,
    /// A view that is not in line has an arrow with its letter beside the base view.
    pub definition: bool,
}

impl DrawingBaseViewDefinition {
    pub(crate) fn base_links(&self) -> BaseLinks {
        BaseLinks {
            align: !self.alignment_broken,
            orientation: !self.independent_orientation,
            definition: !self.alignment_broken || self.alignment_callout.is_some(),
        }
    }

    /// The model keeps its place on the sheet when its size changes. If not, the middle of the
    /// model stays in the middle of the view.
    pub(crate) fn is_fixed(&self) -> bool {
        let justification = self.justification.as_deref();
        justification.is_some_and(|name| name.eq_ignore_ascii_case(FIXED))
    }

    /// The model point in the middle of the view, for a model that has its middle at `middle`.
    pub(crate) fn model_center(&self, middle: [f64; 3]) -> [f64; 3] {
        let fixed = self.fixed_center_cm.filter(|_| self.is_fixed());
        fixed.unwrap_or(middle)
    }
}

impl DrawingDocument {
    /// Change the links of a projected view to its base view.
    pub(crate) fn link_to_base(
        &mut self,
        sheet: usize,
        name: &str,
        links: BaseLinks,
    ) -> Result<(), DrawingError> {
        let now = self.projected_base_links(sheet, name)?;
        if links.orientation != now.orientation {
            self.link_orientation(sheet, name, links.orientation)?;
        }
        if links.align == now.align && links.definition == now.definition {
            return Ok(());
        }
        if links.align {
            self.return_to_line(sheet, name)
        } else {
            self.leave_line(sheet, name, links.definition)
        }
    }

    fn projected_base_links(
        &mut self,
        sheet: usize,
        name: &str,
    ) -> Result<BaseLinks, DrawingError> {
        let target = self.sheet_mut(sheet)?;
        let view = &target.views[view_index(target, name)?];
        if view.kind != DRAWING_VIEW_PROJECTED {
            return Err(DrawingError(format!(
                "view {name:?}: expected a projected view for the links to a base view"
            )));
        }
        Ok(view.base_links())
    }

    fn link_orientation(
        &mut self,
        sheet: usize,
        name: &str,
        is_linked: bool,
    ) -> Result<(), DrawingError> {
        let standard = self.recipe().standard;
        let target = self.sheet_mut(sheet)?;
        let index = view_index(target, name)?;
        target.views[index].independent_orientation = !is_linked;
        if !is_linked {
            return Ok(());
        }
        let view = &target.views[index];
        let base_name = view.parent_view.as_deref().unwrap_or("");
        let base = &target.views[view_index(target, base_name)?];
        target.views[index].orientation = linked_orientation(base, view, standard);
        Ok(())
    }

    fn return_to_line(&mut self, sheet: usize, name: &str) -> Result<(), DrawingError> {
        self.set_projected_view_alignment(sheet, name, false, "", None)?;
        let target = self.sheet_mut(sheet)?;
        let view = &target.views[view_index(target, name)?];
        let center = [view.center_x_mm, view.center_y_mm];
        self.place_view(sheet, name, center)
    }

    fn leave_line(
        &mut self,
        sheet: usize,
        name: &str,
        has_definition: bool,
    ) -> Result<(), DrawingError> {
        let target = self.sheet_mut(sheet)?;
        let show_label = Some(target.views[view_index(target, name)?].show_label());
        self.set_projected_view_alignment(sheet, name, true, "", None)?;
        if has_definition {
            return Ok(());
        }
        // Without an arrow beside the base view, a letter in the caption has no meaning.
        let target = self.sheet_mut(sheet)?;
        let index = view_index(target, name)?;
        clear_alignment_callout(&mut target.views[index], show_label)
    }

    /// Keep the model at its place on the sheet, or keep its middle in the middle of the view.
    pub(crate) fn fix_view(
        &mut self,
        sheet: usize,
        name: &str,
        is_fixed: bool,
    ) -> Result<(), DrawingError> {
        let target = self.sheet_mut(sheet)?;
        let index = view_index(target, name)?;
        let view = &mut target.views[index];
        if view.is_fixed() != is_fixed {
            view.justification = is_fixed.then(|| FIXED.to_owned());
            view.fixed_center_cm = None;
        }
        Ok(())
    }

    /// The fixed views of the active sheet that do not know their model point yet.
    pub(crate) fn views_to_hold(&mut self) -> impl Iterator<Item = usize> + use<> {
        let views = self.sheets()[self.active_sheet()].views.iter().enumerate();
        let open = views.filter(|(_, view)| view.is_fixed() && view.fixed_center_cm.is_none());
        let open: Vec<_> = open.map(|(index, _)| index).collect();
        open.into_iter()
    }

    pub(crate) fn hold_view(
        &mut self,
        index: usize,
        center_cm: [f64; 3],
    ) -> Result<(), DrawingError> {
        let sheet = self.active_sheet();
        self.sheet_mut(sheet)?.views[index].fixed_center_cm = Some(center_cm);
        Ok(())
    }
}

fn clear_alignment_callout(
    view: &mut DrawingBaseViewDefinition,
    show_label: Option<bool>,
) -> Result<(), DrawingError> {
    view.alignment_callout = None;
    view.set_label(DrawingViewLabelEdit {
        show_label,
        ..Default::default()
    })
}

fn linked_orientation(
    base: &DrawingBaseViewDefinition,
    view: &DrawingBaseViewDefinition,
    standard: oblikovati_api::types::DraftingStandard,
) -> oblikovati_api::types::BaseViewOrientation {
    let middle = |v: &DrawingBaseViewDefinition| [v.center_x_mm, v.center_y_mm];
    let direction = view
        .projected_direction
        .as_deref()
        .and_then(ProjectedDirection::parse)
        .unwrap_or_else(|| ProjectedDirection::from_offset(middle(base), middle(view)));
    projected_orientation(base.orientation, direction, standard)
}

#[cfg(test)]
#[path = "view_links_tests.rs"]
mod tests;
