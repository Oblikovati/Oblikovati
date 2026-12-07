// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for Image chooser, placement, filters, cancel, undo/redo, warning, and visibility.
use super::super::super::ApplicationWorld;
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiSketchImageAction, GuiSketchImageFilter};

#[given("a copy of `fixtures/cad/sketch-image/sketch2-52.opd` is open with Sketch2 being edited")]
#[given(
    "a writable copy of `fixtures/cad/sketch-image/sketch2-52.opd` is open with Sketch2 being edited"
)]
fn open_sketch2_52(world: &mut ApplicationWorld) {
    open_image_fixture(world, "fixtures/cad/sketch-image/sketch2-52.opd", "Sketch2");
}

#[given(
    "a writable copy of `fixtures/cad/sketch-image/sketch-259.opd` is open with Sketch1 being edited"
)]
fn open_sketch_259(world: &mut ApplicationWorld) {
    open_image_fixture(world, "fixtures/cad/sketch-image/sketch-259.opd", "Sketch1");
}

#[given(
    "a writable copy of `fixtures/cad/sketch-image/sketch-255.opd` is open with Sketch1 being edited"
)]
fn open_sketch_255(world: &mut ApplicationWorld) {
    open_image_fixture(world, "fixtures/cad/sketch-image/sketch-255.opd", "Sketch1");
}

#[given("an editable planar sketch and a local reference image file")]
fn editable_planar_sketch(world: &mut ApplicationWorld) {
    assert!(world.app().owner.active_sketch_edit().is_some());
}

#[given(
    "the user opens Image and selects `fixtures/cad/sketch-image/checkerboard.bmp` in the file chooser without enabling Link"
)]
fn open_and_select_checkerboard(world: &mut ApplicationWorld) {
    dispatch_image(world, GuiSketchImageAction::Start);
    let path = fixture_path("fixtures/cad/sketch-image/checkerboard.bmp");
    dispatch_image(
        world,
        GuiSketchImageAction::SelectFile(path.display().to_string()),
    );
    dispatch_image(world, GuiSketchImageAction::SetLink(false));
}

#[given("a checkerboard bitmap is selected in the Image file chooser")]
fn checkerboard_selected(world: &mut ApplicationWorld) {
    let st = image_state(world);
    let chooser = st.chooser.as_ref().expect("Image chooser open");
    assert_eq!(chooser.filename, "checkerboard.bmp");
}

#[given("Link is unchecked")]
fn link_is_unchecked(world: &mut ApplicationWorld) {
    let st = image_state(world);
    let chooser = st.chooser.as_ref().expect("Image chooser open");
    assert!(!chooser.link);
}

#[when("the user click Open and then a canvas placement point")]
fn click_open_and_place(world: &mut ApplicationWorld) {
    dispatch_image(world, GuiSketchImageAction::ConfirmChooser);
    let pixel = sketch_pixel(world, [2.0, 2.0]);
    click_viewport(world, pixel);
}

#[then("the checkerboard appears and the command remains ready for another placement")]
fn checkerboard_appears_and_ready(world: &mut ApplicationWorld) {
    assert_eq!(active_images(world).len(), 1);
    assert!(image_state(world).placement_active);
    world.expect_status("Select Sketch Point");
}

#[then("the image remains and the sketch returns Ready")]
#[then("the already placed image remains and the sketch returns Ready")]
fn image_remains_and_ready(world: &mut ApplicationWorld) {
    assert!(!active_images(world).is_empty());
    assert!(!image_state(world).placement_active);
    world.expect_ready();
}

#[when("the user open Image and cancel its file chooser")]
fn open_and_cancel_chooser(world: &mut ApplicationWorld) {
    dispatch_image(world, GuiSketchImageAction::Start);
    dispatch_image(world, GuiSketchImageAction::CancelChooser);
}

#[then("the chooser closes without a visible new image")]
fn chooser_closed_no_image(world: &mut ApplicationWorld) {
    assert!(image_state(world).chooser.is_none());
    assert!(active_images(world).is_empty());
}

#[given(
    "the user inserts `fixtures/cad/sketch-image/checkerboard.bmp` with Link unchecked and places one image without exiting the placement command"
)]
fn insert_checkerboard_stay_active(world: &mut ApplicationWorld) {
    let path = fixture_path("fixtures/cad/sketch-image/checkerboard.bmp");
    insert_image_file(world, &path, false, [2.0, 2.0], false);
}

#[given("the user have placed one image and Select Sketch Point remains active")]
fn one_image_and_select_point_active(world: &mut ApplicationWorld) {
    assert_eq!(active_images(world).len(), 1);
    assert!(image_state(world).placement_active);
    world.expect_status("Select Sketch Point");
}

