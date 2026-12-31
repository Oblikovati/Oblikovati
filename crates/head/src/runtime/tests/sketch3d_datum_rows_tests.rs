// SPDX-License-Identifier: GPL-2.0-only
use super::datum_prefix_for_panel;
use oblikovati_gui::Sketch3DPanelKind as Kind;

#[test]
fn a_panel_takes_only_the_work_features_that_it_can_use() {
    let prefix = |kind| {
        ["Work Plane", "Work Axis", "Work Point"].map(|row| datum_prefix_for_panel(kind, row))
    };
    assert_eq!(prefix(Kind::Mirror), [Some("plane"), None, None]);
    assert_eq!(prefix(Kind::Transform), [Some("plane"), Some("axis"), None]);
    assert_eq!(prefix(Kind::Line), [None; 3]);
}
