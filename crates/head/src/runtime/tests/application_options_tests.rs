// SPDX-License-Identifier: GPL-2.0-only
//! The options of the person: the window follows them, and the next start has them (#4394).

use super::{call_wire, ribbon_area_tests::click_on};
use crate::runtime::DesktopRuntime;
use oblikovati_api::{
    types::{STARTUP_EMPTY_WORKSPACE, STARTUP_NEW_PART},
    wire::*,
};
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{GuiAccessibleRole, ShellPanelKind};
use oblikovati_viewport::{ViewportEvent, ViewportModifiers, ViewportPhysicalKey};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::{Value, json};
use std::path::Path;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn started(options: &Path) -> Runtime {
    let rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    rt.with_prompt_prefs_path(Some(options.to_path_buf()))
        .unwrap()
}

fn frame(rt: &mut Runtime) {
    rt.step_frame([1280, 800], [1.0, 1.0], 1.0 / 60.0).unwrap();
}

fn group(rt: &mut Runtime, name: &str) -> Value {
    call_wire(rt, METHOD_OPTIONS_GET_GROUP, json!({"group": name}))[name].clone()
}

fn set(rt: &mut Runtime, name: &str, field: &str, value: Value) {
    let mut wanted = group(rt, name);
    wanted[field] = value;
    call_wire(
        rt,
        METHOD_OPTIONS_SET_GROUP,
        json!({"group": name, name: wanted}),
    );
}

#[test]
fn the_window_and_the_next_start_use_the_options_of_a_client() {
    let folder = tempfile::tempdir().unwrap();
    let options = folder.path().join("options.yaml");
    let mut rt = started(&options);
    frame(&mut rt);
    assert!(!options.exists(), "nothing changed yet");
    set(&mut rt, "display", "cubeSizePx", json!(200));
    set(&mut rt, "display", "cubeCorner", json!(3));
    set(&mut rt, "display", "colorScheme", json!("Light"));
    set(
        &mut rt,
        "general",
        "startupAction",
        json!(STARTUP_NEW_PART.0),
    );
    frame(&mut rt);
    let shown = rt.shell.display_options(DisplayOptionsView::default());
    assert_eq!((shown.cube_size_px, shown.cube_corner), (200, 3));
    let display = group(&mut rt, "display");
    drop(rt);

    let mut next = started(&options);
    assert_eq!(group(&mut next, "display"), display);
    assert_eq!(
        next.workspace().preferences().themes.active().name(),
        "Light"
    );
    next.run_startup_action().unwrap();
    assert!(next.workspace().active_document_id().is_some());
}

#[test]
fn a_choice_of_the_person_in_the_window_reaches_the_options() {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    frame(&mut rt);
    let mut shown = rt.shell.display_options(DisplayOptionsView::default());
    shown.view_cube_hidden = true;
    shown.compass_hidden = false;
    rt.shell.show_display_options(&shown);
    frame(&mut rt);
    let display = group(&mut rt, "display");
    assert_eq!(display["viewCubeHidden"], json!(true));
    // The JSON form leaves out a value that is false.
    assert_eq!(display["compassHidden"], Value::Null);
}

#[test]
fn the_options_panel_shows_the_values_in_effect_and_keeps_the_other_ones() {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    set(&mut rt, "save", "oldVersionsToKeep", json!(4));
    set(&mut rt, "display", "colorScheme", json!("Light"));
    rt.open_shell_panel(ShellPanelKind::ApplicationOptions);
    rt.edit_shell_panel_field("save_dependents", PanelValue::Toggle(true));
    rt.apply_shell_panel().unwrap();
    let save = group(&mut rt, "save");
    assert_eq!(save["oldVersionsToKeep"], json!(4));
    assert_eq!(save["saveDependents"], json!(true));
    assert_eq!(group(&mut rt, "display")["colorScheme"], json!("Light"));
    let startup = group(&mut rt, "general")["startupAction"].clone();
    assert_eq!(startup, json!(STARTUP_EMPTY_WORKSPACE.0));
}

fn options_are_open(rt: &Runtime) -> bool {
    let mut widgets = rt.frame.accessible_widgets.iter();
    widgets.any(|it| it.label == "Application Options" && it.role == GuiAccessibleRole::Dialog)
}

/// Stretch-32: Alt+A is Apply only while the options are open, and Alt+F4 closes only them.
#[test]
fn the_open_options_take_the_apply_key_and_the_close_request() {
    let _gui = super::lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    let alt = ViewportModifiers {
        alt: true,
        ..Default::default()
    };
    let key = ViewportPhysicalKey::A;
    frame(&mut rt);
    assert!(!rt.route_physical_key(key, alt, true), "no options");
    click_on(&mut rt, "File");
    click_on(&mut rt, "Options...");
    for _ in 0..3 {
        frame(&mut rt);
    }
    assert!(options_are_open(&rt));
    assert!(rt.route_physical_key(key, alt, true));
    rt.push_viewport_event(ViewportEvent::CloseRequested);
    frame(&mut rt);
    frame(&mut rt);
    assert!(!options_are_open(&rt) && !rt.exit_requested());
    rt.push_viewport_event(ViewportEvent::CloseRequested);
    frame(&mut rt);
    assert!(rt.exit_requested());
}

#[test]
fn a_damaged_section_gives_a_message_and_the_defaults() {
    let folder = tempfile::tempdir().unwrap();
    let options = folder.path().join("options.yaml");
    std::fs::write(&options, "application_options:\n  save: 7\n").unwrap();
    let rt = started(&options);
    assert!(
        rt.status_message().contains("application options"),
        "{}",
        rt.status_message()
    );
    assert!(!rt.workspace().starts_with_new_part());
}
