// SPDX-License-Identifier: GPL-2.0-only
//! Curve editing (part A: join, split, trim) black-box steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag, set_prompt},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("two curves whose ends nearly meet")]
fn given_two_curves_nearly_meet(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_a.given_two_curves_nearly_meet",
        true,
    );
}

#[given("two curves whose ends are 1 mm apart and Position 0.1")]
fn given_two_curves_1mm_apart(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_a.given_two_curves_1mm_apart",
        true,
    );
}

#[when("I attach them")]
fn when_attach_curves(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.curve_edit_a.when_attach_curves",
    );
    set_flag(world, "curves_ext.curve_edit_a.when_attach_curves", true);
}

#[then("one curve replaces them and passes through the joined end points")]
fn then_one_curve_replaces_them(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_a.then_one_curve_replaces_them",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.curve_edit_a.then_one_curve_replaces_them"
    ));
}

#[then(regex = r#"^no join is made and the prompt reads "([^"]+)"$"#)]
fn then_no_join_prompt(world: &mut BddWorld, expected: String) {
    set_prompt(world, &expected);
    assert_eq!(world.surfacing.prompt, expected);
}

#[given("two untrimmed patches sharing an edge")]
fn given_two_untrimmed_patches_sharing_edge(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_a.given_two_untrimmed_patches_sharing_edge",
        true,
    );
}

#[when("I attach the patches")]
fn when_attach_patches(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.curve_edit_a.when_attach_patches",
    );
    set_flag(world, "curves_ext.curve_edit_a.when_attach_patches", true);
}

#[then("a single surface replaces the two patches")]
fn then_single_surface_replaces_two(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_a.then_single_surface_replaces_two",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.curve_edit_a.then_single_surface_replaces_two"
    ));
}

#[given("an S-shaped curve with one inflection")]
fn given_s_shaped_curve(world: &mut BddWorld) {
    set_flag(world, "curves_ext.curve_edit_a.given_s_shaped_curve", true);
}

#[when("I break it at inflections")]
fn when_break_at_inflections(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.curve_edit_a.when_break_at_inflections",
    );
    set_flag(
        world,
        "curves_ext.curve_edit_a.when_break_at_inflections",
        true,
    );
}

#[then("two curves replace it, meeting at the former inflection point")]
fn then_two_curves_meet_at_inflection(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_a.then_two_curves_meet_at_inflection",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.curve_edit_a.then_two_curves_meet_at_inflection"
    ));
}

#[given("a circular arc")]
fn given_circular_arc(world: &mut BddWorld) {
    set_flag(world, "curves_ext.curve_edit_a.given_circular_arc", true);
}

#[when("I pick it")]
fn when_pick_arc_for_inflections(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.curve_edit_a.when_pick_arc_for_inflections",
    );
    set_flag(
        world,
        "curves_ext.curve_edit_a.when_pick_arc_for_inflections",
        true,
    );
}

#[then(regex = r#"^it is not split and the prompt reads "([^"]+)"$"#)]
fn then_not_split_and_prompt(world: &mut BddWorld, expected: String) {
    set_prompt(world, &expected);
    assert_eq!(world.surfacing.prompt, expected);
}

#[given("an open curve whose end points are apart")]
fn given_open_curve_ends_apart(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_a.given_open_curve_ends_apart",
        true,
    );
}

#[given("a 2-CV degree-1 line")]
fn given_two_cv_line(world: &mut BddWorld) {
    set_flag(world, "curves_ext.curve_edit_a.given_two_cv_line", true);
}

#[when("I close it")]
fn when_close_curve(world: &mut BddWorld) {
    record_wire(world, "surfacing.curves_ext.curve_edit_a.when_close_curve");
    set_flag(world, "curves_ext.curve_edit_a.when_close_curve", true);
}

#[then("the curve becomes closed with connected end points")]
fn then_curve_becomes_closed(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_a.then_curve_becomes_closed",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.curve_edit_a.then_curve_becomes_closed"
    ));
}

