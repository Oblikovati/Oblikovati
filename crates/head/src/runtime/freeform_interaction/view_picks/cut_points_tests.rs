// SPDX-License-Identifier: GPL-2.0-only
//! Places on the edges of a cage for a cut (#4405).
use super::*;
use crate::runtime::{freeform_commands::tests::runtime_over_sheet, tests::lock_gui_runtime};

const EDGE: [[f64; 3]; 3] = [[0.0; 3], [50.0, 0.0, 0.0], [100.0, 0.0, 0.0]];

#[test]
fn a_click_near_an_end_or_the_middle_goes_there() {
    assert_eq!(snapped([3.0, 7.0, 0.0], EDGE, 0.03), Share::End(0));
    assert_eq!(snapped([95.0, 5.0, 0.0], EDGE, 0.95), Share::End(1));
    assert_eq!(snapped([56.0, 2.0, 0.0], EDGE, 0.56), Share::Middle);
    assert_eq!(snapped([70.0, 2.0, 0.0], EDGE, 0.7), Share::Between(0.7));
}

#[test]
fn the_reference_of_an_edge_has_its_form_and_its_number() {
    assert_eq!(feature_and_number("freeform/12/edge/3"), Some((12, 3)));
    assert_eq!(feature_and_number("freeform/12/face/3"), None);
}

#[test]
fn clicks_give_the_cut_a_vertex_a_middle_and_a_place() {
    let _guard = lock_gui_runtime();
    let (mut rt, id) = runtime_over_sheet();
    let mut at = |place: [f64; 3]| {
        let pixel = rt.view_pixel(place).expect("in the view");
        rt.cut_point_at(pixel).unwrap().expect("a cut point")
    };
    let edge = format!("freeform/{id}/edge/");
    let corner = at([0.0; 3]);
    assert!(
        corner.starts_with(&format!("freeform/{id}/vertex/")),
        "{corner}"
    );
    let middle = at([-1.0, 0.0, 0.0]);
    assert!(
        middle.starts_with(&edge) && !middle.contains('@'),
        "{middle}"
    );
    let between = at([1.5, 0.0, 0.0]);
    let share = between.split_once('@').expect("a share").1;
    let share: f64 = share.parse().unwrap();
    assert!((share.min(1.0 - share) - 0.25).abs() < 0.02, "{between}");
}
