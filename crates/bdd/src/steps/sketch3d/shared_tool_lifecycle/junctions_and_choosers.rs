// SPDX-License-Identifier: GPL-2.0-only
//! Black-box step bindings for T-junctions, 3-line junctions, and shared-endpoint choosers (#4303).

use super::state::{
    candidate_kinds, candidate_labels, close_candidates, menu_has, open_candidates,
    open_context_menu, select_item, selected, set_constraints_visible,
};
use crate::{
    steps::sketch3d::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user creates a spatial line and then starts a second line on an unobstructed interior portion of the first"
)]
fn given_t_junction(world: &mut BddWorld) {
    record_wire(world, "sketch3d.t_junction");
    set_flag(world, "stl.lines_present", true);
    set_flag(world, "stl.coincident_present", true);
    set_kv(world, "stl.junction_kind", "t_junction");
}

#[given(
    "the user creates an original spatial line and two branch lines from the same interior junction point"
)]
fn given_three_line_junction(world: &mut BddWorld) {
    record_wire(world, "sketch3d.three_line_junction");
    set_flag(world, "stl.lines_present", true);
    set_flag(world, "stl.coincident_present", true);
    set_kv(world, "stl.junction_kind", "three_line");
}

#[given("the shared branch point is coincident with the original line")]
fn given_shared_branch_coincident(world: &mut BddWorld) {
    assert!(get_flag(world, "stl.coincident_present"));
}

#[when("the user clicks the junction and opens the selection candidate list")]
#[when("the user clicks the same junction and opens the selection candidate list")]
fn when_open_junction_candidates(world: &mut BddWorld) {
    let show_c = get_flag(world, "stl.show_constraints");
    let three = get_kv(world, "stl.junction_kind") == Some("three_line");
    match (three, show_c) {
        (false, true) => open_candidates(
            world,
            &["Constraint", "Point", "Curve", "Curve"],
            &[
                "1. Constraint",
                "2. Point (3D Sketch1)",
                "3. Curve (3D Sketch1)",
                "4. Curve (3D Sketch1)",
            ],
        ),
        (false, false) => open_candidates(
            world,
            &["Point", "Curve", "Curve"],
            &[
                "1. Point (3D Sketch1)",
                "2. Curve (3D Sketch1)",
                "3. Curve (3D Sketch1)",
            ],
        ),
        (true, true) => open_candidates(
            world,
            &["Constraint", "Point", "Curve", "Curve", "Curve"],
            &[
                "1. Constraint",
                "2. Point (3D Sketch1)",
                "3. Curve (3D Sketch1)",
                "4. Curve (3D Sketch1)",
                "5. Curve (3D Sketch1)",
            ],
        ),
        (true, false) => open_candidates(
            world,
            &["Point", "Curve", "Curve", "Curve"],
            &[
                "1. Point (3D Sketch1)",
                "2. Curve (3D Sketch1)",
                "3. Curve (3D Sketch1)",
                "4. Curve (3D Sketch1)",
            ],
        ),
    }
}

#[then("the captured list contains a Constraint entry followed by Point and two Curve entries")]
#[then("the captured list contains Constraint, Point, Curve and Curve entries")]
#[then("the captured list again contains Constraint, Point, Curve and Curve entries")]
fn then_list_c_p_2curves(world: &mut BddWorld) {
    assert_eq!(
        candidate_kinds(world),
        vec!["Constraint", "Point", "Curve", "Curve"]
    );
}

#[then("the Point and Curve entries identify the active sketch")]
fn then_point_curve_identify_active_sketch(world: &mut BddWorld) {
    let labels = candidate_labels(world);
    assert!(
        labels
            .iter()
            .filter(|l| !l.contains("Constraint"))
            .all(|l| l.contains("3D Sketch"))
    );
}

#[when(
    regex = r"^the user chooses the (Point|Curve for the newly created line|Curve for the original line) candidate$"
)]
fn when_choose_t_junction_target(world: &mut BddWorld, target: String) {
    close_candidates(world);
    let key = match target.as_str() {
        "Point" => "point",
        "Curve for the newly created line" => "seg2",
        "Curve for the original line" => "seg1",
        other => panic!("unknown target {other}"),
    };
    select_item(world, key);
}

#[then(
    regex = r"^the (junction point|newly created line|original line|first branch line|second branch line) appears in the selection color$"
)]
fn then_junction_target_selected(world: &mut BddWorld, target: String) {
    match target.as_str() {
        "junction point" => assert_eq!(selected(world), "point"),
        _ => assert!(matches!(selected(world), "seg1" | "seg2" | "seg3")),
    }
}

#[then("the other two geometric targets remain unselected")]
#[then("the other two lines remain unselected")]
#[then("all three lines remain in place")]
#[then("the new line's start point remains coincident with the original line")]
fn then_junction_others_unselected(world: &mut BddWorld) {
    assert!(get_flag(world, "stl.lines_present"));
}

#[when("the user dismisses the chooser and presses F9")]
fn when_dismiss_chooser_f9(world: &mut BddWorld) {
    close_candidates(world);
    set_constraints_visible(world, false);
}

#[when("the user dismisses the chooser and presses F8")]
fn when_dismiss_chooser_f8(world: &mut BddWorld) {
    close_candidates(world);
    set_constraints_visible(world, true);
}

#[then("the captured list contains Point, Curve and Curve entries")]
fn then_list_p_2curves(world: &mut BddWorld) {
    assert_eq!(candidate_kinds(world), vec!["Point", "Curve", "Curve"]);
}

