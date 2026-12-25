// SPDX-License-Identifier: GPL-2.0-only
//! The fields of a view for its links to the base view and for its justification (#4434).

use super::{PanelInput, Values, view_values::choice};
use crate::{
    model::{BaseLinks, DrawingBaseViewDefinition, DrawingDocument},
    models::DrawingModels,
    slices::{
        DrawingCommandSlice,
        wire::{find_view, wire_err},
    },
};
use oblikovati_api::types::DRAWING_VIEW_PROJECTED;
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DomainError;
use oblikovati_part::EvaluatedPart;

const JUSTIFICATION: &str = "justification";

pub(super) fn values_of(view: &DrawingBaseViewDefinition) -> Values {
    let links = view.base_links();
    let justification = if view.is_fixed() { "Fixed" } else { "Centered" };
    let values = [
        ("align_base", PanelValue::Toggle(links.align)),
        ("orientation_base", PanelValue::Toggle(links.orientation)),
        ("definition_base", PanelValue::Toggle(links.definition)),
        (JUSTIFICATION, choice(justification)),
    ];
    let named = values.map(|(id, value)| (id.to_owned(), value));
    named.into_iter().collect()
}

pub(super) fn commit(
    doc: &mut DrawingDocument,
    sheet: usize,
    name: &str,
    input: &PanelInput,
) -> Result<(), DomainError> {
    let refusal = |cause| wire_err("view", cause);
    let kind = find_view(doc, sheet, name)?.kind;
    if kind == DRAWING_VIEW_PROJECTED {
        let links = BaseLinks {
            align: input.is_checked("align_base")?,
            orientation: input.is_checked("orientation_base")?,
            definition: input.is_checked("definition_base")?,
        };
        doc.link_to_base(sheet, name, links).map_err(refusal)?;
    }
    let is_fixed = input.shown(JUSTIFICATION)? == "Fixed";
    doc.fix_view(sheet, name, is_fixed).map_err(refusal)
}

impl DrawingCommandSlice {
    /// Let each fixed view of the active sheet remember the model point in its middle. Thus the
    /// model keeps its place on the sheet when its size changes.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument, DrawingModels};
    /// let (mut drawing, models) = (DrawingDocument::new(), DrawingModels::default());
    /// assert!(DrawingCommandSlice::hold_fixed_views(&mut drawing, &models).is_ok());
    /// ```
    pub fn hold_fixed_views(
        doc: &mut DrawingDocument,
        models: &DrawingModels<'_>,
    ) -> Result<(), DomainError> {
        for index in doc.views_to_hold() {
            let views = &doc.sheets()[doc.active_sheet()].views;
            let view = &views[index];
            let missing = || {
                let expected = format!("an open model for the fixed view {:?}", view.name);
                wire_err(JUSTIFICATION, format!("{expected}, got none"))
            };
            let parts = models.of_view(views, view).ok_or_else(missing)?.parts()?;
            let placed: Vec<_> = parts.iter().map(|one| (one.part, one.place)).collect();
            let center = EvaluatedPart::transformed_bounds_center(&placed)?;
            let held = doc.hold_view(index, center);
            held.map_err(|cause| wire_err(JUSTIFICATION, cause))?;
        }
        Ok(())
    }
}
