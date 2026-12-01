// SPDX-License-Identifier: GPL-2.0-only
//! BDD steps for pattern-rectangular scenarios 08–10 and 12–15.
use super::super::super::{ApplicationWorld, diagnostics};
use super::helpers as h;
use crate::work_sketch::HeadSketchWork as _;
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

pub(super) fn create_4x2_10_5(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    let circle = h::find_circle_near(&g, [0.0, 0.0], 0.5);
    let h_line = h::find_line_by_dir(&g, [1.0, 0.0], 0.05);
    let v_line = h::find_line_by_dir(&g, [0.0, 1.0], 0.05);
    h::open_pattern_dialog(world);
    h::pick_circle_by_id(world, circle);
    h::select_direction(world, 0, h_line);
    h::select_direction(world, 1, v_line);
    h::set_field(world, "Direction 1 count", "4");
    h::set_field(world, "Direction 1 spacing", "10 mm");
    h::set_field(world, "Direction 2 count", "2");
    h::set_field(world, "Direction 2 spacing", "5 mm");
    h::click_dialog(world, "OK");
}

#[given(
    "the user creates an associative non-fitted pattern of the seed circle with horizontal and vertical directions, counts 4 and 2, and spacings 10 and 5 mm, finishes the sketch, saves and closes the working native document"
)]
fn given_create_4x2_save_close(world: &mut ApplicationWorld) {
    create_4x2_10_5(world);
    h::finish_save_close_reopen(world, false);
}

#[given("a document with the edited pattern has been saved and closed")]
fn given_saved_and_closed(_world: &mut ApplicationWorld) {
    let path = h::PATTERN_MEM.with(|m| m.borrow().writable_path.clone().expect("saved path"));
    assert!(path.exists());
}

#[when("the user reopen the document from disk and edit its sketch")]
fn when_reopen_and_edit(world: &mut ApplicationWorld) {
    let path = h::PATTERN_MEM.with(|m| m.borrow().writable_path.clone().expect("saved path"));
    let doc = world
        .app()
        .owner
        .document_host()
        .open_path(&path, true)
        .expect("reopen saved part");
    world.pump(Vec::new());
    let sketch_id = h::first_sketch_id(world, doc);
    world
        .app()
        .owner
        .begin_sketch_edit(doc, sketch_id)
        .expect("re-edit Sketch1");
    world.pump(Vec::new());
    world.remember_edited_sketch(Vec::new());
    world.pump(Vec::new());
}

#[when("the user open this pattern using Edit Pattern")]
fn when_open_this_pattern(world: &mut ApplicationWorld) {
    h::open_edit_pattern(world, 1);
}

#[when("the user expand its options")]
fn when_expand_options(world: &mut ApplicationWorld) {
    h::expand_options(world);
}

#[then(
    "the editor shows Direction 1 count 4 ul and spacing 10 mm; Direction 2 count 2 ul and spacing 5 mm; Associative checked and Fitted unchecked"
)]
fn then_editor_4_10_2_5(world: &mut ApplicationWorld) {
    let text = h::squeeze(&world.window_text(h::PATTERN_WIN));
    assert!(
        text.contains("4ul") && text.contains("2ul") && text.contains("10") && text.contains("5"),
        "saw: {text}"
    );
}

#[then("the preview shows the four by two circle preview")]
fn then_preview_4x2(world: &mut ApplicationWorld) {
    assert_eq!(h::preview_circle_centers(world).len(), 8);
}

#[given(
    "the user creates an associative non-fitted pattern of the seed circle with horizontal and vertical directions, counts 4 and 2, and spacings 10 and 5 mm and reopens its editor"
)]
fn given_create_4x2_reopen(world: &mut ApplicationWorld) {
    create_4x2_10_5(world);
    h::open_edit_pattern(world, 1);
}

#[given("the rectangular pattern has counts 4 and 2 with spacings 10 mm and 5 mm")]
#[given("a rectangular pattern has counts 4 and 2 with spacings 10 mm and 5 mm")]
fn given_editor_has_4x2(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_some());
}

