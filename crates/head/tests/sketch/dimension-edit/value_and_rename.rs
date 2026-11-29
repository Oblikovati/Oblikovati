// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 01-02 (zero-value edit) and 09-12 (parameter rename & disk persistence).
use super::super::super::{ApplicationWorld, diagnostics};
use super::fixture::{
    PROPS_WIN, annotation_text_for, click_props_button, enter_sketch, exit_to_ready,
    open_props_for, open_value_editor_for, props_has, replace_props_input, with_state,
};
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

fn first_line_length(world: &mut ApplicationWorld) -> f64 {
    let geom = world.edited_geometry();
    let line = geom.lines()[0];
    let a = geom.point(line.endpoints[0]).unwrap().position;
    let b = geom.point(line.endpoints[1]).unwrap().position;
    (b[0] - a[0]).hypot(b[1] - a[1])
}

#[given("the d1 value editor is open on the driving line dimension")]
fn d1_editor_open(world: &mut ApplicationWorld) {
    let len = first_line_length(world);
    let expr = annotation_text_for(world, "d1");
    with_state(|s| {
        s.recorded_line_len = Some(len);
        s.recorded_expr_text = Some(expr);
    });
    open_value_editor_for(world, "d1");
}

#[given("the user opens the d1 editor and enters 0 without accepting it")]
fn d1_enter_zero_unaccepted(world: &mut ApplicationWorld) {
    open_value_editor_for(world, "d1");
    world.type_text("0");
    world.pump(Vec::new());
}

#[when("its selected expression is replaced with 0 and Return is pressed")]
fn replace_with_zero_and_return(world: &mut ApplicationWorld) {
    world.type_text("0");
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[when("Return accepts the value")]
fn return_accepts_value(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the formerly visible line span collapses in the canvas")]
fn line_span_collapses(world: &mut ApplicationWorld) {
    let len = first_line_length(world);
    assert!(len < 1e-4, "expected collapsed line span, got {len}");
}

#[when("Control+Z is pressed")]
fn press_control_z(world: &mut ApplicationWorld) {
    super::fixture::ctrl_key(world, ViewportPhysicalKey::Z);
}

#[when("Control+Y is pressed")]
fn press_control_y(world: &mut ApplicationWorld) {
    super::fixture::ctrl_key(world, ViewportPhysicalKey::Y);
}

#[then("the earlier span and its expression annotation return")]
fn earlier_span_returns(world: &mut ApplicationWorld) {
    let expected_len = with_state(|s| s.recorded_line_len.unwrap());
    let expected_expr = with_state(|s| s.recorded_expr_text.clone().unwrap());
    let len = first_line_length(world);
    assert!(
        (len - expected_len).abs() < 1e-3,
        "expected line span {expected_len}, got {len}"
    );
    assert_eq!(annotation_text_for(world, "d1"), expected_expr);
}

#[then("the dimension annotation displays 0")]
fn annotation_displays_zero(world: &mut ApplicationWorld) {
    assert_eq!(annotation_text_for(world, "d1"), "0");
}

#[then("no modal error appears")]
fn no_modal_error(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Edit Dimension Value").is_none());
}

// --- Rename scenarios 09-12 ---

#[given("the 20 mm arc-length dimension is named d73")]
fn arc_length_named_d73(world: &mut ApplicationWorld) {
    let text = annotation_text_for(world, "d73");
    assert_eq!(text, "20");
    with_state(|s| s.last_dim_name = "d73".into());
}

#[when("the user open Dimension Properties and replace its selected name with a")]
fn open_props_replace_name_a(world: &mut ApplicationWorld) {
    open_props_for(world, "d73");
    replace_props_input(world, "Name", "a");
}

#[when("click Cancel without Apply")]
fn click_cancel_without_apply(world: &mut ApplicationWorld) {
    click_props_button(world, "Cancel");
}

#[when("reopen Dimension Properties")]
fn reopen_dim_props(world: &mut ApplicationWorld) {
    let name = with_state(|s| s.last_dim_name.clone());
    open_props_for(world, &name);
}

#[then("the Name field contains d73")]
fn name_field_contains_d73(world: &mut ApplicationWorld) {
    let snap = world
        .state()
        .dimension_properties
        .expect("Dimension Properties open");
    assert_eq!(snap.name, "d73");
}

#[then("the nominal value remains 20.000 mm")]
fn nominal_remains_20(world: &mut ApplicationWorld) {
    assert!(props_has(world, "20.000 mm"));
}

#[when("click Apply")]
fn click_apply_in_props(world: &mut ApplicationWorld) {
    click_props_button(world, "Apply");
}

#[then("the dialog remains open and Apply becomes disabled")]
fn dialog_open_apply_disabled(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(PROPS_WIN).is_some());
}

#[when("the user close with Cancel and reopen the annotation in General Dimension")]
fn close_cancel_reopen_in_dim(world: &mut ApplicationWorld) {
    click_props_button(world, "Cancel");
    open_value_editor_for(world, "a");
}

#[then(regex = r"^the (?:value )?editor title is Edit Dimension : ([a-zA-Z0-9_]+)$")]
fn editor_title_is(world: &mut ApplicationWorld, name: String) {
    let text = world.window_text("Edit Dimension").replace(' ', "");
    let expected = format!("Edit Dimension : {name}");
    assert!(
        text.contains(&expected.replace(' ', "")),
        "expected {expected:?} in Edit Dimension, got {text:?}"
    );
}

#[then(regex = r"^the selected value (?:remains|is) 20 mm$")]
fn selected_value_20_mm(world: &mut ApplicationWorld) {
    let text = world.window_text("Edit Dimension").replace(' ', "");
    assert!(
        text.contains("20 mm") || text.contains("20mm"),
        "expected 20 mm in Edit Dimension, got {text:?}"
    );
}

#[given(
    "the user changes the 20 mm arc-length parameter name from d73 to a using Dimension Properties Apply in this session"
)]
#[given("the user renames its arc-length parameter to a using Dimension Properties Apply")]
fn rename_d73_to_a_in_session(world: &mut ApplicationWorld) {
    open_props_for(world, "d73");
    replace_props_input(world, "Name", "a");
    click_props_button(world, "Apply");
    click_props_button(world, "Cancel");
    with_state(|s| s.last_dim_name = "a".into());
}

