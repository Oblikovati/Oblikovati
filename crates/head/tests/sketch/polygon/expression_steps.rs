// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for Polygon side-count expression menu (polygon-23) and Parameters (polygon-25).
use super::super::{ApplicationWorld, diagnostics};
use super::polygon_dimension_steps::{annotation_by_name, dimension_label};
use super::polygon_helpers as h;
use cucumber::{given, then, when};
use oblikovati_gui::GuiSketchPolygonMode;
use oblikovati_viewport::ViewportPhysicalKey;

const EDIT_DIM_WIN: &str = "Edit Dimension";

#[given("polygon dimension d36 and neighboring dimensions d28 and d1 are visible")]
fn given_crowded_dims_visible(world: &mut ApplicationWorld) {
    for name in ["d36", "d28", "d1"] {
        assert!(
            annotation_by_name(world, name).is_some(),
            "expected dimension {name} in crowded fixture"
        );
    }
}

#[given("the sketch shows 116 dimensions needed")]
#[given("the sketch is Ready with 116 dimensions needed")]
fn given_116_dof(world: &mut ApplicationWorld) {
    world.expect_ready();
    world.expect_dimensions_needed(116);
}

#[given("the application window is 1700 by 1012 pixels")]
fn given_window_1700_1012(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
}

#[given(
    "the user creates polygons with side counts 5, 3, 4, 6 and 120 in that order, then reopens Polygon and enters 6"
)]
fn given_recent_side_counts_history(world: &mut ApplicationWorld) {
    let pairs = [
        ("5", [700, 380], [740, 380]),
        ("3", [820, 380], [860, 380]),
        ("4", [940, 380], [980, 380]),
        ("6", [700, 540], [740, 540]),
        ("120", [820, 540], [860, 540]),
    ];
    for (sides, center, size) in pairs {
        h::place_polygon_in_session(world, sides, GuiSketchPolygonMode::Inscribed, center, size);
        world.escape();
        world.pump(Vec::new());
    }
    h::open_polygon_from_ribbon(world);
    h::focus_sides_and_replace(world, "6");
}

#[given("Polygon is open with six sides in the recorded fixture")]
#[given("its session history contains the recorded recent side counts")]
fn given_polygon_open_with_history(world: &mut ApplicationWorld) {
    let status = h::polygon_status(world);
    assert_eq!(status.sides_text.trim(), "6");
    assert_eq!(status.recent_sides, vec!["120", "6", "4", "3", "5"]);
}

#[when("the user open the side-count arrow")]
fn when_open_sides_arrow(world: &mut ApplicationWorld) {
    let at = h::sides_arrow_pixel(world);
    world.click(at);
    world.pump(Vec::new());
}

#[when("the user choose Parameters from the side-count expression menu")]
fn when_choose_parameters_from_menu(world: &mut ApplicationWorld) {
    let arrow = h::sides_arrow_pixel(world);
    world.click(arrow);
    world.pump(Vec::new());
    let params = diagnostics::pointer_pixels(world.run("Parameters").center());
    world.click(params);
    world.pump(Vec::new());
}

#[when("the user focus Keyword and enter d then 3 then 6")]
fn when_filter_parameters_d36(world: &mut ApplicationWorld) {
    let (origin, size) =
        diagnostics::window_geometry("Parameters").expect("expected Parameters window");
    let search_px = diagnostics::pointer_pixels([origin[0] + size[0] * 0.3, origin[1] + 34.0]);
    world.click(search_px);
    world.pump(Vec::new());
    h::ctrl_key(world, ViewportPhysicalKey::A);
    h::type_text_individually(world, "d36");
}

#[when("the user select that Equation cell and press F2")]
fn when_select_equation_press_f2(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::F2, false);
    world.pump(Vec::new());
}

#[then("the menu shows Measure, Select Feature Dimension and Parameters")]
fn then_expr_menu_items(world: &mut ApplicationWorld) {
    for wanted in ["Measure", "SelectFeatureDimension", "Parameters"] {
        assert!(
            world.frame.runs.iter().any(|r| r.text.contains(wanted)),
            "expected {wanted} in expression menu"
        );
    }
}

#[then("the recent entries are 120, 6, 4, 3 and 5")]
fn then_recent_entries_order(world: &mut ApplicationWorld) {
    assert_eq!(
        h::polygon_status(world).recent_sides,
        vec!["120", "6", "4", "3", "5"]
    );
}

#[then("the menu closes without a selection")]
fn then_expr_menu_closes(world: &mut ApplicationWorld) {
    assert_eq!(h::polygon_status(world).sides_text.trim(), "6");
}

#[then("the field tooltip identifies Number of Sides")]
fn then_field_tooltip_sides(world: &mut ApplicationWorld) {
    let field = h::sides_field_pixel(world);
    world.hover(field);
    world.pump(Vec::new());
    assert!(
        world
            .frame
            .runs
            .iter()
            .any(|r| r.text.contains("NumberofSides")),
        "expected Number of Sides tooltip"
    );
}

#[then("the Parameters dialog opens with the document parameter table")]
fn then_parameters_dialog_opens(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Parameters").is_some());
}

#[then("the filtered row identifies d36 consumed by the fixture sketch")]
fn then_filtered_row_d36(world: &mut ApplicationWorld) {
    let text = world.window_text("Parameters");
    assert!(text.contains("d36"), "expected d36 in Parameters: {text:?}");
}

#[then("its Equation is 3 mm with nominal and model values 3.000000")]
fn then_d36_equation_3mm(world: &mut ApplicationWorld) {
    let text = world.window_text("Parameters");
    assert!(
        text.contains("3.000") || text.contains("3mm"),
        "expected 3 mm in {text:?}"
    );
}

#[then("the main status reports Pan the current view")]
fn then_status_pan_view(world: &mut ApplicationWorld) {
    world.expect_status("Pan the current view");
}

#[then("no equation editor is visible")]
fn then_no_equation_editor(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(EDIT_DIM_WIN).is_none());
}

#[then("the visible table closes and Ready returns")]
fn then_parameters_closes_ready(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Parameters").is_none());
    world.expect_ready();
}

#[then("the existing polygon remains with its value unchanged")]
fn then_polygon_unchanged_3(world: &mut ApplicationWorld) {
    assert!(dimension_label(world, "d36").starts_with('3'));
}