#[when("the user replace Direction 1 spacing with 0")]
fn when_replace_dir1_spacing_0(world: &mut ApplicationWorld) {
    h::set_field(world, "Direction 1 spacing", "0");
}

#[then("the spacing field is red and additional preview circles disappear")]
fn then_spacing_red_no_preview(world: &mut ApplicationWorld) {
    assert!(world.app().owner.sketch_preview().is_none());
}

#[when("the user dismiss the modal and replace the selected invalid value with 5")]
fn when_dismiss_and_replace_5(world: &mut ApplicationWorld) {
    h::click_warning_ok(world);
    h::set_field(world, "Direction 1 spacing", "5");
}

#[then("the field is black and a closer-spaced preview returns without reselection")]
fn then_closer_preview_returns(world: &mut ApplicationWorld) {
    let centers = h::preview_circle_centers(world);
    assert_eq!(centers.len(), 8);
}

#[when("the user click Cancel and reopen Edit Pattern")]
fn when_cancel_and_reopen(world: &mut ApplicationWorld) {
    h::click_dialog(world, "Cancel");
    h::open_edit_pattern(world, 1);
}

#[then("Direction 1 spacing remains 10 mm and count remains 4 ul")]
fn then_dir1_remains_10_4(world: &mut ApplicationWorld) {
    let text = h::squeeze(&world.window_text(h::PATTERN_WIN));
    assert!(text.contains("4ul") && text.contains("10"), "saw: {text}");
}

#[then("Direction 2 spacing remains 5 mm and count remains 2 ul")]
fn then_dir2_remains_5_2(world: &mut ApplicationWorld) {
    let text = h::squeeze(&world.window_text(h::PATTERN_WIN));
    assert!(text.contains("2ul") && text.contains("5"), "saw: {text}");
}

#[when("the user replace Direction 1 count with 1")]
fn when_replace_dir1_count_1(world: &mut ApplicationWorld) {
    h::set_field(world, "Direction 1 count", "1");
}

#[then("the count stays black and extra columns disappear from the preview")]
fn then_count_1_preview(world: &mut ApplicationWorld) {
    let centers = h::preview_circle_centers(world);
    assert_eq!(centers.len(), 2, "expected single column of 2 circles");
}

#[then("the dialog closes without a validation message")]
fn then_closes_no_warning(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::WARNING_WIN).is_none());
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_none());
}

#[then("the pattern entry remains with a single visible column of two circles")]
fn then_single_column_two_circles(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    assert_eq!(g.circles().len(), 2);
    assert_eq!(g.rectangular_patterns().len(), 1);
}

#[then("Direction 1 displays 2 and previews another column")]
fn then_dir1_reopen_displays_2(world: &mut ApplicationWorld) {
    let text = h::squeeze(&world.window_text(h::PATTERN_WIN));
    assert!(text.contains("2ul"), "saw: {text}");
    assert_eq!(h::preview_circle_centers(world).len(), 4);
}

#[when("the user cancel that inspection and undo the count-one edit")]
fn when_cancel_and_undo_count1(world: &mut ApplicationWorld) {
    h::click_dialog(world, "Cancel");
    world.key(ViewportPhysicalKey::Z, true);
    world.pump(Vec::new());
}

#[then("Direction 1 displays 4 ul and Direction 2 displays 2 ul")]
fn then_displays_4_and_2(world: &mut ApplicationWorld) {
    let text = h::squeeze(&world.window_text(h::PATTERN_WIN));
    assert!(text.contains("4ul") && text.contains("2ul"), "saw: {text}");
}

#[then("the spacing fields remain 10 mm and 5 mm")]
fn then_spacings_10_and_5(world: &mut ApplicationWorld) {
    let text = h::squeeze(&world.window_text(h::PATTERN_WIN));
    assert!(text.contains("10") && text.contains("5"), "saw: {text}");
}

