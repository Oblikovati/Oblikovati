// SPDX-License-Identifier: GPL-2.0-only
//! The items of a coordinate system in the selections of a panel (#4432).
use crate::{document::PartDocument, features::spec::InitialPanelValues};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DomainError;

/// The values with a work feature of `doc` for each item of a coordinate system. Do this before
/// a copy of the part, because the feature of the panel keeps the identity of the work feature.
/// Example: `let values = own_items(doc, values)?;`.
pub(in crate::features) fn own_items(
    doc: &mut PartDocument,
    values: &InitialPanelValues,
) -> Result<InitialPanelValues, DomainError> {
    let mut owned = values.clone();
    let selections = owned.values_mut().filter_map(|value| match value {
        PanelValue::Selection(items) => Some(items),
        _ => None,
    });
    for item in selections.flatten() {
        *item = doc.own_datum(item)?;
    }
    Ok(owned)
}
