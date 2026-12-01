// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for direct drag rejection, Move, Scale, and Measure on Sketch Images.
use super::super::super::ApplicationWorld;
use super::helpers::*;
use crate::work_sketch::HeadSketchWork as _;
use cucumber::{given, then, when};
use oblikovati_gui::{
    GuiInspectAction, GuiSketchImageAction, GuiSketchMoveAction, GuiSketchScaleAction,
    GuiSketchScaleStage,
};
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers};

#[given("the restored linked Image2 at its original bounds and count 263")]
fn restored_linked_image2_263(world: &mut ApplicationWorld) {
    let img2 = find_image_by_name(world, "Image2");
    assert!(img2.linked);
    assert_eq!(world.dimensions_needed(), 263);
    STATE.with(|s| {
        let mut st = s.borrow_mut();
        st.saved_anchor = Some(img2.anchor);
        st.saved_size = Some(img2.display_size());
    });
}

#[when("the user perform interior and corner drags separately")]
fn interior_and_corner_drags(world: &mut ApplicationWorld) {
    let img2 = find_image_by_name(world, "Image2");
    let [bl, _br, tr, _tl] = img2.corners();
    let center = [(bl[0] + tr[0]) * 0.5, (bl[1] + tr[1]) * 0.5];
    let center_px = sketch_pixel(world, center);
    drag_viewport(world, center_px, [30, -30]);
    let bl_px = sketch_pixel(world, bl);
    drag_viewport(world, bl_px, [-25, 25]);
}

fn drag_viewport(world: &mut ApplicationWorld, start: [i32; 2], delta: [i32; 2]) {
    let end = [start[0] + delta[0], start[1] + delta[1]];
    let modifiers = ViewportModifiers::default();
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position: start,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position: start,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Motion {
            position: end,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: false,
            position: end,
            modifiers,
        }),
    ]);
}

#[then("its visible bounds remain unchanged in those trials")]
fn visible_bounds_unchanged(world: &mut ApplicationWorld) {
    let img2 = find_image_by_name(world, "Image2");
    let (orig_anchor, orig_size) = STATE.with(|s| {
        let st = s.borrow();
        (
            st.saved_anchor.expect("saved anchor"),
            st.saved_size.expect("saved size"),
        )
    });
    assert!((img2.anchor[0] - orig_anchor[0]).abs() < 1e-6);
    assert!((img2.anchor[1] - orig_anchor[1]).abs() < 1e-6);
    assert!((img2.display_size()[0] - orig_size[0]).abs() < 1e-6);
    assert!((img2.display_size()[1] - orig_size[1]).abs() < 1e-6);
}

#[when("the user select Image2 in the browser and invoke Move")]
fn select_image2_invoke_move(world: &mut ApplicationWorld) {
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("active sketch edit");
    let img2 = find_image_by_name(world, "Image2");
    dispatch_image(
        world,
        GuiSketchImageAction::SelectBrowser {
            sketch: edit.sketch,
            image: img2.id,
        },
    );
    world
        .app()
        .owner
        .sketch_move_from_gui(GuiSketchMoveAction::Start)
        .expect("start sketch Move");
    world.pump(Vec::new());
}

#[when("select its right boundary and activate Base Point")]
fn move_select_right_boundary_and_base_point(world: &mut ApplicationWorld) {
    let mid = right_boundary_midpoint(world);
    let mid_px = sketch_pixel(world, mid);
    click_viewport(world, mid_px);
    if world
        .state()
        .sketch_move
        .as_ref()
        .is_some_and(|m| m.stage == oblikovati_gui::GuiSketchMoveStage::Geometry)
    {
        world
            .app()
            .owner
            .sketch_move_from_gui(GuiSketchMoveAction::ChooseBase)
            .expect("activate Move Base Point");
        world.pump(Vec::new());
    }
}

#[then("Select base point appears")]
fn select_base_point_appears(world: &mut ApplicationWorld) {
    world.expect_status("base point");
}

#[when("the user click its lower-left corner and an endpoint 100 pixels above it")]
fn move_click_lower_left_and_100px_above(world: &mut ApplicationWorld) {
    let img2 = find_image_by_name(world, "Image2");
    let [bl, _, _, _] = img2.corners();
    let base_px = sketch_pixel(world, bl);
    click_viewport(world, base_px);
    let target_px = [base_px[0], base_px[1] - 100];
    click_viewport(world, target_px);
}

#[then("the whole checkerboard moves upward and Select geometry to move appears")]
fn checkerboard_moves_upward_select_geometry(world: &mut ApplicationWorld) {
    let img2 = find_image_by_name(world, "Image2");
    let orig_anchor = STATE
        .with(|s| s.borrow().saved_anchor)
        .expect("saved anchor");
    let moved = (img2.anchor[0] - orig_anchor[0]).hypot(img2.anchor[1] - orig_anchor[1]);
    assert!(
        moved > 1e-3,
        "expected image to move from {orig_anchor:?}, got {:?}",
        img2.anchor
    );
    world.expect_status("Select geometry");
}

