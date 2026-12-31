// SPDX-License-Identifier: GPL-2.0-only
//! What the user did in the panel, for the host (#4405).

use super::QuantityTool;
use crate::declarative::panel_presets::PresetAction;
use oblikovati_command_core::{PanelValue, SelectorKind};

/// Typed UI event emitted by [`super::PropertyPanelRenderer`] / [`super::GenericPropertyPanel`].
#[derive(Clone, Debug, PartialEq)]
pub enum PropertyPanelEvent {
    FieldChanged {
        field_id: String,
        value: PanelValue,
    },
    SelectorActivated {
        field_id: String,
        kind: SelectorKind,
    },
    Preset(PresetAction),
    /// The user wants a choice field as a list, or as a row of icons. The panel keeps it.
    SelectorStyle {
        field_id: String,
        is_list: bool,
    },
    /// Show the table with the parameters of the document for the quantity field `field_id`.
    OpenParameters {
        field_id: String,
    },
    /// Give the quantity field `field_id` its value, or its tolerance, with a tool.
    QuantityTool {
        field_id: String,
        tool: QuantityTool,
    },
    Apply,
    Ok,
    /// Edit the source sketch of the feature in place of the feature.
    EditSource(oblikovati_foundation::DocumentSketchId),
    /// Enter in a field of a panel that can be accepted. A sketch tool uses Enter for its sizes,
    /// thus the host decides if it is OK.
    Confirm,
    Cancel,
}

impl PropertyPanelEvent {
    pub(super) fn accepts(&self) -> bool {
        matches!(self, Self::Ok | Self::Apply | Self::Confirm)
    }

    pub(super) fn changed(field: &str, value: PanelValue) -> Self {
        Self::FieldChanged {
            field_id: field.to_owned(),
            value,
        }
    }
}
