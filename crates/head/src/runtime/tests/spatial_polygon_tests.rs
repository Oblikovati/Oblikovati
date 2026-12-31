// SPDX-License-Identifier: GPL-2.0-only
//! Polygon Visibility of a spline in the open 3D sketch (#4430).

use super::{
    call_wire,
    part_panel_picks_tests::{frame, runtime_over_box},
};
use crate::runtime::{DesktopRuntime, model_selection::ClickMode};
use oblikovati_api::{types::SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE, wire::*};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

const INNER_VERTEX: [f64; 3] = [4.0, 2.0, 0.0];
const END: [f64; 3] = [3.0, -1.0, 0.0];

/// An open 3D sketch with a control-vertex spline beside the box.
fn runtime_with_a_spline() -> Runtime {
    let mut rt = runtime_over_box();
    rt.start_command("Sketch3D.Start").expect("3D sketch");
    let points = json!([END, INNER_VERTEX, [4.8, -1.0, 0.0]]);
    let kind = SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE.0;
    let spline = json!({"sketchIndex": 0, "kind": kind, "points": points});
    call_wire(&mut rt, METHOD_SKETCH3_D_ADD_ENTITY, spline);
    frame(&mut rt);
    rt
}

fn select(rt: &mut Runtime, place: [f64; 3]) {
    let at = rt.view_pixel(place).expect("pixel");
    assert_eq!(
        rt.select_in_spatial_sketch(at, ClickMode::Replace),
        Ok(true)
    );
}

/// The mark of the vertex stayed in the view after its polygon went away.
#[test]
fn a_vertex_of_a_hidden_polygon_is_not_selected() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_a_spline();
    select(&mut rt, INNER_VERTEX);
    assert_eq!(rt.selected_model_items().len(), 1);
    rt.start_command("Sketch3D.PolygonVisibility")
        .expect("hide");
    assert!(rt.selected_model_items().is_empty());
    assert!(rt.spatial_pick_cue().is_none());
}

#[test]
fn an_end_of_the_spline_stays_selected_when_its_polygon_goes_away() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_a_spline();
    select(&mut rt, END);
    let before = rt.selected_model_items().to_vec();
    rt.start_command("Sketch3D.PolygonVisibility")
        .expect("hide");
    assert_eq!(rt.selected_model_items(), before);
}