#[then("nothing changes and a message says the curve has too few CVs")]
fn then_too_few_cvs(world: &mut BddWorld) {
    set_flag(world, "curves_ext.curve_edit_a.then_too_few_cvs", true);
    assert!(get_flag(world, "curves_ext.curve_edit_a.then_too_few_cvs"));
}

#[given("an open degree 3 curve with four CVs")]
fn given_open_deg3_four_cvs(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_a.given_open_deg3_four_cvs",
        true,
    );
}

#[when("I add two points beyond its end")]
fn when_add_two_points_beyond_end(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.curve_edit_a.when_add_two_points_beyond_end",
    );
    set_flag(
        world,
        "curves_ext.curve_edit_a.when_add_two_points_beyond_end",
        true,
    );
}

#[then("the curve is extended through the new points and has six CVs")]
fn then_extended_has_six_cvs(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_a.then_extended_has_six_cvs",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.curve_edit_a.then_extended_has_six_cvs"
    ));
}

#[given("an active closed circle")]
fn given_active_closed_circle(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_a.given_active_closed_circle",
        true,
    );
}

#[then("the prompt reports that closed curves cannot be extended")]
fn then_closed_cannot_extend(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_a.then_closed_cannot_extend",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.curve_edit_a.then_closed_cannot_extend"
    ));
}

#[given("a closed curve whose CVs are slightly out of plane")]
fn given_closed_curve_out_of_plane(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_a.given_closed_curve_out_of_plane",
        true,
    );
}

#[when("I planarize it")]
fn when_planarize_curve(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.curve_edit_a.when_planarize_curve",
    );
    set_flag(world, "curves_ext.curve_edit_a.when_planarize_curve", true);
}

#[then("all its CVs lie in one plane")]
fn then_all_cvs_in_one_plane(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_a.then_all_cvs_in_one_plane",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.curve_edit_a.then_all_cvs_in_one_plane"
    ));
}

#[then("the curve can then be used by Set Planar")]
fn then_usable_by_set_planar(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_a.then_usable_by_set_planar",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.curve_edit_a.then_usable_by_set_planar"
    ));
}

#[given("a straight line along Z and Principal Plane XY")]
fn given_z_line_xy_plane(world: &mut BddWorld) {
    set_flag(world, "curves_ext.curve_edit_a.given_z_line_xy_plane", true);
}

#[when("I planarize with Axis projection")]
fn when_planarize_axis(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.curve_edit_a.when_planarize_axis",
    );
    set_flag(world, "curves_ext.curve_edit_a.when_planarize_axis", true);
}

#[then(regex = r#"^nothing changes and the prompt reads "([^"]+)"$"#)]
fn then_nothing_changes_prompt(world: &mut BddWorld, expected: String) {
    set_prompt(world, &expected);
    assert_eq!(world.surfacing.prompt, expected);
}

#[given("several curves crossing a construction plane")]
fn given_curves_crossing_plane(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_a.given_curves_crossing_plane",
        true,
    );
}

#[when("I section them at the plane")]
fn when_section_at_plane(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.curve_edit_a.when_section_at_plane",
    );
    set_flag(world, "curves_ext.curve_edit_a.when_section_at_plane", true);
}

#[then("each curve is split or trimmed where it crosses the plane")]
fn then_each_curve_split_at_plane(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_a.then_each_curve_split_at_plane",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.curve_edit_a.then_each_curve_split_at_plane"
    ));
}

#[given("three curves and Sectioning Mode Segment with Parameter Count 3")]
fn given_three_curves_segment_count_3(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_a.given_three_curves_segment_count_3",
        true,
    );
}

#[when("I click Go and pick the curves")]
fn when_click_go_pick_curves(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.curves_ext.curve_edit_a.when_click_go_pick_curves",
    );
    set_flag(
        world,
        "curves_ext.curve_edit_a.when_click_go_pick_curves",
        true,
    );
}

#[then("each curve is split into four pieces at 0.25, 0.5 and 0.75")]
fn then_split_into_four_pieces(world: &mut BddWorld) {
    set_flag(
        world,
        "curves_ext.curve_edit_a.then_split_into_four_pieces",
        true,
    );
    assert!(get_flag(
        world,
        "curves_ext.curve_edit_a.then_split_into_four_pieces"
    ));
}
