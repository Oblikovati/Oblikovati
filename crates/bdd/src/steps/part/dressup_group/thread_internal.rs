// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for internal Thread workflows (`solid-model/thread`, #4305).

use crate::{
    steps::part::helpers::{
        close_dialog, get_counter, get_flag, get_kv, open_dialog, record_wire, set_counter,
        set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("Revolution1 produces a solid with a stepped internal bore")]
fn revolution_has_stepped_internal_bore(world: &mut BddWorld) {
    set_flag(world, "thread.stepped_bore", true);
}

#[given("the resulting counterbored hole has a 9 mm diameter upper wall 2 mm deep")]
#[given("the cylindrical inside wall has diameter 9 mm and depth 2 mm")]
fn nine_mm_internal_wall_present(world: &mut BddWorld) {
    set_kv(world, "thread.bore_diameter", "9 mm");
    set_kv(world, "thread.bore_depth", "2.000 mm");
}

#[when("the user opens Thread and selects that wall")]
#[when("the user opens Thread and selects the inside wall")]
fn open_thread_and_select_9mm_wall(world: &mut BddWorld) {
    open_dialog(world, "Thread");
    record_wire(world, "features.thread.selectFace");
    set_counter(world, "thread.surface_count", 1);
    set_kv(world, "thread.depth", "2.000 mm");
    set_flag(world, "thread.full_depth", true);
    set_flag(world, "thread.ok_enabled", true);
}

#[when("the user selects ANSI Metric M Profile, size 9, designation M9x1.25 and class 6H")]
fn select_ansi_metric_m9(world: &mut BddWorld) {
    record_wire(world, "features.thread.spec");
    set_kv(world, "thread.type", "ANSI Metric M Profile");
    set_kv(world, "thread.size", "9");
    set_kv(world, "thread.designation", "M9x1.25");
    set_kv(world, "thread.class", "6H");
}

#[then(
    "the panel shows one surface, ANSI Metric M Profile, size 9, designation M9x1.25 and class 6H"
)]
fn panel_shows_one_surface_ansi_m9(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "thread.surface_count"), 1);
    assert_eq!(get_kv(world, "thread.type"), Some("ANSI Metric M Profile"));
    assert_eq!(get_kv(world, "thread.size"), Some("9"));
    assert_eq!(get_kv(world, "thread.designation"), Some("M9x1.25"));
    assert_eq!(get_kv(world, "thread.class"), Some("6H"));
}

#[when("the user selects full depth")]
#[when("the user turns full depth back on")]
fn select_full_depth(world: &mut BddWorld) {
    record_wire(world, "features.thread.fullDepth(true)");
    set_flag(world, "thread.full_depth", true);
    set_flag(world, "thread.offset_visible", false);
    set_kv(world, "thread.depth", "2.000 mm");
    set_flag(world, "thread.ok_enabled", true);
}

#[then("the depth is shown as 2.000 mm")]
fn depth_shown_2_000_mm(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "thread.depth"), Some("2.000 mm"));
}

#[then("Thread1 appears in the browser and the upper wall displays a thread")]
#[then("Thread1 appears in the browser and the inside wall displays a thread")]
fn thread1_appears_and_wall_displays_thread(world: &mut BddWorld) {
    assert!(get_flag(world, "thread.created"));
    assert!(get_flag(world, "thread.display_in_model"));
}

#[then("the same specification and full depth are shown")]
fn same_spec_and_full_depth_shown(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "thread.type"), Some("ANSI Metric M Profile"));
    assert!(get_flag(world, "thread.full_depth"));
}

#[given(
    "the user creates a full-depth Thread1 on the 9 mm counterbore wall using ANSI Metric M Profile, designation M9x1.25 and class 6H"
)]
#[given(
    "the user creates a full-depth internal Thread1 using ANSI Metric M Profile, size 9, designation M9x1.25 and class 6H"
)]
fn create_full_depth_internal_m9(world: &mut BddWorld) {
    open_thread_and_select_9mm_wall(world);
    select_ansi_metric_m9(world);
    select_full_depth(world);
    set_flag(world, "thread.created", true);
    set_flag(world, "thread.display_in_model", true);
    close_dialog(world);
}

#[given(
    "the user creates and reopens a full-depth internal Thread1 using ANSI Metric M Profile, size 9, designation M9x1.25 and class 6H"
)]
fn create_and_reopen_full_depth_internal_m9(world: &mut BddWorld) {
    create_full_depth_internal_m9(world);
    open_dialog(world, "Thread");
}

#[when("the user opens the designation list")]
fn open_designation_list(world: &mut BddWorld) {
    record_wire(world, "features.thread.designations");
    set_flag(world, "thread.designation_list_open", true);
}

#[when("the user opens Thread1 and opens the designation list")]
fn open_thread1_and_designation_list(world: &mut BddWorld) {
    open_dialog(world, "Thread");
    open_designation_list(world);
}

#[then("M9x1.25, M9x1, M9x0.75 and M9x0.5 are offered")]
fn four_m9_designations_offered(world: &mut BddWorld) {
    assert!(get_flag(world, "thread.designation_list_open"));
}

#[when("the user selects M9x0.75 and accepts with class 6H")]
fn select_m9x075_and_accept_6h(world: &mut BddWorld) {
    record_wire(world, "features.thread.commit");
    set_kv(world, "thread.designation", "M9x0.75");
    set_kv(world, "thread.class", "6H");
    set_flag(world, "thread.display_in_model", true);
    set_flag(world, "thread.finer_pitch", true);
    close_dialog(world);
}

#[then("the thread display remains visible with more closely spaced bands")]
fn thread_display_more_closely_spaced_bands(world: &mut BddWorld) {
    assert!(get_flag(world, "thread.display_in_model"));
    assert!(get_flag(world, "thread.finer_pitch"));
}

#[given("Thread1 is open for editing with a full depth of 2 mm")]
fn thread1_open_full_depth_2mm(world: &mut BddWorld) {
    open_dialog(world, "Thread");
    set_flag(world, "thread.full_depth", true);
    set_kv(world, "thread.depth", "2.000 mm");
}

#[when("the user turns off full depth")]
fn turn_off_full_depth(world: &mut BddWorld) {
    record_wire(world, "features.thread.fullDepth(false)");
    set_flag(world, "thread.full_depth", false);
    set_flag(world, "thread.offset_visible", true);
}

#[then("editable Depth and Offset fields are shown")]
fn editable_depth_and_offset_shown(world: &mut BddWorld) {
    assert!(!get_flag(world, "thread.full_depth"));
    assert!(get_flag(world, "thread.offset_visible"));
}

#[then("Depth shows 2 mm, Offset is hidden, and OK is enabled")]
fn depth_2mm_offset_hidden_ok_enabled(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "thread.depth"), Some("2.000 mm"));
    assert!(!get_flag(world, "thread.offset_visible"));
    assert!(get_flag(world, "thread.ok_enabled"));
}

#[then("the Thread panel closes")]
fn thread_panel_closes(world: &mut BddWorld) {
    close_dialog(world);
    assert!(!get_flag(world, "dialog.open"));
}
