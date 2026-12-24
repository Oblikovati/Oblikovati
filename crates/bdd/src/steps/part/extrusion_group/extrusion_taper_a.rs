// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion taper angle and preview steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{
        accept_part_panel, cancel_part_panel, click_part_widget, ensure_live_solid_box,
        open_part_fixture, open_part_panel, undo_part_wire,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-rect-8mm.opd` is open with its accepted untapered Extrusion1"
)]
fn given_open_published_part(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/extrusion/extrusion-rect-8mm.opd");
    open_part_panel(world, "Part.Extrude", "Extrude");
}

#[given("the fixture contains its accepted untapered extrusion")]
fn given_open_published_part_2(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[given(r#"a disposable copy of the native fixture "fixtures/cad/extrusion/extrusion-rect-8mm.opd" is open in the part modeling workspace"#)]
fn given_open_published_part_3(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/extrusion/extrusion-rect-8mm.opd");
    open_part_panel(world, "Part.Extrude", "Extrude");
}

#[given("the accepted untapered Extrusion1")]
fn given_open_pinned_part(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("Edit Feature is chosen from its browser context menu")]
fn when_edit_feature(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[given("Edit Feature is reopened")]
fn given_edit_feature(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Extrude", "Extrude");
}

#[when("the user opens the extrusion for editing")]
fn when_edit_feature_2(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[when("the user reopens the extrusion for editing")]
fn when_edit_feature_3(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[given("the user reopens the extrusion for editing")]
fn given_edit_feature_2(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Extrude", "Extrude");
}

#[then("Distance A is retained as 8 mm and Taper A as zero degrees")]
fn then_starts_untapered(_world: &mut BddWorld) {
    expect::not_implemented("Distance A is retained as 8 mm and Taper A as zero degrees");
}

#[then("Distance A is 8 mm and Taper A is zero")]
fn then_starts_untapered_2(_world: &mut BddWorld) {
    expect::not_implemented("Distance A is 8 mm and Taper A is zero");
}

#[when("Taper A is replaced with 5 and OK is clicked")]
fn when_accept_positive_taper(world: &mut BddWorld) {
    click_part_widget(world, "Taper");
}

#[when("the user enters 5 degrees for Taper A and confirms the edit")]
fn when_accept_positive_taper_2(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[given("the user edits Extrusion1, sets Taper A to positive 5 degrees, and accepts the edit")]
fn given_setup_accepted_taper(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[given("the user edits the fixture extrusion, sets Taper A to 5 degrees and accepts the edit")]
fn given_setup_published_taper(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[given("Extrusion1 has accepted positive taper of 5 degrees")]
fn given_setup_pinned_taper(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[then("the edited solid visibly widens toward the far end")]
fn then_check_accepted_shape(_world: &mut BddWorld) {
    expect::not_implemented("the edited solid visibly widens toward the far end");
}

#[then("the solid visibly widens toward its far end")]
fn then_check_accepted_shape_2(_world: &mut BddWorld) {
    expect::not_implemented("the solid visibly widens toward its far end");
}

#[when("Undo then Redo are invoked and Edit Feature is opened")]
fn when_undo_redo_and_reopen(world: &mut BddWorld) {
    undo_part_wire(world);
}

#[then("the widening shape returns and Taper A shows 5 degrees")]
fn then_check_saved_taper(_world: &mut BddWorld) {
    expect::not_implemented("the widening shape returns and Taper A shows 5 degrees");
}

#[given("Edit Feature with Taper A 5 degrees")]
fn given_setup_pinned_reversed_edit(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("its sign control is clicked")]
fn when_reverse_taper(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[when("the user reverses the taper sign")]
fn when_reverse_taper_2(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("Taper A shows -5 degrees and the preview narrows")]
fn then_check_reversed_draft(_world: &mut BddWorld) {
    expect::not_implemented("Taper A shows -5 degrees and the preview narrows");
}

#[then("Taper A is -5 degrees and the preview narrows")]
fn then_check_reversed_draft_2(_world: &mut BddWorld) {
    expect::not_implemented("Taper A is -5 degrees and the preview narrows");
}

#[when("Cancel is clicked and Edit Feature is reopened")]
fn when_cancel_reversed_taper(world: &mut BddWorld) {
    cancel_part_panel(world);
}

#[when("the user cancels the edit and reopens the extrusion for editing")]
fn when_cancel_reversed_taper_2(world: &mut BddWorld) {
    cancel_part_panel(world);
}

#[then("the retained value is positive 5 degrees")]
fn then_retained_positive_taper(world: &mut BddWorld) {
    expect::text_shown(world, &["Taper A", "5"]);
}

#[then("Taper A is 5 degrees")]
fn then_retained_positive_taper_2(world: &mut BddWorld) {
    expect::text_shown(world, &["Taper A", "5"]);
}

#[then("Taper A remains 5 degrees")]
fn then_retained_positive_taper_3(world: &mut BddWorld) {
    expect::text_shown(world, &["Taper A", "5"]);
}