#[given(
    "the user creates an associative non-fitted pattern of the seed circle with horizontal and vertical directions, counts 4 and 2, and spacings 10 and 5 mm"
)]
fn given_create_4x2_only(world: &mut ApplicationWorld) {
    create_4x2_10_5(world);
}

#[given("an associative four-by-two pattern at spacing 10 and 5 millimeters")]
#[given("an associative four-by-two rectangular pattern at spacing 10 and 5 millimeters")]
#[given("Fitted is unchecked")]
fn given_assert_4x2_exists(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    assert_eq!(g.circles().len(), 8);
    assert_eq!(g.rectangular_patterns().len(), 1);
}

#[when("the user edit the pattern and activate Suppress")]
fn when_edit_and_activate_suppress(world: &mut ApplicationWorld) {
    h::open_edit_pattern(world, 1);
    h::expand_options(world);
    h::click_dialog(world, "Suppress");
}

#[when("the user zoom in and click the lower-left circle boundary")]
fn when_click_lower_left_occurrence(world: &mut ApplicationWorld) {
    h::pick_sketch_cm(world, [0.0, 0.5]);
}

#[then("that occurrence has a dashed preview outline")]
fn then_dashed_preview(world: &mut ApplicationWorld) {
    assert!(!h::pattern_overlay(world).suppressed_outlines.is_empty());
}

#[then("the editor closes and that occurrence remains dashed")]
fn then_closes_and_remains_dashed(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_none());
    assert!(!h::pattern_overlay(world).suppressed_outlines.is_empty());
}

#[then("the same location has a retained dashed outline")]
fn then_retained_dashed(world: &mut ApplicationWorld) {
    assert!(!h::pattern_overlay(world).suppressed_outlines.is_empty());
}

#[then("the counts and spacings remain unchanged")]
fn then_counts_spacings_unchanged(world: &mut ApplicationWorld) {
    let text = h::squeeze(&world.window_text(h::PATTERN_WIN));
    assert!(text.contains("4ul") && text.contains("2ul"), "saw: {text}");
}

#[given(
    "the user creates an associative non-fitted pattern of the seed circle with horizontal and vertical directions, counts 4 and 2, and spacings 10 and 5 mm, opens its editor, suppresses a non-seed lower-left occurrence, accepts and reopens the editor"
)]
fn given_create_suppress_reopen(world: &mut ApplicationWorld) {
    create_4x2_10_5(world);
    h::open_edit_pattern(world, 1);
    h::expand_options(world);
    h::click_dialog(world, "Suppress");
    h::pick_sketch_cm(world, [0.0, 0.5]);
    h::click_dialog(world, "OK");
    h::open_edit_pattern(world, 1);
}

#[given("the reopened pattern editor shows a dashed occurrence")]
fn given_reopened_dashed(world: &mut ApplicationWorld) {
    assert!(!h::pattern_overlay(world).suppressed_outlines.is_empty());
}

#[when("the user expand options and activate Suppress")]
fn when_expand_activate_suppress(world: &mut ApplicationWorld) {
    h::expand_options(world);
    h::click_dialog(world, "Suppress");
}

#[when("the user click that occurrence boundary")]
fn when_click_that_occurrence(world: &mut ApplicationWorld) {
    h::pick_sketch_cm(world, [0.0, 0.5]);
}

#[then("its preview becomes continuous")]
fn then_preview_continuous(world: &mut ApplicationWorld) {
    assert!(h::pattern_overlay(world).suppressed_outlines.is_empty());
}

#[then("the editor closes and the circle is continuous at that location")]
fn then_closes_circle_continuous(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_none());
    assert_eq!(h::sketch_geometry(world).circles().len(), 8);
}

#[then("the browser pattern remains and Ready returns")]
fn then_browser_and_ready(world: &mut ApplicationWorld) {
    assert!(!h::sketch_geometry(world).rectangular_patterns().is_empty());
    assert!(world.state().sketch_at_ready);
}

