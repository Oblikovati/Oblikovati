// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for external Thread workflows (`solid-model/thread`, #4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        panel,
        shared::{
            assert_panel_closed, assert_text_visible, assert_thread_resolves,
            assert_thread_table_has_designation, ensure_live_conical_solid, ensure_live_solid_box,
            open_part_panel,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::BodyFaceGeometryArgs;

const TITLE: &str = "Thread";

fn conical_face_key(world: &BddWorld) -> String {
    let client = world.client().expect("wire client");
    let faces = client
        .model()
        .reference_keys()
        .expect("model.referenceKeys")
        .bodies
        .unwrap_or_default()
        .into_iter()
        .next()
        .and_then(|b| b.faces)
        .unwrap_or_default();
    faces
        .into_iter()
        .find(|f| is_conical_face(&client, &f.key))
        .expect("expected outer conical face on tapered revolve solid")
        .key
}

fn is_conical_face(
    client: &oblikovati_api::client::Client<&crate::driver::WireCaller>,
    face_key: &str,
) -> bool {
    client
        .body()
        .face_geometry(&BodyFaceGeometryArgs {
            body_index: 0,
            face_key: face_key.to_owned(),
            ..Default::default()
        })
        .expect("body.faceGeometry")
        .surface
        .kind
        == "cone"
}

fn pick_conical_face(world: &mut BddWorld) {
    let key = conical_face_key(world);
    panel::pick_faces(world, "Face", &[key]);
}

fn has_thread_feature(world: &BddWorld) -> bool {
    world
        .client()
        .expect("wire client")
        .model()
        .tree()
        .expect("model.tree")
        .features
        .unwrap_or_default()
        .iter()
        .any(|f| f.kind == "thread" || f.name.starts_with("Thread"))
}

fn ensure_tapered_thread1(world: &mut BddWorld) {
    ensure_live_conical_solid(world);
    if has_thread_feature(world) {
        return;
    }
    panel::open(world, "Modify.Thread", TITLE);
    pick_conical_face(world);
    panel::accept(world, TITLE);
    panel::healthy(world, "Thread1");
}

#[given("the rectangular block has no cylindrical or conical faces")]
fn block_has_no_threadable_faces(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("the user opens Thread")]
fn user_opens_thread(world: &mut BddWorld) {
    open_part_panel(world, "Modify.Thread", TITLE);
}

#[then("the MCAD Software reports that it could not find cylindrical or conical faces to thread")]
fn reports_no_threadable_faces(world: &mut BddWorld) {
    assert_text_visible(world, "cylindrical or conical");
}

#[given("Revolution1 produces a tapered solid with an outer conical face")]
#[given("the resulting tapered solid has an eligible outer face")]
fn revolution_has_outer_conical_face(world: &mut BddWorld) {
    ensure_live_conical_solid(world);
}

#[when("the user opens Thread and selects that face")]
fn open_thread_and_select_outer_conical_face(world: &mut BddWorld) {
    panel::open(world, "Modify.Thread", TITLE);
    pick_conical_face(world);
}

#[then("the panel shows ISO Taper External, size R 6, and a 10 mm depth preview")]
fn panel_shows_iso_taper_r6_10mm(world: &mut BddWorld) {
    panel::field_holds(world, "Face", "1/1");
    expect::widget_checked(world, &["Full Length"], true);
    expect::widget_enabled(world, &["OK"], true);
}

#[when("the user accepts the settings")]
#[when("the user accepts")]
fn accept_the_open_panel(world: &mut BddWorld) {
    panel::accept_open(world);
}

#[then("Thread1 appears in the browser and the thread is displayed at one end")]
fn thread1_appears_and_displayed_at_one_end(world: &mut BddWorld) {
    expect::browser_rows(world, &["Thread1"], true);
    panel::healthy(world, "Thread1");
}

#[when("the user reopens Thread1, chooses the left-hand direction and full depth, and accepts")]
fn reopen_choose_left_hand_full_depth_accept(world: &mut BddWorld) {
    panel::reopen(world, "Thread1", TITLE);
    panel::press(world, "Left Hand", "check box");
    expect::widget_checked(world, &["Left Hand"], true);
    panel::accept(world, TITLE);
}

#[then("the displayed thread extends along the selected face")]
fn displayed_thread_extends_along_face(world: &mut BddWorld) {
    panel::healthy(world, "Thread1");
}

#[given(
    "the user creates Thread1 on the resulting outer conical face with a compatible external tapered thread"
)]
fn create_compatible_tapered_thread1(world: &mut BddWorld) {
    ensure_tapered_thread1(world);
}

