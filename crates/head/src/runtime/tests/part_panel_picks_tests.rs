// SPDX-License-Identifier: GPL-2.0-only
//! A click in the viewport selects the item at the cursor for the open Part panel (#4308).

use super::{author_extruded_part, call_wire};
use crate::runtime::DesktopRuntime;
use oblikovati_api::{types::ORTHOGRAPHIC_PROJECTION, wire::*};
use oblikovati_command_core::PanelValue;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;
const EXTENT: [u32; 2] = [1280, 800];

fn frame(rt: &mut Runtime) {
    rt.step_frame(EXTENT, [1.0, 1.0], 1.0 / 60.0).unwrap();
}

/// Look down on a box from (0, 0) to (2, 1) that is 0.5 cm high; (1, 0.5) is in the centre.
fn runtime_over_box() -> Runtime {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    author_extruded_part(&mut rt, "Picks", "5 mm");
    look_down(&mut rt);
    rt
}

fn look_down(rt: &mut Runtime) {
    frame(rt);
    let view = json!({
        "eye": [1, 0.5, 20], "target": [1, 0.5, 0], "up": [0, 1, 0], "fov": 0.5,
        "projection": ORTHOGRAPHIC_PROJECTION.0,
    });
    call_wire(rt, METHOD_VIEW_SET_CAMERA, view);
    frame(rt);
}

/// Click at a position of the XY plane, in centimeters.
fn click_at(rt: &mut Runtime, [x, y]: [f64; 2]) {
    let pixels = f64::from(EXTENT[1]) / rt.current_camera().scale;
    let at = [640.0 + (x - 1.0) * pixels, 400.0 - (y - 0.5) * pixels];
    let [x, y] = at.map(|value| value.round() as i32);
    let click = json!({"x": x, "y": y, "button": "left"});
    call_wire(rt, METHOD_VIEWPORT_CLICK, click);
    frame(rt);
}

fn selection(rt: &Runtime, field: &str) -> Vec<String> {
    let tool = rt.workspace().repl().active_tool().expect("tool");
    match tool.commit_values().get(field) {
        Some(PanelValue::Selection(items)) => items.clone(),
        _ => Vec::new(),
    }
}

fn start(rt: &mut Runtime, command: &str) {
    call_wire(rt, METHOD_COMMANDS_EXECUTE, json!({"id": command}));
    let prompt = rt.active_part_prompt().expect("panel");
    assert_eq!(
        rt.status_message(),
        prompt,
        "the prompt tells what to select"
    );
    frame(rt);
}

#[test]
fn a_fillet_takes_the_edge_at_the_cursor_and_ok_makes_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    start(&mut rt, "Modify.Fillet");
    click_at(&mut rt, [1.0, 0.5]);
    assert!(selection(&rt, "edges").is_empty(), "a face is not an edge");
    assert!(
        rt.status_message().contains("no edge"),
        "{}",
        rt.status_message()
    );
    click_at(&mut rt, [1.0, 0.0]);
    let front = selection(&rt, "edges");
    click_at(&mut rt, [2.0, 0.5]);
    let both = selection(&rt, "edges");
    assert_eq!((front.len(), both.len()), (1, 2), "{both:?}");
    assert_eq!(front[0], both[0]);
    assert_ne!(both[0], both[1]);
    // A second click on an edge removes it.
    click_at(&mut rt, [2.0, 0.5]);
    assert_eq!(selection(&rt, "edges"), front);
    let field = json!("1 mm");
    let value = PanelValue::Expression(field.as_str().unwrap().into());
    rt.handle_property_panel_event(&oblikovati_gui::PropertyPanelEvent::FieldChanged {
        field_id: "radius".into(),
        value,
    });
    rt.commit_part_panel(false).unwrap();
    let features = call_wire(&mut rt, METHOD_FEATURES_LIST, json!({}));
    assert!(
        features.to_string().to_lowercase().contains("fillet"),
        "{features}"
    );
}

#[test]
fn a_click_beside_the_model_selects_nothing() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    start(&mut rt, "Modify.Shell");
    click_at(&mut rt, [4.0, 0.5]);
    assert!(selection(&rt, "remove_faces").is_empty());
    assert!(
        rt.status_message().contains("no face"),
        "{}",
        rt.status_message()
    );
    click_at(&mut rt, [1.0, 0.5]);
    let picked = selection(&rt, "remove_faces");
    assert!(
        picked.len() == 1 && picked[0].starts_with("face:"),
        "{picked:?}"
    );
}

#[test]
fn an_extrude_takes_the_profile_under_the_cursor() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    start(&mut rt, "Part.Extrude");
    click_at(&mut rt, [3.0, 0.5]);
    assert!(selection(&rt, "profiles").is_empty());
    click_at(&mut rt, [0.5, 0.5]);
    let picked = selection(&rt, "profiles");
    assert!(
        picked.len() == 1 && picked[0].ends_with("/profile/0"),
        "{picked:?}"
    );
}

#[test]
fn a_click_for_a_panel_without_a_tool_tells_that_it_is_not_available() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    start(&mut rt, "Part.Coil");
    click_at(&mut rt, [1.0, 0.5]);
    assert!(
        rt.status_message().contains("no FeatureSlice"),
        "{}",
        rt.status_message()
    );
}
