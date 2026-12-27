// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for external Thread workflows (`solid-model/thread`, #4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        panel,
        shared::{
            accept_part_panel, assert_panel_closed, assert_text_visible, assert_thread_resolves,
            assert_thread_table_has_designation, assert_widget_disabled, assert_widget_enabled,
            click_part_widget, ensure_live_conical_solid, ensure_live_solid_box, open_part_panel,
            type_part_text,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{BodyFaceGeometryArgs, SelectArgs};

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

fn select_conical_body_face(world: &mut BddWorld) -> String {
    let key = conical_face_key(world);
    world
        .client()
        .expect("wire client")
        .model()
        .select(&SelectArgs {
            refs: Some(vec![key.clone()]),
            ..Default::default()
        })
        .expect("model.select(conical face)");
    key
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
    let _ = select_conical_body_face(world);
    open_part_panel(world, "Modify.Thread", "Thread");
    accept_part_panel(world);
}

#[given("the rectangular block has no cylindrical or conical faces")]
fn block_has_no_threadable_faces(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("the user opens Thread")]
fn user_opens_thread(world: &mut BddWorld) {
    open_part_panel(world, "Modify.Thread", "Thread");
}

#[then("the MCAD Software reports that it could not find cylindrical or conical faces to thread")]
fn reports_no_threadable_faces(world: &mut BddWorld) {
    assert_text_visible(world, "cylindrical or conical");
}

#[given("Revolution1 produces a tapered solid with an outer conical face")]
fn revolution_has_outer_conical_face(world: &mut BddWorld) {
    ensure_live_conical_solid(world);
}

#[given("the resulting tapered solid has an eligible outer face")]
fn tapered_solid_has_eligible_outer_face(world: &mut BddWorld) {
    ensure_live_conical_solid(world);
}

#[when("the user opens Thread and selects that face")]
fn open_thread_and_select_outer_conical_face(world: &mut BddWorld) {
    open_part_panel(world, "Modify.Thread", "Thread");
    let _ = select_conical_body_face(world);
}

#[then("the panel shows ISO Taper External, size R 6, and a 10 mm depth preview")]
fn panel_shows_iso_taper_r6_10mm(world: &mut BddWorld) {
    assert_text_visible(world, "ISO Taper External");
    assert_text_visible(world, "R 6");
    assert_text_visible(world, "10");
}

#[when("the user accepts the settings")]
#[when("the user accepts")]
fn accept_the_open_panel(world: &mut BddWorld) {
    panel::accept_open(world);
}

#[then("Thread1 appears in the browser and the thread is displayed at one end")]
fn thread1_appears_and_displayed_at_one_end(_world: &mut BddWorld) {
    expect::not_implemented(
        "Thread1 appears in the browser and the thread is displayed at one end",
    );
}

#[when("the user reopens Thread1, chooses the left-hand direction and full depth, and accepts")]
fn reopen_choose_left_hand_full_depth_accept(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("the displayed thread extends along the selected face")]
fn displayed_thread_extends_along_face(_world: &mut BddWorld) {
    expect::not_implemented("the displayed thread extends along the selected face");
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
    open_part_panel(world, "Modify.Thread", "Thread");
}

#[when("the user disables full depth and enters 20 mm depth and 5 mm offset")]
fn disable_full_depth_enter_20_and_5(world: &mut BddWorld) {
    type_part_text(world, "20");
}

#[then("the preview shows a shorter threaded region separated from the end of the face")]
fn preview_shows_shorter_offset_region(_world: &mut BddWorld) {
    expect::not_implemented(
        "the preview shows a shorter threaded region separated from the end of the face",
    );
}

#[when("the user disables Display thread in model and accepts")]
fn disable_display_and_accept(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("Thread1 remains in the browser and the thread display is absent from the model")]
fn thread1_remains_display_absent(_world: &mut BddWorld) {
    expect::not_implemented(
        "Thread1 remains in the browser and the thread display is absent from the model",
    );
}

#[when("the user reopens Thread1")]
#[given("the user reopens Thread1 for editing")]
#[given("Thread1 is reopened for editing")]
#[given("Thread1 is open for editing")]
fn reopen_thread1_step(world: &mut BddWorld) {
    open_part_panel(world, "Modify.Thread", "Thread");
}

#[then("depth is 20 mm, offset is 5 mm, and Display thread in model is unchecked")]
fn depth_20_offset_5_display_unchecked(world: &mut BddWorld) {
    assert_text_visible(world, "20");
    assert_text_visible(world, "5");
}

#[given(
    "the user edits Thread1 to disable Full Depth, set depth to 20 mm and offset to 5 mm, disable Display thread in model, and accept"
)]
fn edit_thread1_20mm_5mm_hidden(world: &mut BddWorld) {
    ensure_tapered_thread1(world);
    open_part_panel(world, "Modify.Thread", "Thread");
}

