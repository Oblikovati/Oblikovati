// SPDX-License-Identifier: GPL-2.0-only
//! Dynamic Section and Visual Clip on the live runtime (#4405).
use crate::runtime::DesktopRuntime;
use crate::runtime::tests::{
    call_wire,
    part_panel_picks_tests::{change, frame, runtime_over_box, runtime_over_rectangle},
};
use oblikovati_command_core::PanelValue;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::{Value, json};

type Runtime = DesktopRuntime<MemoryDocumentFiles>;
const COMMAND: &str = "Inspect.DynamicSection";

/// Look down on a box from (0, 0) to (2, 1) that is 0.5 cm high, with the running tool.
fn running(command: &str) -> Runtime {
    let mut rt = runtime_over_box();
    rt.start_command(command).unwrap();
    frame(&mut rt);
    rt
}

fn number(rt: &mut Runtime, field: &str, text: &str) {
    change(rt, field, PanelValue::Expression(text.into()));
    frame(rt);
}

/// X of the planes of the shown sections, without repetition.
fn places(rt: &Runtime) -> Vec<f64> {
    let sections = rt.frame.dynamic_sections.shown.sections.iter();
    let mut places: Vec<f64> = sections.map(|section| section.path[0][0]).collect();
    places.sort_by(f64::total_cmp);
    places.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    places
}

fn assert_places(rt: &Runtime, expected: &[f64]) {
    let places = places(rt);
    let is_same = |(a, b): (&f64, &f64)| (a - b).abs() < 0.01;
    assert!(
        places.len() == expected.len() && places.iter().zip(expected).all(is_same),
        "{places:?}, not {expected:?}"
    );
}

fn pixel(rt: &Runtime, at: [f64; 3]) -> [i32; 2] {
    rt.badge_pixel(at).expect("a place in the view")
}

fn click(rt: &mut Runtime, at: [f64; 3]) {
    let pixel = pixel(rt, at);
    assert!(rt.try_route_section_click(pixel));
    rt.release_section(pixel);
    frame(rt);
}

fn state(rt: &mut Runtime) -> Value {
    call_wire(rt, "dynamicSection.get", json!({}))
}

fn feature_count(rt: &mut Runtime) -> usize {
    let front = rt.workspace.active_document().unwrap();
    front
        .as_part()
        .unwrap()
        .document()
        .features()
        .features()
        .len()
}

#[test]
fn the_tool_cuts_the_visible_bodies_through_their_middle() {
    let _lease = crate::test_context::acquire();
    let mut rt = running(COMMAND);
    assert_places(&rt, &[1.0]);
    assert!(!rt.build_frame_commands().gizmo_lines.is_empty());
    number(&mut rt, "planeCount", "3");
    number(&mut rt, "stepSize", "5 mm");
    assert_places(&rt, &[0.5, 1.0, 1.5]);
    number(&mut rt, "planeCount", "");
    assert_places(&rt, &[0.5, 1.0, 1.5]);
}

#[test]
fn a_click_selects_a_face_and_brings_the_plane_there() {
    let _lease = crate::test_context::acquire();
    let mut rt = running(COMMAND);
    click(&mut rt, [0.5, 0.5, 0.5]);
    assert_places(&rt, &[0.5]);
    let state = state(&mut rt);
    let surfaces = state["surfaces"].as_array().unwrap();
    assert!(
        surfaces.len() == 1 && surfaces[0].get("bodyKey").is_none(),
        "{state}"
    );
}

#[test]
fn a_plane_of_the_browser_and_the_origin_field_put_the_sections() {
    let _lease = crate::test_context::acquire();
    let mut rt = running(COMMAND);
    number(&mut rt, "originX", "15 mm");
    assert_places(&rt, &[1.5]);
    assert!(!rt.take_section_plane_row("sketch:1"));
    assert!(rt.take_section_plane_row("origin/plane/xz"));
    frame(&mut rt);
    let on_plane = state(&mut rt);
    assert_eq!(on_plane["planeRef"], "origin/plane/xz", "{on_plane}");
    assert!(on_plane.get("origin").is_none(), "{on_plane}");
    change(&mut rt, "direction", PanelValue::Choice("X".into()));
    frame(&mut rt);
    assert_places(&rt, &[0.0]);
    assert!(state(&mut rt).get("planeRef").is_none());
}

/// The origin planes are hidden, thus the click finds no plane, and it selects no surface.
#[test]
fn a_click_for_the_plane_field_selects_no_surface() {
    let _lease = crate::test_context::acquire();
    let mut rt = running(COMMAND);
    let surfaces = state(&mut rt)["surfaces"].clone();
    let panel = rt.shell.property_panel_mut();
    panel.set_active_selector(Some("plane".into()));
    click(&mut rt, [0.5, 0.5, 0.5]);
    assert_eq!(state(&mut rt)["surfaces"], surfaces);
}

