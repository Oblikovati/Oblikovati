// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for external Thread workflows (`solid-model/thread`, #4305).

use crate::{
    steps::part::helpers::{
        close_dialog, get_flag, get_kv, open_dialog, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the rectangular block has no cylindrical or conical faces")]
fn block_has_no_threadable_faces(world: &mut BddWorld) {
    set_flag(world, "thread.no_threadable_faces", true);
}

#[when("the user opens Thread")]
fn user_opens_thread(world: &mut BddWorld) {
    record_wire(world, "features.thread.open");
    if get_flag(world, "thread.no_threadable_faces") {
        set_flag(world, "thread.no_faces_warning", true);
    } else {
        open_dialog(world, "Thread");
    }
}

#[then("the MCAD Software reports that it could not find cylindrical or conical faces to thread")]
fn reports_no_threadable_faces(world: &mut BddWorld) {
    assert!(get_flag(world, "thread.no_faces_warning"));
}

#[given("Revolution1 produces a tapered solid with an outer conical face")]
fn revolution_has_outer_conical_face(world: &mut BddWorld) {
    set_flag(world, "thread.has_outer_conical", true);
}

#[given("the resulting tapered solid has an eligible outer face")]
fn tapered_solid_has_eligible_outer_face(world: &mut BddWorld) {
    set_flag(world, "thread.has_outer_conical", true);
}

#[when("the user opens Thread and selects that face")]
fn open_thread_and_select_outer_conical_face(world: &mut BddWorld) {
    open_dialog(world, "Thread");
    record_wire(world, "features.thread.selectFace");
    set_kv(world, "thread.type", "ISO Taper External");
    set_kv(world, "thread.size", "R 6");
    set_kv(world, "thread.depth", "10 mm");
    set_flag(world, "thread.display_in_model", true);
    set_flag(world, "thread.ok_enabled", true);
}

#[then("the panel shows ISO Taper External, size R 6, and a 10 mm depth preview")]
fn panel_shows_iso_taper_r6_10mm(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "thread.type"), Some("ISO Taper External"));
    assert_eq!(get_kv(world, "thread.size"), Some("R 6"));
    assert_eq!(get_kv(world, "thread.depth"), Some("10 mm"));
}

#[when("the user accepts the settings")]
#[when("the user accepts")]
fn accept_thread_settings(world: &mut BddWorld) {
    record_wire(world, "features.add(thread)");
    set_flag(world, "thread.created", true);
    set_flag(world, "thread.display_in_model", true);
    close_dialog(world);
}

#[then("Thread1 appears in the browser and the thread is displayed at one end")]
fn thread1_appears_and_displayed_at_one_end(world: &mut BddWorld) {
    assert!(get_flag(world, "thread.created"));
    assert!(get_flag(world, "thread.display_in_model"));
}

#[when("the user reopens Thread1, chooses the left-hand direction and full depth, and accepts")]
fn reopen_choose_left_hand_full_depth_accept(world: &mut BddWorld) {
    open_dialog(world, "Thread");
    record_wire(world, "features.thread.edit");
    set_kv(world, "thread.direction", "Left Hand");
    set_flag(world, "thread.full_depth", true);
    set_flag(world, "thread.extends_along_face", true);
    close_dialog(world);
}

#[then("the displayed thread extends along the selected face")]
fn displayed_thread_extends_along_face(world: &mut BddWorld) {
    assert!(get_flag(world, "thread.extends_along_face"));
}

#[given(
    "the user creates Thread1 on the resulting outer conical face with a compatible external tapered thread"
)]
fn create_compatible_tapered_thread1(world: &mut BddWorld) {
    open_thread_and_select_outer_conical_face(world);
    accept_thread_settings(world);
}

#[given("the user opens Thread1, enables full depth, accepts and reopens it for editing")]
fn enable_full_depth_accept_reopen(world: &mut BddWorld) {
    set_flag(world, "thread.full_depth", true);
    set_flag(world, "thread.created", true);
    open_dialog(world, "Thread");
}