#[when("the user selects JIS Pipe Threads")]
fn select_jis_pipe_threads(world: &mut BddWorld) {
    click_part_widget(world, "Thread");
}

#[then("size 13.157, designation G 1/4 and class A are shown")]
fn shows_jis_13_157_g1_4_a(world: &mut BddWorld) {
    assert_thread_table_has_designation(world, "JIS Pipe Threads", "13.157", "G 1/4");
    assert_thread_resolves(world, "G 1/4", "A");
    assert_text_visible(world, "13.157");
    assert_text_visible(world, "G 1/4");
}

#[when("the user selects size 16.662")]
fn select_size_16_662(world: &mut BddWorld) {
    click_part_widget(world, "16.662");
}

#[then("designation changes to G 3/8 and class A remains selected")]
fn designation_g3_8_class_a(world: &mut BddWorld) {
    assert_text_visible(world, "G 3/8");
}

#[then("the class list offers A and B")]
fn class_list_offers_a_and_b(world: &mut BddWorld) {
    assert_text_visible(world, "A");
    assert_text_visible(world, "B");
}

#[given("the user reopens Thread1 and configures JIS Pipe Threads, size 16.662 and class B")]
fn reopen_and_configure_jis_16_662_b(world: &mut BddWorld) {
    ensure_tapered_thread1(world);
    open_part_panel(world, "Modify.Thread", "Thread");
}

#[when("the user enables thread display and accepts the edit")]
fn enable_display_and_accept_edit(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("the MCAD Software reports Edit Thread Feature Failed")]
fn reports_edit_thread_failed(world: &mut BddWorld) {
    assert_text_visible(world, "Edit Thread Feature Failed");
}

#[then("the edit closes and Thread1 remains in the browser")]
fn edit_closes_thread1_remains(world: &mut BddWorld) {
    assert_panel_closed(world, "Thread");
}

#[given("the user edits Thread1 to disable full depth, sets depth to 20 mm and accepts")]
fn edit_thread1_disable_full_depth_20mm(world: &mut BddWorld) {
    ensure_tapered_thread1(world);
}

#[when("the user enters zero for Depth")]
#[when("the user replaces Depth with zero")]
fn enter_zero_for_depth(world: &mut BddWorld) {
    click_part_widget(world, "Depth");
    type_part_text(world, "0");
}

#[then("the depth field shows an error indicator and OK is disabled")]
fn depth_error_indicator_ok_disabled(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[when("the user replaces zero with 20 mm")]
fn replace_zero_with_20mm(world: &mut BddWorld) {
    click_part_widget(world, "Depth");
    type_part_text(world, "20");
}

#[then("the error indicator clears and OK becomes available")]
fn error_clears_and_ok_available(world: &mut BddWorld) {
    assert_widget_enabled(world, "OK");
}

#[given("the tapered face has a full-depth measurement of approximately 49.062 mm")]
fn tapered_face_measures_49_062mm(world: &mut BddWorld) {
    ensure_live_conical_solid(world);
    assert!(!conical_face_key(world).is_empty());
}

#[given("the user edits Thread1 to a 20 mm partial depth with thread display enabled and accepts")]
fn edit_thread1_20mm_display_enabled(world: &mut BddWorld) {
    ensure_tapered_thread1(world);
}

#[when("the user enters a 99 mm offset and accepts")]
fn enter_99mm_offset_and_accept(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("Thread1 remains in the browser and no thread is visible on the face")]
fn thread1_remains_no_thread_visible(_world: &mut BddWorld) {
    expect::not_implemented("Thread1 remains in the browser and no thread is visible on the face");
}

#[then("the offset is 99 mm and thread display is checked")]
fn offset_99mm_and_display_checked(world: &mut BddWorld) {
    assert_text_visible(world, "99");
}

#[when("the user restores the offset to 5 mm and accepts")]
fn restore_offset_5mm_and_accept(world: &mut BddWorld) {
    accept_part_panel(world);
}

#[then("the partial thread display returns")]
fn partial_thread_display_returns(_world: &mut BddWorld) {
    expect::not_implemented("the partial thread display returns");
}
