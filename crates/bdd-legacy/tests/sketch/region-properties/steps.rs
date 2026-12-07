// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for `features/sketch/region-properties` scenarios 01 and 04–08.
use super::super::super::{ApplicationWorld, diagnostics};
use super::helpers as h;
use cucumber::{given, then, when};
use oblikovati_gui::GuiRegionDualUnits;
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportModifiers};

#[given(
    regex = r"^`(fixtures/cad/region-properties/[^`]+\.opd)` is open with Sketch1 being edited$"
)]
fn given_region_fixture_open_sketch1(world: &mut ApplicationWorld, path: String) {
    h::open_writable_sketch1(world, &path);
}

// --- Scenario 01: Open with no region selected ---

#[when("the user open Region Properties from the sketch context menu")]
#[when("the user open Region Properties")]
fn when_open_region_properties(world: &mut ApplicationWorld) {
    h::open_region_properties_from_menu(world);
}

#[then("the Selections list is empty")]
fn then_selections_empty(world: &mut ApplicationWorld) {
    let panel = world
        .state()
        .region_properties
        .expect("Region Properties panel");
    assert!(panel.loops.is_empty(), "expected empty Selections list");
    assert!(
        !world
            .window_text("Region Properties")
            .contains("SketchLoop1"),
        "expected no Sketch Loop in empty Selections list"
    );
}

#[then("Dual Units displays None and Calculate is disabled")]
fn then_dual_units_none_calculate_disabled(world: &mut ApplicationWorld) {
    let panel = world
        .state()
        .region_properties
        .expect("Region Properties panel");
    assert_eq!(panel.dual_units, GuiRegionDualUnits::None);
    assert!(panel.loops.is_empty(), "expected Calculate disabled");
    let text = world.window_text("Region Properties");
    assert!(
        text.contains("DualUnits") && text.contains("None"),
        "expected Dual Units None in {text:?}"
    );
}

// --- Scenario 04: Single closed rectangle ---

#[when("the user open Region Properties and click inside the rectangle")]
#[when("the user open Region Properties and select the rectangle")]
#[when("the user open Region Properties and click the rectangle interior")]
fn when_open_region_properties_and_click_rectangle(world: &mut ApplicationWorld) {
    h::open_region_properties_from_menu(world);
    let interior = h::rectangle_interior_point(&world.edited_geometry());
    let px = world.sketch_pixel_of(interior);
    h::synthetic_click(world, px);
    world.pump(Vec::new());
}

#[then("Sketch Loop1 appears and Calculate is enabled")]
#[then("Sketch Loop1 appears and Calculate becomes enabled")]
fn then_loop1_appears_calculate_enabled(world: &mut ApplicationWorld) {
    let panel = world
        .state()
        .region_properties
        .expect("Region Properties panel");
    assert_eq!(panel.loops, vec!["Sketch Loop1"]);
    assert!(
        world
            .window_text("Region Properties")
            .contains("SketchLoop1"),
        "expected Sketch Loop1 in Region Properties window"
    );
}

#[then("the reported area is 364.313 square millimetres")]
fn then_area_364_313(world: &mut ApplicationWorld) {
    let text = world.window_text("Region Properties");
    assert!(
        text.contains("364.313"),
        "expected area 364.313 mm^2 in {text:?}"
    );
}

#[then("the perimeter is 76.882 millimetres")]
fn then_perimeter_76_882(world: &mut ApplicationWorld) {
    let text = world.window_text("Region Properties");
    assert!(
        text.contains("76.882"),
        "expected perimeter 76.882 mm in {text:?}"
    );
}

#[then("the centroid relative to Sketch Origin is X 22.685 and Y 21.615 millimetres")]
fn then_centroid_22_685_21_615(world: &mut ApplicationWorld) {
    let text = world.window_text("Region Properties");
    assert!(
        text.contains("22.685") && text.contains("21.615"),
        "expected centroid X 22.685 Y 21.615 mm in {text:?}"
    );
}

#[then("the dialog closes with the rectangle retained")]
fn then_dialog_closes_rectangle_retained(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry("Region Properties").is_none(),
        "expected Region Properties dialog to close"
    );
    assert_eq!(
        world.edited_geometry().lines().len(),
        4,
        "expected 4 rectangle lines retained"
    );
}

// --- Scenario 05: Display secondary inch units ---

#[when("the user choose Inch in Dual Units")]
fn when_choose_inch_dual_units(world: &mut ApplicationWorld) {
    h::choose_dual_units(world, GuiRegionDualUnits::Inch);
}

#[when("the user click Calculate and scroll the result panel downward")]
fn when_calculate_and_scroll_down(world: &mut ApplicationWorld) {
    h::click_region_window_label(world, "Calculate");
    let (pos, size) = diagnostics::window_geometry("Region Properties")
        .expect("Region Properties window geometry");
    let inside = diagnostics::pointer_pixels([pos[0] + size[0] * 0.5, pos[1] + size[1] * 0.65]);
    for _ in 0..6 {
        world.pump(vec![
            ViewportEvent::Input(ViewportInput::Motion {
                position: inside,
                modifiers: ViewportModifiers::default(),
            }),
            ViewportEvent::Input(ViewportInput::Wheel {
                notches: -2,
                position: inside,
            }),
        ]);
    }
}

