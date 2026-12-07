// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for Image Properties, Orientation controls, Use Mask, and Set Chroma Key.
use super::super::super::ApplicationWorld;
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiSketchImageAction, GuiSketchImageOrientationAction};

#[given(
    "the user inserts `fixtures/cad/sketch-image/i.bmp` as Image1, then inserts `fixtures/cad/sketch-image/checkerboard.bmp` with Link checked as Image2 and exits placement"
)]
#[given(
    "the user inserts `fixtures/cad/sketch-image/i.bmp` as Image1, then inserts `fixtures/cad/sketch-image/checkerboard.bmp` with Link checked as Image2 and exits placement in this session"
)]
fn insert_i_and_checkerboard(world: &mut ApplicationWorld) {
    let i_path = fixture_path("fixtures/cad/sketch-image/i.bmp");
    insert_image_file(world, &i_path, true, [-4.0, 2.0], true);
    let cb_path = fixture_path("fixtures/cad/sketch-image/checkerboard.bmp");
    insert_image_file(world, &cb_path, true, [2.0, 0.0], true);
    let img2 = find_image_by_name(world, "Image2");
    STATE.with(|s| {
        let mut st = s.borrow_mut();
        st.saved_anchor = Some(img2.anchor);
        st.saved_size = Some(img2.display_size());
        st.baseline_phase_flip = Some(img2.orientation.flip_horizontal);
    });
}

#[given("a newly inserted linked Image2")]
fn newly_inserted_linked_image2(world: &mut ApplicationWorld) {
    let img2 = find_image_by_name(world, "Image2");
    assert!(img2.linked);
    assert!(!img2.use_mask);
}

#[when("the user open its Properties from the browser context menu")]
#[when("the user reopen Image Properties")]
fn open_image2_properties(world: &mut ApplicationWorld) {
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("active sketch edit");
    let img2 = find_image_by_name(world, "Image2");
    dispatch_image(
        world,
        GuiSketchImageAction::OpenProperties {
            sketch: edit.sketch,
            image: img2.id,
        },
    );
}

#[then("Not transparent is selected and four Orientation icons are visible")]
fn not_transparent_and_four_orientations(world: &mut ApplicationWorld) {
    let st = image_state(world);
    let props = st.properties.as_ref().expect("Image Properties open");
    assert!(!props.use_mask);
}

#[when("the user click the lower-right Orientation icon")]
#[when("the user click lower-right Orientation")]
fn click_lower_right_orientation(world: &mut ApplicationWorld) {
    dispatch_image(
        world,
        GuiSketchImageAction::ApplyOrientation(GuiSketchImageOrientationAction::LowerRight),
    );
}

#[when("the user click upper-left Orientation")]
fn click_upper_left_orientation(world: &mut ApplicationWorld) {
    dispatch_image(
        world,
        GuiSketchImageAction::ApplyOrientation(GuiSketchImageOrientationAction::UpperLeft),
    );
}

#[when("the user click upper-right Orientation")]
fn click_upper_right_orientation(world: &mut ApplicationWorld) {
    dispatch_image(
        world,
        GuiSketchImageAction::ApplyOrientation(GuiSketchImageOrientationAction::UpperRight),
    );
}

#[when("the user click lower-left Orientation")]
fn click_lower_left_orientation(world: &mut ApplicationWorld) {
    dispatch_image(
        world,
        GuiSketchImageAction::ApplyOrientation(GuiSketchImageOrientationAction::LowerLeft),
    );
}

#[then("the checker pattern phase changes within the same apparent bounds")]
fn checker_phase_changes_same_bounds(world: &mut ApplicationWorld) {
    let img2 = find_image_by_name(world, "Image2");
    let orig_size = STATE.with(|s| s.borrow().saved_size).expect("saved size");
    assert!((img2.display_size()[0] - orig_size[0]).abs() < 1e-6);
    assert!((img2.display_size()[1] - orig_size[1]).abs() < 1e-6);
    assert!(img2.orientation.flip_horizontal);
    // After horizontal flip, top-left is blue and bottom-left is yellow.
    let corners = rendered_corners(&img2);
    assert_eq!(classify_color(corners[0]), "blue");
    assert_eq!(classify_color(corners[2]), "yellow");
}

#[when("the user select Use Mask")]
fn select_use_mask(world: &mut ApplicationWorld) {
    dispatch_image(world, GuiSketchImageAction::SetUseMask(true));
}

#[then("yellow checker squares become background-colored")]
#[then("the mask effect remains after both dialogs close")]
#[then("the mask effect returns")]
fn yellow_squares_masked(world: &mut ApplicationWorld) {
    let img2 = find_image_by_name(world, "Image2");
    assert!(img2.use_mask);
    let corners = rendered_corners(&img2);
    assert_eq!(classify_color(corners[2]), "masked");
    assert_eq!(classify_color(corners[0]), "blue");
}

