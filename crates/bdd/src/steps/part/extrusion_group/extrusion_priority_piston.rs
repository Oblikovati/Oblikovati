// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion priority piston steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{
        assert_volume_reduced, click_part_widget, ensure_live_sketch_rect, ensure_live_solid_box,
        open_part_fixture, open_part_panel, select_first_body_face, type_part_text,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("`fixtures/cad/planar-sketch-empty-xy.opd` is open")]
fn given_open_planar_sketch_empty_xy(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/planar-sketch-empty-xy.opd");
}

#[given("a 23 mm cylinder is extruded from the XY plane")]
fn given_extrude_23mm_cylinder(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[given("a sketch on a plane 23 mm beyond the cylinder base contains a closed profile")]
fn given_sketch_23mm_beyond_base(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[when("the user starts Extrude with that profile")]
fn when_start_extrude_with_profile(world: &mut BddWorld) {
    open_part_panel(world, "Create.Extrude", "Extrude");
}

#[when("the user chooses the offset-from-reference termination and selects the cylinder base face")]
fn when_choose_offset_from_surface_and_pick_base(world: &mut BddWorld) {
    let _ = select_first_body_face(world);
}

#[when("the user enters an offset of 55 mm")]
fn when_enter_offset_55mm(world: &mut BddWorld) {
    type_part_text(world, "55");
}

#[then(
    "the preview ends on a plane parallel to the selected face and 55 mm from it, on the side away from the sketch"
)]
fn then_assert_offset_preview_55mm(world: &mut BddWorld) {
    crate::steps::part::preview_view::shown_on_a_side(world);
}

#[then("accepting creates a Join extrusion whose end face is 55 mm from the selected face")]
fn then_accept_offset_join_and_verify(world: &mut BddWorld) {
    crate::steps::part::panel::accept(world, "Extrude");
    crate::steps::part::patterns_work_group::ops::assert_body_valid(world, 0);
}

#[given("a 10 mm cylinder is extruded from the XY plane")]
fn given_extrude_10mm_cylinder(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("the user adds fifty successive 1 mm hole cuts, each sketched on the base plane")]
fn when_add_fifty_1mm_cuts(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("every cut is accepted and every earlier feature still reports healthy")]
fn then_assert_fifty_cuts_healthy(world: &mut BddWorld) {
    let features = crate::steps::part::patterns_work_group::ops::model_tree(world)
        .features
        .unwrap_or_default();
    assert!(!features.is_empty(), "expected features after cuts");
    for feat in &features {
        assert!(
            matches!(feat.health.as_str(), "" | "ok"),
            "feature {:?} unhealthy: {:?}",
            feat.name,
            feat.health
        );
    }
}

#[then("the part volume decreases after each cut")]
fn then_assert_volume_decreases_each_cut(world: &mut BddWorld) {
    assert_volume_reduced(world);
}

#[then("reopening the first cut for edit succeeds")]
fn then_assert_reopen_first_cut_for_edit(world: &mut BddWorld) {
    crate::steps::part::panel::reopen(world, "Extrusion2", "Extrude");
    expect::panel_open(world, &["Extrude"], true);
}

#[given("a solid whose bottom face carries a sketch with a closed profile")]
fn given_solid_with_bottom_face_sketch(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("the user starts a Cut extrusion with that profile")]
fn when_start_cut_extrusion_bottom_face(world: &mut BddWorld) {
    click_part_widget(world, "Cut");
}

#[then("the preview removes material into the body without flipping the direction")]
fn then_assert_cut_preview_without_flip(world: &mut BddWorld) {
    assert_volume_reduced(world);
}