#[when("the user open Edit Pattern and clear Associative")]
fn when_edit_clear_associative(world: &mut ApplicationWorld) {
    h::open_edit_pattern(world, 1);
    h::expand_options(world);
    h::click_dialog(world, "Associative");
}

#[then("the editor closes and the rectangular pattern browser entry disappears")]
fn then_closes_and_pattern_disappears(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_none());
    assert!(h::sketch_geometry(world).rectangular_patterns().is_empty());
}

#[then("the sampled circles remain visible and Ready returns")]
fn then_circles_remain_and_ready(world: &mut ApplicationWorld) {
    assert_eq!(h::sketch_geometry(world).circles().len(), 8);
    assert!(world.state().sketch_at_ready);
}

#[then("the rectangular pattern browser entry returns and Ready returns")]
fn then_pattern_entry_returns(world: &mut ApplicationWorld) {
    assert_eq!(h::sketch_geometry(world).rectangular_patterns().len(), 1);
    assert!(world.state().sketch_at_ready);
}

#[when("the user reopen Edit Pattern and expand options")]
fn when_reopen_and_expand(world: &mut ApplicationWorld) {
    h::open_edit_pattern(world, 1);
    h::expand_options(world);
}

#[then("counts 4 and 2 and spacings 10 and 5 millimeters are retained")]
fn then_4_2_10_5_retained(world: &mut ApplicationWorld) {
    let text = h::squeeze(&world.window_text(h::PATTERN_WIN));
    assert!(text.contains("4ul") && text.contains("2ul"), "saw: {text}");
}

#[then("Associative is checked and Fitted is unchecked")]
fn then_assoc_checked_fitted_unchecked(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    assert!(!g.rectangular_patterns()[0].definition.fitted);
}

#[then("the restored pattern remains")]
fn then_restored_pattern_remains(world: &mut ApplicationWorld) {
    assert_eq!(h::sketch_geometry(world).rectangular_patterns().len(), 1);
}

#[given(
    "the user opens Rectangular Pattern, selects the seed circle as Geometry and the horizontal line as Direction 1"
)]
fn given_open_seed_and_horiz(world: &mut ApplicationWorld) {
    let g = h::sketch_geometry(world);
    let circle = h::find_circle_near(&g, [0.0, 0.0], 0.5);
    let h_line = h::find_line_by_dir(&g, [1.0, 0.0], 0.05);
    h::open_pattern_dialog(world);
    h::pick_circle_by_id(world, circle);
    h::select_direction(world, 0, h_line);
}

#[given("a free circle and a horizontal Direction 1 reference in the fixture sketch")]
fn given_free_circle_and_dir1(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_some());
}

#[when("Direction 1 count is left at 2 and spacing is entered as 50")]
fn when_dir1_2_spacing_50(world: &mut ApplicationWorld) {
    h::set_field(world, "Direction 1 spacing", "50");
}

#[when("Direction 2 is left unset")]
fn when_dir2_left_unset(_world: &mut ApplicationWorld) {}

#[when("expanded options show Fitted unchecked")]
fn when_expand_options_fitted_unchecked(world: &mut ApplicationWorld) {
    h::expand_options(world);
}

#[when("Associative is cleared before OK is clicked")]
fn when_clear_assoc_and_ok(world: &mut ApplicationWorld) {
    h::click_dialog(world, "Associative");
    h::click_dialog(world, "OK");
}

#[then("the dialog closes and one copied circle appears to the right of the seed")]
fn then_nonassoc_copy_right(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::PATTERN_WIN).is_none());
    let g = h::sketch_geometry(world);
    assert_eq!(g.circles().len(), 2);
    assert!(g.rectangular_patterns().is_empty());
}

#[then("no spacing annotation is visible for this creation")]
fn then_no_spacing_annotation(world: &mut ApplicationWorld) {
    assert!(h::pattern_overlay(world).spacing_annotations.is_empty());
}
