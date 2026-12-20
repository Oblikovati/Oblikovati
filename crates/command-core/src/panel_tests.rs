// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `panel` helpers in `oblikovati-command-core`.

use crate::{PanelValue, collect_selected_tags};
use std::collections::BTreeMap;

#[test]
fn collect_selected_tags_flattens_selections_in_key_order_and_skips_other_variants() {
    let mut values = BTreeMap::new();
    values.insert(
        "b_faces".into(),
        PanelValue::Selection(vec!["face:2".into()]),
    );
    values.insert(
        "a_edges".into(),
        PanelValue::Selection(vec!["edge:0".into(), "edge:1".into()]),
    );
    values.insert("grounded".into(), PanelValue::Toggle(true));
    values.insert("path".into(), PanelValue::Text("part.opd".into()));
    assert_eq!(
        collect_selected_tags(&values),
        vec!["edge:0", "edge:1", "face:2"]
    );
}
