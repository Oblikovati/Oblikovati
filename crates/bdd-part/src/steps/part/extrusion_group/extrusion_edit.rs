// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion property editing and preview visibility steps (#4305).

use super::extrude_ops::{FIRST, TAPER, one_solid, reopen};
use crate::{
    steps::{
        expect,
        part::{
            panel, preview_view,
            shared::{
                assert_widget_disabled, ensure_live_solid_box, open_part_fixture, open_part_panel,
            },
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "`fixtures/cad/extrusion/extrusion-rect-20mm.opd` is open with Extrusion1 and one solid body"
)]
fn given_open_part(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/extrusion/extrusion-rect-20mm.opd");
    expect::browser_rows(world, &[FIRST], true);
    one_solid(world, 24.0);
}

#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-rect-20mm.opd` is open with Edit Feature active for Extrusion1"
)]
fn given_start_published_edit(world: &mut BddWorld) {
    given_open_part(world);
    reopen(world, FIRST);
}

#[given("Edit Feature is open for the captured solid extrusion")]
fn given_start_pinned_edit(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Create.Extrude", "Extrude");
}

#[when("the user double-clicks Extrusion1 in the model browser")]
fn when_double_click_feature(world: &mut BddWorld) {
    reopen(world, FIRST);
}

#[then("the Extrusion panel restores 1 Profile from 1 Sketch Plane")]
fn then_input_restored(world: &mut BddWorld) {
    panel::field_holds(world, "Profiles", "1");
    panel::field_holds(world, "Extent", "Distance");
    panel::field_holds(world, "Distance", "20 mm");
}

#[then("Distance A is 20 mm and a body name is displayed")]
fn then_output_restored(world: &mut BddWorld) {
    panel::field_holds(world, "Distance", "20 mm");
    // The field is below the edge of a small panel until the panel scrolls to it.
    panel::field_holds(world, "Body Name", "Solid1");
}

#[then("Match Shape is visible and disabled")]
fn then_fixed_shape(world: &mut BddWorld) {
    panel::reveal(world, "Match Shape");
    assert_widget_disabled(world, "Match Shape");
}

#[then("Taper A is 0 degrees with Match Shape checked and disabled")]
fn then_fixed_shape_and_taper(world: &mut BddWorld) {
    panel::field_holds(world, TAPER, "0 deg");
    then_fixed_shape(world);
    expect::widget_checked(world, &["Match Shape"], true);
}

#[then("a 20 mm viewport preview appears")]
fn then_depth_preview(world: &mut BddWorld) {
    preview_view::shown_on_a_side(world);
    panel::field_holds(world, "Distance", "20 mm");
}

#[then("the panel closes and the committed solid remains unchanged")]
fn then_solid_is_unchanged(world: &mut BddWorld) {
    expect::dialog_open(world, false);
    one_solid(world, 24.0);
}

#[given("a valid feature is being edited and its Properties breadcrumb offers preview visibility")]
fn given_edit_with_preview(world: &mut BddWorld) {
    let _ = crate::steps::part::shared::ensure_live_sketch_rect(world);
    crate::steps::part::preset_ops::open_draft(world, "Extrude");
}

#[when("the user hides the preview using that control")]
fn when_hide_preview(world: &mut BddWorld) {
    panel::press(world, "Preview", "check box");
}

#[then("the feature preview disappears while the input selections and values remain displayed")]
fn then_assert_hidden(world: &mut BddWorld) {
    expect::panel_open(world, &["Extrude"], true);
    expect::widget_checked(world, &["Preview"], false);
    expect::field_value(world, "Profiles", "1 (min 1)");
}

#[when("the user shows the preview again")]
fn when_show_preview(world: &mut BddWorld) {
    panel::press(world, "Preview", "check box");
}

#[then("it returns using the same definition")]
fn then_assert_preview(world: &mut BddWorld) {
    expect::widget_checked(world, &["Preview"], true);
    preview_view::shown_on_a_side(world);
}