#[test]
fn the_tool_waits_in_an_empty_part_and_cuts_the_first_body() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_rectangle();
    rt.start_command("Inspect.VisualClip").unwrap();
    frame(&mut rt);
    assert_eq!(rt.status_message(), super::NO_BODY);
    assert_eq!(state(&mut rt)["active"], false);
    change(&mut rt, "visualClip", PanelValue::Toggle(true));
    number(&mut rt, "clipOffset", "2 mm");
    let panel = rt.shell.property_panel().active_spec().expect("a window");
    assert!(panel.disabled_fields.is_empty(), "the clip is on");
    let box_of_rectangle = json!({
        "kind": "extrude", "args": { "sketchIndex": 0, "distance": "5 mm" }
    });
    call_wire(&mut rt, "features.add", box_of_rectangle);
    frame(&mut rt);
    assert_places(&rt, &[1.0]);
    assert_eq!(rt.status_message(), super::PROMPT);
    let clip = state(&mut rt);
    assert_eq!(
        (&clip["visualClip"], &clip["clipOffset"]),
        (&json!(true), &json!("2 mm"))
    );
    assert_eq!(rt.live_clip_planes().len(), 1);
}

#[test]
fn a_click_on_a_visible_plane_gives_the_field_its_plane() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let above = json!({
        "kind": "plane-offset", "refs": ["origin/plane/xy"], "offset": "30 mm"
    });
    let name = call_wire(&mut rt, "workPlanes.create", above)["ref"].clone();
    rt.start_command(COMMAND).unwrap();
    frame(&mut rt);
    let panel = rt.shell.property_panel_mut();
    panel.set_active_selector(Some("plane".into()));
    // A face wins over the inner area of a plane that covers it, thus the click is beside the box.
    click(&mut rt, [2.4, 0.5, 3.0]);
    assert_eq!(state(&mut rt)["planeRef"], name);
    let next = rt.shell.property_panel().active_selector();
    assert_eq!(next, Some("surfaces"), "the next click is for a surface");
}

#[test]
fn a_drag_moves_the_planes_and_the_document_gets_the_last_place_only() {
    let _lease = crate::test_context::acquire();
    let mut rt = running(COMMAND);
    let origin = state(&mut rt)["origin"].clone();
    let press = pixel(&rt, [1.0, 0.5, 0.5]);
    assert!(rt.try_route_section_click(press));
    rt.drag_section(pixel(&rt, [1.3, 0.5, 0.5]));
    frame(&mut rt);
    assert_places(&rt, &[1.3]);
    assert_eq!(state(&mut rt)["origin"], origin);
    let end = pixel(&rt, [1.5, 0.5, 0.5]);
    rt.release_section(end);
    frame(&mut rt);
    assert_places(&rt, &[1.5]);
    assert_ne!(state(&mut rt)["origin"], origin);
}

#[test]
fn a_frame_without_a_change_does_not_cut_again() {
    let _lease = crate::test_context::acquire();
    let mut rt = running(COMMAND);
    rt.frame.dynamic_sections.shown.sections.clear();
    frame(&mut rt);
    assert!(places(&rt).is_empty(), "the last result stays");
    number(&mut rt, "stepSize", "5 mm");
    assert_places(&rt, &[1.0]);
}

#[test]
fn escape_removes_the_sections_and_persistent_sections_become_a_contour() {
    let _lease = crate::test_context::acquire();
    let mut rt = running(COMMAND);
    let before = feature_count(&mut rt);
    rt.escape_active_interaction();
    frame(&mut rt);
    assert_eq!(state(&mut rt)["active"], false);
    assert!(places(&rt).is_empty() && feature_count(&mut rt) == before);
    rt.start_command(COMMAND).unwrap();
    frame(&mut rt);
    click(&mut rt, [0.5, 0.5, 0.5]);
    change(&mut rt, "persistentSections", PanelValue::Toggle(true));
    rt.escape_active_interaction();
    frame(&mut rt);
    assert_eq!(
        feature_count(&mut rt),
        before + 1,
        "{}",
        rt.status_message()
    );
    assert_eq!(state(&mut rt)["active"], false);
}

#[test]
fn visual_clip_hides_one_side_until_the_tool_ends() {
    let _lease = crate::test_context::acquire();
    let mut rt = running(COMMAND);
    rt.start_command("Inspect.VisualClip").unwrap();
    frame(&mut rt);
    assert_places(&rt, &[1.0]);
    assert!(rt.live_clip_planes().is_empty());
    change(&mut rt, "visualClip", PanelValue::Toggle(true));
    frame(&mut rt);
    assert_eq!(rt.live_clip_planes().len(), 1);
    change(&mut rt, "persistentClip", PanelValue::Toggle(true));
    assert!(rt.commit_head_owned_contextual_panel(false));
    frame(&mut rt);
    assert_eq!(rt.live_clip_planes().len(), 1, "the clip is persistent");
    call_wire(&mut rt, "dynamicSection.clear", json!({}));
    frame(&mut rt);
    assert!(rt.live_clip_planes().is_empty());
}

#[test]
fn a_view_along_the_normal_has_no_way_for_the_planes() {
    let ray = oblikovati_viewport::ViewRay {
        origin: [0.0, 0.0, 9.0],
        direction: [0.0, 0.0, -1.0],
    };
    assert_eq!(super::way_along([0.0; 3], [0.0, 0.0, 1.0], &ray), None);
    let part = super::nearest_part([[0, 0], [10, 0]], [5, 3]);
    assert_eq!(part, (0.5, 3.0));
}
