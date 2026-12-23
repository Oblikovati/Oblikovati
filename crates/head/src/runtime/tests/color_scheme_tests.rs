// SPDX-License-Identifier: GPL-2.0-only

//! The active color scheme reaches the frame state and the viewport background (#4308).

use super::{call_wire, sketch_tool_input_tests::open_sketch};
use oblikovati_api::{types::IMAGE_BACKGROUND, wire::METHOD_COLOR_SCHEMES_SET_ACTIVE};
use serde_json::json;

#[test]
fn a_color_scheme_choice_changes_the_background_of_the_window() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    let before = rt.viewport_background().expect("default background");
    call_wire(
        &mut rt,
        METHOD_COLOR_SCHEMES_SET_ACTIVE,
        json!({"name": "Sky"}),
    );
    let sky = rt.viewport_background().expect("Sky background");
    assert_ne!(before, sky);
    let shown = rt
        .build_frame_commands()
        .color_scheme
        .expect("scheme state");
    assert_eq!(shown.background(), sky);
}

#[test]
fn a_background_that_the_window_cannot_draw_is_refused_once() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    let schemes = &mut rt.workspace_mut().preferences_mut().color_schemes;
    schemes.set_background_type(IMAGE_BACKGROUND).expect("mode");
    assert_eq!(rt.viewport_background(), None);
    assert!(
        rt.status_message().contains("image source"),
        "{}",
        rt.status_message()
    );
    rt.status_message = "Ready".into();
    assert_eq!(rt.viewport_background(), None);
    assert_eq!(rt.status_message(), "Ready");
}
