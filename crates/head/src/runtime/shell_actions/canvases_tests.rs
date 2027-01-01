// SPDX-License-Identifier: GPL-2.0-only
//! Import, list, reload, and delete canvases on the live runtime (#4405).
use super::*;
use crate::runtime::tests::{
    call_wire,
    part_panel_picks_tests::{change, frame, runtime_over_box},
};
use oblikovati_api::wire::{
    METHOD_SKETCH_ADD_ENTITY, METHOD_TRANSACTION_UNDO, METHOD_WORK_PLANES_CREATE,
};
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{DeclarativeGuiEvent, PropertyPanelEvent};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

const PATH: &str = "/pictures/side.bmp";

/// A bitmap of one pixel with a shade of blue.
fn put(rt: &mut Runtime, blue: u8) {
    let mut bytes = b"BM".to_vec();
    let header: [u32; 13] = [58, 0, 54, 40, 1, 1, 0x0018_0001, 0, 4, 100, 100, 0, 0];
    bytes.extend(header.iter().flat_map(|part| part.to_le_bytes()));
    bytes.extend([blue, 0, 0, 0]);
    let files = rt.workspace.files_mut();
    files.insert(PATH, bytes).expect("a picture file");
}

fn press_ok(rt: &mut Runtime) {
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Ok));
    frame(rt);
}

fn import(rt: &mut Runtime, path: &str) {
    rt.start_command(IMPORT).unwrap();
    change(rt, FILE, PanelValue::Text(path.into()));
    press_ok(rt);
}

/// A part with a canvas on a work plane, which is the picked item.
fn with_canvas() -> (Runtime, String) {
    let mut rt = runtime_over_box();
    put(&mut rt, 10);
    let plane = json!({"kind": "plane-offset", "refs": ["origin/plane/xy"], "offset": "30 mm"});
    call_wire(&mut rt, METHOD_WORK_PLANES_CREATE, plane);
    let plane = rt.newest_plane().expect("the plane");
    rt.show_selected_item(plane.clone());
    import(&mut rt, PATH);
    (rt, plane)
}

fn lister_texts(rt: &Runtime) -> Vec<String> {
    let panel = rt.shell.property_panel().active_spec().expect("the list");
    let controls = panel.sections[0].controls.iter();
    let texts = controls.filter_map(|control| match control {
        PanelControlSpec::Toggle { label, .. } | PanelControlSpec::Button { label, .. } => {
            Some(label.clone())
        }
        PanelControlSpec::Note { text, .. } => Some(text.clone()),
        _ => None,
    });
    texts.collect()
}

#[test]
fn a_canvas_goes_on_the_picked_plane_in_one_undo_step() {
    let _lease = crate::test_context::acquire();
    let (mut rt, plane) = with_canvas();
    let canvases = rt.canvases();
    assert_eq!(canvases.len(), 1, "{}", rt.status_message());
    assert_eq!(
        (canvases[0].name.as_str(), &canvases[0].plane),
        ("side", &plane)
    );
    assert!(rt.frame.edited_sketch.is_none(), "no sketch stays open");
    let (_, image) = rt.workspace.sketch_images()[0];
    assert_eq!(image.anchor, [-image.width / 2.0, -image.height / 2.0]);
    call_wire(&mut rt, METHOD_TRANSACTION_UNDO, json!({}));
    assert!(rt.canvases().is_empty());
}

#[test]
fn without_a_pick_the_canvas_goes_on_the_xy_plane_and_a_drawing_is_no_canvas() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    put(&mut rt, 10);
    import(&mut rt, PATH);
    let canvases = rt.canvases();
    assert_eq!(canvases.len(), 1, "{}", rt.status_message());
    let sketch = canvases[0].index;
    let line = json!({"sketchIndex": sketch, "kind": "line", "points": [[0, 0], [3, 1]]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, line);
    assert!(rt.canvases().is_empty(), "the sketch has a line");
}

#[test]
fn a_file_that_is_no_picture_keeps_the_panel_and_the_document() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = with_canvas();
    import(&mut rt, "/pictures/none.bmp");
    assert!(rt.canvas_panel_is_open());
    assert_eq!(rt.canvases().len(), 1);
}

#[test]
fn the_list_hides_a_canvas_and_reloads_a_changed_file() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = with_canvas();
    rt.start_command(lister::COMMAND).unwrap();
    assert_eq!(lister_texts(&rt), ["Show side", "Linked file", "Refresh"]);
    put(&mut rt, 200);
    frame(&mut rt);
    assert_eq!(lister_texts(&rt)[1], "Linked file", "a frame reads no file");
    change(&mut rt, "Refresh", PanelValue::Toggle(true));
    let changed = ["Show side", "File out-of-date", "Reload side", "Refresh"];
    assert_eq!(lister_texts(&rt), changed);
    let key = rt.canvases()[0].sketch.0.to_string();
    change(&mut rt, &format!("reload/{key}"), PanelValue::Toggle(true));
    assert_eq!(
        lister_texts(&rt)[1],
        "Linked file",
        "{}",
        rt.status_message()
    );
    change(&mut rt, &key, PanelValue::Toggle(false));
    press_ok(&mut rt);
    assert!(!rt.canvases()[0].visible);
}

#[test]
fn a_canvas_without_its_file_is_missing() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = with_canvas();
    rt.workspace.files_mut().remove(PATH);
    rt.start_command(lister::COMMAND).unwrap();
    assert_eq!(lister_texts(&rt), ["Show side", "File missing", "Refresh"]);
}

#[test]
fn delete_asks_and_keeps_the_plane_and_other_sketches() {
    let _lease = crate::test_context::acquire();
    let (mut rt, plane) = with_canvas();
    let sketches = |rt: &Runtime| {
        let part = rt.workspace.active_document().unwrap().as_part().unwrap();
        part.document().sketches().sketches().len()
    };
    let before = sketches(&rt);
    rt.clear_model_items();
    assert_eq!(rt.start_command(DELETE), Err(NO_PLANE.into()));
    rt.show_selected_item(plane.clone());
    rt.start_command(DELETE).unwrap();
    assert_eq!(rt.canvases().len(), 1, "the question comes first");
    let confirm = notice_command(DELETE_CANVASES_TITLE).unwrap();
    rt.start_command(confirm).unwrap();
    assert!(rt.canvases().is_empty());
    assert_eq!(sketches(&rt), before - 1);
    assert_eq!(rt.newest_plane(), Some(plane));
}
