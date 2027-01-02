// SPDX-License-Identifier: GPL-2.0-only
//! A curve without a face is drawn, fitted, and selected in the view (#4405).
use super::{
    call_wire,
    part_panel_picks_tests::{click_at, frame, runtime_over_box},
};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::{METHOD_BODY_SET_VISIBLE, METHOD_FEATURES_ADD};
use oblikovati_viewport::ViewportDatumAxis;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

/// A line beside the box, which goes from (0, 0) to (2, 1).
const LINE: [[f64; 3]; 2] = [[0.0, -0.5, 0.0], [2.0, -0.5, 0.0]];

fn add_line(rt: &mut Runtime) {
    let args = json!({"shape": "line", "points": LINE});
    let line = json!({"kind": "keypointCurve", "args": args});
    call_wire(rt, METHOD_FEATURES_ADD, line);
    frame(rt);
}

fn lines(rt: &mut Runtime) -> Vec<ViewportDatumAxis> {
    rt.take_work_overlay().expect("a new overlay").lines
}

#[test]
fn a_curve_is_drawn_as_a_full_line_until_it_is_hidden() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    add_line(&mut rt);
    let drawn = lines(&mut rt);
    let [line] = drawn.as_slice() else {
        panic!("expected one straight line, got {drawn:?}");
    };
    assert_eq!(line.endpoints, LINE);
    assert!(line.selected, "a line with dashes looks like a work axis");
    assert!(rt.take_work_overlay().is_none(), "nothing changed");
    let hide = json!({"bodyIndex": 1, "visible": false});
    call_wire(&mut rt, METHOD_BODY_SET_VISIBLE, hide);
    frame(&mut rt);
    assert_eq!(lines(&mut rt), []);
}

#[test]
fn a_click_selects_a_curve() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    add_line(&mut rt);
    click_at(&mut rt, [1.0, -0.5]);
    let [item] = rt.selected_model_items() else {
        panic!("expected one item, got {:?}", rt.selected_model_items());
    };
    assert!(item.starts_with("edge:"), "{item}");
}

#[test]
fn zoom_all_shows_a_curve_that_is_far_from_the_solids() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let args = json!({"shape": "line", "points": [[0.0, 0.0, 0.0], [100.0, 0.0, 0.0]]});
    let line = json!({"kind": "keypointCurve", "args": args});
    call_wire(&mut rt, METHOD_FEATURES_ADD, line);
    frame(&mut rt);
    rt.show_all();
    let scale = rt.workspace.camera().frustum_bounds().0;
    assert!(scale > 20.0, "a view of {scale} cm does not show 100 cm");
}
