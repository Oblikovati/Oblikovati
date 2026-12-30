// SPDX-License-Identifier: GPL-2.0-only
//! The preview of the Freeform panels (#4405).
use super::super::super::tests::call_wire;
use crate::runtime::{DesktopRuntime, tests::lock_gui_runtime};
use oblikovati_api::wire::{
    METHOD_DOCUMENTS_CREATE, METHOD_FEATURES_ADD, METHOD_FREEFORM_SET_LEVEL, METHOD_MODEL_SELECT,
    METHOD_VIEW_SET_CAMERA,
};
use oblikovati_command_core::{PanelValue, SelectorKind};
use oblikovati_gui::PropertyPanelEvent;
use oblikovati_workspace::{MemoryDocumentFiles, WorkspaceDisplaySnapshot};
use serde_json::{Value, json};

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn runtime_with(kind: &str, args: &Value) -> (Runtime, u64) {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    let body = json!({ "kind": kind, "args": args });
    let id = call_wire(&mut rt, METHOD_FEATURES_ADD, body)["id"].as_u64();
    frame(&mut rt);
    (rt, id.unwrap())
}

fn sheet() -> (Runtime, u64) {
    let size = json!({ "sizeX": "4 cm", "sizeY": "4 cm", "level": 2 });
    runtime_with("freeformPlane", &size)
}

fn frame(rt: &mut Runtime) {
    rt.step_frame([1280, 800], [1.0; 2], 0.016).expect("frame");
}

fn select(rt: &mut Runtime, items: &[String]) {
    call_wire(rt, METHOD_MODEL_SELECT, json!({ "refs": items }));
    frame(rt);
}

fn is_green(triangle: &oblikovati_viewport::ViewportTriangle) -> bool {
    let close = |(a, b): (&f32, &f32)| (a - b).abs() < 1e-3;
    let expected = &WorkspaceDisplaySnapshot::ADDED_RGBA;
    let mut parts = triangle.color.iter().zip(expected).take(3);
    parts.all(close)
}

fn shows_preview(rt: &Runtime) -> bool {
    rt.current_scene.triangles.iter().any(is_green)
}

fn history(rt: &Runtime) -> (u64, bool) {
    let document = rt.workspace().active_document().unwrap();
    (document.generation(), document.can_undo())
}

#[test]
fn thicken_shows_its_result_and_cancel_shows_the_sheet_again() {
    let _guard = lock_gui_runtime();
    let (mut rt, id) = sheet();
    let before = (history(&rt), rt.current_scene.triangles.len());
    rt.start_command("Freeform.Thicken").unwrap();
    frame(&mut rt);
    assert!(!shows_preview(&rt), "no body is selected");
    select(&mut rt, &[format!("freeform/{id}")]);
    assert!(shows_preview(&rt), "{}", rt.status_message());
    let document = rt.workspace().active_document().unwrap();
    let part = document.as_part().unwrap().document();
    assert_eq!(
        part.features().features().len(),
        1,
        "the preview adds nothing"
    );
    rt.handle_property_panel_event(&PropertyPanelEvent::Cancel);
    frame(&mut rt);
    assert!(!shows_preview(&rt));
    assert_eq!((history(&rt), rt.current_scene.triangles.len()), before);
}

/// A centered form is its own image. The view shows one of them: the image.
#[test]
fn the_image_of_a_symmetric_form_hides_the_form() {
    let _guard = lock_gui_runtime();
    let size = json!({ "sizeX": "4 cm", "sizeY": "4 cm", "sizeZ": "2 cm" });
    let (mut rt, id) = runtime_with("freeformBox", &size);
    // A box without an edit has rounded edges, which are not the surface of its cage.
    let level = json!({ "id": id, "level": 1 });
    call_wire(&mut rt, METHOD_FREEFORM_SET_LEVEL, level);
    rt.start_command("Freeform.Mirror").unwrap();
    select(
        &mut rt,
        &[format!("freeform/{id}"), "origin/plane/yz".into()],
    );
    assert!(rt.current_scene.triangles.iter().all(is_green));
}

#[test]
fn a_changed_field_changes_the_preview_and_a_wrong_value_removes_it() {
    let _guard = lock_gui_runtime();
    let (mut rt, id) = sheet();
    rt.start_command("Freeform.Thicken").unwrap();
    select(&mut rt, &[format!("freeform/{id}")]);
    let mut shown = |thickness: &str| {
        rt.handle_property_panel_event(&PropertyPanelEvent::FieldChanged {
            field_id: "thickness".into(),
            value: PanelValue::Text(thickness.into()),
        });
        frame(&mut rt);
        shows_preview(&rt).then(|| format!("{:?}", rt.current_scene.triangles))
    };
    let thin = shown("1 mm").expect("a preview");
    assert_ne!(thin, shown("3 mm").expect("a preview"));
    assert!(shown("wide").is_none());
    assert!(rt.status_message().contains("No preview"));
}

#[test]
fn the_accepted_change_is_shown_without_the_color_of_a_preview() {
    let _guard = lock_gui_runtime();
    let (mut rt, id) = sheet();
    rt.start_command("Freeform.Crease").unwrap();
    select(&mut rt, &[format!("freeform/{id}/edge/0")]);
    let undone = history(&rt).0;
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    frame(&mut rt);
    assert!(!rt.shell().property_panel().is_open());
    assert!(!shows_preview(&rt));
    assert!(history(&rt).0 > undone);
}