#[when("the user open Set Chroma Key and expand Define Custom Colors")]
fn open_chroma_key_and_expand(world: &mut ApplicationWorld) {
    dispatch_image(world, GuiSketchImageAction::OpenChromaKey);
    dispatch_image(world, GuiSketchImageAction::ExpandCustomColors);
}

#[then("RGB 240/180/40 and Hue/Sat/Lum 28/209/132 are displayed")]
fn rgb_and_hsl_displayed(world: &mut ApplicationWorld) {
    let st = image_state(world);
    let chroma = st
        .properties
        .as_ref()
        .and_then(|p| p.chroma_dialog.as_ref())
        .expect("Chroma Key dialog open");
    assert!(chroma.custom_expanded);
    assert_eq!(chroma.selected_rgb, [240, 180, 40]);
    assert_eq!(chroma.hsl, [28, 209, 132]);
}

#[when("the user cancel Color and press Escape in Image Properties")]
fn cancel_color_and_escape_properties(world: &mut ApplicationWorld) {
    dispatch_image(world, GuiSketchImageAction::CancelChromaKey);
    dispatch_image(world, GuiSketchImageAction::ClosePropertiesEscape);
    assert!(image_state(world).properties.is_none());
}

#[then("Use Mask remains selected")]
fn use_mask_remains_selected(world: &mut ApplicationWorld) {
    let st = image_state(world);
    let props = st.properties.as_ref().expect("Image Properties open");
    assert!(props.use_mask);
}

#[when("the user close unchanged Properties with OK and undo")]
fn close_ok_and_undo(world: &mut ApplicationWorld) {
    dispatch_image(world, GuiSketchImageAction::ClosePropertiesOk);
    world.undo();
}

#[then("yellow checker squares return while Image2 remains")]
fn yellow_squares_return_image2_remains(world: &mut ApplicationWorld) {
    let img2 = find_image_by_name(world, "Image2");
    assert!(!img2.use_mask);
    let corners = rendered_corners(&img2);
    assert_eq!(classify_color(corners[2]), "yellow");
}

#[when("the user undo mask and then the preceding orientation operation separately")]
fn undo_mask_then_orientation(world: &mut ApplicationWorld) {
    world.undo();
    assert!(!find_image_by_name(world, "Image2").use_mask);
    world.undo();
}

#[then("the original checker phase returns")]
fn original_checker_phase_returns(world: &mut ApplicationWorld) {
    let img2 = find_image_by_name(world, "Image2");
    assert_eq!(img2.orientation, Default::default());
    let corners = rendered_corners(&img2);
    assert_eq!(classify_color(corners[0]), "yellow");
}

#[given(
    "the user inserts `fixtures/cad/sketch-image/i.bmp`, opens its Properties, and chooses the orientation showing green and white above red and blue"
)]
fn insert_i_bmp_choose_green_white_over_red_blue(world: &mut ApplicationWorld) {
    let path = fixture_path("fixtures/cad/sketch-image/i.bmp");
    insert_image_file(world, &path, false, [0.0, 0.0], true);
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("active sketch edit");
    let img1 = find_image_by_name(world, "Image1");
    dispatch_image(
        world,
        GuiSketchImageAction::OpenProperties {
            sketch: edit.sketch,
            image: img1.id,
        },
    );
    // Rotate 90 CCW from source [R, G / B, W] -> [G, W / R, B] with horizontal bar.
    dispatch_image(
        world,
        GuiSketchImageAction::ApplyOrientation(GuiSketchImageOrientationAction::UpperLeft),
    );
}

#[given("Image Properties is open for an image with screen corners green white over red blue")]
fn properties_open_green_white_over_red_blue(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_image.properties.is_some());
    assert_i_bmp_corners(world, ["green", "white", "red", "blue"], false);
}

#[then("its corners become white blue over green red and the bar is vertical")]
fn corners_white_blue_over_green_red_vertical(world: &mut ApplicationWorld) {
    assert_i_bmp_corners(world, ["white", "blue", "green", "red"], true);
}

#[then("the baseline corners and horizontal bar return")]
fn baseline_corners_and_horizontal_bar(world: &mut ApplicationWorld) {
    assert_i_bmp_corners(world, ["green", "white", "red", "blue"], false);
}

#[then("corners become red blue over green white")]
fn corners_red_blue_over_green_white(world: &mut ApplicationWorld) {
    assert_i_bmp_corners(world, ["red", "blue", "green", "white"], false);
}

#[then("corners become blue red over white green")]
fn corners_blue_red_over_white_green(world: &mut ApplicationWorld) {
    assert_i_bmp_corners(world, ["blue", "red", "white", "green"], false);
}