#[given(
    "the user inserts `fixtures/cad/sketch-image/checkerboard.bmp` with Link unchecked, places it, and exits the placement command in this session"
)]
fn insert_checkerboard_and_exit(world: &mut ApplicationWorld) {
    let path = fixture_path("fixtures/cad/sketch-image/checkerboard.bmp");
    insert_image_file(world, &path, false, [2.0, 2.0], true);
}

#[given("the initial checkerboard insertion has ended at Ready")]
fn initial_checkerboard_at_ready(world: &mut ApplicationWorld) {
    assert_eq!(active_images(world).len(), 1);
    world.expect_ready();
}

#[then("the image disappears")]
fn image_disappears(world: &mut ApplicationWorld) {
    assert!(active_images(world).is_empty());
}

#[then("the checkerboard is restored")]
fn checkerboard_restored(world: &mut ApplicationWorld) {
    assert_eq!(active_images(world).len(), 1);
}

#[given("Sketch2 is Ready with 52 dimensions needed")]
fn sketch2_ready_52(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert_eq!(world.dimensions_needed(), 52);
}

#[when("the user open Image and select `fixtures/cad/sketch-image/i.bmp`")]
fn open_image_select_i_bmp(world: &mut ApplicationWorld) {
    dispatch_image(world, GuiSketchImageAction::Start);
    let path = fixture_path("fixtures/cad/sketch-image/i.bmp");
    dispatch_image(
        world,
        GuiSketchImageAction::SelectFile(path.display().to_string()),
    );
}

#[when("the user check Link and click Open")]
fn check_link_and_open(world: &mut ApplicationWorld) {
    dispatch_image(world, GuiSketchImageAction::SetLink(true));
    dispatch_image(world, GuiSketchImageAction::ConfirmChooser);
}

#[when("the user click the clear lower-right canvas point and press Escape")]
fn click_lower_right_and_escape(world: &mut ApplicationWorld) {
    let pixel = sketch_pixel(world, [4.0, -2.0]);
    click_viewport(world, pixel);
    world.escape();
}

#[then("Image1 is retained and 56 dimensions needed is displayed")]
fn image1_retained_56_dof(world: &mut ApplicationWorld) {
    let imgs = active_images(world);
    assert_eq!(imgs.len(), 1);
    assert_eq!(imgs[0].display_name(), "Image1");
    assert_eq!(world.dimensions_needed(), 56);
}

#[then("the colored corners distinguish its orientation from the symmetric earlier fixture")]
fn colored_corners_distinguish_orientation(world: &mut ApplicationWorld) {
    let img = find_image_by_name(world, "Image1");
    let corners = rendered_corners(&img);
    let names: Vec<&str> = corners.iter().map(|c| classify_color(*c)).collect();
    assert_eq!(names, vec!["red", "green", "blue", "white"]);
}

#[when("the user open Image and enable Link without selecting a file")]
fn open_image_enable_link_no_file(world: &mut ApplicationWorld) {
    dispatch_image(world, GuiSketchImageAction::Start);
    dispatch_image(world, GuiSketchImageAction::SetLink(true));
}

#[then("Link is checked in the file dialog")]
fn link_checked_in_dialog(world: &mut ApplicationWorld) {
    let st = image_state(world);
    let chooser = st.chooser.as_ref().expect("Image chooser open");
    assert!(chooser.link);
}

#[then("Open closes and the sketch returns Ready without a new image or placement outline")]
fn open_closes_ready_no_image(world: &mut ApplicationWorld) {
    let st = image_state(world);
    assert!(st.chooser.is_none());
    assert!(!st.placement_active);
    assert!(st.placement_preview.is_none());
    assert!(active_images(world).is_empty());
    world.expect_ready();
}

#[when("the user reopen Image")]
fn reopen_image(world: &mut ApplicationWorld) {
    dispatch_image(world, GuiSketchImageAction::Start);
}

#[then("Link is unchecked and the filename is blank")]
fn link_unchecked_filename_blank(world: &mut ApplicationWorld) {
    let st = image_state(world);
    let chooser = st.chooser.as_ref().expect("Image chooser open");
    assert!(!chooser.link);
    assert!(chooser.filename.is_empty());
}

#[given("the Image Open dialog shows All Image Files")]
fn image_open_shows_all_image_files(world: &mut ApplicationWorld) {
    world.ensure_editable_sketch();
    dispatch_image(world, GuiSketchImageAction::Start);
    let st = image_state(world);
    let chooser = st.chooser.as_ref().expect("Image chooser open");
    assert_eq!(chooser.filter, GuiSketchImageFilter::AllImageFiles);
}

