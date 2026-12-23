// SPDX-License-Identifier: GPL-2.0-only
//! Failure paths for declarative shell panels: a real apply failure keeps the panel open with
//! the error quoted in the status bar instead of reporting success (#4307).

use super::*;
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{DeclarativeGuiEvent, PropertyPanelEvent, ShellPanelKind};
use oblikovati_workspace::MemoryDocumentFiles;

type Rt = DesktopRuntime<MemoryDocumentFiles>;

fn runtime() -> Rt {
    DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap()
}

fn set_field(rt: &mut Rt, field: &str, value: PanelValue) {
    let ev = PropertyPanelEvent::FieldChanged {
        field_id: field.into(),
        value,
    };
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(ev));
}

/// Open `kind`, set `field`, press OK, and assert the panel stayed open with its spec intact.
fn assert_ok_keeps_panel_open(rt: &mut Rt, kind: ShellPanelKind, field: &str, value: PanelValue) {
    rt.open_shell_panel(kind);
    set_field(rt, field, value);
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Ok));
    assert_eq!(
        rt.active_shell_panel(),
        Some(kind),
        "{kind:?} closed on failure"
    );
    assert!(rt.shell().property_panel().spec().is_some());
}

fn choice(value: &str) -> PanelValue {
    PanelValue::Choice(value.into())
}

#[test]
fn unknown_theme_keeps_application_options_open_with_error() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime();
    let kind = ShellPanelKind::ApplicationOptions;
    assert_ok_keeps_panel_open(&mut rt, kind, "theme", choice("Solarized"));
    assert!(
        rt.status_message().contains("\"Solarized\""),
        "{}",
        rt.status_message()
    );
    assert_eq!(rt.workspace().preferences().themes.active().name(), "Dark");
}

#[test]
fn unknown_startup_action_keeps_application_options_open_with_error() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime();
    let kind = ShellPanelKind::ApplicationOptions;
    assert_ok_keeps_panel_open(&mut rt, kind, "startup_action", choice("Reboot"));
    assert!(rt.status_message().contains("startup action \"Reboot\""));
}

#[test]
fn unknown_color_scheme_keeps_theme_panel_open_with_error() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime();
    let kind = ShellPanelKind::ThemeColorScheme;
    let before = rt
        .workspace()
        .preferences()
        .color_schemes
        .active()
        .name
        .clone();
    assert_ok_keeps_panel_open(&mut rt, kind, "color_scheme", choice("Winter Day"));
    assert!(
        rt.status_message().contains("\"Winter Day\""),
        "{}",
        rt.status_message()
    );
    assert_eq!(
        rt.workspace().preferences().color_schemes.active().name,
        before
    );
}

#[test]
fn invalid_ui_scale_keeps_window_layout_open_with_error() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime();
    let kind = ShellPanelKind::WindowLayoutDocking;
    assert_ok_keeps_panel_open(&mut rt, kind, "ui_scale", choice("huge"));
    assert!(rt.status_message().contains("ui scale \"huge\""));
    assert_ok_keeps_panel_open(&mut rt, kind, "ui_scale", choice("9.0"));
    assert!(
        rt.status_message()
            .contains("expected a factor from 0.5 to 2"),
        "{}",
        rt.status_message()
    );
    assert!((rt.workspace().preferences().ui_scale.font() - 1.0).abs() < f32::EPSILON);
}

#[test]
fn unsupported_dock_edge_keeps_window_layout_open_with_error() {
    // Regression (PR #4375 review): "top" used to apply as no dock at all.
    let _guard = lock_gui_runtime();
    let mut rt = runtime();
    let kind = ShellPanelKind::WindowLayoutDocking;
    assert_ok_keeps_panel_open(&mut rt, kind, "dock_edge", choice("top"));
    assert!(
        rt.status_message().contains("dock edge \"top\""),
        "{}",
        rt.status_message()
    );
}

#[test]
fn unknown_document_kind_keeps_new_document_open_with_error() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime();
    let kind = ShellPanelKind::HomeNewDocument;
    assert_ok_keeps_panel_open(&mut rt, kind, "document_kind", choice("Sheet Metal"));
    assert!(
        rt.status_message()
            .contains("document kind \"Sheet Metal\"")
    );
    assert!(rt.workspace().active_document().is_none());
}

#[test]
fn unknown_material_keeps_browser_open_and_no_document_is_a_no_op() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime();
    let kind = ShellPanelKind::MaterialAppearanceBrowser;
    rt.open_shell_panel(kind);
    set_field(&mut rt, "material", choice("Unobtainium"));
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Ok));
    assert_eq!(
        rt.active_shell_panel(),
        None,
        "no active document is an intentional no-op"
    );
    rt.start_command(ShellPanelKind::HomeNewDocument.command_id())
        .unwrap();
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Ok));
    assert!(
        rt.workspace().active_document().is_some(),
        "{}",
        rt.status_message()
    );
    assert_ok_keeps_panel_open(&mut rt, kind, "material", choice("Unobtainium"));
    assert!(rt.status_message().contains("material \"Unobtainium\""));
}
