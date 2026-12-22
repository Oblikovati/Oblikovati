// SPDX-License-Identifier: GPL-2.0-only
//! ADR-0048 level-2 keyboard precedence: keys typed while a 2D sketch HUD dimension field is
//! focused edit that field, while HUD-less panels and idle state keep Command Window typing (#4306).

use super::super::DesktopRuntime;
use oblikovati_command_core::ToolLaunchMode;
use oblikovati_gui::SketchPanelKind;
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey};
use oblikovati_workspace::MemoryDocumentFiles;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn runtime() -> Runtime {
    DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").expect("runtime")
}

fn press(rt: &mut Runtime, keys: &[ViewportPhysicalKey]) {
    for &key in keys {
        for pressed in [true, false] {
            rt.push_viewport_event(ViewportEvent::Input(ViewportInput::PhysicalKey {
                key,
                layout_key: key,
                command: None,
                pressed,
                modifiers: ViewportModifiers::default(),
            }));
        }
    }
    let _ = rt
        .step_frame([1024, 768], [1.0, 1.0], 1.0 / 60.0)
        .expect("frame");
}

fn focused_id(rt: &Runtime) -> Option<String> {
    let hud = rt.sketch_panel_interaction().focused_hud_field()?;
    Some(hud.id.clone())
}

fn hud_value(rt: &Runtime, field_id: &str) -> Option<(String, bool)> {
    let fields = rt.sketch_panel_interaction().hud_fields();
    let field = fields.iter().find(|f| f.id == field_id)?;
    Some((field.value.clone(), field.locked))
}

#[test]
fn focused_hud_field_takes_digits_backspace_tab_and_enter_before_command_window() {
    use ViewportPhysicalKey::{Alpha1, Alpha2, Alpha5, Backspace, Enter, Minus, Period, Tab};
    let _guard = super::lock_gui_runtime();
    let mut rt = runtime();
    rt.open_sketch_panel(SketchPanelKind::Line, ToolLaunchMode::Create);
    let _ = rt.record_sketch_viewport_pick([1.0, 1.0]);
    assert_eq!(focused_id(&rt).as_deref(), Some("length"));

    press(&mut rt, &[Minus, Alpha1, Alpha2, Period, Alpha5, Backspace]);
    assert_eq!(rt.sketch_panel_interaction().hud_edit_buffer(), "-12.");
    assert_eq!(rt.shell().command_window().input(), "");

    press(&mut rt, &[Alpha5, Tab]);
    assert_eq!(hud_value(&rt, "length"), Some(("-12.5".into(), true)));
    assert_eq!(focused_id(&rt).as_deref(), Some("angle"));

    press(&mut rt, &[Alpha2, Enter]);
    assert_eq!(hud_value(&rt, "angle"), Some(("2".into(), true)));
    assert_eq!(rt.status_message(), "Set angle = 2");
    assert_eq!(rt.active_sketch_panel(), Some(SketchPanelKind::Line));
    assert_eq!(rt.shell().command_window().input(), "");
}

#[test]
fn enter_with_empty_hud_buffer_commits_the_sketch_panel() {
    let _guard = super::lock_gui_runtime();
    let mut rt = runtime();
    let _ = super::call_wire(
        &mut rt,
        oblikovati_api::wire::METHOD_DOCUMENTS_CREATE,
        serde_json::json!({"type": "part", "name": "HudEnterPart"}),
    );
    let _ = rt.start_sketch_on_plane("XY").expect("start XY sketch");
    rt.open_sketch_panel(SketchPanelKind::Circle, ToolLaunchMode::Create);
    let _ = rt.record_sketch_viewport_pick([1.0, 1.0]);
    assert_eq!(focused_id(&rt).as_deref(), Some("diameter"));

    press(&mut rt, &[ViewportPhysicalKey::Enter]);
    assert_eq!(rt.active_sketch_panel(), None);
    assert_eq!(focused_id(&rt), None);
}

#[test]
fn hud_panel_before_first_pick_has_no_focused_field_and_keeps_command_window_typing() {
    let _guard = super::lock_gui_runtime();
    let mut rt = runtime();
    rt.open_sketch_panel(SketchPanelKind::Line, ToolLaunchMode::Create);
    assert_eq!(focused_id(&rt), None);
    press(&mut rt, &[ViewportPhysicalKey::E]);
    assert_eq!(rt.shell().command_window().input(), "e");
}

#[test]
fn hud_less_trim_panel_keeps_command_window_typing_after_a_pick() {
    let _guard = super::lock_gui_runtime();
    let mut rt = runtime();
    rt.open_sketch_panel(SketchPanelKind::Trim, ToolLaunchMode::Create);
    let _ = rt.record_sketch_viewport_pick([1.0, 1.0]);
    assert_eq!(focused_id(&rt), None);
    press(&mut rt, &[ViewportPhysicalKey::T]);
    assert_eq!(rt.shell().command_window().input(), "t");
    assert_eq!(rt.active_sketch_panel(), Some(SketchPanelKind::Trim));
}

#[test]
fn printable_keys_without_any_panel_start_command_window_typing() {
    let _guard = super::lock_gui_runtime();
    let mut rt = runtime();
    assert_eq!(rt.active_sketch_panel(), None);
    press(&mut rt, &[ViewportPhysicalKey::L]);
    assert_eq!(rt.shell().command_window().input(), "l");
    assert_eq!(rt.sketch_panel_interaction().hud_edit_buffer(), "");
}
