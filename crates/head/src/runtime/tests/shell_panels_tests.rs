// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for declarative application shell & chrome panels on [`DesktopRuntime`].

use super::*;
use oblikovati_api::wire::{
    ListViewFramesResult, METHOD_STATUS_SET_TEXT, METHOD_WINDOWS_LIST_FRAMES, SetStatusTextArgs,
};
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{DeclarativeGuiEvent, PropertyPanelEvent, ShellPanelAction, ShellPanelKind};
use oblikovati_viewport::ViewportEvent;
use oblikovati_workspace::MemoryDocumentFiles;

#[test]
fn start_command_opens_every_declarative_shell_panel_and_exposes_accesskit_controls() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    for &kind in ShellPanelKind::ALL {
        rt.start_command(kind.command_id()).unwrap();
        assert_eq!(rt.active_shell_panel(), Some(kind));
        assert_eq!(rt.active_shell_panel_prompt(), Some(kind.status_prompt()));
        assert_eq!(rt.status_message(), kind.status_prompt());
        assert_shell_panel_accesskit_nodes(&rt, kind);
    }
}

fn assert_shell_panel_accesskit_nodes(
    rt: &DesktopRuntime<MemoryDocumentFiles>,
    kind: ShellPanelKind,
) {
    let tree = rt.accessibility_tree([1280, 800]);
    assert!(
        tree.nodes
            .iter()
            .any(|(id, n)| *id == accesskit::NodeId(610) && n.label() == Some(kind.title())),
        "AccessKit dialog node 610 missing for {kind:?}"
    );
    assert!(
        tree.nodes
            .iter()
            .any(|(id, n)| *id == accesskit::NodeId(611) && n.value() == Some(kind.status_prompt())),
        "AccessKit prompt node 611 missing for {kind:?}"
    );
    assert!(has_button(&tree, "OK") && has_button(&tree, "Cancel"));
}

fn has_button(tree: &accesskit::TreeUpdate, label: &str) -> bool {
    tree.nodes
        .iter()
        .any(|(_, n)| n.role() == accesskit::Role::Button && n.label() == Some(label))
}

#[test]
fn shell_panel_tab_filter_apply_ok_and_escape_lifecycle() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    let cmd = ShellPanelKind::ApplicationOptions.command_id().into();
    rt.handle_gui_event(&DeclarativeGuiEvent::ExecuteCommand(cmd));
    assert_eq!(
        rt.active_shell_panel(),
        Some(ShellPanelKind::ApplicationOptions)
    );
    assert_tab_selection_and_apply(&mut rt);
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Ok));
    assert_eq!(rt.active_shell_panel(), None);
    assert_eq!(rt.status_message(), "Applied Application Options");
    assert_escape_cancels_shell_panel(&mut rt);
}

fn assert_tab_selection_and_apply(rt: &mut DesktopRuntime<MemoryDocumentFiles>) {
    let expected = ShellPanelAction::TabSelected {
        kind: ShellPanelKind::ApplicationOptions,
        tab: "Display".into(),
    };
    assert_eq!(rt.select_shell_panel_tab("Display"), Some(expected));
    set_field(rt, "theme", PanelValue::Choice("Light".into()));
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(
        PropertyPanelEvent::Apply,
    ));
    assert_eq!(rt.workspace().preferences().themes.active().name(), "Light");
    assert_eq!(
        rt.active_shell_panel(),
        Some(ShellPanelKind::ApplicationOptions)
    );
}

fn assert_escape_cancels_shell_panel(rt: &mut DesktopRuntime<MemoryDocumentFiles>) {
    rt.open_shell_panel(ShellPanelKind::Projects);
    rt.handle_gui_event(&DeclarativeGuiEvent::EscapeCommandLine);
    assert_eq!(rt.active_shell_panel(), None);
    assert_eq!(rt.status_message(), "Ready");
}

#[test]
fn opening_and_cancelling_shell_panel_over_repl_tool_does_not_resurrect_panel() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    author_extruded_part(&mut rt, "Bracket", "10 mm");
    let _ = rt.step_frame([1280, 720], [1.0, 1.0], 1.0 / 60.0).unwrap();
    let feat_id = rt.browser_rows()[0].id;
    rt.handle_gui_event(&DeclarativeGuiEvent::EditFeature(feat_id));
    assert!(rt.workspace().repl().active_tool().is_some());
    rt.open_shell_panel(ShellPanelKind::ApplicationOptions);
    assert!(rt.workspace().repl().active_tool().is_none());
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(
        PropertyPanelEvent::Cancel,
    ));
    let _ = rt.step_frame([1280, 720], [1.0, 1.0], 1.0 / 60.0).unwrap();
    assert_eq!(rt.active_shell_panel(), None);
    assert!(!rt.shell.property_panel().is_open());
}

