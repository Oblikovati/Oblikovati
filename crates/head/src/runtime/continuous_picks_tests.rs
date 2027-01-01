// SPDX-License-Identifier: GPL-2.0-only
use crate::runtime::{
    DesktopRuntime,
    tests::{
        call_wire,
        part_panel_picks_tests::{click_at, frame, pixel_at, runtime_over_rectangle, selection},
    },
};
use oblikovati_api::wire::METHOD_FEATURES_ADD;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

const HEIGHTS: [f64; 4] = [0.2, 0.4, 0.6, 0.8];

/// Four lines in the direction X below the open Skin or Network Surface panel.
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
    let mut rt = runtime_with_lines("Surface.Skin");
    click(&mut rt, 0);
    click(&mut rt, 1);
    assert_eq!((skins(&rt), selection(&rt, "uCurves").len()), (0, 2));
    click(&mut rt, 2);
    assert_eq!((skins(&rt), selection(&rt, "uCurves").len()), (1, 1));
}

#[test]
fn a_click_that_adds_puts_a_third_section_into_the_skin() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_lines("Surface.Skin");
    for (line, y) in HEIGHTS.into_iter().take(3).enumerate() {
        let place = pixel_at(&rt, [0.7, y]);
        assert!(rt.try_route_panel_click(place, line > 0));
    }
    assert_eq!((skins(&rt), selection(&rt, "uCurves").len()), (0, 3));
}

#[test]
fn a_network_surface_takes_all_plain_clicks() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_lines("Surface.NetworkSurface");
    for line in 0..4 {
        click(&mut rt, line);
    }
    assert_eq!((skins(&rt), selection(&rt, "uCurves").len()), (0, 4));
}

/// Before the correction only an edge of a body was a section.
#[test]
fn the_lines_of_a_sketch_are_sections_of_a_skin() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_rectangle();
    rt.start_command("Surface.Skin").unwrap();
    frame(&mut rt);
    for y in [0.0, 1.0] {
        click_at(&mut rt, [0.7, y]);
    }
    let picked = selection(&rt, "uCurves");
    let of_sketch = |item: &String| item.starts_with("sketch:") && item.contains("/entity/");
    assert!(
        picked.len() == 2 && picked.iter().all(of_sketch),
        "{picked:?}"
    );
}