fn assert_i_bmp_corners(world: &mut ApplicationWorld, expected: [&str; 4], vertical: bool) {
    let img = find_image_by_name(world, "Image1");
    let corners = rendered_corners(&img);
    let actual: Vec<&str> = corners.iter().map(|c| classify_color(*c)).collect();
    assert_eq!(actual, expected);
    assert_eq!(dark_bar_is_vertical(&img), vertical);
}

#[given(
    "the user inserts a writable copy of i.bmp, opens Image Properties and selects the reflected orientation with Not transparent"
)]
fn insert_writable_i_bmp_reflected(world: &mut ApplicationWorld) {
    let path = STATE
        .with(|s| s.borrow().working_i_bmp.clone())
        .expect("staged i.bmp");
    insert_image_file(world, &path, false, [0.0, 0.0], true);
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("active sketch edit");
    let img1 = find_image_by_name(world, "Image1");
    dispatch_image(
        world,
        GuiSketchImageAction::OpenProperties {
            sketch: edit.sketch,
            image: img1.id,
        },
    );
    // Rotate 90 CW (UpperRight) -> [B, R / W, G] where bottom-left is white!
    dispatch_image(
        world,
        GuiSketchImageAction::ApplyOrientation(GuiSketchImageOrientationAction::UpperRight),
    );
}

#[given("the reflected asymmetric image has Not transparent selected")]
fn reflected_asymmetric_not_transparent(world: &mut ApplicationWorld) {
    let st = image_state(world);
    let props = st.properties.as_ref().expect("Image Properties open");
    assert!(!props.use_mask);
    assert_i_bmp_corners(world, ["blue", "red", "white", "green"], false);
}

#[then("its white corner becomes background-colored")]
fn white_corner_masked(world: &mut ApplicationWorld) {
    let img = find_image_by_name(world, "Image1");
    assert!(img.use_mask);
    let corners = rendered_corners(&img);
    assert_eq!(classify_color(corners[2]), "masked");
}

#[when("the user open Set Chroma Key and select basic red and accept Color")]
fn open_chroma_select_basic_red_accept(world: &mut ApplicationWorld) {
    dispatch_image(world, GuiSketchImageAction::OpenChromaKey);
    dispatch_image(world, GuiSketchImageAction::SelectChromaKey([255, 0, 0]));
    dispatch_image(world, GuiSketchImageAction::AcceptChromaKey);
}

#[then("the white corner returns and the fixture red remains visible")]
fn white_returns_fixture_red_visible(world: &mut ApplicationWorld) {
    let img = find_image_by_name(world, "Image1");
    assert!(img.use_mask);
    assert_eq!(img.chroma_key, Some([255, 0, 0]));
    let corners = rendered_corners(&img);
    assert_eq!(classify_color(corners[2]), "white");
    assert_eq!(classify_color(corners[1]), "red");
}

#[when("the user close Properties and save and reopen the document")]
fn close_props_save_reopen(world: &mut ApplicationWorld) {
    dispatch_image(world, GuiSketchImageAction::ClosePropertiesOk);
    let path = save_and_close_working_doc(world);
    use crate::work::HeadWork as _;
    world
        .app()
        .owner
        .open_document_from_gui(&oblikovati_api::wire::OpenDocumentArgs {
            full_document_name: path.display().to_string(),
            ..Default::default()
        })
        .expect("reopen saved document");
    world.pump(Vec::new());
    let doc_id = world
        .app()
        .owner
        .documents()
        .workspace()
        .active_document()
        .expect("reopened document");
    let sketch_id = find_sketch_id(world, doc_id, "Sketch2");
    world
        .app()
        .owner
        .begin_sketch_edit(doc_id, sketch_id)
        .expect("edit reopened Sketch2");
    world.pump(Vec::new());
}

#[when("the user inspect Properties and Set Chroma Key")]
fn inspect_properties_and_chroma_key(world: &mut ApplicationWorld) {
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("active sketch edit");
    let img1 = find_image_by_name(world, "Image1");
    dispatch_image(
        world,
        GuiSketchImageAction::OpenProperties {
            sketch: edit.sketch,
            image: img1.id,
        },
    );
    dispatch_image(world, GuiSketchImageAction::OpenChromaKey);
}

#[then("Use Mask and the red selection are retained")]
fn use_mask_and_red_retained(world: &mut ApplicationWorld) {
    let st = image_state(world);
    let props = st.properties.as_ref().expect("Image Properties open");
    assert!(props.use_mask);
    assert_eq!(props.chroma_key, [255, 0, 0]);
    let chroma = props.chroma_dialog.as_ref().expect("Chroma Key open");
    assert_eq!(chroma.selected_rgb, [255, 0, 0]);
}