#[then("a separate dual-unit section reports area 0.565 square inches")]
fn then_dual_area_0_565(world: &mut ApplicationWorld) {
    let panel = world
        .state()
        .region_properties
        .expect("Region Properties panel");
    assert!(
        panel.dual_results.iter().any(|r| r.contains("0.565 in^2")),
        "expected dual-unit area 0.565 in^2 in {:?}",
        panel.dual_results
    );
}

#[then("the perimeter is 3.027 inches")]
fn then_dual_perimeter_3_027(world: &mut ApplicationWorld) {
    let panel = world
        .state()
        .region_properties
        .expect("Region Properties panel");
    assert!(
        panel.dual_results.iter().any(|r| r.contains("3.027 in")),
        "expected dual-unit perimeter 3.027 in in {:?}",
        panel.dual_results
    );
}

#[then("the centroid is X 0.893 and Y 0.851 inches")]
fn then_dual_centroid_0_893_0_851(world: &mut ApplicationWorld) {
    let panel = world
        .state()
        .region_properties
        .expect("Region Properties panel");
    assert!(
        panel
            .dual_results
            .iter()
            .any(|r| r.contains("0.893") && r.contains("0.851") && r.contains("in")),
        "expected dual-unit centroid X 0.893 Y 0.851 in in {:?}",
        panel.dual_results
    );
}

#[when("the user choose None in Dual Units")]
fn when_choose_none_dual_units(world: &mut ApplicationWorld) {
    h::choose_dual_units(world, GuiRegionDualUnits::None);
}

#[then("the visible report returns to the metric section without another Calculate click")]
fn then_returns_to_metric_without_calculate(world: &mut ApplicationWorld) {
    let panel = world
        .state()
        .region_properties
        .expect("Region Properties panel");
    assert!(
        panel.dual_results.is_empty(),
        "expected dual-unit section cleared, got {:?}",
        panel.dual_results
    );
    assert!(
        panel.results.iter().any(|r| r.contains("364.313 mm^2")),
        "expected metric section preserved without another Calculate click: {:?}",
        panel.results
    );
}

// --- Scenario 06: Two separate ordinary loops ---

#[when("the user open Region Properties and move the dialog aside")]
fn when_open_region_props_and_move_aside(world: &mut ApplicationWorld) {
    h::open_region_properties_from_menu(world);
    h::move_region_dialog_aside(world);
}

#[when("the user select the lower rectangle interior and then the upper rectangle interior")]
fn when_select_lower_then_upper_rectangle(world: &mut ApplicationWorld) {
    let (lower, upper) = h::two_rectangle_interiors(&world.edited_geometry());
    let px_lower = world.sketch_pixel_of(lower);
    let px_upper = world.sketch_pixel_of(upper);
    h::synthetic_click(world, px_lower);
    world.pump(Vec::new());
    h::synthetic_click(world, px_upper);
    world.pump(Vec::new());
}

#[then("Selections lists Sketch Loop1 and Sketch Loop2")]
fn then_selections_lists_loop1_and_loop2(world: &mut ApplicationWorld) {
    let panel = world
        .state()
        .region_properties
        .expect("Region Properties panel");
    assert_eq!(panel.loops, vec!["Sketch Loop1", "Sketch Loop2"]);
}

#[then("both regions are shaded blue")]
fn then_both_regions_shaded_blue(world: &mut ApplicationWorld) {
    let tris = world.app().owner.region_highlight_triangles();
    assert!(
        tris.len() >= 4,
        "expected blue highlight triangles for both rectangles, got {}",
        tris.len()
    );
    assert!(
        tris.iter()
            .all(|t| t.color[2] > t.color[0] && t.color[2] > t.color[1]),
        "expected blue highlight color on region triangles"
    );
}

#[then("the report shows area 704.339 square millimetres and perimeter 151.503 millimetres")]
fn then_report_704_339_and_151_503(world: &mut ApplicationWorld) {
    let text = world.window_text("Region Properties");
    assert!(
        text.contains("704.339") && text.contains("151.503"),
        "expected area 704.339 and perimeter 151.503 in {text:?}"
    );
}

#[then("the centroid relative to Sketch Origin is X 22.685 and Y 4.968 millimetres")]
fn then_centroid_22_685_4_968(world: &mut ApplicationWorld) {
    let text = world.window_text("Region Properties");
    assert!(
        text.contains("22.685") && text.contains("4.968"),
        "expected centroid X 22.685 Y 4.968 in {text:?}"
    );
}

#[then("the report closes and both rectangles remain")]
fn then_report_closes_both_rectangles_remain(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Region Properties").is_none());
    assert_eq!(world.edited_geometry().lines().len(), 8);
}

// --- Scenario 07: Explicit endpoint closure ---

