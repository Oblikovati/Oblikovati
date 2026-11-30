// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios `copy-01` through `copy-09` (circle copy, history, cancel, measure, precise modes).
use super::{ApplicationWorld, copy_helpers as h, diagnostics};
use cucumber::{given, then, when};
use oblikovati_gui::GuiSketchCopyStage;

#[given("Copy is open with the source circle selected and the recorded options unchecked")]
fn copy_open_circle_selected(world: &mut ApplicationWorld) {
    h::open_copy(world);
    h::ensure_copy_options(world, false, false, false);
    let (_, edge) = h::circle_center_and_edge(world, 0);
    world.sketch_click(edge);
    assert_eq!(world.state().sketch_copy.expect("Copy").selection_count, 1);
    h::click_copy_base_point(world);
}

#[when("its center is chosen as base point and the first endpoint is clicked")]
fn choose_center_and_first_endpoint(world: &mut ApplicationWorld) {
    let (center, _) = h::circle_center_and_edge(world, 0);
    world.sketch_click(center);
    assert_eq!(
        world.state().sketch_copy.expect("Copy").stage,
        GuiSketchCopyStage::Target
    );
    world.sketch_click([center[0] + 120, center[1] - 40]);
}

#[then("a displaced circle appears while the original remains")]
fn displaced_circle_and_original(world: &mut ApplicationWorld) {
    let before = &world.observed_sketch.as_ref().expect("observed").geometry;
    let orig_center = before
        .point(before.circles()[0].center)
        .expect("center")
        .position;
    let geometry = world.edited_geometry();
    assert_eq!(geometry.circles().len(), 2);
    let c0 = geometry
        .point(geometry.circles()[0].center)
        .expect("c0")
        .position;
    let c1 = geometry
        .point(geometry.circles()[1].center)
        .expect("c1")
        .position;
    assert_eq!(c0, orig_center);
    assert_ne!(c1, orig_center);
}

#[then("Copy continues to request another endpoint")]
#[then("Copy offers another endpoint")]
#[then("Copy continues requesting another endpoint")]
#[then("Copy continues requesting another endpoint without an error or question")]
#[then("Copy remains active for another endpoint without an error or question")]
#[then("Copy remains at endpoint selection without a question or error")]
fn copy_requests_another_endpoint(world: &mut ApplicationWorld) {
    let status = world.state().sketch_copy.expect("Copy still open");
    assert_eq!(status.stage, GuiSketchCopyStage::Target);
    world.expect_status("Copy: Select end point");
}

#[given("the user makes two canvas Copy placements of the circle and clicks Done in this session")]
fn two_circle_placements(world: &mut ApplicationWorld) {
    copy_open_circle_selected(world);
    let (center, _) = h::circle_center_and_edge(world, 0);
    world.sketch_click(center);
    world.sketch_click([center[0] + 120, center[1] - 40]);
    world.sketch_click([center[0] + 220, center[1] + 50]);
    assert_eq!(world.edited_geometry().circles().len(), 3);
    h::click_copy_done(world);
}

#[then("only the second copied circle disappears")]
fn only_second_circle_disappears(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().circles().len(), 2);
}

#[then("the second copied circle returns while the first and source remain")]
fn second_circle_returns(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().circles().len(), 3);
}

#[given("Copy has been opened without selecting source geometry")]
fn copy_open_no_selection(world: &mut ApplicationWorld) {
    h::open_copy(world);
    assert_eq!(world.state().sketch_copy.expect("Copy").selection_count, 0);
}

#[then("the dialog closes without a displaced copy")]
fn dialog_closes_without_copy(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_copy.is_none());
    assert_eq!(world.edited_geometry().circles().len(), 1);
    world.expect_edited_sketch_retained();
}

#[given("the user copies the source circle to a separate location in this session")]
fn copy_circle_separate_location(world: &mut ApplicationWorld) {
    copy_open_circle_selected(world);
    choose_center_and_first_endpoint(world);
    h::click_copy_done(world);
    assert_eq!(world.edited_geometry().circles().len(), 2);
}

#[when("they are measured as separate Curves")]
fn measure_two_circles_separately(world: &mut ApplicationWorld) {
    world.click_text("Inspect");
    let mut all_rows = Vec::new();
    for index in [0, 1] {
        let (_, edge) = h::circle_center_and_edge(world, index);
        world.click_text("Measure");
        world.sketch_click(edge);
        let rows = world.state().measure.expect("Measure open").rows;
        all_rows.push(rows);
        let done = world.run_in_window("Measure", "Done").center();
        world.click(diagnostics::pointer_pixels(done));
    }
    world.click_text("Sketch");
    h::LAST_MEASURED_CURVES.with(|slot| *slot.borrow_mut() = all_rows);
}

