// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for Wave 3 declarative 3D Sketch `PropertyPanelSpec` definitions (#4303).

use crate::declarative::{GenericPropertyPanel, Sketch3dPanelKind};
use oblikovati_command_core::ToolLaunchMode;
use oblikovati_foundation::FeatureId;
use std::collections::BTreeSet;

#[test]
fn sketch3d_panels_cover_all_15_tools_with_unique_ids_and_modes() {
    assert_eq!(Sketch3dPanelKind::ALL.len(), 15);
    let mut ids = BTreeSet::new();
    for &kind in Sketch3dPanelKind::ALL {
        let create_spec = kind.panel_spec(ToolLaunchMode::Create);
        assert!(
            ids.insert(create_spec.command_id.clone()),
            "duplicate command_id {:?}",
            create_spec.command_id
        );
        assert!(!create_spec.title.is_empty());
        assert!(!kind.prompt().is_empty());
        assert!(!create_spec.sections.is_empty());

        let edit_spec = kind.panel_spec(ToolLaunchMode::Edit {
            target_id: FeatureId::new(1).expect("id"),
        });
        assert!(edit_spec.title.starts_with("Edit "));
        let mut panel = GenericPropertyPanel::default();
        panel.open(edit_spec);
        assert!(panel.is_open());
    }
}