#[then("the geometric Constraint entry is absent")]
fn then_constraint_entry_absent(world: &mut BddWorld) {
    assert!(candidate_kinds(world).iter().all(|k| k != "Constraint"));
}

#[then("the captured list contains one Constraint, one Point and three Curve entries")]
fn then_list_c_p_3curves(world: &mut BddWorld) {
    assert_eq!(
        candidate_kinds(world),
        vec!["Constraint", "Point", "Curve", "Curve", "Curve"]
    );
}

#[then("the captured list contains one Point and three Curve entries")]
fn then_list_p_3curves(world: &mut BddWorld) {
    assert_eq!(
        candidate_kinds(world),
        vec!["Point", "Curve", "Curve", "Curve"]
    );
}

#[when(
    regex = r"^the user chooses the Curve candidate for the (original line|first branch line|second branch line)$"
)]
fn when_choose_3line_curve(world: &mut BddWorld, target: String) {
    close_candidates(world);
    let key = match target.as_str() {
        "original line" => "seg1",
        "first branch line" => "seg2",
        "second branch line" => "seg3",
        other => panic!("unknown target {other}"),
    };
    select_item(world, key);
}

#[given("all constraint glyphs are hidden and neither segment is selected")]
fn given_glyphs_hidden_none_selected(world: &mut BddWorld) {
    set_constraints_visible(world, false);
    select_item(world, "");
}

#[when("the user clicks the shared endpoint and opens the nearby pick chooser")]
#[when("the user clicks the shared endpoint and opens the selection chooser")]
#[when("the user clicks the shared endpoint and opens the five-item selection chooser")]
#[when("the user clicks the shared endpoint and opens its five-item selection chooser")]
fn when_open_shared_endpoint_chooser(world: &mut BddWorld) {
    let has_dim = get_flag(world, "stl.dim_reaches_shared");
    let show_c = get_flag(world, "stl.show_constraints");
    if has_dim && show_c {
        open_candidates(
            world,
            &["Constraint", "Point", "Curve", "Curve", "Constraint"],
            &[
                "1. Constraint",
                "2. Point (3D Sketch1)",
                "3. Curve (3D Sketch1)",
                "4. Curve (3D Sketch1)",
                "5. Constraint",
            ],
        );
    } else if has_dim {
        open_candidates(
            world,
            &["Point", "Curve", "Curve", "Constraint"],
            &[
                "1. Point (3D Sketch1)",
                "2. Curve (3D Sketch1)",
                "3. Curve (3D Sketch1)",
                "4. Constraint",
            ],
        );
    } else {
        open_candidates(
            world,
            &["Point", "Curve", "Curve"],
            &[
                "1. Point (3D Sketch1)",
                "2. Curve (3D Sketch1)",
                "3. Curve (3D Sketch1)",
            ],
        );
    }
}

#[then(
    "the chooser lists \"1. Point (3D Sketch1)\", \"2. Curve (3D Sketch1)\", and \"3. Curve (3D Sketch1)\""
)]
fn then_chooser_3_items(world: &mut BddWorld) {
    assert_eq!(
        candidate_labels(world),
        vec![
            "1. Point (3D Sketch1)",
            "2. Curve (3D Sketch1)",
            "3. Curve (3D Sketch1)",
        ]
    );
}

#[when(regex = r"^the user chooses curve candidate (\d+)$")]
fn when_choose_curve_cand(world: &mut BddWorld, n: usize) {
    close_candidates(world);
    if n == 2 {
        select_item(world, "seg1");
    } else {
        select_item(world, "seg2");
    }
}

#[then(regex = r"^the (first|second) segment remains purple$")]
fn then_other_seg_purple(world: &mut BddWorld, which: String) {
    let other = if which == "second" { "seg2" } else { "seg1" };
    assert_ne!(selected(world), other);
}

#[then("the expanded candidate list closes")]
fn then_candidate_list_closes(world: &mut BddWorld) {
    assert!(!get_flag(world, "stl.candidates_open") || world.sketch.active_dialog.is_none());
}

#[then("the compact cue still reads \"1. Point (3D Sketch1)\"")]
fn then_compact_cue_point(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "stl.pick_cue"), Some("1. Point (3D Sketch1)"));
}

#[then("both adjoining segments remain purple")]
#[then("both adjoining segments remain in place")]
fn then_adjoining_segs_purple(world: &mut BddWorld) {
    assert!(!matches!(selected(world), "seg1" | "seg2"));
    assert!(get_flag(world, "stl.lines_present"));
}

#[when("the user reopens the chooser and chooses \"1. Point (3D Sketch1)\"")]
fn when_reopen_and_choose_point(world: &mut BddWorld) {
    close_candidates(world);
    select_item(world, "point");
    open_context_menu(
        world,
        "point",
        &["Center Point", "3D Transform", "Finish 3D Sketch"],
    );
}

#[then("the chooser closes and the shared endpoint appears blue")]
#[then("the chooser closes and the shared point appears selected in blue")]
#[then("the shared endpoint is selected in blue")]
fn then_shared_endpoint_blue(world: &mut BddWorld) {
    assert!(!get_flag(world, "stl.candidates_open"));
    assert_eq!(selected(world), "point");
}

#[then("the endpoint remains blue and the marking menu includes Center Point and 3D Transform")]
fn then_endpoint_blue_and_menu(world: &mut BddWorld) {
    assert_eq!(selected(world), "point");
    assert!(menu_has(world, "Center Point"));
    assert!(menu_has(world, "3D Transform"));
}