/// Flatten sends a request for each vertex, and all of them are in one preview.
#[test]
fn flatten_and_crease_show_the_changed_form() {
    let _guard = lock_gui_runtime();
    let size = json!({ "sizeX": "4 cm", "sizeY": "3 cm", "sizeZ": "2 cm", "level": 2 });
    let (mut rt, id) = runtime_with("freeformBox", &size);
    let corners = [0, 1, 2, 6].map(|vertex| format!("freeform/{id}/vertex/{vertex}"));
    for (tool, items) in [
        ("Freeform.Crease", &[format!("freeform/{id}/edge/0")][..]),
        ("Freeform.Flatten", &corners[..]),
    ] {
        rt.start_command(tool).unwrap();
        select(&mut rt, items);
        assert!(shows_preview(&rt), "{tool}: {}", rt.status_message());
        rt.handle_property_panel_event(&PropertyPanelEvent::Cancel);
        frame(&mut rt);
        assert!(!shows_preview(&rt), "{tool}");
    }
}

/// The cage of the default box has 9 vertices in the top plane and 8 at the half height.
#[test]
fn flatten_parallel_to_a_plane_shows_the_changed_form() {
    let _guard = lock_gui_runtime();
    let (mut rt, id) = runtime_with("freeformBox", &json!({}));
    flatten_parallel_to_xy(&mut rt, id, [4, 5, 6, 20]);
    assert!(shows_preview(&rt), "{}", rt.status_message());
}

/// Two corners go to the vertices between them and the other corners, and the body has no shape.
#[test]
fn a_change_that_gives_no_body_has_no_preview() {
    let _guard = lock_gui_runtime();
    let (mut rt, id) = runtime_with("freeformBox", &json!({}));
    let before = rt.current_scene.triangles.len();
    flatten_parallel_to_xy(&mut rt, id, [0, 1, 15, 17]);
    let message = rt.status_message();
    assert!(message.contains("No preview"), "{message}");
    assert_eq!(rt.current_scene.triangles.len(), before);
}

fn flatten_parallel_to_xy(rt: &mut Runtime, id: u64, vertices: [usize; 4]) {
    let items = vertices.map(|vertex| format!("freeform/{id}/vertex/{vertex}"));
    rt.start_command("Freeform.Flatten").unwrap();
    select(rt, &items);
    rt.handle_property_panel_event(&PropertyPanelEvent::FieldChanged {
        field_id: "direction".into(),
        value: PanelValue::Choice("Parallel Plane".into()),
    });
    frame(rt);
    assert!(!shows_preview(rt), "no plane is selected");
    select(rt, &["origin/plane/xy".into()]);
}

/// The command line owns the panel of Align Form, thus its selections are not in the shell.
#[test]
fn align_form_shows_the_moved_form_and_follows_flip() {
    let _guard = lock_gui_runtime();
    let (mut rt, id) = runtime_with("freeformBox", &json!({}));
    let before = history(&rt);
    rt.start_command("Freeform.AlignForm").unwrap();
    let mut shown = |field: &str, value: PanelValue| {
        rt.handle_property_panel_event(&PropertyPanelEvent::FieldChanged {
            field_id: field.into(),
            value,
        });
        frame(&mut rt);
        assert_eq!(history(&rt).1, before.1, "the preview adds no undo step");
        shows_preview(&rt).then(|| format!("{:?}", rt.current_scene.triangles))
    };
    let picked = |item: String| PanelValue::Selection(vec![item]);
    let vertex = picked(format!("freeform/{id}/vertex/0"));
    assert_eq!(shown("geometry", vertex), None, "no plane is selected");
    let aligned = shown("target_plane", picked("origin/plane/yz".into()));
    let flipped = shown("flip", PanelValue::Toggle(true));
    assert_ne!(aligned.expect("a preview"), flipped.expect("a preview"));
    rt.handle_property_panel_event(&PropertyPanelEvent::Cancel);
    frame(&mut rt);
    assert!(!shows_preview(&rt));
    assert_eq!(history(&rt), before);
}

/// The view does not draw the vertices of a form, thus a click takes the nearest one (#4405).
#[test]
fn a_click_on_the_form_gives_its_nearest_vertex_to_align_form() {
    let _guard = lock_gui_runtime();
    let (mut rt, id) = runtime_with("freeformBox", &json!({}));
    let camera = json!({"eye": [0, 0, 40], "target": [0, 0, 0], "up": [0, 1, 0], "fov": 0.4});
    call_wire(&mut rt, METHOD_VIEW_SET_CAMERA, camera);
    rt.start_command("Freeform.AlignForm").unwrap();
    frame(&mut rt);
    let mut click = |mode: &str| {
        rt.handle_property_panel_event(&PropertyPanelEvent::FieldChanged {
            field_id: "mode".into(),
            value: PanelValue::Choice(mode.into()),
        });
        let field = rt.field_of_kind(SelectorKind::AnyEntity).expect("Geometry");
        let pixel = rt.view_pixel([0.0; 3]).expect("a pixel of the form");
        rt.items_for_click(&field, pixel).unwrap().expect("an item")
    };
    let vertex = click("Vertex");
    assert_eq!(vertex.len(), 1);
    assert!(
        vertex[0].starts_with(&format!("freeform/{id}/vertex/")),
        "{vertex:?}"
    );
    let other = click("Symmetry Plane");
    assert!(
        !other.iter().any(|item| item.contains("/vertex/")),
        "{other:?}"
    );
}