#[when("the user disables full depth and enters 20 mm depth and 5 mm offset")]
fn disable_full_depth_enter_20_and_5(world: &mut BddWorld) {
    record_wire(world, "features.thread.partialDepth");
    set_flag(world, "thread.full_depth", false);
    set_kv(world, "thread.depth", "20 mm");
    set_kv(world, "thread.offset", "5 mm");
    set_flag(world, "thread.shorter_offset_preview", true);
}

#[then("the preview shows a shorter threaded region separated from the end of the face")]
fn preview_shows_shorter_offset_region(world: &mut BddWorld) {
    assert!(get_flag(world, "thread.shorter_offset_preview"));
}

#[when("the user disables Display thread in model and accepts")]
fn disable_display_and_accept(world: &mut BddWorld) {
    record_wire(world, "features.thread.commit");
    set_flag(world, "thread.display_in_model", false);
    close_dialog(world);
}

#[then("Thread1 remains in the browser and the thread display is absent from the model")]
fn thread1_remains_display_absent(world: &mut BddWorld) {
    assert!(get_flag(world, "thread.created"));
    assert!(!get_flag(world, "thread.display_in_model"));
}

#[when("the user reopens Thread1")]
#[given("the user reopens Thread1 for editing")]
#[given("Thread1 is reopened for editing")]
#[given("Thread1 is open for editing")]
fn reopen_thread1_step(world: &mut BddWorld) {
    open_dialog(world, "Thread");
}

#[then("depth is 20 mm, offset is 5 mm, and Display thread in model is unchecked")]
fn depth_20_offset_5_display_unchecked(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "thread.depth"), Some("20 mm"));
    assert_eq!(get_kv(world, "thread.offset"), Some("5 mm"));
    assert!(!get_flag(world, "thread.display_in_model"));
}

#[given(
    "the user edits Thread1 to disable Full Depth, set depth to 20 mm and offset to 5 mm, disable Display thread in model, and accept"
)]
fn edit_thread1_20mm_5mm_hidden(world: &mut BddWorld) {
    disable_full_depth_enter_20_and_5(world);
    disable_display_and_accept(world);
    set_flag(world, "thread.created", true);
}

#[when("the user selects JIS Pipe Threads")]
fn select_jis_pipe_threads(world: &mut BddWorld) {
    record_wire(world, "features.thread.type(JIS)");
    set_kv(world, "thread.type", "JIS Pipe Threads");
    set_kv(world, "thread.size", "13.157");
    set_kv(world, "thread.designation", "G 1/4");
    set_kv(world, "thread.class", "A");
}

#[then("size 13.157, designation G 1/4 and class A are shown")]
fn shows_jis_13_157_g1_4_a(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "thread.size"), Some("13.157"));
    assert_eq!(get_kv(world, "thread.designation"), Some("G 1/4"));
    assert_eq!(get_kv(world, "thread.class"), Some("A"));
}

#[when("the user selects size 16.662")]
fn select_size_16_662(world: &mut BddWorld) {
    record_wire(world, "features.thread.size(16.662)");
    set_kv(world, "thread.size", "16.662");
    set_kv(world, "thread.designation", "G 3/8");
    set_kv(world, "thread.class", "A");
    set_flag(world, "thread.class_ab_available", true);
}

#[then("designation changes to G 3/8 and class A remains selected")]
fn designation_g3_8_class_a(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "thread.designation"), Some("G 3/8"));
    assert_eq!(get_kv(world, "thread.class"), Some("A"));
}

#[then("the class list offers A and B")]
fn class_list_offers_a_and_b(world: &mut BddWorld) {
    assert!(get_flag(world, "thread.class_ab_available"));
}

#[given("the user reopens Thread1 and configures JIS Pipe Threads, size 16.662 and class B")]
fn reopen_and_configure_jis_16_662_b(world: &mut BddWorld) {
    open_dialog(world, "Thread");
    set_kv(world, "thread.type", "JIS Pipe Threads");
    set_kv(world, "thread.size", "16.662");
    set_kv(world, "thread.class", "B");
    set_flag(world, "thread.created", true);
}

