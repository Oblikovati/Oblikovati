// SPDX-License-Identifier: GPL-2.0-only
//! The table while the user edits it, and the items of the part that can be columns.

use crate::{
    document::PartDocument,
    ipart_factory::{IPART_COMPUTE, IpartColumnKind, IpartFactory, IpartMember, suppression_text},
};
use oblikovati_api::types::{MODEL_PARAM, ModelStatePropertyKey, USER_PARAM};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::{
    DESIGN_TRACKING, DOCUMENT_SUMMARY, Document, SUMMARY_INFORMATION, USER_DEFINED,
};
use oblikovati_parameters::ParameterSheet;
use std::collections::BTreeMap;

pub(crate) const PARAMETERS: &str = "Parameters";
pub(crate) const PROPERTIES: &str = "Properties";
pub(crate) const SUPPRESSION: &str = "Suppression";
pub(crate) const OTHER: &str = "Other";
pub(crate) const TABS: [&str; 4] = [PARAMETERS, PROPERTIES, SUPPRESSION, OTHER];

/// The usual properties of a product; the part number has its own column.
const PROPERTY_NAMES: &[(&str, &str)] = &[
    (SUMMARY_INFORMATION, "Title"),
    (SUMMARY_INFORMATION, "Subject"),
    (SUMMARY_INFORMATION, "Author"),
    (SUMMARY_INFORMATION, "Comments"),
    (DOCUMENT_SUMMARY, "Category"),
    (DOCUMENT_SUMMARY, "Manager"),
    (DOCUMENT_SUMMARY, "Company"),
    (DESIGN_TRACKING, "Description"),
    (DESIGN_TRACKING, "Revision Number"),
    (DESIGN_TRACKING, "Project"),
    (DESIGN_TRACKING, "Designer"),
];

/// An item of the part that can be a column.
pub(super) struct Source {
    pub(super) tab: &'static str,
    pub(super) label: String,
    header: String,
    pub(super) kind: IpartColumnKind,
    value: String,
}

pub(super) struct IpartDraft {
    pub(super) table: IpartFactory,
    pub(super) parameters: ParameterSheet,
    sources: Vec<Source>,
}

impl IpartDraft {
    pub(super) fn of(part: &PartDocument) -> Self {
        let table = part.current_table();
        let mut sources = parameter_sources(part);
        sources.extend(property_sources(part));
        sources.extend(suppression_sources(part));
        Self {
            table: table.unwrap_or_else(|| {
                IpartFactory::new_for_document(part.base().metadata().display_name.as_str())
            }),
            parameters: part.parameters().clone(),
            sources,
        }
    }

    /// The items of a tab: the name for the user and the identity of the column.
    pub(super) fn items(&self, tab: &str) -> Vec<(String, String)> {
        if tab == OTHER {
            let columns = self.table.columns.iter();
            let others = columns.filter(|it| matches!(it.kind, IpartColumnKind::Other { .. }));
            return others
                .map(|it| (it.header.clone(), it.id.clone()))
                .collect();
        }
        let sources = self.sources.iter().filter(|source| source.tab == tab);
        let items = sources.map(|source| (source.label.clone(), source.kind.column_id()));
        items.collect()
    }

    pub(super) fn has_column(&self, id: &str) -> bool {
        self.table.columns.iter().any(|column| column.id == id)
    }

    pub(super) fn add(&mut self, id: &str) -> Result<(), String> {
        let mut sources = self.sources.iter();
        let source = sources.find(|source| source.kind.column_id() == id);
        let source =
            source.ok_or_else(|| format!("column {id:?}: expected an item of the part"))?;
        let added = self
            .table
            .add_column(source.kind.clone(), &source.header, &source.value);
        added.then_some(()).ok_or_else(|| {
            format!(
                "{}: expected an item that is not in the table",
                source.label
            )
        })
    }

    pub(super) fn edit_row(&mut self, row: &str, action: &str) -> Result<(), String> {
        let member = self.member(row)?.id;
        match action {
            "Insert Row" => {
                self.table.insert_row(Some(member));
                Ok(())
            }
            "Delete Row" if self.table.delete_row(member) => Ok(()),
            "Delete Row" => Err("Delete Row: expected a table with more than one member".into()),
            other => Err(format!("{other:?}: expected Insert Row or Delete Row")),
        }
    }

