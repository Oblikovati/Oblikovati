// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion taper angle and preview steps (#4305, #4424).

use super::extrude_ops::{
    BLOCK_CM3, FIRST, TAPER, TITLE, accept, edit_from_menu, keep_preview, one_solid,
    preview_changed, reopen, undo_and_redo,
};
use crate::{
    steps::{
        expect,
        part::{panel, shared::open_part_fixture},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

/// The volume of the block when each side goes out by 5 degrees over the depth (cm³).
fn widened_cm3() -> f64 {
    let (depth, out) = (0.8, 0.8 * 5.0_f64.to_radians().tan());
    let area = |share: f64| (4.0 + 2.0 * out * share) * (3.0 + 2.0 * out * share);
    depth / 6.0 * (area(0.0) + 4.0 * area(0.5) + area(1.0))
}

#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-rect-8mm.opd` is open with its accepted untapered Extrusion1"
)]
#[given(
    r#"a disposable copy of the native fixture "fixtures/cad/extrusion/extrusion-rect-8mm.opd" is open in the part modeling workspace"#
)]
fn given_open_published_part(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/extrusion/extrusion-rect-8mm.opd");
    one_solid(world, BLOCK_CM3);
}

#[given("the fixture contains its accepted untapered extrusion")]
#[given("the accepted untapered Extrusion1")]
fn given_untapered_extrusion(world: &mut BddWorld) {
    expect::browser_rows(world, &[FIRST], true);
    one_solid(world, BLOCK_CM3);
}

#[when("Edit Feature is chosen from its browser context menu")]
fn when_edit_feature(world: &mut BddWorld) {
    edit_from_menu(world, FIRST);
}

#[given("Edit Feature is reopened")]
#[given("the user reopens the extrusion for editing")]
#[when("the user opens the extrusion for editing")]
#[when("the user reopens the extrusion for editing")]
fn edit_feature(world: &mut BddWorld) {
    reopen(world, FIRST);
}

#[then("Distance A is retained as 8 mm and Taper A as zero degrees")]
#[then("Distance A is 8 mm and Taper A is zero")]
fn then_starts_untapered(world: &mut BddWorld) {
    panel::field_holds(world, "Distance", "8 mm");
    panel::field_holds(world, TAPER, "0 deg");
}

#[when("Taper A is replaced with 5 and OK is clicked")]
#[when("the user enters 5 degrees for Taper A and confirms the edit")]
fn when_accept_positive_taper(world: &mut BddWorld) {
    panel::enter(world, TAPER, "5 deg");
    accept(world, FIRST);
}

#[given("the user edits Extrusion1, sets Taper A to positive 5 degrees, and accepts the edit")]
#[given("the user edits the fixture extrusion, sets Taper A to 5 degrees and accepts the edit")]
#[given("Extrusion1 has accepted positive taper of 5 degrees")]
fn given_accepted_taper(world: &mut BddWorld) {
    reopen(world, FIRST);
    when_accept_positive_taper(world);
    then_check_accepted_shape(world);
}

#[then("the edited solid visibly widens toward the far end")]
#[then("the solid visibly widens toward its far end")]
fn then_check_accepted_shape(world: &mut BddWorld) {
    one_solid(world, widened_cm3());
}

#[when("Undo then Redo are invoked and Edit Feature is opened")]
fn when_undo_redo_and_reopen(world: &mut BddWorld) {
    undo_and_redo(world, |world| one_solid(world, BLOCK_CM3));
    reopen(world, FIRST);
}

#[then("the widening shape returns and Taper A shows 5 degrees")]
fn then_check_saved_taper(world: &mut BddWorld) {
    one_solid(world, widened_cm3());
    panel::field_holds(world, TAPER, "5 deg");
}

#[given("Edit Feature with Taper A 5 degrees")]
fn given_setup_pinned_reversed_edit(world: &mut BddWorld) {
    reopen(world, FIRST);
    panel::enter(world, TAPER, "5 deg");
}

#[when("its sign control is clicked")]
#[when("the user reverses the taper sign")]
fn when_reverse_taper(world: &mut BddWorld) {
    keep_preview(world);
    panel::press(world, "Reverse Taper", "button");
}

#[then("Taper A shows -5 degrees and the preview narrows")]
#[then("Taper A is -5 degrees and the preview narrows")]
fn then_check_reversed_draft(world: &mut BddWorld) {
    panel::field_holds(world, TAPER, "-5 deg");
    preview_changed(world);
}

#[when("Cancel is clicked and Edit Feature is reopened")]
#[when("the user cancels the edit and reopens the extrusion for editing")]
fn when_cancel_reversed_taper(world: &mut BddWorld) {
    panel::cancel(world, TITLE);
    reopen(world, FIRST);
}

#[then("the retained value is positive 5 degrees")]
#[then("Taper A is 5 degrees")]
#[then("Taper A remains 5 degrees")]
fn then_retained_positive_taper(world: &mut BddWorld) {
    panel::field_holds(world, TAPER, "5 deg");
}
