// SPDX-License-Identifier: GPL-2.0-only
//! Place Tool on the live runtime (#4405).
use super::*;
use crate::runtime::tests::{
    call_wire,
    part_panel_picks_tests::{click_at, frame, runtime_over_box, selection},
};
use oblikovati_api::types::WORK_POINT_POSITION;
use oblikovati_command_core::PanelValue;
use serde_json::json;

/// The only body is the object. The last To point ends the tool, and a work point gives its place.
#[test]
fn clicks_on_points_place_a_body() {
    let mut rt = runtime_over_box();
    let target = json!({ "kind": WORK_POINT_POSITION.0, "at": [1.5, 0.75, 1.0] });
    call_wire(&mut rt, "workPoints.create", target);
    frame(&mut rt);
    rt.start_command(COMMAND).unwrap();
    frame(&mut rt);
    click_at(&mut rt, [1.0, 0.5]);
    assert_eq!(selection(&rt, "object").len(), 1, "{}", rt.status_message);
    click_at(&mut rt, [0.0, 0.0]);
    assert_eq!(selection(&rt, FROM), ["0,0,0.5"], "{}", rt.status_message);
    rt.apply_panel_field_change("next", PanelValue::Toggle(true));
    frame(&mut rt);
    click_at(&mut rt, [1.5, 0.75]);
    assert!(!rt.places_an_object(), "{}", rt.status_message);
    let part = rt.workspace().active_document().unwrap().as_part().unwrap();
    assert_eq!(
        part.document().features().features().last().unwrap().name(),
        "Move1"
    );
}

/// A plane gives all three points, thus it replaces the point that was there.
#[test]
fn work_planes_are_the_source_and_the_target() {
    let mut rt = runtime_over_box();
    let plane = json!({
        "kind": "plane-offset", "refs": ["origin/plane/xy"], "offset": "20 mm"
    });
    call_wire(&mut rt, "workPlanes.create", plane);
    frame(&mut rt);
    rt.start_command(COMMAND).unwrap();
    frame(&mut rt);
    click_at(&mut rt, [1.0, 0.5]);
    click_at(&mut rt, [0.0, 0.0]);
    rt.offer_row_to_panel("origin/plane/xy").unwrap();
    assert_eq!(
        selection(&rt, FROM),
        ["0,0,0", "1,0,0", "0,1,0"],
        "{}",
        rt.status_message
    );
    rt.apply_panel_field_change("next", PanelValue::Toggle(true));
    frame(&mut rt);
    let part = rt.workspace().active_document().unwrap().as_part().unwrap();
    let plane = part.document().features().features().last().unwrap().id();
    rt.offer_row_to_panel(&format!("feature:{}", plane.0))
        .unwrap();
    assert!(!rt.places_an_object(), "{}", rt.status_message);
    let range = call_wire(&mut rt, "body.rangeBox", json!({ "bodyIndex": 0 }));
    let top = range["max"][2].as_f64().unwrap();
    assert!((top - 2.5).abs() < 1e-6, "{range}"); // tol:test
}