#[when("the user press Escape and then click Done separately")]
fn press_escape_then_done(world: &mut ApplicationWorld) {
    world.escape();
    let _ = world
        .app()
        .owner
        .sketch_move_from_gui(GuiSketchMoveAction::Done);
    world.pump(Vec::new());
}

#[then("Move closes and the relocated image remains with count 263")]
fn move_closes_relocated_263(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_move.is_none());
    let img2 = find_image_by_name(world, "Image2");
    let orig_anchor = STATE
        .with(|s| s.borrow().saved_anchor)
        .expect("saved anchor");
    let moved = (img2.anchor[0] - orig_anchor[0]).hypot(img2.anchor[1] - orig_anchor[1]);
    assert!(moved > 1e-3);
    assert_eq!(world.dimensions_needed(), 263);
}

#[then("the original image location returns")]
#[then("the original location is restored")]
fn original_image_location_returns(world: &mut ApplicationWorld) {
    let img2 = find_image_by_name(world, "Image2");
    let orig_anchor = STATE
        .with(|s| s.borrow().saved_anchor)
        .expect("saved anchor");
    assert!((img2.anchor[0] - orig_anchor[0]).abs() < 1e-5);
    assert!((img2.anchor[1] - orig_anchor[1]).abs() < 1e-5);
}

#[then("the relocated image returns")]
fn relocated_image_returns(world: &mut ApplicationWorld) {
    let img2 = find_image_by_name(world, "Image2");
    let orig_anchor = STATE
        .with(|s| s.borrow().saved_anchor)
        .expect("saved anchor");
    let moved = (img2.anchor[0] - orig_anchor[0]).hypot(img2.anchor[1] - orig_anchor[1]);
    assert!(moved > 1e-3);
}

#[given(
    "the user measures Image2 boundaries and confirms the original lengths are 22.575 mm and 16.931 mm before closing Measure"
)]
fn measure_original_boundaries_and_close(world: &mut ApplicationWorld) {
    let (a, b) = measure_image2_boundaries(world);
    assert_lengths_match(a, b, 22.575, 16.931);
    close_measure(world);
}

#[given("Image2 restored to its original location and size")]
fn image2_at_original_location_and_size(world: &mut ApplicationWorld) {
    let img2 = find_image_by_name(world, "Image2");
    let (orig_anchor, orig_size) = STATE.with(|s| {
        let st = s.borrow();
        (
            st.saved_anchor.expect("saved anchor"),
            st.saved_size.expect("saved size"),
        )
    });
    assert!((img2.anchor[0] - orig_anchor[0]).abs() < 1e-5);
    assert!((img2.display_size()[0] - orig_size[0]).abs() < 1e-5);
}

#[when("the user invoke Scale and select its right boundary")]
fn invoke_scale_and_select_right_boundary(world: &mut ApplicationWorld) {
    world
        .app()
        .owner
        .sketch_scale_from_gui(GuiSketchScaleAction::Start)
        .expect("start sketch Scale");
    world.pump(Vec::new());
    let mid = right_boundary_midpoint(world);
    let mid_px = sketch_pixel(world, mid);
    click_viewport(world, mid_px);
}

#[when("activate Base Point and select its lower-left corner")]
fn scale_activate_base_and_select_lower_left(world: &mut ApplicationWorld) {
    world
        .app()
        .owner
        .sketch_scale_from_gui(GuiSketchScaleAction::ChooseBasePoint)
        .expect("activate Scale Base Point");
    world.pump(Vec::new());
    let img2 = find_image_by_name(world, "Image2");
    let [bl, _, _, _] = img2.corners();
    let bl_px = sketch_pixel(world, bl);
    click_viewport(world, bl_px);
}

#[then("factor 0,000 is selected and Apply is disabled")]
fn factor_zero_selected_apply_disabled(world: &mut ApplicationWorld) {
    let state = world.state();
    let scale = state.sketch_scale.as_ref().expect("Scale panel active");
    assert_eq!(scale.stage, GuiSketchScaleStage::Factor);
    assert!(scale.factor == "0" || scale.factor == "0.000" || scale.factor == "0,000");
    assert!(!scale.apply_enabled);
}

#[then("an enlarged boundary previews and Apply becomes enabled")]
fn enlarged_boundary_previews_apply_enabled(world: &mut ApplicationWorld) {
    let state = world.state();
    let scale = state.sketch_scale.as_ref().expect("Scale panel active");
    assert!(scale.apply_enabled);
    assert!(world.app().owner.sketch_preview().is_some());
}

#[when("the user click Apply and then Done separately")]
fn scale_click_apply_then_done(world: &mut ApplicationWorld) {
    world
        .app()
        .owner
        .sketch_scale_from_gui(GuiSketchScaleAction::Apply)
        .expect("Scale Apply");
    world.pump(Vec::new());
    world
        .app()
        .owner
        .sketch_scale_from_gui(GuiSketchScaleAction::Done)
        .expect("Scale Done");
    world.pump(Vec::new());
}

