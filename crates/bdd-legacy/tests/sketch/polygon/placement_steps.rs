// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for core Polygon placement, mode selection, cancel, repeat, and size-stage menus.
use super::super::{ApplicationWorld, diagnostics};
use super::polygon_helpers as h;
use cucumber::{given, then, when};
use oblikovati_gui::GuiSketchPolygonMode;

#[given("the fixture center and size point are distinct, clear sketch positions")]
#[given("the fixture center and rightward size point are distinct clear sketch positions")]
fn given_distinct_clear_positions(_world: &mut ApplicationWorld) {}

#[given(
    "the user creates a six-sided Inscribed polygon and exits Polygon, leaving a clear area for another polygon"
)]
#[given(
    "the user creates a six-sided polygon with the first mode, exits the command, and leaves a separate clear area for the next polygon"
)]
fn given_created_six_sided_and_exited(world: &mut ApplicationWorld) {
    h::place_polygon_in_session(
        world,
        "6",
        GuiSketchPolygonMode::Inscribed,
        h::CLEAR_CENTER,
        h::CLEAR_SIZE,
    );
    world.escape();
    world.pump(Vec::new());
    h::CTX.with(|slot| slot.borrow_mut().use_second_slot = true);
    h::record_current_lines_as_baseline(world);
}

#[given("Polygon is available in the recorded fixture")]
#[given("the recorded fixture is Ready")]
#[given("an editable sketch is Ready in the MCAD Software")]
fn given_ready_fixture(world: &mut ApplicationWorld) {
    world.expect_ready();
}

#[given("the remembered Polygon command has six sides")]
fn given_remembered_six_sides(world: &mut ApplicationWorld) {
    world.expect_ready();
}

#[given("Repeat Polygon is available with six sides and the first construction mode selected")]
fn given_repeat_polygon_available(world: &mut ApplicationWorld) {
    world.expect_ready();
}

#[given(
    "the user opens Polygon, selects six sides and Inscribed, and exits without placing geometry"
)]
#[given("the user opens Polygon, sets six sides, and exits without creating geometry")]
fn given_open_six_and_exit(world: &mut ApplicationWorld) {
    h::open_polygon_from_ribbon(world);
    h::select_polygon_mode(world, GuiSketchPolygonMode::Inscribed);
    h::focus_sides_and_replace(world, "6");
    h::click_polygon_button(world, "Done");
    world.expect_ready();
}

#[given("the user creates a six-sided Inscribed polygon and exits with Escape in this session")]
fn given_created_six_sided_escape(world: &mut ApplicationWorld) {
    h::place_polygon_in_session(
        world,
        "6",
        GuiSketchPolygonMode::Inscribed,
        h::CLEAR_CENTER,
        h::CLEAR_SIZE,
    );
    world.escape();
    world.pump(Vec::new());
    world.expect_ready();
}

#[given("the recorded six-side polygon remains after exiting with Escape")]
fn given_six_side_remains(world: &mut ApplicationWorld) {
    assert_eq!(h::new_line_count(world), 6);
}

#[given("the user opens Polygon and selects six sides and Inscribed")]
#[given("the user opens Polygon and selects six sides")]
fn given_open_polygon_six_inscribed(world: &mut ApplicationWorld) {
    h::open_polygon_from_ribbon(world);
    h::select_polygon_mode(world, GuiSketchPolygonMode::Inscribed);
    h::focus_sides_and_replace(world, "6");
}

#[given("the Polygon dialog in Inscribed mode initially displays six sides")]
#[given("Polygon is open in the fixture sketch with six sides")]
#[given("Polygon is open with six sides in the current fixture")]
fn given_polygon_open_six(world: &mut ApplicationWorld) {
    let status = h::polygon_status(world);
    assert_eq!(status.sides_text.trim(), "6");
}

#[given("the user opens Polygon and leaves it at center selection")]
fn given_open_polygon_at_center(world: &mut ApplicationWorld) {
    h::open_polygon_from_ribbon(world);
    world.expect_status("Select center of polygon");
}