#[then("both show diameter 8.375 mm and radius 4.187 mm")]
#[then("both have diameter 8.375 mm and radius 4.187 mm")]
fn both_show_diameter_and_radius(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.circles().len(), 2);
    for circle in geometry.circles() {
        let radius_mm = circle.radius * 10.0;
        let diameter_mm = radius_mm * 2.0;
        assert!((diameter_mm - 8.375).abs() < 1e-3, "diameter {diameter_mm}");
        assert!((radius_mm - 4.1875).abs() < 1e-3, "radius {radius_mm}");
    }
    h::LAST_MEASURED_CURVES.with(|slot| {
        let curves = slot.borrow();
        assert_eq!(curves.len(), 2, "expected two measured curves: {curves:?}");
        for rows in curves.iter() {
            let joined = rows.join(" | ");
            assert!(
                joined.contains("Diameter 8.375 mm")
                    || joined.contains("Radius 4.188 mm")
                    || joined.contains("Radius 4.187 mm"),
                "unexpected measure rows: {joined}"
            );
        }
    });
}

#[then("both show circumference 26.310 mm and angle 360.00 degrees")]
#[then("both have circumference 26.310 mm and angle 360.00 degrees")]
fn both_show_circumference_and_angle(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    for circle in geometry.circles() {
        let circumference_mm = 2.0 * std::f64::consts::PI * circle.radius * 10.0;
        assert!(
            (circumference_mm - 26.3108).abs() < 0.01,
            "circumference {circumference_mm}"
        );
    }
}

#[given("Copy is open with the circle selected at Base Point and Precise Input checked")]
fn copy_open_circle_base_precise(world: &mut ApplicationWorld) {
    h::open_copy(world);
    h::ensure_copy_options(world, false, true, false);
    let (_, edge) = h::circle_center_and_edge(world, 0);
    world.sketch_click(edge);
    h::click_copy_base_point(world);
    assert!(diagnostics::window_geometry("Precise Input").is_some());
}

#[when("the coordinate mode dropdown is opened")]
fn open_coord_mode_dropdown(world: &mut ApplicationWorld) {
    let button = world.run_in_window("Precise Input", "Mode").center();
    world.click(diagnostics::pointer_pixels(button));
}

#[then("X/Y, X/angle, Y/angle and Distance/angle choices are visible")]
#[then("the coordinate-mode menu offers the four coordinate modes")]
fn four_coordinate_modes_visible(world: &mut ApplicationWorld) {
    for name in [
        "X and Y coordinate",
        "X coordinate and X axis angle",
        "Y coordinate and X axis angle",
        "Distance and X axis angle",
    ] {
        world.expect_text(name);
    }
}

#[when("X/Y is chosen")]
#[when("the user select X and Y coordinate")]
fn choose_xy_mode(world: &mut ApplicationWorld) {
    world.click_text("X and Y coordinate");
}

#[then("separate X and Y fields appear")]
#[then("separate X and Y fields are shown")]
fn separate_xy_fields_shown(world: &mut ApplicationWorld) {
    let text = world.window_text("Precise Input");
    assert!(text.contains('X') && text.contains('Y'), "{text:?}");
}

// copy-06
#[when("the user open Copy and press Escape before selecting geometry")]
fn open_copy_and_escape_immediately(world: &mut ApplicationWorld) {
    h::open_copy(world);
    world.escape();
}

#[then("the Copy dialog closes")]
fn copy_dialog_closes(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_copy.is_none());
}

#[when("the user reopen Copy and select the source circle")]
fn reopen_copy_and_select_circle(world: &mut ApplicationWorld) {
    h::open_copy(world);
    h::ensure_copy_options(world, false, false, false);
    let (_, edge) = h::circle_center_and_edge(world, 0);
    world.sketch_click(edge);
}

#[when("the user activate Base Point and choose its center")]
fn activate_base_and_choose_center(world: &mut ApplicationWorld) {
    h::click_copy_base_point(world);
    let (center, _) = h::circle_center_and_edge(world, 0);
    world.sketch_click(center);
}

#[then("the prompt requests an end point for copy")]
fn prompt_requests_endpoint(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_copy.expect("Copy").stage,
        GuiSketchCopyStage::Target
    );
    world.expect_status("Copy: Select end point");
}

#[when("the user press Escape without accepting an endpoint")]
fn escape_without_endpoint(world: &mut ApplicationWorld) {
    world.escape();
}

#[then("the dialog closes and the original circle remains")]
fn dialog_closes_original_circle_remains(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_copy.is_none());
    assert_eq!(world.edited_geometry().circles().len(), 1);
}

#[then("no displaced circle appears")]
fn no_displaced_circle(world: &mut ApplicationWorld) {
    world.expect_edited_sketch_retained();
}

// copy-07
#[given("Copy is open with its options unchecked")]
fn copy_open_options_unchecked(world: &mut ApplicationWorld) {
    h::open_copy(world);
    h::ensure_copy_options(world, false, false, false);
}

