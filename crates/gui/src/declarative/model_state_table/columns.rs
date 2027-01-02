// SPDX-License-Identifier: GPL-2.0-only
//! What a column of the model-state table shows (#4429).

use oblikovati_api::types::{
    MODEL_STATE_TABLE_PARAMETER_COLUMN, MODEL_STATE_TABLE_PROPERTY_COLUMN,
    MODEL_STATE_TABLE_SUPPRESSION_COLUMN, ModelStatePropertyKey,
};
use oblikovati_api::wire::{
    ModelStateTableColumnRef, ModelStateTableParameter, ModelStateTableProperty,
    ModelStateTableSuppression, ModelStateTableView,
};

/// The identity of a column.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum ColumnKey {
    Property { set: String, name: String },
    Suppression(u64),
    Parameter(u64),
}

impl ColumnKey {
    pub(super) fn property(key: &ModelStatePropertyKey) -> Self {
        Self::Property {
            set: key.set.clone(),
            name: key.name.clone(),
        }
    }

    /// A column with a kind that this version does not know has no key.
    pub(super) fn from_wire(column: &ModelStateTableColumnRef) -> Option<Self> {
        match column.kind {
            MODEL_STATE_TABLE_PROPERTY_COLUMN => column.property.as_deref().map(Self::property),
            MODEL_STATE_TABLE_SUPPRESSION_COLUMN => Some(Self::Suppression(column.feature_id)),
            MODEL_STATE_TABLE_PARAMETER_COLUMN => Some(Self::Parameter(column.parameter_id)),
            _ => None,
        }
    }

    pub(super) fn to_wire(&self) -> ModelStateTableColumnRef {
        let mut column = ModelStateTableColumnRef::default();
        match self {
            Self::Property { set, name } => {
                column.kind = MODEL_STATE_TABLE_PROPERTY_COLUMN;
                column.property = Some(Box::new(property_key(set, name)));
            }
            Self::Suppression(id) => {
                column.kind = MODEL_STATE_TABLE_SUPPRESSION_COLUMN;
                column.feature_id = *id;
            }
            Self::Parameter(id) => {
                column.kind = MODEL_STATE_TABLE_PARAMETER_COLUMN;
                column.parameter_id = *id;
            }
        }
        column
    }

    pub(super) fn is_property(&self, key: &ModelStatePropertyKey) -> bool {
        matches!(self, Self::Property { set, name } if *set == key.set && *name == key.name)
    }

    /// The name in the head of the column.
    pub(super) fn title(&self, table: &ModelStateTableView) -> String {
        let found = match self {
            Self::Property { name, .. } => Some(name),
            Self::Suppression(id) => {
                let mut features = table.available_features.iter().flatten();
                features.find(|it| it.id == *id).map(|it| &it.name)
            }
            Self::Parameter(id) => {
                let mut parameters = table.available_parameters.iter().flatten();
                parameters.find(|it| it.id == *id).map(|it| &it.name)
            }
        };
        found.cloned().unwrap_or_else(|| "(deleted)".to_owned())
    }

    /// A column needs its values in the table before a row can have its own value.
    pub(super) fn ensure_cells(&self, table: &mut ModelStateTableView) {
        match self {
            Self::Property { set, name } => self.ensure_property(table, set, name),
            Self::Suppression(id) => ensure_suppression(table, *id),
            Self::Parameter(id) => ensure_parameter(table, *id),
        }
    }

    fn ensure_property(&self, table: &mut ModelStateTableView, set: &str, name: &str) {
        let properties = table.properties.get_or_insert_default();
        if properties.iter().any(|it| self.is_property(&it.property)) {
            return;
        }
        let mut choices = table.available_properties.iter().flatten();
        let choice = choices.find(|it| self.is_property(&it.property));
        properties.push(ModelStateTableProperty {
            property: property_key(set, name),
            base: choice.and_then(|it| it.base.clone()),
            cells: Some(Vec::new()),
        });
    }
}

fn property_key(set: &str, name: &str) -> ModelStatePropertyKey {
    ModelStatePropertyKey {
        set: set.to_owned(),
        name: name.to_owned(),
    }
}

fn ensure_suppression(table: &mut ModelStateTableView, id: u64) {
    let features = table.suppressions.get_or_insert_default();
    if features.iter().any(|it| it.feature_id == id) {
        return;
    }
    let mut choices = table.available_features.iter().flatten();
    let choice = choices.find(|it| it.id == id);
    features.push(ModelStateTableSuppression {
        feature_id: id,
        base: choice.is_some_and(|it| it.base_suppressed),
        cells: Some(Vec::new()),
    });
}

fn ensure_parameter(table: &mut ModelStateTableView, id: u64) {
    let parameters = table.parameters.get_or_insert_default();
    if parameters.iter().any(|it| it.parameter_id == id) {
        return;
    }
    let mut choices = table.available_parameters.iter().flatten();
    let choice = choices.find(|it| it.id == id);
    parameters.push(ModelStateTableParameter {
        parameter_id: id,
        base: choice.map_or(String::new(), |it| it.base_expression.clone()),
        cells: Some(Vec::new()),
    });
}
