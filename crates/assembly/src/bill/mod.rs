// SPDX-License-Identifier: GPL-2.0-only
//! The bill of materials of an assembly: its views, its item numbers, and what the document saves
//! of them (#4433).

mod lines;
mod numbers;
mod table;
#[cfg(test)]
mod tests;

pub(crate) use lines::{Line, parts_only, structured};

use crate::{
    assembly::AssemblyOccurrenceRecipe, assembly_in_place::effective_bom_structure,
    document::AssemblyDocument,
};
use oblikovati_command_core::{BillChange, BillComponent, BillTable, BillView, BillViewSettings};
use oblikovati_foundation::DomainError;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The number of each row that has one, by the key of the row.
type Numbers = BTreeMap<String, String>;

/// What the document keeps of its bill of materials.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct BillState {
    views: [BillViewSettings; 3],
    structured_numbers: Numbers,
    parts_only_numbers: Numbers,
    custom_columns: Vec<(String, String)>,
    hidden_columns: Vec<String>,
}

impl BillState {
    /// The file of an assembly without a changed bill of materials does not tell of it.
    pub(crate) fn is_new(&self) -> bool {
        *self == Self::default()
    }

    fn numbers(&self, view: BillView) -> &Numbers {
        match view {
            BillView::PartsOnly => &self.parts_only_numbers,
            BillView::ModelData | BillView::Structured => &self.structured_numbers,
        }
    }

    fn numbers_mut(&mut self, view: BillView) -> &mut Numbers {
        match view {
            BillView::PartsOnly => &mut self.parts_only_numbers,
            BillView::ModelData | BillView::Structured => &mut self.structured_numbers,
        }
    }
}

/// What the workspace knows of the document of a component: its texts by column, and its own
/// components when it is an assembly.
type DocumentFacts = (BTreeMap<String, String>, Option<Vec<BillComponent>>);

impl AssemblyDocument {
    /// The components for the bill of materials. A suppressed or excluded one is not in it.
    /// `facts` reads the document of a component; it is not called for a virtual one.
    ///
    /// # Example
    /// ```
    /// let id = oblikovati_foundation::DocumentId::new(1).unwrap();
    /// let doc = oblikovati_assembly::AssemblyDocument::new(id, "A");
    /// assert!(doc.bill_components(|_| Default::default()).is_empty());
    /// ```
    pub fn bill_components(
        &self,
        mut facts: impl FnMut(&AssemblyOccurrenceRecipe) -> DocumentFacts,
    ) -> Vec<BillComponent> {
        let placed = self.occurrences().iter();
        let counted = placed.filter(|row| !row.suppressed && !row.excluded);
        counted.map(|row| bill_component(row, &mut facts)).collect()
    }

    /// One view of the bill of materials with the item numbers that the document has.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::BillView;
    /// let id = oblikovati_foundation::DocumentId::new(1).unwrap();
    /// let doc = oblikovati_assembly::AssemblyDocument::new(id, "A");
    /// assert!(doc.bill_table(&[], BillView::ModelData).rows.is_empty());
    /// ```
    pub fn bill_table(&self, components: &[BillComponent], view: BillView) -> BillTable {
        table::table(&self.wire_state().bill, components, view)
    }

    /// Change the views, the item numbers, or the columns of the bill of materials.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::BillChange;
    /// let id = oblikovati_foundation::DocumentId::new(1).unwrap();
    /// let mut doc = oblikovati_assembly::AssemblyDocument::new(id, "A");
    /// let hide = BillChange::Columns { custom: vec![], hidden: vec!["REV".into()] };
    /// doc.change_bill(&[], &hide).unwrap();
    /// ```
    pub fn change_bill(
        &mut self,
        components: &[BillComponent],
        change: &BillChange,
    ) -> Result<(), DomainError> {
        let mut state = self.wire_state().bill.clone();
        match change {
            BillChange::Settings(view, settings) => {
                numbers::change_settings(&mut state, components, *view, settings)?;
            }
            BillChange::Renumber {
                view,
                rows,
                start,
                increment,
            } => {
                let settings = state.views[*view as usize].clone();
                let wanted = numbers::Renumbering::new(&settings, start, increment)?;
                numbers::renumber(&mut state, components, (*view, rows.as_deref()), &wanted)?;
            }
            BillChange::Columns { custom, hidden } => {
                table::check_columns(custom)?;
                state.custom_columns.clone_from(custom);
                state.hidden_columns.clone_from(hidden);
            }
        }
        self.mutate_wire_state(|saved| saved.bill = state);
        Ok(())
    }
}

fn bill_component(
    row: &AssemblyOccurrenceRecipe,
    facts: &mut impl FnMut(&AssemblyOccurrenceRecipe) -> DocumentFacts,
) -> BillComponent {
    let (mut texts, children) = match row.virtual_ {
        true => (virtual_texts(row), None),
        false => facts(row),
    };
    let number = texts.entry("Part Number".into()).or_default();
    if number.is_empty() {
        base_part_number(&row.name).clone_into(number);
    }
    let key = match row.virtual_ {
        true => format!("virtual {number}"),
        false => row.component.clone(),
    };
    let structure = match row.reference {
        true => "Reference".to_owned(),
        false => effective_bom_structure(row),
    };
    BillComponent {
        key,
        is_virtual: row.virtual_,
        is_assembly: children.is_some(),
        structure: capitalized(&structure),
        texts,
        children: children.unwrap_or_default(),
    }
}

fn virtual_texts(row: &AssemblyOccurrenceRecipe) -> BTreeMap<String, String> {
    [
        ("Part Number", &row.virtual_part_number),
        ("Description", &row.virtual_description),
    ]
    .map(|(column, text)| (column.to_owned(), text.clone()))
    .into()
}

/// The name without the number of the placement: "Bolt" for "Bolt:2".
fn base_part_number(name: &str) -> &str {
    match name.rsplit_once(':') {
        Some((stem, number)) if number.chars().all(|digit| digit.is_ascii_digit()) => stem,
        _ => name,
    }
}

/// The wire saves the structures in small letters, and the window shows them as names.
fn capitalized(structure: &str) -> String {
    let lower = structure.to_ascii_lowercase();
    let mut letters = lower.chars();
    let first = letters.next().map(|letter| letter.to_ascii_uppercase());
    first.into_iter().chain(letters).collect()
}
