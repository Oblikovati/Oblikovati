// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests verifying all Wave 2 declarative Assembly panels (#4302).

use crate::declarative::{AssemblyPanelKind, GenericPropertyPanel};
use oblikovati_command_core::ToolLaunchMode;
use std::collections::BTreeSet;

#[test]
fn all_assembly_panel_kinds_round_trip_and_render_in_generic_panel() {
    assert_eq!(AssemblyPanelKind::ALL.len(), 15);
    let mut seen_ids = BTreeSet::new();
    for &kind in AssemblyPanelKind::ALL {
        let id = kind.command_id();
        assert!(seen_ids.insert(id), "duplicate command_id {id}");
        assert_eq!(AssemblyPanelKind::from_command_id(id), Some(kind));
        assert!(!kind.title().is_empty());
        assert!(!kind.prompt().is_empty());

        let create = kind.panel_spec(ToolLaunchMode::Create);
        assert_eq!(create.command_id, id);
        assert!(!create.sections.is_empty());

        let mut panel = GenericPropertyPanel::default();
        panel.open(create);
        assert!(panel.is_open());

        let edit = kind.panel_spec(ToolLaunchMode::Edit {
            target_id: oblikovati_foundation::FeatureId::new(1).expect("id"),
        });
        assert!(edit.title.starts_with("Edit "));
    }
    assert_eq!(AssemblyPanelKind::from_command_id("Assembly.Unknown"), None);
}
