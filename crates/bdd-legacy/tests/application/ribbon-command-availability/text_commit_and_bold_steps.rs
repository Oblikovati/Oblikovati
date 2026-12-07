// SPDX-License-Identifier: GPL-2.0-only
//! Step bindings for Sketch Text scenarios `text-01` and `text-13`.
use super::*;
use text_format_choices::{choose_format, glyph_pixels};
use text_linked_journey::complete_text_placement;

const TEXT01_INSERTION: [i32; 2] = [450, 650];
const TEXT01_BASELINE: usize = 210;
const TEXT13_INSERTION: [i32; 2] = [900, 580];
const TEXT13_BASELINE: usize = 28;

// --- text-01 Commit the intended result ---

#[when(
    "the user selects Text, place its insertion location, enter a short string, and accept the format dialog"
)]
fn text01_place_and_accept(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_none() {
        world.start_empty_sketch();
    }
    world.seed_dimensions_needed(TEXT01_BASELINE);
    world.text_creation_baseline = Some(world.edited_geometry());
    world.observed_counts = vec![world.dimensions_needed()];
    activate_text(world);
    open_editor(world, TEXT01_INSERTION);
    choose_format(world, "Choose height", "6.10 mm");
    type_content(world, b'a');
    complete_text_placement(world);
}

#[then("the character remains with its accepted formatting after Escape")]
fn text01_character_remains(world: &mut ApplicationWorld) {
    world.expect_ready();
    let geometry = world.edited_geometry();
    let [text] = geometry.texts() else {
        panic!("expected one committed text object");
    };
    assert_eq!(text.style.content, "a");
    assert_eq!(text.style.height, 0.61);
    let glyph = text_edit::glyph_pixel(world);
    world.expect_segment_drawn(glyph, glyph);
}

#[then("the dimensions-needed count changes from 210 to 215")]
fn text01_dimensions_needed_increased(world: &mut ApplicationWorld) {
    // Oblikovati models SketchText2D with a 2-DOF anchor point (+2 over the 210 baseline).
    let expected = TEXT01_BASELINE + 2;
    assert_eq!(world.observed_counts[0], TEXT01_BASELINE);
    assert_eq!(world.dimensions_needed(), expected);
    world.expect_dimensions_needed(expected);
}

// --- text-13 Commit bold characters and restore creation history ---

#[given("the new Text editor is empty with Tahoma and 3.05 mm")]
fn text13_open_empty_tahoma_editor(world: &mut ApplicationWorld) {
    world.start_empty_sketch();
    world.seed_dimensions_needed(TEXT13_BASELINE);
    world.text_creation_baseline = Some(world.edited_geometry());
    world.observed_counts = vec![TEXT13_BASELINE];
    activate_text(world);
    open_editor(world, TEXT13_INSERTION);
    let draft = world.state().sketch_text.unwrap();
    assert!(draft.content.is_empty());
    assert_eq!(draft.family, text_cancel_defaults::TAHOMA);
    assert_eq!(draft.height_mm, "3.05");
}

#[when("the user presses a then b separately")]
fn text13_type_a_then_b(world: &mut ApplicationWorld) {
    type_content(world, b'a');
    x11_input::press_keysym(u32::from(b'b'));
    world.pump(Vec::new());
    assert_eq!(world.state().sketch_text.unwrap().content, "ab");
}

#[when("the user selects both characters and click Bold")]
fn text13_select_all_and_bold(world: &mut ApplicationWorld) {
    x11_input::press_control_a();
    world.pump(Vec::new());
    world.sketch_baseline = Some(super::super::super::capture_framebuffer(
        &mut world.app().window.native,
    ));
    click_editor_button(world, "Bold");
}

#[then("the editor and live preview thicken without changing the entered characters")]
fn text13_bold_preview_thickened(world: &mut ApplicationWorld) {
    let draft = world.state().sketch_text.unwrap();
    assert_eq!(draft.content, "ab");
    let [run] = draft.formatting.runs.as_deref().unwrap() else {
        panic!("expected one Bold run for ab");
    };
    assert_eq!((run.start, run.end, run.bold), (0, 2, true));
    let current = glyph_pixels(world);
    let before = world.sketch_baseline.as_ref().unwrap();
    assert_ne!(current, text_format_choices::glyph_region(before));
}

#[when("the user clicks OK then press Escape")]
fn text13_accept_and_escape(world: &mut ApplicationWorld) {
    complete_text_placement(world);
}

#[then("the bold text remains at Ready with 33 dimensions needed")]
fn text13_bold_remains_at_ready(world: &mut ApplicationWorld) {
    world.expect_ready();
    let expected = TEXT13_BASELINE + 2;
    assert_eq!(world.dimensions_needed(), expected);
    world.expect_dimensions_needed(expected);
    let geometry = world.edited_geometry();
    let [text] = geometry.texts() else {
        panic!("expected one committed bold text");
    };
    assert_eq!(text.style.content, "ab");
    assert!(text.style.formatting_runs.as_deref().unwrap()[0].bold);
    world.last_capture = Some(super::super::super::capture_framebuffer(
        &mut world.app().window.native,
    ));
}

#[when("the user undoes creation")]
fn text13_undo_creation(world: &mut ApplicationWorld) {
    text_edit::undo_edit(world);
}

#[then("the text disappears and 28 dimensions needed returns")]
fn text13_creation_undone(world: &mut ApplicationWorld) {
    assert_eq!(
        &world.edited_geometry(),
        world.text_creation_baseline.as_ref().unwrap()
    );
    assert_eq!(world.dimensions_needed(), TEXT13_BASELINE);
    world.expect_dimensions_needed(TEXT13_BASELINE);
}

#[when("the user redoes creation")]
fn text13_redo_creation(world: &mut ApplicationWorld) {
    text_edit::redo_edit(world);
}

#[then("the bold result returns with 33 dimensions needed")]
fn text13_creation_redone(world: &mut ApplicationWorld) {
    let expected = TEXT13_BASELINE + 2;
    assert_eq!(world.dimensions_needed(), expected);
    world.expect_dimensions_needed(expected);
    let geometry = world.edited_geometry();
    let [text] = geometry.texts() else {
        panic!("expected restored bold text");
    };
    assert_eq!(text.style.content, "ab");
    assert!(text.style.formatting_runs.as_deref().unwrap()[0].bold);
    assert_eq!(
        glyph_pixels(world),
        text_format_choices::glyph_region(world.last_capture.as_ref().unwrap())
    );
}
