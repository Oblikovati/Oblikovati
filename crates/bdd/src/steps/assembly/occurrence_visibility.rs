// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/occurrence-visibility` (#4302).

use crate::{
    steps::assembly::helpers::{
        capture_assembly_frame, get_flag, get_kv, list_occurrences, open_assembly_fixture,
        record_wire, refresh_assembly_state, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{OccurrenceInfo, SetVisibleOccurrenceArgs};

const SINGLE_OCCURRENCE_SRC: &str = "fixtures/cad/single-occurrence.oad";
const SUPPRESSION_TWO_SRC: &str = "fixtures/cad/suppression-two-occurrences.oad";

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

fn assert_occ_hidden(world: &mut BddWorld, name: &str) {
    assert!(
        !get_flag(world, "occ.menu_open"),
        "expected context menu closed"
    );
    let occ = find_occ(world, name);
    assert!(
        !occ.visible && !occ.suppressed,
        "expected {name:?} hidden and unsuppressed"
    );
    capture_assembly_frame(world, "occurrence-visibility-hidden");
}

fn assert_occ_visible(world: &mut BddWorld, name: &str) {
    assert!(
        !get_flag(world, "occ.menu_open"),
        "expected context menu closed"
    );
    let occ = find_occ(world, name);
    assert!(
        occ.visible && !occ.suppressed,
        "expected {name:?} visible and unsuppressed"
    );
    capture_assembly_frame(world, "occurrence-visibility-visible");
}

#[given(
    "a disposable working copy of \"fixtures/cad/single-occurrence.oad\" with one visible occurrence is active in the MCAD Software"
)]
fn disposable_single_occurrence_visible_active(world: &mut BddWorld) {
    let staged = world
        .copy_pinned_fixture(SINGLE_OCCURRENCE_SRC)
        .expect("stage single-occurrence.oad");
    set_kv(
        world,
        "saving.saved_path",
        staged.to_string_lossy().into_owned(),
    );
    open_assembly_fixture(world, SINGLE_OCCURRENCE_SRC);
    let occ = find_occ(world, "LayoutComponent:1");
    assert!(
        occ.visible && occ.enabled && !occ.suppressed,
        "expected LayoutComponent:1 visible and enabled"
    );
    set_kv(world, "occ.target", "LayoutComponent:1");
    capture_assembly_frame(world, "occurrence-visibility-single-baseline");
}

#[given(
    "the saved assembly fixture \"fixtures/cad/suppression-two-occurrences.oad\" is active in the MCAD Software with two visible overlapping occurrences"
)]
fn saved_two_overlapping_occurrences_visibility_active(world: &mut BddWorld) {
    open_assembly_fixture(world, SUPPRESSION_TWO_SRC);
    for name in ["LayoutComponent:1", "LayoutComponent:2"] {
        let occ = find_occ(world, name);
        assert!(
            occ.visible && occ.enabled && !occ.suppressed,
            "expected {name:?} visible and enabled"
        );
    }
    set_kv(world, "occ.target", "LayoutComponent:1");
    capture_assembly_frame(world, "occurrence-visibility-two-baseline");
}

#[when("the user clicks Visibility")]
fn user_clicks_visibility(world: &mut BddWorld) {
    let name = target_name(world);
    let occ = find_occ(world, &name);
    record_wire(world, "assembly.setVisible");
    let _ =
        world
            .client()
            .expect("wire client")
            .assembly()
            .set_visible(&SetVisibleOccurrenceArgs {
                id: occ.id,
                visible: !occ.visible,
            });
    refresh_assembly_state(world);
    set_flag(world, "occ.menu_open", false);
}

#[then("Visibility is not checked in the context menu")]
#[then("Visibility has no checkmark")]
fn visibility_is_not_checked_in_context_menu(world: &mut BddWorld) {
    assert!(
        get_flag(world, "occ.menu_open"),
        "expected context menu open"
    );
    let name = target_name(world);
    assert!(
        !find_occ(world, &name).visible,
        "expected Visibility unchecked for {name:?}"
    );
}

#[then(regex = r"^the shaded geometry for ([^\s]+) is hidden in the viewport$")]
fn shaded_geometry_for_occurrence_is_hidden(world: &mut BddWorld, name: String) {
    assert_occ_hidden(world, &name);
}

#[then("its shaded geometry is hidden in the viewport")]
#[then("its shaded geometry remains hidden in the viewport")]
fn its_shaded_geometry_is_hidden(world: &mut BddWorld) {
    assert_occ_hidden(world, "LayoutComponent:1");
}

#[then(regex = r"^the shaded geometry for ([^\s]+) is visible in the viewport$")]
fn shaded_geometry_for_occurrence_is_visible(world: &mut BddWorld, name: String) {
    assert_occ_visible(world, &name);
}

#[then("its shaded geometry is visible in the viewport")]
fn its_shaded_geometry_is_visible(world: &mut BddWorld) {
    assert_occ_visible(world, "LayoutComponent:1");
}

#[then("both occurrence geometries are visible with normal shading")]
fn both_occurrence_geometries_visible_with_normal_shading(world: &mut BddWorld) {
    assert!(
        !get_flag(world, "occ.menu_open"),
        "expected context menu closed"
    );
    for name in ["LayoutComponent:1", "LayoutComponent:2"] {
        let occ = find_occ(world, name);
        assert!(
            occ.visible && occ.enabled && !occ.suppressed,
            "expected {name:?} visible with normal shading"
        );
    }
    capture_assembly_frame(world, "occurrence-visibility-both-restored");
}
