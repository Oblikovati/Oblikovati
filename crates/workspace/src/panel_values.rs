// SPDX-License-Identifier: GPL-2.0-only
//! Read typed values from the committed fields of a property panel.

use oblikovati_command_core::PanelValue;
use std::collections::BTreeMap;

pub(crate) fn text_value(values: &BTreeMap<String, PanelValue>, key: &str) -> Option<String> {
    match values.get(key) {
        Some(PanelValue::Text(s)) => Some(s.clone()),
        _ => None,
    }
}
