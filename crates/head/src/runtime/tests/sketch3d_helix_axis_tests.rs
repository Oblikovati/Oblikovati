// SPDX-License-Identifier: GPL-2.0-only
//! The finished curve of Helical Curve goes along the clicked axis (#4430).

use super::{super::part_panel_picks_tests::runtime_over_box, start};

#[test]
fn the_finished_helix_is_on_the_clicked_axis() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    start(&mut rt, "Sketch3D.HelicalCurve");
    for at in [[1.0, 0.0, 0.0], [3.0, 0.0, 0.0], [1.0, 0.0, 2.0]] {
        rt.handle_sketch3d_viewport_pick("", at).expect("pick");
    }
    rt.commit_sketch3d_panel(false).expect("commit");
    let part = rt.workspace().active_document().and_then(|it| it.as_part());
    let sketches = part.expect("part").document().sketches().spatial_sketches();
    let helix = &sketches[0].helices()[0];
    assert_eq!(helix.axis_start, [1.0, 0.0, 0.0]);
    assert_eq!(helix.axis_end, [2.0, 0.0, 0.0]);
    assert_eq!(helix.start_point, [1.0, 0.0, 0.5]);
}