#[test]
fn frame_cancelled_shell_panel_restores_ready_and_keeps_panel_closed() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    author_extruded_part(&mut rt, "Bracket", "10 mm");
    let _ = rt.step_frame([1280, 720], [1.0, 1.0], 1.0 / 60.0).unwrap();
    let feat_id = rt.browser_rows()[0].id;
    rt.handle_gui_event(&DeclarativeGuiEvent::EditFeature(feat_id));
    rt.open_shell_panel(ShellPanelKind::ApplicationOptions);
    assert!(rt.shell.property_panel_mut().trigger_cancel().is_some());
    let _ = rt.step_frame([1280, 720], [1.0, 1.0], 1.0 / 60.0).unwrap();
    assert_eq!(rt.active_shell_panel(), None);
    let cancel = DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Cancel);
    rt.handle_gui_event(&cancel);
    let _ = rt.step_frame([1280, 720], [1.0, 1.0], 1.0 / 60.0).unwrap();
    assert_eq!(rt.status_message(), "Ready");
    assert_eq!(rt.shell.peek_cancelled_shell_panel(), None);
    assert!(rt.workspace().repl().active_tool().is_none());
    assert!(!rt.shell.property_panel().is_open());
}

#[test]
fn close_requested_exits_when_clean_and_stays_open_when_dirty() {
    let _guard = lock_gui_runtime();
    let mut clean = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    clean.push_viewport_event(ViewportEvent::CloseRequested);
    let _ = clean
        .step_frame([1280, 720], [1.0, 1.0], 1.0 / 60.0)
        .unwrap();
    assert!(clean.exit_requested() && clean.close_prompt().is_none());
    drop(clean);

    let mut dirty = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    author_extruded_part(&mut dirty, "UnsavedPart", "10 mm");
    dirty.push_viewport_event(ViewportEvent::CloseRequested);
    let _ = dirty
        .step_frame([1280, 720], [1.0, 1.0], 1.0 / 60.0)
        .unwrap();
    assert!(!dirty.exit_requested() && dirty.close_prompt().is_some());
    assert!(dirty.status_message().contains("Save changes"));
}

#[test]
fn cancel_shell_panel_returns_cancelled_kind_after_frame_cancel() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    rt.open_shell_panel(ShellPanelKind::ApplicationOptions);
    assert!(rt.shell.property_panel_mut().trigger_cancel().is_some());
    let _ = rt.step_frame([1280, 720], [1.0, 1.0], 1.0 / 60.0).unwrap();
    assert_eq!(rt.active_shell_panel(), None);
    assert_eq!(
        rt.cancel_shell_panel(),
        ShellPanelAction::Cancelled(Some(ShellPanelKind::ApplicationOptions))
    );
    assert_eq!(rt.status_message(), "Ready");
}

#[test]
fn opening_shell_panel_clears_active_domain_panel_before_cancel() {
    use oblikovati_command_core::ToolLaunchMode;
    use oblikovati_gui::PartPanelKind;
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    rt.open_part_panel(PartPanelKind::Extrude, ToolLaunchMode::Create);
    assert_eq!(rt.active_part_panel(), Some(PartPanelKind::Extrude));
    rt.open_shell_panel(ShellPanelKind::ApplicationOptions);
    assert_eq!(rt.active_part_panel(), None);
    assert!(rt.shell.property_panel_mut().trigger_cancel().is_some());
    let _ = rt.step_frame([1280, 720], [1.0, 1.0], 1.0 / 60.0).unwrap();
    let cancel = DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Cancel);
    rt.handle_gui_event(&cancel);
    assert_eq!(rt.active_shell_panel(), None);
    assert_eq!(rt.shell.peek_cancelled_shell_panel(), None);
    assert_eq!(rt.status_message(), "Ready");
}

#[test]
fn all_eleven_shell_panels_mutate_real_workspace_and_shell_state_on_ok() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    verify_doc_and_project_shell_panels(&mut rt);
    verify_customization_and_theme_shell_panels(&mut rt);
    verify_material_and_model_state_shell_panels(&mut rt);
    verify_search_and_docking_shell_panels(&mut rt);
}

fn verify_doc_and_project_shell_panels(rt: &mut DesktopRuntime<MemoryDocumentFiles>) {
    use ShellPanelKind as K;
    commit_text(rt, K::HomeNewDocument, "document_name", "Bracket");
    assert_eq!(
        rt.workspace().active_document().unwrap().display_name(),
        "Bracket"
    );
    commit_text(rt, K::Projects, "project_name", "EngineProject");
    assert_eq!(rt.workspace().project().name(), "EngineProject");
    commit_choice(rt, K::DocumentSettings, "length_unit", "cm");
    rt.refresh_document_projection();
    let units = rt.build_frame_commands().document_units;
    assert_eq!(units.expect("units of the document").length_unit, "cm");
    // The settings of one document do not change the units of the next document.
    let options = &rt.workspace().preferences().options;
    assert_eq!(options.default_length_unit, "mm");
}