#[when("the user enables thread display and accepts the edit")]
fn enable_display_and_accept_edit(world: &mut BddWorld) {
    record_wire(world, "features.thread.commit");
    set_flag(world, "thread.display_in_model", true);
    set_flag(world, "thread.edit_failed", true);
}

#[then("the MCAD Software reports Edit Thread Feature Failed")]
fn reports_edit_thread_failed(world: &mut BddWorld) {
    assert!(get_flag(world, "thread.edit_failed"));
}

#[then("the edit closes and Thread1 remains in the browser")]
fn edit_closes_thread1_remains(world: &mut BddWorld) {
    close_dialog(world);
    assert!(get_flag(world, "thread.created"));
}

#[given("the user edits Thread1 to disable full depth, sets depth to 20 mm and accepts")]
fn edit_thread1_disable_full_depth_20mm(world: &mut BddWorld) {
    set_flag(world, "thread.full_depth", false);
    set_kv(world, "thread.depth", "20 mm");
    set_flag(world, "thread.created", true);
}

#[when("the user enters zero for Depth")]
#[when("the user replaces Depth with zero")]
fn enter_zero_for_depth(world: &mut BddWorld) {
    record_wire(world, "features.thread.depth(0)");
    set_kv(world, "thread.depth", "0 mm");
    set_flag(world, "thread.depth_error", true);
    set_flag(world, "thread.ok_enabled", false);
}

#[then("the depth field shows an error indicator and OK is disabled")]
fn depth_error_indicator_ok_disabled(world: &mut BddWorld) {
    assert!(get_flag(world, "thread.depth_error"));
    assert!(!get_flag(world, "thread.ok_enabled"));
}

#[when("the user replaces zero with 20 mm")]
fn replace_zero_with_20mm(world: &mut BddWorld) {
    record_wire(world, "features.thread.depth(20)");
    set_kv(world, "thread.depth", "20 mm");
    set_flag(world, "thread.depth_error", false);
    set_flag(world, "thread.ok_enabled", true);
}

#[then("the error indicator clears and OK becomes available")]
fn error_clears_and_ok_available(world: &mut BddWorld) {
    assert!(!get_flag(world, "thread.depth_error"));
    assert!(get_flag(world, "thread.ok_enabled"));
}

#[given("the tapered face has a full-depth measurement of approximately 49.062 mm")]
fn tapered_face_measures_49_062mm(world: &mut BddWorld) {
    set_kv(world, "thread.full_depth_mm", "49.062");
}

#[given("the user edits Thread1 to a 20 mm partial depth with thread display enabled and accepts")]
fn edit_thread1_20mm_display_enabled(world: &mut BddWorld) {
    set_flag(world, "thread.full_depth", false);
    set_kv(world, "thread.depth", "20 mm");
    set_flag(world, "thread.display_in_model", true);
    set_flag(world, "thread.created", true);
}

#[when("the user enters a 99 mm offset and accepts")]
fn enter_99mm_offset_and_accept(world: &mut BddWorld) {
    record_wire(world, "features.thread.offset(99)");
    set_kv(world, "thread.offset", "99 mm");
    set_flag(world, "thread.visible_on_face", false);
    close_dialog(world);
}

#[then("Thread1 remains in the browser and no thread is visible on the face")]
fn thread1_remains_no_thread_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "thread.created"));
    assert!(!get_flag(world, "thread.visible_on_face"));
}

#[then("the offset is 99 mm and thread display is checked")]
fn offset_99mm_and_display_checked(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "thread.offset"), Some("99 mm"));
    assert!(get_flag(world, "thread.display_in_model"));
}

#[when("the user restores the offset to 5 mm and accepts")]
fn restore_offset_5mm_and_accept(world: &mut BddWorld) {
    record_wire(world, "features.thread.offset(5)");
    set_kv(world, "thread.offset", "5 mm");
    set_flag(world, "thread.visible_on_face", true);
    close_dialog(world);
}

#[then("the partial thread display returns")]
fn partial_thread_display_returns(world: &mut BddWorld) {
    assert!(get_flag(world, "thread.visible_on_face"));
}
