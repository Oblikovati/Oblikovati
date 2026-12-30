// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/occurrence-suppression` (#4302).

use crate::{
    steps::{
        assembly::helpers::{
            assert_widget_absent, capture_assembly_frame, click_widget_live, find_occ, target_name,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{then, when};

#[then("Suppress has no checkmark")]
fn suppress_has_no_checkmark(world: &mut BddWorld) {
    expect::widget_checked(world, &["Suppress"], false);
}

#[then("the Suppression notice opens")]
#[then("the Suppression notice opens again")]
fn suppression_notice_opens(world: &mut BddWorld) {
    expect::panel_open(world, &["Suppression"], true);
    world.assembly.active_dialog = Some("Suppression".into());
}

#[then("the notice says suppressed components do not participate in the Bill of Materials")]
fn notice_says_suppressed_excluded_from_bom(world: &mut BddWorld) {
    let notice = "Suppressed components do not participate in the Bill of Materials";
    expect::text_shown(world, &[notice]);
}

#[then("the notice shows \"Always show this message\"")]
fn notice_shows_always_show_this_message(world: &mut BddWorld) {
    expect::text_shown(world, &["Always show this message"]);
}

#[when("the user accepts the Suppression notice")]
fn user_accepts_suppression_notice(world: &mut BddWorld) {
    click_widget_live(world, "OK");
    world.assembly.active_dialog = None;
}

#[then("the notice closes")]
fn notice_closes(world: &mut BddWorld) {
    expect::panel_open(world, &["Suppression"], false);
}

#[then("the browser entry appears dimmed")]
fn browser_entry_appears_dimmed(world: &mut BddWorld) {
    let name = target_name(world);
    assert!(
        find_occ(world, &name).suppressed,
        "expected {name:?} suppressed and dimmed in browser"
    );
}

#[then(regex = r"^the shaded geometry for ([^\s]+) is absent from the viewport$")]
fn shaded_geometry_for_occurrence_is_absent(world: &mut BddWorld, name: String) {
    assert_widget_absent(world, "Open File Location");
    assert!(
        find_occ(world, &name).suppressed,
        "expected {name:?} suppressed with geometry absent"
    );
    capture_assembly_frame(world, "occurrence-suppression-absent");
}