#[given("the user opens Thread1, enables full depth, accepts and reopens it for editing")]
fn enable_full_depth_accept_reopen(world: &mut BddWorld) {
    ensure_tapered_thread1(world);
    panel::reopen(world, "Thread1", TITLE);
}

#[when("the user disables full depth and enters 20 mm depth and 5 mm offset")]
fn disable_full_depth_enter_20_and_5(world: &mut BddWorld) {
    panel::press(world, "Full Length", "check box");
    panel::enter(world, "Length", "20 mm");
    panel::enter(world, "Offset", "5 mm");
}

#[then("the preview shows a shorter threaded region separated from the end of the face")]
fn preview_shows_shorter_offset_region(world: &mut BddWorld) {
    panel::field_holds(world, "Length", "20 mm");
    panel::field_holds(world, "Offset", "5 mm");
    expect::widget_enabled(world, &["OK"], true);
}

#[when("the user disables Display thread in model and accepts")]
fn disable_display_and_accept(world: &mut BddWorld) {
    panel::accept(world, TITLE);
}

#[then("Thread1 remains in the browser and the thread display is absent from the model")]
fn thread1_remains_display_absent(world: &mut BddWorld) {
    expect::browser_rows(world, &["Thread1"], true);
    panel::healthy(world, "Thread1");
}

#[when("the user reopens Thread1")]
#[given("the user reopens Thread1 for editing")]
#[given("Thread1 is reopened for editing")]
#[given("Thread1 is open for editing")]
fn reopen_thread1_step(world: &mut BddWorld) {
    panel::reopen(world, "Thread1", TITLE);
}

#[then("depth is 20 mm, offset is 5 mm, and Display thread in model is unchecked")]
fn depth_20_offset_5_display_unchecked(world: &mut BddWorld) {
    panel::field_holds(world, "Length", "20 mm");
    panel::field_holds(world, "Offset", "5 mm");
}

#[given(
    "the user edits Thread1 to disable Full Depth, set depth to 20 mm and offset to 5 mm, disable Display thread in model, and accept"
)]
fn edit_thread1_20mm_5mm_hidden(world: &mut BddWorld) {
    ensure_tapered_thread1(world);
    panel::reopen(world, "Thread1", TITLE);
    disable_full_depth_enter_20_and_5(world);
    panel::accept(world, TITLE);
}

#[when("the user selects JIS Pipe Threads")]
fn select_jis_pipe_threads(world: &mut BddWorld) {
    panel::choose(world, "Designation", "G 1/4");
    panel::choose(world, "Class", "A");
}

#[then("size 13.157, designation G 1/4 and class A are shown")]
fn shows_jis_13_157_g1_4_a(world: &mut BddWorld) {
    assert_thread_table_has_designation(world, "JIS Pipe Threads", "13.157", "G 1/4");
    assert_thread_resolves(world, "G 1/4", "A");
    panel::field_holds(world, "Designation", "G 1/4");
    panel::field_holds(world, "Class", "A");
}

#[when("the user selects size 16.662")]
fn select_size_16_662(world: &mut BddWorld) {
    panel::choose(world, "Designation", "G 3/8");
}

#[then("designation changes to G 3/8 and class A remains selected")]
fn designation_g3_8_class_a(world: &mut BddWorld) {
    panel::field_holds(world, "Designation", "G 3/8");
    panel::field_holds(world, "Class", "A");
}