#[when("the user expand the file type list")]
#[when("expand its file-type list")]
fn expand_file_type_list(world: &mut ApplicationWorld) {
    dispatch_image(world, GuiSketchImageAction::SetFilterListOpen(true));
}

#[then("the list includes bitmap, GIF, JPEG, PNG, workbook, document and all-files filters")]
#[then("image, document and All Files filters are visible")]
fn file_type_filters_visible(world: &mut ApplicationWorld) {
    let st = image_state(world);
    let chooser = st.chooser.as_ref().expect("Image chooser open");
    assert!(chooser.filter_list_open);
    let labels: Vec<&str> = GuiSketchImageFilter::ALL
        .iter()
        .map(|f| f.label())
        .collect();
    for needle in [
        "Bitmap",
        "GIF",
        "JPEG",
        "PNG",
        "Workbook",
        "Document",
        "All Files",
    ] {
        assert!(
            labels.iter().any(|l| l.contains(needle)),
            "expected filter containing {needle} in {labels:?}"
        );
    }
}

#[then("the list closes while Open remains active with All Image Files selected")]
#[then("only the filter list closes")]
fn filter_list_closes_only(world: &mut ApplicationWorld) {
    let st = image_state(world);
    let chooser = st
        .chooser
        .as_ref()
        .expect("Image chooser should remain open");
    assert!(!chooser.filter_list_open);
    assert_eq!(chooser.filter, GuiSketchImageFilter::AllImageFiles);
}

#[given("the sketch is Ready with count 259")]
fn sketch_ready_259(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert_eq!(world.dimensions_needed(), 259);
}

#[when("the user open Image and check Link")]
fn open_image_and_check_link(world: &mut ApplicationWorld) {
    dispatch_image(world, GuiSketchImageAction::Start);
    dispatch_image(world, GuiSketchImageAction::SetLink(true));
}

#[then("the sketch returns Ready without a new visible image or browser node")]
fn returns_ready_no_image_or_browser(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert!(active_images(world).is_empty());
    let browser_imgs = world.state().browser.as_ref().map_or(0, |b| b.images.len());
    assert_eq!(browser_imgs, 0);
}

#[then("Link is unchecked and All Image Files remains selected")]
fn link_unchecked_all_image_files(world: &mut ApplicationWorld) {
    let st = image_state(world);
    let chooser = st.chooser.as_ref().expect("Image chooser open");
    assert!(!chooser.link);
    assert_eq!(chooser.filter, GuiSketchImageFilter::AllImageFiles);
}

#[given(
    "the user inserts `fixtures/cad/sketch-image/i.bmp` as Image1, exits placement, then opens Image and navigates to `fixtures/cad/sketch-image`"
)]
#[given(
    "the user inserts `fixtures/cad/sketch-image/i.bmp` with Link checked as Image1, exits placement, then opens Image and navigates to `fixtures/cad/sketch-image`"
)]
fn insert_i_bmp_then_open_dir(world: &mut ApplicationWorld) {
    let i_path = fixture_path("fixtures/cad/sketch-image/i.bmp");
    insert_image_file(world, &i_path, true, [-4.0, 2.0], true);
    dispatch_image(world, GuiSketchImageAction::Start);
    let dir = fixture_path("fixtures/cad/sketch-image");
    dispatch_image(
        world,
        GuiSketchImageAction::NavigateDirectory(dir.display().to_string()),
    );
}

#[given("a reference bitmap is available in the file picker")]
fn reference_bitmap_available(world: &mut ApplicationWorld) {
    let st = image_state(world);
    let chooser = st.chooser.as_ref().expect("Image chooser open");
    assert!(chooser.entries.iter().any(|e| e.name == "checkerboard.bmp"));
}

#[when("the user select its row, check Link and click Open separately")]
fn select_row_check_link_open(world: &mut ApplicationWorld) {
    dispatch_image(
        world,
        GuiSketchImageAction::SelectFile("checkerboard.bmp".into()),
    );
    dispatch_image(world, GuiSketchImageAction::SetLink(true));
    dispatch_image(world, GuiSketchImageAction::ConfirmChooser);
}

#[then("Select Sketch Point and a placement outline appear")]
#[then("the placement prompt and outline appear")]
fn select_point_and_outline_appear(world: &mut ApplicationWorld) {
    assert!(image_state(world).placement_active);
    world.expect_status("Select Sketch Point");
}

#[when("the user click a clear canvas point and press Escape")]
#[when("the user place it and press Escape")]
fn click_clear_point_and_escape(world: &mut ApplicationWorld) {
    let pixel = sketch_pixel(world, [2.0, 0.0]);
    click_viewport(world, pixel);
    world.escape();
}

