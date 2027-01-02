// SPDX-License-Identifier: GPL-2.0-only
use super::ContinuousPicks;
use crate::runtime::{
    DesktopRuntime,
    tests::{
        call_wire,
        part_panel_picks_tests::{
            click_at, frame, look_down, pixel_at, runtime_over_rectangle, selection,
        },
    },
};
use oblikovati_api::wire::METHOD_FEATURES_ADD;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

const HEIGHTS: [f64; 4] = [0.2, 0.4, 0.6, 0.8];

/// Four lines in the direction X below the open panel of Loft or Network Surface.
fn runtime_with_lines(command: &str) -> DesktopRuntime<MemoryDocumentFiles> {
    let mut rt = runtime_over_rectangle();
    for y in HEIGHTS {
        let args = json!({"points": [[0.2, y, 0], [1.8, y, 0]], "degree": 1});
        let line = json!({"kind": "cvCurve", "args": args});
        call_wire(&mut rt, METHOD_FEATURES_ADD, line);
    }
    rt.start_command(command).unwrap();
    frame(&mut rt);
    rt
}

fn click(rt: &mut DesktopRuntime<MemoryDocumentFiles>, line: usize) {
    click_at(rt, [0.7, HEIGHTS[line]]);
}

fn skins(rt: &DesktopRuntime<MemoryDocumentFiles>) -> usize {
    let part = rt.workspace().active_document().unwrap().as_part().unwrap();
    let features = part.document().features().features();
    features.len() - HEIGHTS.len()
}

#[test]
fn a_third_plain_click_makes_the_skin_and_starts_the_next_one() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_lines("Create.Loft");
    click(&mut rt, 0);
    click(&mut rt, 1);
    assert_eq!((skins(&rt), selection(&rt, "sections").len()), (0, 2));
    click(&mut rt, 2);
    assert_eq!((skins(&rt), selection(&rt, "sections").len()), (1, 1));
}

#[test]
fn a_click_that_adds_puts_a_third_section_into_the_skin() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_lines("Create.Loft");
    for (line, y) in HEIGHTS.into_iter().take(3).enumerate() {
        let place = pixel_at(&rt, [0.7, y]);
        assert!(rt.try_route_panel_click(place, line > 0));
    }
    assert_eq!((skins(&rt), selection(&rt, "sections").len()), (0, 3));
}

/// The next pick goes to the other direction, and no click makes a surface.
#[test]
fn a_network_surface_takes_all_plain_clicks() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_lines("Surface.NetworkSurface");
    for line in 0..4 {
        click(&mut rt, line);
    }
    let counts = ["uCurves", "vCurves"].map(|field| selection(&rt, field).len());
    assert_eq!((skins(&rt), counts), (0, [2, 2]));
}

fn add_sketch_line(rt: &mut DesktopRuntime<MemoryDocumentFiles>, y: f64) {
    let sketch = json!({ "plane": "XY" });
    let index = call_wire(rt, "sketch.create", sketch)["sketchIndex"].clone();
    let line = json!({
        "sketchIndex": index, "kind": "line", "points": [[0.2, y], [1.8, y]]
    });
    call_wire(rt, "sketch.addEntity", line);
    call_wire(rt, "sketch.exitEdit", json!({}));
}

/// An old add-in starts the command with the name from before Loft and Skin became one. Before the
/// correction only an edge of a body was a section.
#[test]
fn the_open_lines_of_sketches_are_sections_of_a_skin() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_rectangle();
    for y in [0.3, 0.7] {
        add_sketch_line(&mut rt, y);
    }
    look_down(&mut rt);
    rt.start_command("Surface.Skin").unwrap();
    frame(&mut rt);
    for y in [0.3, 0.7] {
        click_at(&mut rt, [0.7, y]);
    }
    let picked = selection(&rt, "sections");
    let of_sketch = |item: &String| item.starts_with("sketch:") && item.contains("/entity/");
    assert!(
        picked.len() == 2 && picked.iter().all(of_sketch),
        "{picked:?}"
    );
}

#[test]
fn a_loft_through_profiles_does_not_continue_after_two_picks() {
    let mut picks = ContinuousPicks::default();
    picks.note_command("Create.Loft");
    let items = |kind: &str| ["1", "2"].map(|at| format!("sketch:{at}/{kind}/0"));
    assert!(picks.is_complete("sections", &items("entity")));
    assert!(!picks.is_complete("sections", &items("profile")));
}
