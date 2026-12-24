// SPDX-License-Identifier: GPL-2.0-only
//! The bill of materials between the assembly, its window, and the exported files (#4433).

mod customization;
#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The three tabs of the bill of materials.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum BillView {
    #[default]
    ModelData,
    Structured,
    PartsOnly,
}

impl BillView {
    pub const ALL: [Self; 3] = [Self::ModelData, Self::Structured, Self::PartsOnly];

    /// The text of the tab; example: `BillView::PartsOnly.label()` is `"Parts Only"`.
    pub fn label(self) -> &'static str {
        match self {
            Self::ModelData => "Model Data",
            Self::Structured => "Structured",
            Self::PartsOnly => "Parts Only",
        }
    }

    /// The columns that the view has before a person adds one; only a numbered view has items.
    ///
    /// ```
    /// use oblikovati_command_core::BillView;
    /// assert_eq!(BillView::Structured.columns()[0], "Item");
    /// assert_eq!(BillView::ModelData.columns()[0], "Part Number");
    /// ```
    pub fn columns(self) -> &'static [&'static str] {
        const COLUMNS: [&str; 9] = [
            "Item",
            "Part Number",
            "Thumbnail",
            "BOM Structure",
            "Unit QTY",
            "QTY",
            "Stock Number",
            "Description",
            "REV",
        ];
        match self {
            Self::ModelData => &COLUMNS[1..],
            Self::Structured | Self::PartsOnly => &COLUMNS,
        }
    }
}

/// How one view shows and numbers its rows. The assembly saves it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct BillViewSettings {
    pub enabled: bool,
    /// Structured: also the components of the subassemblies.
    pub all_levels: bool,
    /// Between the numbers of two levels.
    pub delimiter: String,
    /// Parts Only: letters in place of numbers.
    pub alphabetic: bool,
    pub lower_case: bool,
    pub min_digits: usize,
    /// The columns in the order of their priority, and true for a descending order.
    pub sort: Vec<(String, bool)>,
}

impl Default for BillViewSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            all_levels: false,
            delimiter: ".".into(),
            alphabetic: false,
            lower_case: false,
            min_digits: 1,
            sort: Vec::new(),
        }
    }
}

/// One placed component with what its document tells of it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BillComponent {
    /// The same for each component of one document.
    pub key: String,
    pub is_virtual: bool,
    pub is_assembly: bool,
    /// Normal, Phantom, Reference, Purchased, or Inseparable.
    pub structure: String,
    /// The text of each column that the document fills, and of its own properties.
    pub texts: BTreeMap<String, String>,
    pub children: Vec<BillComponent>,
}

/// One line of the table.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BillRow {
    /// The keys of the subassemblies above the component and its own key.
    pub key: String,
    /// The number of subassemblies above the component.
    pub level: usize,
    pub is_virtual: bool,
    pub is_assembly: bool,
    /// One text for each column of the table.
    pub cells: Vec<String>,
}

/// One view of the bill of materials, ready to show or to export.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BillTable {
    pub view: BillView,
    /// The settings of each view, in the order of [`BillView::ALL`].
    pub settings: [BillViewSettings; 3],
    /// The columns of the view, also the hidden ones.
    pub columns: Vec<String>,
    pub hidden: Vec<String>,
    /// The added property columns: the name and the type of data.
    pub custom: Vec<(String, String)>,
    /// Empty when the view is disabled.
    pub rows: Vec<BillRow>,
}

impl BillTable {
    /// Example: `table.settings_of(BillView::Structured).all_levels`.
    pub fn settings_of(&self, view: BillView) -> &BillViewSettings {
        &self.settings[view as usize]
    }

    /// The changes that give another assembly the customization of this one, as an XML text.
    ///
    /// ```
    /// use oblikovati_command_core::{BillChange, BillTable};
    /// let text = BillTable::default().customization().unwrap();
    /// assert_eq!(BillChange::from_customization(&text).unwrap().len(), 4);
    /// ```
    pub fn customization(&self) -> Result<String, String> {
        customization::write(self)
    }
}

/// One change that a person makes in the window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BillChange {
    Settings(BillView, Box<BillViewSettings>),
    /// Give new item numbers to the rows with these keys, or to all rows.
    Renumber {
        view: BillView,
        rows: Option<Vec<String>>,
        start: String,
        increment: String,
    },
    Columns {
        custom: Vec<(String, String)>,
        hidden: Vec<String>,
    },
}

impl BillChange {
    /// Read the text of [`BillTable::customization`]; a text of another kind is refused.
    ///
    /// ```
    /// use oblikovati_command_core::BillChange;
    /// assert!(BillChange::from_customization("<Parameters/>").is_err());
    /// ```
    pub fn from_customization(text: &str) -> Result<Vec<Self>, String> {
        customization::read(text)
    }
}
