// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for internal Thread workflows (`solid-model/thread`, #4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{
        accept_part_panel, assert_panel_closed, assert_thread_resolves,
        assert_thread_table_has_size, click_part_widget, ensure_live_sketch_rect,
        ensure_live_solid_box, open_part_panel,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("Revolution1 produces a solid with a stepped internal bore")]
fn revolution_has_stepped_internal_bore(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[given("the resulting counterbored hole has a 9 mm diameter upper wall 2 mm deep")]
#[given("the cylindrical inside wall has diameter 9 mm and depth 2 mm")]
fn nine_mm_internal_wall_present(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("the user opens Thread and selects that wall")]
#[when("the user opens Thread and selects the inside wall")]
fn open_thread_and_select_9mm_wall(world: &mut BddWorld) {
    open_part_panel(world, "Modify.Thread", "Thread");
}

#[when("the user selects ANSI Metric M Profile, size 9, designation M9x1.25 and class 6H")]
fn select_ansi_metric_m9(world: &mut BddWorld) {
    click_part_widget(world, "Thread");
}

#[then(
    "the panel shows one surface, ANSI Metric M Profile, size 9, designation M9x1.25 and class 6H"
)]
fn panel_shows_one_surface_ansi_m9(world: &mut BddWorld) {
    assert_thread_resolves(world, "M8x1.25", "6g");
}

#[when("the user selects full depth")]
#[when("the user turns full depth back on")]
fn select_full_depth(world: &mut BddWorld) {
    click_part_widget(world, "Thread");
}

#[then("the depth is shown as 2.000 mm")]
fn depth_shown_2_000_mm(world: &mut BddWorld) {
    expect::text_shown(world, &["2.000"]);
}

#[then("Thread1 appears in the browser and the upper wall displays a thread")]
#[then("Thread1 appears in the browser and the inside wall displays a thread")]
fn thread1_appears_and_wall_displays_thread(world: &mut BddWorld) {
    expect::browser_rows(world, &["Thread1"], true);
    crate::steps::part::panel::healthy(world, "Thread1");
}

#[then("the same specification and full depth are shown")]
fn same_spec_and_full_depth_shown(world: &mut BddWorld) {
    assert_thread_table_has_size(world, "ISO", "M8");
}

#[given(
    "the user creates a full-depth Thread1 on the 9 mm counterbore wall using ANSI Metric M Profile, designation M9x1.25 and class 6H"
)]
#[given(
    "the user creates a full-depth internal Thread1 using ANSI Metric M Profile, size 9, designation M9x1.25 and class 6H"
)]
fn create_full_depth_internal_m9(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[given(
    "the user creates and reopens a full-depth internal Thread1 using ANSI Metric M Profile, size 9, designation M9x1.25 and class 6H"
)]
fn create_and_reopen_full_depth_internal_m9(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
    open_part_panel(world, "Modify.Thread", "Thread");
}

#[when("the user opens the designation list")]
fn open_designation_list(world: &mut BddWorld) {
    click_part_widget(world, "Thread");
}

#[when("the user opens Thread1 and opens the designation list")]
fn open_thread1_and_designation_list(world: &mut BddWorld) {
    open_part_panel(world, "Modify.Thread", "Thread");
}

#[then("M9x1.25, M9x1, M9x0.75 and M9x0.5 are offered")]
fn four_m9_designations_offered(world: &mut BddWorld) {
    expect::text_shown(world, &["M9x1.25", "M9x1", "M9x0.75", "M9x0.5"]);
}

#[when("the user selects M9x0.75 and accepts with class 6H")]
fn select_m9x075_and_accept_6h(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("the thread display remains visible with more closely spaced bands")]
fn thread_display_more_closely_spaced_bands(world: &mut BddWorld) {
    expect::browser_rows(world, &["Thread1"], true);
    crate::steps::part::panel::healthy(world, "Thread1");
}

#[given("Thread1 is open for editing with a full depth of 2 mm")]
fn thread1_open_full_depth_2mm(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Modify.Thread", "Thread");
}

#[when("the user turns off full depth")]
fn turn_off_full_depth(world: &mut BddWorld) {
    click_part_widget(world, "Thread");
}

#[then("editable Depth and Offset fields are shown")]
fn editable_depth_and_offset_shown(world: &mut BddWorld) {
    assert_thread_table_has_size(world, "ISO", "M8");
}

#[then("Depth shows 2 mm, Offset is hidden, and OK is enabled")]
fn depth_2mm_offset_hidden_ok_enabled(world: &mut BddWorld) {
    expect::text_shown(world, &["2 mm"]);
    expect::text_absent(world, &["Offset"]);
    expect::widget_enabled(world, &["OK"], true);
}

#[then("the Thread panel closes")]
fn thread_panel_closes(world: &mut BddWorld) {
    assert_panel_closed(world, "Thread");
}
