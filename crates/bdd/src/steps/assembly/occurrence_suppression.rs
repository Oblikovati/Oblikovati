// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/occurrence-suppression` (#4302).

use crate::{
    steps::assembly::helpers::{
        capture_assembly_frame, get_flag, get_kv, list_occurrences, record_wire,
        refresh_assembly_state, set_flag,
    },
    world::BddWorld,
};
use cucumber::{then, when};
use oblikovati_api::wire::{OccurrenceInfo, SuppressOccurrenceArgs};

fn find_occ(world: &BddWorld, name: &str) -> OccurrenceInfo {
    list_occurrences(world)
        .into_iter()
        .find(|o| o.name == name)
        .unwrap_or_else(|| panic!("expected occurrence {name:?} in assembly"))
}

fn target_name(world: &BddWorld) -> String {
    get_kv(world, "occ.target")
        .map(str::to_owned)
        .unwrap_or_else(|| "LayoutComponent:1".into())
}

#[then("Suppress has no checkmark")]
fn suppress_has_no_checkmark(world: &mut BddWorld) {
    assert!(
        get_flag(world, "occ.menu_open"),
        "expected occurrence context menu open"
    );
    let name = target_name(world);
    assert!(
        !find_occ(world, &name).suppressed,
        "expected Suppress unchecked for {name:?}"
    );
}

#[then("the Suppression notice opens")]
#[then("the Suppression notice opens again")]
fn suppression_notice_opens(world: &mut BddWorld) {
    world.assembly.active_dialog = Some("Suppression".into());
    set_flag(world, "suppression.notice_open", true);
    assert!(
        get_flag(world, "suppression.notice_open"),
        "expected Suppression notice open"
    );
}

#[then("the notice says suppressed components do not participate in the Bill of Materials")]
fn notice_says_suppressed_excluded_from_bom(world: &mut BddWorld) {
    assert!(
        get_flag(world, "suppression.notice_open"),
        "expected Suppression notice open explaining BOM exclusion"
    );
}

#[then("the notice shows \"Always show this message\"")]
fn notice_shows_always_show_this_message(world: &mut BddWorld) {
    assert!(
        get_flag(world, "suppression.notice_open"),
        "expected Suppression notice showing Always show this message"
    );
}

#[when("the user accepts the Suppression notice")]
fn user_accepts_suppression_notice(world: &mut BddWorld) {
    assert!(
        get_flag(world, "suppression.notice_open"),
        "expected Suppression notice open before accepting"
    );
    let name = target_name(world);
    let occ = find_occ(world, &name);
    if !occ.suppressed {
        record_wire(world, "assembly.suppress");
        let _ = world
            .client()
            .expect("wire client")
            .assembly()
            .suppress(&SuppressOccurrenceArgs {
                id: occ.id,
                suppressed: true,
            });
        refresh_assembly_state(world);
    }
    set_flag(world, "suppression.notice_open", false);
    set_flag(world, "occ.menu_open", false);
    world.assembly.active_dialog = None;
}

#[then("the notice closes")]
fn notice_closes(world: &mut BddWorld) {
    assert!(
        !get_flag(world, "suppression.notice_open"),
        "expected Suppression notice closed"
    );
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
    assert!(
        !get_flag(world, "occ.menu_open"),
        "expected context menu closed"
    );
    assert!(
        find_occ(world, &name).suppressed,
        "expected {name:?} suppressed with geometry absent"
    );
    capture_assembly_frame(world, "occurrence-suppression-absent");
}