#[then("the enlarged bitmap remains with count 263")]
fn enlarged_bitmap_remains_263(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_scale.is_none());
    let img2 = find_image_by_name(world, "Image2");
    let orig_size = STATE.with(|s| s.borrow().saved_size).expect("saved size");
    assert!((img2.display_size()[0] - orig_size[0] * 2.0).abs() < 1e-4);
    assert!((img2.display_size()[1] - orig_size[1] * 2.0).abs() < 1e-4);
    assert_eq!(world.dimensions_needed(), 263);
}

#[when("the user measure its right and lower boundaries separately")]
fn measure_right_and_lower(world: &mut ApplicationWorld) {
    let (a, b) = measure_image2_boundaries(world);
    STATE.with(|s| s.borrow_mut().measured_lengths = vec![a, b]);
}

#[then("lengths are 45,150 mm and 33,862 mm respectively")]
fn lengths_45_150_and_33_862(world: &mut ApplicationWorld) {
    let _ = world;
    let lens = STATE.with(|s| s.borrow().measured_lengths.clone());
    assert_eq!(lens.len(), 2);
    assert_lengths_match(lens[0], lens[1], 45.150, 33.862);
}

#[then("the original image size returns")]
fn original_image_size_returns(world: &mut ApplicationWorld) {
    let img2 = find_image_by_name(world, "Image2");
    let orig_size = STATE.with(|s| s.borrow().saved_size).expect("saved size");
    assert!((img2.display_size()[0] - orig_size[0]).abs() < 1e-4);
    assert!((img2.display_size()[1] - orig_size[1]).abs() < 1e-4);
}

#[then("the enlarged image returns")]
fn enlarged_image_returns(world: &mut ApplicationWorld) {
    let img2 = find_image_by_name(world, "Image2");
    let orig_size = STATE.with(|s| s.borrow().saved_size).expect("saved size");
    assert!((img2.display_size()[0] - orig_size[0] * 2.0).abs() < 1e-4);
    assert!((img2.display_size()[1] - orig_size[1] * 2.0).abs() < 1e-4);
}

#[when("the user undo again and measure the original boundaries separately")]
fn undo_again_and_measure_original(world: &mut ApplicationWorld) {
    world.undo();
    let (a, b) = measure_image2_boundaries(world);
    STATE.with(|s| s.borrow_mut().measured_lengths = vec![a, b]);
}

#[then("lengths are 22,575 mm and 16,931 mm respectively")]
fn lengths_22_575_and_16_931(world: &mut ApplicationWorld) {
    let _ = world;
    let lens = STATE.with(|s| s.borrow().measured_lengths.clone());
    assert_eq!(lens.len(), 2);
    assert_lengths_match(lens[0], lens[1], 22.575, 16.931);
}

#[when("the user close Measure and undo insertion")]
fn close_measure_and_undo_insertion(world: &mut ApplicationWorld) {
    close_measure(world);
    world.undo();
}

fn right_boundary_midpoint(world: &mut ApplicationWorld) -> [f64; 2] {
    let img2 = find_image_by_name(world, "Image2");
    let edges = img2.boundary_edges();
    let (a, b) = edges[1];
    [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]
}

fn measure_image2_boundaries(world: &mut ApplicationWorld) -> (f64, f64) {
    world
        .app()
        .owner
        .inspect_from_gui(GuiInspectAction::StartMeasure)
        .expect("start Measure");
    world.pump(Vec::new());
    let img2 = find_image_by_name(world, "Image2");
    let edges = img2.boundary_edges();
    let bottom_mid = [
        (edges[0].0[0] + edges[0].1[0]) * 0.5,
        (edges[0].0[1] + edges[0].1[1]) * 0.5,
    ];
    let right_mid = [
        (edges[1].0[0] + edges[1].1[0]) * 0.5,
        (edges[1].0[1] + edges[1].1[1]) * 0.5,
    ];
    let b_px = sketch_pixel(world, bottom_mid);
    click_viewport(world, b_px);
    let len0 = parse_measured_mm(world);
    let r_px = sketch_pixel(world, right_mid);
    click_viewport(world, r_px);
    let len1 = parse_measured_mm(world);
    (len0, len1)
}

fn parse_measured_mm(world: &mut ApplicationWorld) -> f64 {
    let rows = world
        .state()
        .measure
        .as_ref()
        .map(|m| m.rows.clone())
        .unwrap_or_default();
    let row = rows
        .iter()
        .find(|r| r.contains("Length"))
        .unwrap_or_else(|| panic!("expected Length row in Measure, got {rows:?}"));
    row.split_whitespace()
        .find_map(|tok| tok.replace(',', ".").parse::<f64>().ok())
        .unwrap_or_else(|| panic!("failed to parse numeric length from {row:?}"))
}

fn assert_lengths_match(a: f64, b: f64, expected_long: f64, expected_short: f64) {
    let long = a.max(b);
    let short = a.min(b);
    assert!(
        (long - expected_long).abs() < 0.02 && (short - expected_short).abs() < 0.02,
        "expected ({expected_long:.3}, {expected_short:.3}), got ({a:.3}, {b:.3})"
    );
}

fn close_measure(world: &mut ApplicationWorld) {
    let _ = world
        .app()
        .owner
        .inspect_from_gui(GuiInspectAction::FinishMeasure);
    world.pump(Vec::new());
}