fn verify_customization_and_theme_shell_panels(rt: &mut DesktopRuntime<MemoryDocumentFiles>) {
    use ShellPanelKind as K;
    commit_panel_field(
        rt,
        K::RibbonCustomization,
        "show_key_tips",
        PanelValue::Toggle(true),
    );
    assert!(rt.shell().show_key_tips());
    commit_text(rt, K::KeyboardMarkingMenu, "shortcut", "Ctrl+Shift+E");
    assert!(rt.status_message().contains("Create.Extrude"));
    commit_choice(rt, K::ThemeColorScheme, "color_scheme", "Presentation");
    assert_eq!(
        rt.workspace().preferences().color_schemes.active().name,
        "Presentation"
    );
}

fn verify_material_and_model_state_shell_panels(rt: &mut DesktopRuntime<MemoryDocumentFiles>) {
    rt.open_shell_panel(ShellPanelKind::MaterialAppearanceBrowser);
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Ok));
    assert!(
        rt.status_message()
            .starts_with("Applied Material & Appearance Browser")
    );
    commit_text(
        rt,
        ShellPanelKind::ModelStateTable,
        "state_name",
        "Simplified",
    );
    let status = rt.status_message().to_owned();
    let doc = rt.workspace().active_document().unwrap();
    let part = doc.as_part().unwrap().document();
    assert_eq!(
        part.model_states().active().unwrap().name,
        "Simplified",
        "status={status:?}"
    );
}

fn verify_search_and_docking_shell_panels(rt: &mut DesktopRuntime<MemoryDocumentFiles>) {
    commit_text(rt, ShellPanelKind::CommandSearch, "query", "extrude");
    assert_eq!(rt.shell().command_search_declarative().query(), "extrude");
    commit_choice(rt, ShellPanelKind::WindowLayoutDocking, "ui_scale", "1.5");
    assert!((rt.workspace().preferences().ui_scale.font() - 1.5).abs() < f32::EPSILON);
}

fn commit_text(rt: &mut DesktopRuntime<MemoryDocumentFiles>, k: ShellPanelKind, f: &str, v: &str) {
    commit_panel_field(rt, k, f, PanelValue::Text(v.into()));
}

fn commit_choice(
    rt: &mut DesktopRuntime<MemoryDocumentFiles>,
    k: ShellPanelKind,
    f: &str,
    v: &str,
) {
    commit_panel_field(rt, k, f, PanelValue::Choice(v.into()));
}

fn commit_panel_field(
    rt: &mut DesktopRuntime<MemoryDocumentFiles>,
    kind: ShellPanelKind,
    field: &str,
    value: PanelValue,
) {
    rt.open_shell_panel(kind);
    set_field(rt, field, value);
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Ok));
}

fn set_field(rt: &mut DesktopRuntime<MemoryDocumentFiles>, field: &str, value: PanelValue) {
    let ev = PropertyPanelEvent::FieldChanged {
        field_id: field.into(),
        value,
    };
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(ev));
}

#[test]
fn invalid_bare_shortcut_keeps_keyboard_panel_open_with_error() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    rt.open_shell_panel(ShellPanelKind::KeyboardMarkingMenu);
    set_field(&mut rt, "shortcut", PanelValue::Text("E".into()));
    assert_eq!(rt.apply_shell_panel(), None);
    assert!(rt.status_message().contains("Failed to bind shortcut"));
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Ok));
    assert_eq!(
        rt.active_shell_panel(),
        Some(ShellPanelKind::KeyboardMarkingMenu)
    );
    assert!(rt.shell().property_panel().spec().is_some());
}

#[test]
fn desktop_runtime_syncs_window_frame_dimensions_and_status_text_over_wire() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    rt.push_viewport_event(ViewportEvent::Resized([1600, 960]));
    rt.step_frame([1600, 960], [1.0, 1.0], 0.016).unwrap();
    assert_wire_window_frame(&mut rt, (1600, 960));
    assert_wire_status_text_sync(&mut rt, "Custom Wire Status");
}

fn assert_wire_window_frame(rt: &mut DesktopRuntime<MemoryDocumentFiles>, expected: (i64, i64)) {
    let mut no_cap = || Err("no capture".to_owned());
    let bytes = rt
        .dispatch_wire(METHOD_WINDOWS_LIST_FRAMES, b"{}", &mut no_cap)
        .unwrap();
    let frames: ListViewFramesResult = serde_json::from_slice(&bytes).unwrap();
    let frame = &frames.frames.unwrap()[0];
    assert_eq!((frame.width, frame.height), expected);
}

fn assert_wire_status_text_sync(rt: &mut DesktopRuntime<MemoryDocumentFiles>, text: &str) {
    let mut no_cap = || Err("no capture".to_owned());
    let payload = serde_json::to_vec(&SetStatusTextArgs { text: text.into() }).unwrap();
    rt.dispatch_wire(METHOD_STATUS_SET_TEXT, &payload, &mut no_cap)
        .unwrap();
    assert_eq!(rt.status_message(), text);
    assert_eq!(rt.workspace().status_text(), text);
}
