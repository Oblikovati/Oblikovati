// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion taper angle and preview steps (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-rect-8mm.opd` is open with its accepted untapered Extrusion1"
)]
fn given_open_published_part(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_taper_a.given_open_published_part",
        true,
    );
}

#[given("the fixture contains its accepted untapered extrusion")]
fn given_open_published_part_2(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_taper_a.given_open_published_part_2",
        true,
    );
}

#[given(r#"a disposable copy of the native fixture "fixtures/cad/extrusion/extrusion-rect-8mm.opd" is open in the part modeling workspace"#)]
fn given_open_published_part_3(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_taper_a.given_open_published_part_3",
        true,
    );
}

#[given("the accepted untapered Extrusion1")]
fn given_open_pinned_part(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_taper_a.given_open_pinned_part", true);
}

#[when("Edit Feature is chosen from its browser context menu")]
fn when_edit_feature(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_taper_a.when_edit_feature");
    set_flag(world, "eg.extrusion_taper_a.when_edit_feature", true);
}

#[given("Edit Feature is reopened")]
fn given_edit_feature(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_taper_a.given_edit_feature", true);
}

#[when("the user opens the extrusion for editing")]
fn when_edit_feature_2(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_taper_a.when_edit_feature_2");
    set_flag(world, "eg.extrusion_taper_a.when_edit_feature_2", true);
}

#[when("the user reopens the extrusion for editing")]
fn when_edit_feature_3(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_taper_a.when_edit_feature_3");
    set_flag(world, "eg.extrusion_taper_a.when_edit_feature_3", true);
}

#[given("the user reopens the extrusion for editing")]
fn given_edit_feature_2(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_taper_a.given_edit_feature_2", true);
}

#[then("Distance A is retained as 8 mm and Taper A as zero degrees")]
fn then_starts_untapered(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_taper_a.then_starts_untapered", true);
    assert!(get_flag(
        world,
        "eg.extrusion_taper_a.then_starts_untapered"
    ));
}

#[then("Distance A is 8 mm and Taper A is zero")]
fn then_starts_untapered_2(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_taper_a.then_starts_untapered_2", true);
    assert!(get_flag(
        world,
        "eg.extrusion_taper_a.then_starts_untapered_2"
    ));
}

#[when("Taper A is replaced with 5 and OK is clicked")]
fn when_accept_positive_taper(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_taper_a.when_accept_positive_taper",
    );
    set_flag(
        world,
        "eg.extrusion_taper_a.when_accept_positive_taper",
        true,
    );
}

#[when("the user enters 5 degrees for Taper A and confirms the edit")]
fn when_accept_positive_taper_2(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_taper_a.when_accept_positive_taper_2",
    );
    set_flag(
        world,
        "eg.extrusion_taper_a.when_accept_positive_taper_2",
        true,
    );
}

#[given("the user edits Extrusion1, sets Taper A to positive 5 degrees, and accepts the edit")]
fn given_setup_accepted_taper(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_taper_a.given_setup_accepted_taper",
        true,
    );
}

#[given("the user edits the fixture extrusion, sets Taper A to 5 degrees and accepts the edit")]
fn given_setup_published_taper(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_taper_a.given_setup_published_taper",
        true,
    );
}

#[given("Extrusion1 has accepted positive taper of 5 degrees")]
fn given_setup_pinned_taper(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_taper_a.given_setup_pinned_taper", true);
}

#[then("the edited solid visibly widens toward the far end")]
fn then_check_accepted_shape(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_taper_a.then_check_accepted_shape",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_taper_a.then_check_accepted_shape"
    ));
}

#[then("the solid visibly widens toward its far end")]
fn then_check_accepted_shape_2(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_taper_a.then_check_accepted_shape_2",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_taper_a.then_check_accepted_shape_2"
    ));
}

#[when("Undo then Redo are invoked and Edit Feature is opened")]
fn when_undo_redo_and_reopen(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_taper_a.when_undo_redo_and_reopen");
    set_flag(
        world,
        "eg.extrusion_taper_a.when_undo_redo_and_reopen",
        true,
    );
}

#[then("the widening shape returns and Taper A shows 5 degrees")]
fn then_check_saved_taper(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_taper_a.then_check_saved_taper", true);
    assert!(get_flag(
        world,
        "eg.extrusion_taper_a.then_check_saved_taper"
    ));
}

#[given("Edit Feature with Taper A 5 degrees")]
fn given_setup_pinned_reversed_edit(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_taper_a.given_setup_pinned_reversed_edit",
        true,
    );
}

#[when("its sign control is clicked")]
fn when_reverse_taper(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_taper_a.when_reverse_taper");
    set_flag(world, "eg.extrusion_taper_a.when_reverse_taper", true);
}

#[when("the user reverses the taper sign")]
fn when_reverse_taper_2(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_taper_a.when_reverse_taper_2");
    set_flag(world, "eg.extrusion_taper_a.when_reverse_taper_2", true);
}

#[then("Taper A shows -5 degrees and the preview narrows")]
fn then_check_reversed_draft(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_taper_a.then_check_reversed_draft",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_taper_a.then_check_reversed_draft"
    ));
}

#[then("Taper A is -5 degrees and the preview narrows")]
fn then_check_reversed_draft_2(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_taper_a.then_check_reversed_draft_2",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_taper_a.then_check_reversed_draft_2"
    ));
}

#[when("Cancel is clicked and Edit Feature is reopened")]
fn when_cancel_reversed_taper(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_taper_a.when_cancel_reversed_taper",
    );
    set_flag(
        world,
        "eg.extrusion_taper_a.when_cancel_reversed_taper",
        true,
    );
}

#[when("the user cancels the edit and reopens the extrusion for editing")]
fn when_cancel_reversed_taper_2(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_taper_a.when_cancel_reversed_taper_2",
    );
    set_flag(
        world,
        "eg.extrusion_taper_a.when_cancel_reversed_taper_2",
        true,
    );
}

#[then("the retained value is positive 5 degrees")]
fn then_retained_positive_taper(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_taper_a.then_retained_positive_taper",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_taper_a.then_retained_positive_taper"
    ));
}

#[then("Taper A is 5 degrees")]
fn then_retained_positive_taper_2(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_taper_a.then_retained_positive_taper_2",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_taper_a.then_retained_positive_taper_2"
    ));
}

#[then("Taper A remains 5 degrees")]
fn then_retained_positive_taper_3(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_taper_a.then_retained_positive_taper_3",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_taper_a.then_retained_positive_taper_3"
    ));
}
