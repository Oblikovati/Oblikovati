// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/occurrence-enabled` (#4302).

use crate::{
    steps::{
        assembly::helpers::{
            capture_assembly_frame, ensure_assembly_document, get_flag, get_kv, list_occurrences,
            open_assembly_fixture, refresh_assembly_state, set_flag, set_kv,
        },
        shell::open_document_wire,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::OccurrenceInfo;
use std::path::PathBuf;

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

fn assert_occ_dimmed(world: &mut BddWorld, name: &str) {
    let occ = find_occ(world, name);
    assert!(
        occ.visible && !occ.suppressed && !occ.enabled,
        "expected {name:?} visible, unsuppressed, and disabled (dimmed)"
    );
    capture_assembly_frame(world, "occurrence-enabled-dimmed");
}

fn assert_occ_normal(world: &mut BddWorld, name: &str) {
    let occ = find_occ(world, name);
    assert!(
        occ.visible && !occ.suppressed && occ.enabled,
        "expected {name:?} visible, unsuppressed, and enabled"
    );
    capture_assembly_frame(world, "occurrence-enabled-normal");
}

#[given(
    "a disposable working copy of \"fixtures/cad/single-occurrence.oad\" with one enabled visible occurrence is active in the MCAD Software"
)]
fn disposable_single_occurrence_enabled_active(world: &mut BddWorld) {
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
        "expected LayoutComponent:1 enabled and visible"
    );
    set_kv(world, "occ.target", "LayoutComponent:1");
    capture_assembly_frame(world, "occurrence-enabled-baseline");
}

#[given(
    "the saved assembly fixture \"fixtures/cad/suppression-two-occurrences.oad\" is active with two visible overlapping occurrences in the MCAD Software"
)]
fn saved_two_overlapping_occurrences_active(world: &mut BddWorld) {
    open_assembly_fixture(world, SUPPRESSION_TWO_SRC);
    for name in ["LayoutComponent:1", "LayoutComponent:2"] {
        let occ = find_occ(world, name);
        assert!(
            occ.visible && occ.enabled && !occ.suppressed,
            "expected {name:?} enabled and visible"
        );
    }
    set_kv(world, "occ.target", "LayoutComponent:1");
    capture_assembly_frame(world, "occurrence-enabled-two-baseline");
}

#[given(regex = r"^([^\s]+) is visible in the assembly and listed in the browser$")]
fn occurrence_visible_and_listed(world: &mut BddWorld, name: String) {
    ensure_assembly_document(world);
    let occ = find_occ(world, &name);
    assert!(
        occ.visible && !occ.suppressed && occ.enabled,
        "expected {name:?} visible and enabled"
    );
    set_kv(world, "occ.target", name);
}

#[given(regex = r"^([^\s]+) is listed in the assembly browser$")]
fn occurrence_listed_in_assembly_browser(world: &mut BddWorld, name: String) {
    ensure_assembly_document(world);
    let _ = find_occ(world, &name);
    set_kv(world, "occ.target", name);
}

#[given(regex = r"^([^\s]+) and ([^\s]+) are listed in the assembly browser$")]
fn two_occurrences_listed_in_assembly_browser(world: &mut BddWorld, first: String, second: String) {
    ensure_assembly_document(world);
    let _ = find_occ(world, &first);
    let _ = find_occ(world, &second);
    set_kv(world, "occ.target", first);
}

#[when(regex = r"^the user opens the secondary-button menu for the ([^\s]+) browser entry$")]
fn open_secondary_menu_for_browser_entry(world: &mut BddWorld, name: String) {
    ensure_assembly_document(world);
    set_kv(world, "occ.target", name);
    set_flag(world, "occ.menu_open", true);
}

#[when(regex = r"^the user opens the occurrence context menu for ([^\s]+) again$")]
fn reopen_occurrence_context_menu_for_named(world: &mut BddWorld, name: String) {
    ensure_assembly_document(world);
    set_kv(world, "occ.target", name);
    set_flag(world, "occ.menu_open", true);
}

#[then("Enabled is checked in the context menu")]
fn enabled_is_checked_in_context_menu(world: &mut BddWorld) {
    assert!(
        get_flag(world, "occ.menu_open"),
        "expected context menu open"
    );
    let name = target_name(world);
    assert!(
        find_occ(world, &name).enabled,
        "expected Enabled checked for {name:?}"
    );
}

#[then("Enabled has no checkmark")]
fn enabled_has_no_checkmark(world: &mut BddWorld) {
    assert!(
        get_flag(world, "occ.menu_open"),
        "expected context menu open"
    );
    let name = target_name(world);
    assert!(
        !find_occ(world, &name).enabled,
        "expected Enabled unchecked for {name:?}"
    );
}

#[then(regex = r"^([^\s]+) remains listed in the browser$")]
fn occurrence_remains_listed_in_browser(world: &mut BddWorld, name: String) {
    assert!(
        !get_flag(world, "occ.menu_open"),
        "expected context menu closed"
    );
    let _ = find_occ(world, &name);
}

#[then("the component geometry remains visible with a dimmed appearance")]
#[then("its geometry remains visible with a dimmed appearance")]
fn geometry_remains_visible_dimmed(world: &mut BddWorld) {
    assert_occ_dimmed(world, "LayoutComponent:1");
}

#[then("the component geometry returns to its normal shaded appearance")]
#[then("its geometry returns to its normal shaded appearance")]
fn geometry_returns_to_normal_shaded(world: &mut BddWorld) {
    assert_occ_normal(world, "LayoutComponent:1");
}

#[then(regex = r"^([^\s]+) remains listed and visible with dimmed translucent shading$")]
fn occurrence_listed_and_dimmed_translucent(world: &mut BddWorld, name: String) {
    assert!(
        !get_flag(world, "occ.menu_open"),
        "expected context menu closed"
    );
    assert_occ_dimmed(world, &name);
}

#[then(regex = r"^([^\s]+) remains visible with normal shading$")]
#[then(regex = r"^([^\s]+) returns to normal shading$")]
fn occurrence_visible_with_normal_shading(world: &mut BddWorld, name: String) {
    assert_occ_normal(world, &name);
}

#[when("the user reopens the same assembly file")]
fn user_reopens_same_assembly_file(world: &mut BddWorld) {
    if let Some(saved) = get_kv(world, "saving.saved_path").map(PathBuf::from)
        && saved.is_file()
    {
        open_document_wire(world, &saved);
        refresh_assembly_state(world);
        return;
    }
    open_assembly_fixture(world, SINGLE_OCCURRENCE_SRC);
}