    /// Change `<member>/name`, `<member>/number`, or `<member>/<position of the column>`.
    pub(super) fn edit_cell(&mut self, cell: &str, value: PanelValue) -> Result<(), String> {
        let (PanelValue::Text(text) | PanelValue::Choice(text)) = value else {
            return Err(format!("cell {cell}: expected a text, got {value:?}"));
        };
        let wrong = || format!("cell {cell:?}: expected a member and a column of the table");
        let (row, column) = cell.split_once('/').ok_or_else(wrong)?;
        let id = self.column_id(column);
        let member = self.member(row)?;
        match (column, id) {
            ("name", _) => member.member_name = text,
            ("number", _) => member.part_number = text,
            (_, Some(id)) => {
                member.values.insert(id, text);
            }
            _ => return Err(wrong()),
        }
        Ok(())
    }

    fn column_id(&self, column: &str) -> Option<String> {
        let at = column.parse::<usize>().ok()?;
        Some(self.table.columns.get(at)?.id.clone())
    }

    fn member(&mut self, row: &str) -> Result<&mut IpartMember, String> {
        let id = row.parse::<u64>().ok();
        let mut members = self.table.members.iter_mut();
        let found = members.find(|member| Some(member.id) == id);
        found.ok_or_else(|| format!("row {row:?}: expected a member of the table"))
    }
}

fn parameter_sources(part: &PartDocument) -> Vec<Source> {
    let sheet = part.parameters();
    let owners = part.parameter_features();
    let names = part.features().features().iter();
    let names: BTreeMap<_, _> = names.map(|own| (own.id().0, own.name())).collect();
    let owner = |id: &u64| owners.get(id).and_then(|own| names.get(own).copied());
    sheet
        .ids()
        .iter()
        .filter_map(|id| Some((*id, sheet.get(*id)?)))
        .filter(|(_, it)| it.kind == MODEL_PARAM || it.kind == USER_PARAM)
        .map(|(id, state)| parameter_source_entry(owner(&id), id, state))
        .collect()
}

fn parameter_source_entry(
    owner: Option<&str>,
    id: u64,
    state: &oblikovati_parameters::ParameterState<u64>,
) -> Source {
    let label = parameter_owner_label(owner, state);
    Source {
        tab: PARAMETERS,
        label,
        header: state.name.clone(),
        kind: IpartColumnKind::Parameter { parameter_id: id },
        value: state.source.clone(),
    }
}

fn parameter_owner_label(
    owner: Option<&str>,
    state: &oblikovati_parameters::ParameterState<u64>,
) -> String {
    let owner = owner.filter(|_| state.kind == MODEL_PARAM);
    owner.map_or_else(
        || state.name.clone(),
        |feature| format!("{feature} {}", state.name),
    )
}

/// The properties that a table can have: the part number, the usual ones, and those of the user.
pub(crate) fn property_keys(part: &PartDocument) -> Vec<ModelStatePropertyKey> {
    let number = std::iter::once((DESIGN_TRACKING, "Part Number"));
    let key = |(set, name): (&str, &str)| ModelStatePropertyKey {
        set: set.to_owned(),
        name: name.to_owned(),
    };
    number.chain(property_names(part)).map(key).collect()
}

fn property_names(part: &PartDocument) -> impl Iterator<Item = (&str, &str)> {
    let own = part.base().metadata().properties.set(USER_DEFINED);
    let own = own.into_iter().flat_map(|set| set.properties());
    let own = own.map(|property| (USER_DEFINED, property.name.as_str()));
    PROPERTY_NAMES.iter().copied().chain(own)
}

fn property_sources(part: &PartDocument) -> Vec<Source> {
    let source = |(set, name): (&str, &str)| Source {
        tab: PROPERTIES,
        label: name.to_owned(),
        header: name.to_owned(),
        kind: IpartColumnKind::Property {
            set: set.to_owned(),
            name: name.to_owned(),
        },
        value: part.property_text(set, name).unwrap_or_default(),
    };
    property_names(part).map(source).collect()
}

fn suppression_sources(part: &PartDocument) -> Vec<Source> {
    let features = part.features().features().iter();
    let source = |feature: &crate::AuthoredFeature<_>| Source {
        tab: SUPPRESSION,
        label: feature.name().to_owned(),
        header: feature.name().to_owned(),
        kind: IpartColumnKind::Suppression {
            feature_id: feature.id().0,
        },
        value: part
            .feature_suppressed(feature.id())
            .map_or(IPART_COMPUTE, suppression_text)
            .to_owned(),
    };
    features.map(source).collect()
}
