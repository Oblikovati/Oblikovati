// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for declarative application shell & chrome panels (`shell_panels.rs`).

use super::*;
use std::collections::BTreeSet;

#[test]
fn shell_panel_kinds_round_trip_command_ids_and_have_unique_metadata() {
    assert_eq!(ShellPanelKind::ALL.len(), 11);
    let mut ids = BTreeSet::new();
    let mut titles = BTreeSet::new();
    for &kind in ShellPanelKind::ALL {
        assert!(ids.insert(kind.command_id()), "duplicate id for {kind:?}");
        assert!(titles.insert(kind.title()), "duplicate title for {kind:?}");
        assert_eq!(
            ShellPanelKind::from_command_id(kind.command_id()),
            Some(kind)
        );
        assert!(!kind.title().is_empty());
        assert!(!kind.status_prompt().is_empty());
    }
    assert_eq!(ShellPanelKind::from_command_id("Shell.Unknown"), None);
}

#[test]
fn shell_panel_interaction_tracks_open_tab_filter_dirty_apply_and_cancel() {
    let mut hook = ShellPanelInteraction::default();
    assert_eq!(hook.active_panel(), None);
    assert_eq!(hook.active_prompt(), None);
    assert_eq!(hook.select_tab("Display"), None);
    assert_eq!(hook.apply(), None);

    assert_eq!(
        hook.open(ShellPanelKind::ApplicationOptions),
        ShellPanelAction::Opened(ShellPanelKind::ApplicationOptions)
    );
    assert_eq!(
        hook.active_panel(),
        Some(ShellPanelKind::ApplicationOptions)
    );
    assert_eq!(
        hook.active_prompt(),
        Some(ShellPanelKind::ApplicationOptions.status_prompt())
    );

    assert_eq!(
        hook.select_tab("Sketch"),
        Some(ShellPanelAction::TabSelected {
            kind: ShellPanelKind::ApplicationOptions,
            tab: "Sketch".into(),
        })
    );
    assert_eq!(hook.active_tab(), Some("Sketch"));

    hook.set_filter("grid");
    assert_eq!(hook.filter_query(), "grid");
    hook.mark_dirty();
    assert!(hook.is_dirty());

    assert_eq!(
        hook.apply(),
        Some(ShellPanelAction::Applied(
            ShellPanelKind::ApplicationOptions
        ))
    );
    assert!(!hook.is_dirty());

    hook.mark_dirty();
    assert_eq!(
        hook.cancel(),
        ShellPanelAction::Cancelled(Some(ShellPanelKind::ApplicationOptions))
    );
    assert_eq!(hook.active_panel(), None);
    assert_eq!(hook.active_tab(), None);
    assert_eq!(hook.filter_query(), "");
    assert!(!hook.is_dirty());
}

#[test]
fn opening_second_shell_panel_resets_prior_transient_state() {
    let mut hook = ShellPanelInteraction::default();
    hook.open(ShellPanelKind::MaterialAppearanceBrowser);
    hook.select_tab("Appearances");
    hook.set_filter("Anodized");
    hook.mark_dirty();

    hook.open(ShellPanelKind::WindowLayoutDocking);
    assert_eq!(
        hook.active_panel(),
        Some(ShellPanelKind::WindowLayoutDocking)
    );
    assert_eq!(hook.active_tab(), None);
    assert_eq!(hook.filter_query(), "");
    assert!(!hook.is_dirty());
}

#[test]
fn shell_dock_edges_round_trip_and_match_the_window_layout_options() {
    for &edge in ShellDockEdge::ALL {
        assert_eq!(ShellDockEdge::parse(edge.label()), Ok(edge));
    }
    let err = ShellDockEdge::parse("floating").unwrap_err();
    assert!(err.contains("\"floating\""), "{err}");
    let spec = ShellPanelKind::WindowLayoutDocking.build_panel_spec();
    let options = spec
        .sections
        .iter()
        .flat_map(|s| &s.controls)
        .find_map(|c| match c {
            oblikovati_command_core::PanelControlSpec::EnumChoice { id, options, .. }
                if id == "dock_edge" =>
            {
                Some(options.clone())
            }
            _ => None,
        })
        .expect("dock_edge choice");
    let labels: Vec<String> = ShellDockEdge::ALL
        .iter()
        .map(|e| e.label().into())
        .collect();
    assert_eq!(options, labels);
}