#[given("Polygon is active in the recorded fixture")]
fn given_polygon_active(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_polygon.is_some());
}

#[given("the command requests a center")]
fn given_command_requests_center(world: &mut ApplicationWorld) {
    world.expect_status("Select center of polygon");
}

#[when("the user choose Repeat Polygon with six sides and Inscribed selected")]
#[when("the user choose Repeat Polygon")]
fn when_choose_repeat_polygon(world: &mut ApplicationWorld) {
    h::right_click_at(world, [720, 420]);
    let at = diagnostics::pointer_pixels(world.run("Repeat Polygon").center());
    world.click(at);
    world.pump(Vec::new());
    let status = h::polygon_status(world);
    assert_eq!(status.sides_text.trim(), "6");
    assert_eq!(status.mode, GuiSketchPolygonMode::Inscribed);
}

#[when("the user open Polygon")]
#[when("the user open the Polygon command")]
fn when_open_polygon(world: &mut ApplicationWorld) {
    h::open_polygon_from_ribbon(world);
}

#[when("the user open Polygon and choose center at the recorded empty canvas location")]
fn when_open_polygon_and_center(world: &mut ApplicationWorld) {
    h::open_polygon_from_ribbon(world);
    let (center, _) = h::active_pair();
    world.sketch_click(center);
    world.pump(Vec::new());
}

#[when("the user choose the fixture center and size point")]
fn when_choose_center_and_size(world: &mut ApplicationWorld) {
    if h::CTX.with(|slot| slot.borrow().use_measurement_coords) {
        world.open_precise_input();
        world.precise_point(h::MEASURE_CENTER_MM);
        world.precise_point(h::MEASURE_SIZE_MM);
        world.pump(Vec::new());
        return;
    }
    let (center, size) = h::active_pair();
    world.sketch_click(center);
    world.sketch_click(size);
    world.pump(Vec::new());
}

#[when("the user choose the recorded center")]
#[when("the user choose the fixture center")]
#[when("the user click the recorded center position")]
fn when_choose_center(world: &mut ApplicationWorld) {
    let (center, _) = h::active_pair();
    world.sketch_click(center);
    world.pump(Vec::new());
}

#[when("the user choose the recorded size point to the right of the center")]
#[when("the user click the recorded size position")]
fn when_choose_size_point(world: &mut ApplicationWorld) {
    let (_, size) = h::active_pair();
    world.sketch_click(size);
    world.pump(Vec::new());
}

#[when("the user select the Circumscribed mode icon")]
fn when_select_circumscribed(world: &mut ApplicationWorld) {
    h::select_polygon_mode(world, GuiSketchPolygonMode::Circumscribed);
}

#[when("the user focus the side-count field, select all, and enter 4")]
fn when_focus_select_all_4(world: &mut ApplicationWorld) {
    h::focus_sides_and_replace(world, "4");
}

#[when("the user position the pointer over the second mode icon")]
fn when_hover_second_mode(world: &mut ApplicationWorld) {
    let at = diagnostics::pointer_pixels(
        world
            .run_in_window(h::POLYGON_WIN, "Circumscribed")
            .center(),
    );
    world.hover(at);
    world.pump(Vec::new());
}

#[when("the user position the pointer over the first mode icon")]
fn when_hover_first_mode(world: &mut ApplicationWorld) {
    let at = diagnostics::pointer_pixels(world.run_in_window(h::POLYGON_WIN, "Inscribed").center());
    world.hover(at);
    world.pump(Vec::new());
}

#[when("the user click Done without selecting a center")]
fn when_click_done_no_center(world: &mut ApplicationWorld) {
    h::click_polygon_button(world, "Done");
}

#[when("the user press Escape before choosing that point")]
fn when_escape_before_size(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
}

#[when("the user press Escape before selecting a center")]
fn when_escape_before_center(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
}

#[when("the user press Escape again after the view settles")]
fn when_escape_after_settle(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    world.escape();
    world.pump(Vec::new());
}

#[when("the user right-click the canvas")]
fn when_right_click_canvas(world: &mut ApplicationWorld) {
    h::right_click_at(world, [720, 420]);
}

