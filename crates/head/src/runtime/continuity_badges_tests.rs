// SPDX-License-Identifier: GPL-2.0-only
//! Edge Continuity Badges on the live runtime (#4405).
use crate::runtime::DesktopRuntime;
use crate::runtime::tests::{
    call_wire,
    part_panel_picks_tests::{change, frame, runtime_over_rectangle},
};
use oblikovati_command_core::PanelValue;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;
const BADGES: &str = "Inspect.EdgeContinuityBadges";

/// Add a strip that is 1 cm wide. It goes up with `slope` from its left side.
fn add_strip(rt: &mut Runtime, x0: f64, slope: f64) {
    let row = |y: f64| [0.0, 0.5, 1.0].map(|x| [x0 + x, y, x * slope]);
    let curves = json!({ "uCurves": [row(0.0), row(0.5), row(1.0)] });
    let add = json!({ "kind": "networkSurface", "args": curves });
    call_wire(rt, "features.add", add);
}

fn labels(rt: &Runtime) -> Vec<String> {
    let lines = rt.build_frame_commands().gizmo_lines.into_iter();
    let labels = lines.map(|(_, _, label)| label);
    labels.filter(|label| !label.is_empty()).collect()
}

fn request(rt: &mut Runtime, level: &str) {
    change(rt, "requested", PanelValue::Choice(level.into()));
    frame(rt);
}

#[test]
fn the_badges_follow_the_model_and_the_requested_continuity() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_rectangle();
    add_strip(&mut rt, 0.0, 0.0);
    rt.start_command(BADGES).unwrap();
    assert_eq!(rt.status_message(), "No shared edges within tolerance");
    add_strip(&mut rt, 1.0, 3.0_f64.to_radians().tan());
    frame(&mut rt);
    assert_eq!(labels(&rt)[0], "misses G2: 3.00 deg");
    request(&mut rt, "G0");
    assert_eq!(labels(&rt), ["G0 met"]);
    // OK keeps the badges, and the same command again removes them.
    assert!(rt.commit_head_owned_contextual_panel(false));
    frame(&mut rt);
    assert_eq!(labels(&rt), ["G0 met"]);
    rt.start_command(BADGES).unwrap();
    frame(&mut rt);
    assert!(labels(&rt).is_empty());
}

#[test]
fn cancel_removes_the_badges() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_rectangle();
    add_strip(&mut rt, 0.0, 0.0);
    add_strip(&mut rt, 1.0, 0.0);
    rt.start_command(BADGES).unwrap();
    frame(&mut rt);
    request(&mut rt, "G1");
    assert_eq!(labels(&rt), ["G1 met (G2)"]);
    assert!(rt.cancel_head_contextual_panel());
    frame(&mut rt);
    assert!(labels(&rt).is_empty());
}