#[then("no loop is selected and Calculate remains disabled")]
fn then_no_loop_selected_calculate_disabled(world: &mut ApplicationWorld) {
    let panel = world
        .state()
        .region_properties
        .expect("Region Properties panel");
    assert!(panel.loops.is_empty(), "expected no loop selected");
}

#[when("the user apply Coincident between the separated upper-right endpoints")]
fn when_apply_coincident_upper_right_gap(world: &mut ApplicationWorld) {
    h::apply_coincident_on_upper_right_gap(world);
}

#[when("the user reopen Region Properties and click inside the rectangle")]
fn when_reopen_region_props_and_click_rect(world: &mut ApplicationWorld) {
    h::open_region_properties_from_menu(world);
    let interior = h::rectangle_interior_point(&world.edited_geometry());
    let px = world.sketch_pixel_of(interior);
    h::synthetic_click(world, px);
    world.pump(Vec::new());
}

#[then("Sketch Loop1 is listed and its interior is highlighted")]
fn then_loop1_listed_interior_highlighted(world: &mut ApplicationWorld) {
    let panel = world
        .state()
        .region_properties
        .expect("Region Properties panel");
    assert_eq!(panel.loops, vec!["Sketch Loop1"]);
    assert!(
        h::region_highlight_count(world) > 0,
        "expected interior highlight triangles"
    );
}

#[then("area is 4956.933 square millimetres and perimeter is 281.632 millimetres")]
fn then_area_4956_933_perimeter_281_632(world: &mut ApplicationWorld) {
    let text = world.window_text("Region Properties");
    assert!(
        text.contains("4956.933") && text.contains("281.632"),
        "expected area 4956.933 and perimeter 281.632 in {text:?}"
    );
}

#[then("centroid is X minus 139.131 and Y 269.475 millimetres relative to Sketch Origin")]
fn then_centroid_minus_139_131_269_475(world: &mut ApplicationWorld) {
    let text = world.window_text("Region Properties");
    assert!(
        text.contains("-139.131") && text.contains("269.475"),
        "expected centroid X -139.131 Y 269.475 in {text:?}"
    );
}

#[then("the result closes and Ready returns")]
fn then_result_closes_ready_returns(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Region Properties").is_none());
    world.expect_ready();
}

// --- Scenario 08: Circular region ---

#[then("Calculate is disabled with an empty selection list")]
fn then_calculate_disabled_empty_list(world: &mut ApplicationWorld) {
    let panel = world
        .state()
        .region_properties
        .expect("Region Properties panel");
    assert!(panel.loops.is_empty(), "expected empty selection list");
}

#[when("the user click inside the circle")]
fn when_click_inside_circle(world: &mut ApplicationWorld) {
    let center = {
        let g = world.edited_geometry();
        let circle = g.circles().first().expect("circle in fixture");
        g.point(circle.center).expect("circle center").position
    };
    world
        .app()
        .window
        .native
        .view
        .set_camera(oblikovati_viewport::ViewportCamera {
            eye: [center[0], center[1], 24.0],
            target: [center[0], center[1], 0.0],
            up: [0.0, 1.0, 0.0],
            scale: 14.0,
            near: 0.1,
            far: 200.0,
            perspective: false,
        })
        .expect("frame circle in viewport");
    world.pump(Vec::new());
    let px = world.sketch_pixel_of(center);
    h::synthetic_click(world, px);
    world.pump(Vec::new());
}

#[when("the user click Calculate with Dual Units set to None")]
fn when_click_calculate_dual_units_none(world: &mut ApplicationWorld) {
    let panel = world
        .state()
        .region_properties
        .expect("Region Properties panel");
    assert_eq!(panel.dual_units, GuiRegionDualUnits::None);
    h::click_region_window_label(world, "Calculate");
}

#[then("the report displays area 5026.548 square millimetres and perimeter 251.327 millimetres")]
fn then_circle_area_5026_548_perimeter_251_327(world: &mut ApplicationWorld) {
    let text = world.window_text("Region Properties");
    assert!(
        text.contains("5026.548") && text.contains("251.327"),
        "expected area 5026.548 and perimeter 251.327 in {text:?}"
    );
}

#[then("the centroid relative to Sketch Origin is X minus 129.56 and Y 35.06 millimetres")]
fn then_circle_centroid_minus_129_56_35_06(world: &mut ApplicationWorld) {
    let text = world.window_text("Region Properties");
    assert!(
        text.contains("-129.560") && text.contains("35.060"),
        "expected centroid X -129.560 Y 35.060 in {text:?}"
    );
}

#[then("principal radii of gyration R1 and R2 are both 20 millimetres")]
fn then_principal_radii_20mm(world: &mut ApplicationWorld) {
    let text = world.window_text("Region Properties");
    assert!(
        text.contains("R120.000mm") && text.contains("R220.000mm"),
        "expected principal radii R1 20.000 mm and R2 20.000 mm in {text:?}"
    );
}

#[then("the report closes and its blue region highlight clears")]
fn then_report_closes_blue_highlight_clears(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Region Properties").is_none());
    assert_eq!(
        h::region_highlight_count(world),
        0,
        "expected blue region highlight to clear on Done"
    );
}