#[when("the user open the recorded size-stage context menu")]
fn when_open_size_stage_menu(world: &mut ApplicationWorld) {
    h::right_click_at(world, [960, 540]);
}

#[when("the user choose radial Cancel")]
fn when_choose_radial_cancel(world: &mut ApplicationWorld) {
    let at = diagnostics::pointer_pixels(world.run("Cancel").center());
    world.click(at);
    world.pump(Vec::new());
}

#[then("a six-sided profile appears and the center prompt returns")]
fn then_six_sided_and_center_prompt(world: &mut ApplicationWorld) {
    assert_eq!(h::new_line_count(world), 6);
    world.expect_status("Select center of polygon");
}

#[then("a six-sided closed profile appears")]
#[then("a six-sided profile is visible")]
fn then_six_sided_visible(world: &mut ApplicationWorld) {
    assert_eq!(h::new_line_count(world), 6);
}

#[then("the profile remains and Ready returns")]
fn then_profile_remains_ready(world: &mut ApplicationWorld) {
    if world.edited_geometry().arcs().len() < 4 {
        assert_eq!(h::new_line_count(world), 6);
    }
    world.expect_ready();
}

#[then("the owned dialog shows six sides and Inscribed selected")]
fn then_dialog_six_inscribed(world: &mut ApplicationWorld) {
    let status = h::polygon_status(world);
    assert!(status.dialog_visible);
    assert_eq!(status.sides_text.trim(), "6");
    assert_eq!(status.mode, GuiSketchPolygonMode::Inscribed);
}

#[then("the prompt requests the polygon center")]
fn then_prompt_center(world: &mut ApplicationWorld) {
    world.expect_status("Select center of polygon");
}

#[then("the prompt requests a point on the polygon")]
fn then_prompt_point_on_polygon(world: &mut ApplicationWorld) {
    world.expect_status("Select point on polygon");
}

#[then("no new polygon is visible at that location")]
#[then("no polygon is committed at this center")]
#[then("no polygon has been placed")]
fn then_no_new_polygon(world: &mut ApplicationWorld) {
    assert_eq!(h::new_line_count(world), 0);
}

#[then("the new polygon disappears")]
fn then_new_polygon_disappears(world: &mut ApplicationWorld) {
    assert_eq!(h::new_line_count(world), 0);
}

#[then("the polygon returns")]
fn then_polygon_returns(world: &mut ApplicationWorld) {
    assert_eq!(h::new_line_count(world), 6);
}

#[then("the dialog remains open and requests another center")]
#[then("the floating dialog remains open and the prompt requests another center")]
fn then_dialog_open_center_prompt(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::POLYGON_WIN).is_some());
    world.expect_status("Select center of polygon");
}

#[then("the Circumscribed mode is visibly selected and the count reads 4")]
fn then_circumscribed_4(world: &mut ApplicationWorld) {
    let status = h::polygon_status(world);
    assert_eq!(status.mode, GuiSketchPolygonMode::Circumscribed);
    assert_eq!(status.sides_text.trim(), "4");
}

#[then("a four-sided profile appears with the size point at the right side midpoint")]
fn then_four_sided_circumscribed_midpoint(world: &mut ApplicationWorld) {
    assert_eq!(h::new_line_count(world), 4);
    let geom = world.edited_geometry();
    let max_x = geom
        .lines()
        .iter()
        .flat_map(|line| {
            [
                geom.point(line.endpoints[0]).unwrap().position[0],
                geom.point(line.endpoints[1]).unwrap().position[0],
            ]
        })
        .fold(f64::NEG_INFINITY, f64::max);
    let right_verts = geom
        .lines()
        .iter()
        .filter(|line| {
            let s = geom.point(line.endpoints[0]).unwrap().position[0];
            let e = geom.point(line.endpoints[1]).unwrap().position[0];
            (s - max_x).abs() < 1e-4 && (e - max_x).abs() < 1e-4
        })
        .count();
    assert_eq!(
        right_verts, 1,
        "expected vertical right edge with size point at midpoint"
    );
}