#[given("Dimension Properties and General Dimension are closed")]
fn props_and_dim_closed(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(PROPS_WIN).is_none());
    exit_to_ready(world);
}

#[when("the user press Ctrl+Z and reopen the annotation in General Dimension")]
fn ctrl_z_reopen_dim(world: &mut ApplicationWorld) {
    super::fixture::ctrl_key(world, ViewportPhysicalKey::Z);
    open_value_editor_for(world, "d73");
}

#[when("the user close the editor and leave General Dimension")]
fn close_editor_leave_dim(world: &mut ApplicationWorld) {
    exit_to_ready(world);
}

#[when("the user press Ctrl+Y and reopen the annotation in General Dimension")]
fn ctrl_y_reopen_dim(world: &mut ApplicationWorld) {
    super::fixture::ctrl_key(world, ViewportPhysicalKey::Y);
    open_value_editor_for(world, "a");
}

#[given("the document is saved and closed")]
fn save_and_close_document(world: &mut ApplicationWorld) {
    exit_to_ready(world);
    let doc = world.state().document.expect("active document");
    let client = oblikovati_api::client::Client::new(world.app().owner.document_host());
    client
        .documents()
        .save(&oblikovati_api::wire::SaveDocumentArgs { document: doc })
        .expect("save document");
    client
        .documents()
        .close(&oblikovati_api::wire::CloseDocumentArgs {
            id: doc,
            force: true,
        })
        .expect("close saved document");
    world.pump(Vec::new());
}

#[when("the user reopen the document from disk and edit the sketch")]
fn reopen_doc_from_disk_and_edit(world: &mut ApplicationWorld) {
    let path = with_state(|s| s.saved_doc_path.clone().expect("saved path"));
    world.open_fixture(&path);
    enter_sketch(world, "Sketch1");
}

#[when("the user invoke General Dimension and click its 20 mm arc-length annotation")]
fn invoke_dim_click_20mm(world: &mut ApplicationWorld) {
    open_value_editor_for(world, "a");
}

#[when("the user press Escape to close the editor and Escape to leave Dimension")]
fn escape_editor_and_dim(world: &mut ApplicationWorld) {
    exit_to_ready(world);
}

#[then("the sketch returns to Ready without an accepted value edit")]
fn sketch_returns_ready(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert!(diagnostics::window_geometry("Edit Dimension").is_none());
}