#[then("Image2 remains in the browser and checkerboard is visible with count 263")]
fn image2_remains_263(world: &mut ApplicationWorld) {
    assert_eq!(active_images(world).len(), 2);
    let img2 = find_image_by_name(world, "Image2");
    assert!(img2.visible);
    assert_eq!(world.dimensions_needed(), 263);
}

#[then("no image property operations have been performed since insertion")]
fn no_property_ops_since_insertion(world: &mut ApplicationWorld) {
    let img2 = find_image_by_name(world, "Image2");
    assert!(!img2.use_mask);
    assert_eq!(img2.orientation, Default::default());
}

#[when("the user undo insertion")]
fn undo_insertion(world: &mut ApplicationWorld) {
    world.undo();
}

#[then("Image2 and its browser node disappear and count is 259")]
#[then("Image2 and its browser node disappear and count returns to 259")]
fn image2_disappears_259(world: &mut ApplicationWorld) {
    assert_eq!(active_images(world).len(), 1);
    assert_eq!(world.dimensions_needed(), 259);
    let browser_imgs = world.state().browser.as_ref().map_or(0, |b| b.images.len());
    assert_eq!(browser_imgs, 1);
}

#[when("the user redo insertion")]
fn redo_insertion(world: &mut ApplicationWorld) {
    world.redo();
}

#[then("the unmasked original-orientation checkerboard returns with count 263")]
fn unmasked_checkerboard_returns_263(world: &mut ApplicationWorld) {
    let img2 = find_image_by_name(world, "Image2");
    assert!(!img2.use_mask);
    assert_eq!(img2.orientation, Default::default());
    assert_eq!(world.dimensions_needed(), 263);
}

#[then("the prior sketch is restored with count 259")]
fn prior_sketch_259(world: &mut ApplicationWorld) {
    assert_eq!(active_images(world).len(), 1);
    assert_eq!(world.dimensions_needed(), 259);
}

#[given("the user opens the Image file chooser and navigates to `fixtures/cad/sketch-image`")]
fn open_chooser_navigate_fixture_dir(world: &mut ApplicationWorld) {
    dispatch_image(world, GuiSketchImageAction::Start);
    let dir = fixture_path("fixtures/cad/sketch-image");
    dispatch_image(
        world,
        GuiSketchImageAction::NavigateDirectory(dir.display().to_string()),
    );
}

#[given("the Image file picker is open and `fixtures/cad/sketch-image/z.bmp` is available")]
fn z_bmp_available(world: &mut ApplicationWorld) {
    let st = image_state(world);
    let chooser = st.chooser.as_ref().expect("Image chooser open");
    assert!(chooser.entries.iter().any(|e| e.name == "z.bmp"));
}

#[when("the user select and Open the 50-byte malformed z.bmp")]
fn select_and_open_z_bmp(world: &mut ApplicationWorld) {
    dispatch_image(world, GuiSketchImageAction::SelectFile("z.bmp".into()));
    dispatch_image(world, GuiSketchImageAction::ConfirmChooser);
}

#[then("a modal says that z.bmp is too large to insert")]
fn modal_says_z_bmp_too_large(world: &mut ApplicationWorld) {
    let msg = image_state(world)
        .warning_modal
        .expect("warning modal should be open");
    assert!(
        msg.contains("z.bmp") && msg.contains("too large to insert"),
        "unexpected warning modal text: {msg}"
    );
}

#[when("the user acknowledge it")]
fn acknowledge_warning(world: &mut ApplicationWorld) {
    dispatch_image(world, GuiSketchImageAction::AcknowledgeWarning);
}

#[then("the sketch returns without another image node")]
fn returns_without_image_node(world: &mut ApplicationWorld) {
    assert!(image_state(world).warning_modal.is_none());
    assert!(active_images(world).is_empty());
    world.expect_ready();
}

#[given("the Image file picker is open and the PNG fixture is available")]
fn png_fixture_available(world: &mut ApplicationWorld) {
    let st = image_state(world);
    let chooser = st.chooser.as_ref().expect("Image chooser open");
    assert!(chooser.entries.iter().any(|e| e.name == "p.png"));
}

#[when("the user select p.png with Link unchecked and click Open")]
fn select_p_png_unlinked_open(world: &mut ApplicationWorld) {
    dispatch_image(world, GuiSketchImageAction::SelectFile("p.png".into()));
    dispatch_image(world, GuiSketchImageAction::SetLink(false));
    dispatch_image(world, GuiSketchImageAction::ConfirmChooser);
}

#[then("Image2 remains and 60 dimensions needed is displayed")]
fn image2_remains_60_dof(world: &mut ApplicationWorld) {
    assert_eq!(active_images(world).len(), 2);
    assert_eq!(find_image_by_name(world, "Image2").display_name(), "Image2");
    assert_eq!(world.dimensions_needed(), 60);
}
