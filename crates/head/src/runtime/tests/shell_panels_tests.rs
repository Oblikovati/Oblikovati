// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for declarative application shell & chrome panels on [`DesktopRuntime`].

use super::*;
use oblikovati_gui::{DeclarativeGuiEvent, ShellPanelAction, ShellPanelKind};
use oblikovati_workspace::MemoryDocumentFiles;

#[test]
fn start_command_opens_every_declarative_shell_panel_and_exposes_accesskit() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    for &kind in ShellPanelKind::ALL {
        rt.start_command(kind.command_id()).unwrap();
        assert_eq!(rt.active_shell_panel(), Some(kind));
        assert_eq!(rt.active_shell_panel_prompt(), Some(kind.status_prompt()));
        assert_eq!(rt.status_message(), kind.status_prompt());

        let tree = rt.accessibility_tree([1280, 800]);
        assert!(
            tree.nodes
                .iter()
                .any(|(_, node)| node.label() == Some(kind.title())),
            "AccessKit dialog missing for {kind:?}"
        );
        assert!(
            tree.nodes
                .iter()
                .any(|(_, node)| node.value() == Some(kind.status_prompt())),
            "AccessKit prompt missing for {kind:?}"
        );
    }
}

#[test]
fn shell_panel_tab_filter_apply_and_escape_lifecycle() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();

    rt.handle_gui_event(&DeclarativeGuiEvent::ExecuteCommand(
        ShellPanelKind::ApplicationOptions.command_id().into(),
    ));
    assert_eq!(
        rt.active_shell_panel(),
        Some(ShellPanelKind::ApplicationOptions)
    );
    assert_eq!(
        rt.select_shell_panel_tab("Display"),
        Some(ShellPanelAction::TabSelected {
            kind: ShellPanelKind::ApplicationOptions,
            tab: "Display".into(),
        })
    );
    rt.set_shell_panel_filter("shadow");
    assert_eq!(
        rt.apply_shell_panel(),
        Some(ShellPanelAction::Applied(
            ShellPanelKind::ApplicationOptions
        ))
    );
    assert_eq!(rt.status_message(), "Applied Application Options");

    rt.handle_gui_event(&DeclarativeGuiEvent::EscapeCommandLine);
    assert_eq!(rt.active_shell_panel(), None);
    assert_eq!(rt.active_shell_panel_prompt(), None);
    assert_eq!(rt.status_message(), "Ready");
}