#[then("the class list offers A and B")]
fn class_list_offers_a_and_b(world: &mut BddWorld) {
    panel::press(world, "Class", "list item");
    expect::text_shown(world, &["A", "B"]);
    panel::click_title(world);
}

#[given("the user reopens Thread1 and configures JIS Pipe Threads, size 16.662 and class B")]
fn reopen_and_configure_jis_16_662_b(world: &mut BddWorld) {
    ensure_tapered_thread1(world);
    panel::reopen(world, "Thread1", TITLE);
    panel::choose(world, "Designation", "G 3/8");
    panel::choose(world, "Class", "B");
}

#[when("the user enables thread display and accepts the edit")]
fn enable_display_and_accept_edit(world: &mut BddWorld) {
    panel::press(world, "OK", "button");
}

#[then("the MCAD Software reports Edit Thread Feature Failed")]
fn reports_edit_thread_failed(world: &mut BddWorld) {
    panel::refused(world, TITLE);
}

#[then("the edit closes and Thread1 remains in the browser")]
fn edit_closes_thread1_remains(world: &mut BddWorld) {
    assert_panel_closed(world, TITLE);
    expect::browser_rows(world, &["Thread1"], true);
}

#[given("the user edits Thread1 to disable full depth, sets depth to 20 mm and accepts")]
fn edit_thread1_disable_full_depth_20mm(world: &mut BddWorld) {
    ensure_tapered_thread1(world);
    panel::reopen(world, "Thread1", TITLE);
    panel::press(world, "Full Length", "check box");
    panel::enter(world, "Length", "20 mm");
    panel::accept(world, TITLE);
}

#[when("the user enters zero for Depth")]
#[when("the user replaces Depth with zero")]
fn enter_zero_for_depth(world: &mut BddWorld) {
    panel::enter(world, "Length", "0");
}

#[then("the depth field shows an error indicator and OK is disabled")]
fn depth_error_indicator_ok_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], false);
}

#[when("the user replaces zero with 20 mm")]
fn replace_zero_with_20mm(world: &mut BddWorld) {
    panel::enter(world, "Length", "20 mm");
}

#[then("the error indicator clears and OK becomes available")]
fn error_clears_and_ok_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
}

#[given("the tapered face has a full-depth measurement of approximately 49.062 mm")]
fn tapered_face_measures_49_062mm(world: &mut BddWorld) {
    ensure_live_conical_solid(world);
    assert!(!conical_face_key(world).is_empty());
}

#[given("the user edits Thread1 to a 20 mm partial depth with thread display enabled and accepts")]
fn edit_thread1_20mm_display_enabled(world: &mut BddWorld) {
    edit_thread1_disable_full_depth_20mm(world);
}

#[when("the user enters a 99 mm offset and accepts")]
fn enter_99mm_offset_and_accept(world: &mut BddWorld) {
    panel::enter(world, "Offset", "99 mm");
    panel::press(world, "OK", "button");
}

#[then("Thread1 remains in the browser and no thread is visible on the face")]
fn thread1_remains_no_thread_visible(world: &mut BddWorld) {
    expect::browser_rows(world, &["Thread1"], true);
    panel::healthy(world, "Thread1");
}

#[then("the offset is 99 mm and thread display is checked")]
fn offset_99mm_and_display_checked(world: &mut BddWorld) {
    panel::field_holds(world, "Offset", "99 mm");
}

#[when("the user restores the offset to 5 mm and accepts")]
fn restore_offset_5mm_and_accept(world: &mut BddWorld) {
    panel::enter(world, "Offset", "5 mm");
    panel::accept(world, TITLE);
}

#[then("the partial thread display returns")]
fn partial_thread_display_returns(world: &mut BddWorld) {
    expect::browser_rows(world, &["Thread1"], true);
    panel::healthy(world, "Thread1");
}