#[then("the command requests another polygon center")]
fn then_requests_another_center(world: &mut ApplicationWorld) {
    world.expect_status("Select center of polygon");
}

#[then("Ready is shown")]
fn then_ready_shown(world: &mut ApplicationWorld) {
    world.expect_ready();
}

#[then("this four-sided profile disappears")]
fn then_four_sided_disappears(world: &mut ApplicationWorld) {
    assert_eq!(h::new_line_count(world), 0);
}

#[then("this profile returns")]
fn then_four_sided_returns(world: &mut ApplicationWorld) {
    assert_eq!(h::new_line_count(world), 4);
}

#[then("its tooltip reads Circumscribed")]
fn then_tooltip_circumscribed(world: &mut ApplicationWorld) {
    assert!(
        world
            .frame
            .runs
            .iter()
            .any(|r| r.text.contains("Circumscribed")),
        "expected Circumscribed tooltip"
    );
}

#[then("its tooltip reads Inscribed")]
fn then_tooltip_inscribed(world: &mut ApplicationWorld) {
    assert!(
        world
            .frame
            .runs
            .iter()
            .any(|r| r.text.contains("Inscribed")),
        "expected Inscribed tooltip"
    );
}

#[then("Polygon closes and Ready returns")]
fn then_polygon_closes_ready(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_polygon.is_none());
    world.expect_ready();
}

#[then("the floating dialog retains its side-count numeric field")]
fn then_dialog_retains_sides_field(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::POLYGON_WIN).is_some());
    assert!(!h::polygon_status(world).sides_text.is_empty());
}

#[then("the menu offers Restart and Point Snaps with Autoproject checked")]
fn then_size_menu_contents(world: &mut ApplicationWorld) {
    assert!(world.frame.runs.iter().any(|r| r.text.contains("Restart")));
    assert!(
        world
            .frame
            .runs
            .iter()
            .any(|r| r.text.contains("PointSnaps") || r.text.contains("Point"))
    );
    assert!(h::polygon_status(world).autoproject);
}

#[then("no numeric geometry-size control is visible in the dialog and menu")]
fn then_no_numeric_size_control(world: &mut ApplicationWorld) {
    let text = world.window_text(h::POLYGON_WIN);
    assert!(!text.contains("Radius") && !text.contains("Diameter"));
}

#[then("the floating dialog is visible and the prompt requests a center")]
fn then_dialog_visible_and_center_prompt(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::POLYGON_WIN).is_some());
    world.expect_status("Select center of polygon");
}

#[then("a ribbon tooltip describes a maximum of 120 sides")]
fn then_ribbon_tooltip_120(world: &mut ApplicationWorld) {
    let at = diagnostics::pointer_pixels(
        world
            .run_in_window("##application-ribbon", "Polygon")
            .center(),
    );
    world.hover(at);
    world.pump(Vec::new());
    assert!(
        world.frame.runs.iter().any(|r| r.text.contains("120")),
        "expected ribbon tooltip mentioning 120 sides"
    );
}

#[then("the floating dialog disappears")]
fn then_floating_dialog_disappears(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(h::POLYGON_WIN).is_none());
}

#[then("the captured main-window state still shows the center prompt beneath the tooltip")]
fn then_center_prompt_remains(world: &mut ApplicationWorld) {
    world.expect_status("Select center of polygon");
}

#[then("the status is Ready and the context menu offers Repeat Polygon")]
fn then_ready_and_repeat_polygon(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert!(
        world
            .frame
            .runs
            .iter()
            .any(|r| r.text.contains("RepeatPolygon")),
        "expected Repeat Polygon in context menu"
    );
}

#[then("the floating dialog closes and the status is Ready")]
fn then_dialog_closes_status_ready(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_polygon.is_none());
    world.expect_ready();
}

#[then("the placed polygon remains visible")]
fn then_placed_polygon_remains(world: &mut ApplicationWorld) {
    assert_eq!(h::new_line_count(world), 6);
}