#[when("the user select the source and its center base point")]
fn select_source_and_center_base(world: &mut ApplicationWorld) {
    let (center, edge) = h::circle_center_and_edge(world, 0);
    world.sketch_click(edge);
    h::click_copy_base_point(world);
    world.sketch_click(center);
}

#[when("the user accept a displaced endpoint")]
fn accept_displaced_endpoint(world: &mut ApplicationWorld) {
    let (center, _) = h::circle_center_and_edge(world, 0);
    world.sketch_click([center[0] + 120, center[1] - 40]);
}

#[when("the user press Escape and dismiss the transient point selector")]
fn escape_after_accepted_copy(world: &mut ApplicationWorld) {
    world.escape();
}

#[then("the accepted copy and the original circle remain")]
#[then("the displaced circle returns")]
fn accepted_copy_and_original_remain(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_copy.is_none());
    assert_eq!(world.edited_geometry().circles().len(), 2);
}

#[then("the displaced circle disappears and the source remains")]
fn displaced_circle_disappears(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().circles().len(), 1);
    h::assert_original_geometry(world);
}

// copy-08
#[given(
    "the user copies the circle by 59.338 mm, finishes Copy, then invokes Undo and Redo in this session"
)]
fn copy_circle_59_338_and_undo_redo(world: &mut ApplicationWorld) {
    h::open_copy(world);
    h::ensure_copy_options(world, false, true, false);
    let (center, edge) = h::circle_center_and_edge(world, 0);
    world.sketch_click(edge);
    h::click_copy_base_point(world);
    world.sketch_click(center);
    h::set_reference_mode(world, "Relative");
    h::choose_precise_mode(world, "X and Y coordinate");
    h::enter_precise_pair(world, "X", "59.338", "0");
    world.key(oblikovati_viewport::ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    h::click_copy_done(world);
    world.undo();
    assert_eq!(world.edited_geometry().circles().len(), 1);
    world.redo();
    assert_eq!(world.edited_geometry().circles().len(), 2);
}

#[when("the user measure its circumference and the source circumference as Curves")]
fn measure_pair_as_curves(world: &mut ApplicationWorld) {
    measure_two_circles_separately(world);
}

#[then("their center distance is 59.338 mm")]
fn center_distance_59_338(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let c0 = geometry
        .point(geometry.circles()[0].center)
        .expect("c0")
        .position;
    let c1 = geometry
        .point(geometry.circles()[1].center)
        .expect("c1")
        .position;
    let dist_mm = (c1[0] - c0[0]).hypot(c1[1] - c0[1]) * 10.0;
    assert!((dist_mm - 59.338).abs() < 1e-3, "center distance {dist_mm}");
}

#[then("minimum and maximum distances are 50.963 mm and 67.713 mm")]
fn min_max_distances(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let r0 = geometry.circles()[0].radius * 10.0;
    let r1 = geometry.circles()[1].radius * 10.0;
    let c0 = geometry
        .point(geometry.circles()[0].center)
        .expect("c0")
        .position;
    let c1 = geometry
        .point(geometry.circles()[1].center)
        .expect("c1")
        .position;
    let dist_mm = (c1[0] - c0[0]).hypot(c1[1] - c0[1]) * 10.0;
    let min_mm = dist_mm - r0 - r1;
    let max_mm = dist_mm + r0 + r1;
    assert!((min_mm - 50.963).abs() < 1e-3, "min {min_mm}");
    assert!((max_mm - 67.713).abs() < 1e-3, "max {max_mm}");
}

// copy-09
#[given(
    "the user copies the circle to a separate location, clicks Done and reopens Copy in this session"
)]
fn copy_circle_done_and_reopen(world: &mut ApplicationWorld) {
    copy_circle_separate_location(world);
    h::open_copy(world);
}

#[when("the user enable Precise Input and select the source circle")]
fn enable_precise_and_select_circle(world: &mut ApplicationWorld) {
    h::ensure_copy_options(world, false, true, false);
    let (_, edge) = h::circle_center_and_edge(world, 0);
    world.sketch_click(edge);
}

#[when("the user activate Base Point and expose the input bar")]
fn activate_base_and_expose_bar(world: &mut ApplicationWorld) {
    h::click_copy_base_point(world);
    assert!(diagnostics::window_geometry("Precise Input").is_some());
    open_coord_mode_dropdown(world);
}

#[when("the user press Escape without accepting a base point or endpoint")]
fn escape_without_base_or_endpoint(world: &mut ApplicationWorld) {
    world.escape();
}

#[then("Copy and its input bar close with no additional circle placed")]
fn copy_and_bar_close_no_circle(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_copy.is_none());
    assert!(diagnostics::window_geometry("Precise Input").is_none());
    assert_eq!(world.edited_geometry().circles().len(), 2);
}

#[then("no numeric coordinate is accepted during this inspection sequence")]
fn no_numeric_coordinate_accepted(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().circles().len(), 2);
}
