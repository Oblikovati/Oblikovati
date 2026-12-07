// SPDX-License-Identifier: GPL-2.0-only
//! Measurement of fitted half-turn circles and nonassociative ellipse pattern scenarios (14, 26, 27).
use super::ApplicationWorld;
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiSketchCircularPatternAction;
use oblikovati_model::sketch::SketchPatternBoundaryMode;

// --- Scenario 14 ---

#[given(
    "the user creates an associative fitted circular pattern of the construction circle about the origin, count 5, span 180 degrees, in the direction that first decreases Z, and accepts it in this session"
)]
fn create_measured_5_180_decreasing_z(world: &mut ApplicationWorld) {
    open_circular_pattern(world);
    pick_circle(world, 0);
    pick_axis(world, [0.0, 0.0]);
    set_count(world, "5");
    set_angle(world, "180");
    ensure_expanded(world);
    dispatch(world, GuiSketchCircularPatternAction::SetAssociative(true));
    dispatch(world, GuiSketchCircularPatternAction::SetFitted(true));
    // Reversing rotates clockwise in YZ plane (first decreasing Z from -6.065 to -26.882).
    dispatch(world, GuiSketchCircularPatternAction::ToggleReverse);
    click_ok(world);
}

#[given("the fixture sketch retains a circular pattern with count 5 and span 180 degrees")]
#[given("its retained Associative and Fitted options are checked")]
fn verify_retained_5_180_assoc_fitted(world: &mut ApplicationWorld) {
    let rows = browser_circular_patterns(world);
    assert_eq!(rows.len(), 1);
    let def = &rows[0].pattern.definition;
    assert_eq!(def.effective_count(), 5);
    assert!((def.sweep_radians.abs().to_degrees() - 180.0).abs() < 1e-3);
    assert!(def.fitted);
}

#[when("the user select its browser entry and open Measure")]
fn select_browser_entry_and_open_measure(world: &mut ApplicationWorld) {
    select_browser_pattern(world, 1);
    world.click_text("Inspect");
    world.click_text("Measure");
    assert!(world.state().measure.is_some(), "Measure did not open");
}

#[when("the user measure each of the five highlighted circle curves separately")]
fn measure_each_of_five_circles(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    assert_eq!(geom.circles().len(), 5, "expected 5 circles in sketch");
    let mut radii = Vec::new();
    let mut diameters = Vec::new();
    let mut centers = Vec::new();
    for circle in geom.circles() {
        // Finish and reopen Measure so each circle is measured cleanly as Selection 1.
        if world.state().measure.is_some() {
            let done =
                super::diagnostics::pointer_pixels(world.run_in_window("Measure", "Done").center());
            world.click(done);
            world.pump(Vec::new());
        }
        // Clear any pre-existing sketch selection at the empty sketch origin before Measure.
        let empty = world.sketch_pixel_of([0.0, 0.0]);
        world.sketch_click(empty);
        world.pump(Vec::new());
        if !world.frame.runs.iter().any(|r| r.text == "Measure") {
            world.click_text("Inspect");
        }
        world.click_text("Measure");
        let c = geom.point(circle.center).expect("center").position;
        let px = world.sketch_pixel_of([c[0] + circle.radius, c[1]]);
        world.sketch_click(px);
        world.pump(Vec::new());
        let rows = world.state().measure.expect("measure open").rows;
        let mut r_val = None;
        let mut d_val = None;
        let mut center_val = None;
        for row in &rows {
            if let Some(rest) = row.strip_prefix("Radius ") {
                r_val = parse_mm(rest);
            } else if let Some(rest) = row.strip_prefix("Diameter ") {
                d_val = parse_mm(rest);
            } else if let Some(rest) = row.strip_prefix("Center X ") {
                center_val = parse_xyz_mm(rest);
            }
        }
        radii.push(r_val.unwrap_or_else(|| panic!("no Radius row in {rows:?}")));
        diameters.push(d_val.unwrap_or_else(|| panic!("no Diameter row in {rows:?}")));
        centers.push(center_val.unwrap_or_else(|| panic!("no Center row in {rows:?}")));
    }
    MEM.with(|m| {
        let mut b = m.borrow_mut();
        b.measured_radii = radii;
        b.measured_diameters = diameters;
        b.measured_centers = centers;
    });
}

#[then("each reports diameter 4.000 mm and radius 2.000 mm")]
fn verify_diameters_and_radii(world: &mut ApplicationWorld) {
    let _ = world;
    MEM.with(|m| {
        let b = m.borrow();
        assert_eq!(b.measured_radii.len(), 5);
        for (&r, &d) in b.measured_radii.iter().zip(&b.measured_diameters) {
            assert!((r - 2.0).abs() < 0.01, "expected radius 2.000 mm, got {r}");
            assert!(
                (d - 4.0).abs() < 0.01,
                "expected diameter 4.000 mm, got {d}"
            );
        }
    });
}

#[then("the displayed global center coordinates in millimeters are")]
fn verify_global_centers_table(world: &mut ApplicationWorld, step: &cucumber::gherkin::Step) {
    let _ = world;
    let table = step.table.as_ref().expect("expected coordinates table");
    let expected: Vec<[f64; 3]> = table
        .rows
        .iter()
        .skip(1)
        .map(|row| {
            [
                row[0].trim().parse::<f64>().expect("X"),
                row[1].trim().parse::<f64>().expect("Y"),
                row[2].trim().parse::<f64>().expect("Z"),
            ]
        })
        .collect();
    MEM.with(|m| {
        let actual = &m.borrow().measured_centers;
        assert_eq!(actual.len(), expected.len());
        for (idx, (a, e)) in actual.iter().zip(&expected).enumerate() {
            for axis in 0..3 {
                assert!(
                    (a[axis] - e[axis]).abs() < 0.05,
                    "circle {idx} axis {axis}: expected {:.3}, got {:.3} (all actual={actual:?})",
                    e[axis],
                    a[axis]
                );
            }
        }
    });
}

#[then("calculations from those coordinates support four approximately 45-degree intervals")]
fn verify_45_deg_intervals(world: &mut ApplicationWorld) {
    let _ = world;
    MEM.with(|m| {
        let centers = &m.borrow().measured_centers;
        for pair in centers.windows(2) {
            let a = pair[0];
            let b = pair[1];
            let dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
            let na = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
            let nb = (b[0] * b[0] + b[1] * b[1] + b[2] * b[2]).sqrt();
            let deg = (dot / (na * nb)).clamp(-1.0, 1.0).acos().to_degrees();
            assert!((deg - 45.0).abs() < 0.2, "expected ~45 deg, got {deg}");
        }
    });
}

#[then("the first and last center vectors are opposites about the selected origin")]
fn verify_first_and_last_opposites(world: &mut ApplicationWorld) {
    let _ = world;
    MEM.with(|m| {
        let centers = &m.borrow().measured_centers;
        let first = centers[0];
        let last = centers[centers.len() - 1];
        for axis in 0..3 {
            assert!(
                (first[axis] + last[axis]).abs() < 0.05,
                "axis {axis}: {first:?} vs {last:?}"
            );
        }
    });
}

#[then("the circular pattern browser entry and its geometry remain present")]
fn pattern_browser_and_geometry_remain(world: &mut ApplicationWorld) {
    assert_eq!(browser_circular_patterns(world).len(), 1);
    assert_eq!(world.edited_geometry().circles().len(), 5);
}

// --- Scenarios 26 & 27 (nonassociative ellipse) ---

#[given(
    "the user opens Circular Pattern, selects the separate ellipse and origin, and sets count 6 and angle 360 degrees"
)]
fn open_select_ellipse_and_origin(world: &mut ApplicationWorld) {
    open_circular_pattern(world);
    pick_ellipse(world, 0);
    pick_axis(world, [0.0, 0.0]);
    set_count(world, "6");
    set_angle(world, "360");
}

#[given("a fresh Circular Pattern selects the separate ellipse and origin")]
#[given("count6 and angle360 degrees preview six ellipse positions")]
fn verify_ellipse_preview(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(s.editing_pattern.is_none());
    assert_eq!(s.preview_occurrence_count, 6);
}

#[when("Associative is cleared with Fitted checked")]
fn clear_associative_keep_fitted(world: &mut ApplicationWorld) {
    ensure_expanded(world);
    dispatch(world, GuiSketchCircularPatternAction::SetAssociative(false));
    dispatch(world, GuiSketchCircularPatternAction::SetFitted(true));
}

#[then("the original ellipse and five additional ellipse outlines remain")]
fn six_ellipses_remain(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().ellipses().len(), 6);
}

#[then("no new circular pattern browser entry is created")]
fn no_new_browser_entry(world: &mut ApplicationWorld) {
    assert!(browser_circular_patterns(world).is_empty());
}

#[given(
    "the user creates two associative circular patterns from the independent line and crossing circle, then creates a separate fitted six-occurrence full-turn ellipse pattern with Associative off and accepts it in this session"
)]
fn setup_scenario_27(world: &mut ApplicationWorld) {
    create_pattern1_and_pattern2_base(world, SketchPatternBoundaryMode::Geometry);
    click_ok(world);
    assert_eq!(browser_circular_patterns(world).len(), 2);
    open_circular_pattern(world);
    pick_ellipse(world, 0);
    pick_axis(world, [0.0, 0.0]);
    set_count(world, "6");
    set_angle(world, "360");
    ensure_expanded(world);
    dispatch(world, GuiSketchCircularPatternAction::SetAssociative(false));
    dispatch(world, GuiSketchCircularPatternAction::SetFitted(true));
    click_ok(world);
}

#[given("the fresh nonassociative ellipse copies were accepted")]
fn verify_nonassoc_ellipses_accepted(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().ellipses().len(), 6);
    assert_eq!(browser_circular_patterns(world).len(), 2);
}

#[then("the five added outlines and their centers disappear while the seed remains")]
fn five_ellipses_disappear(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().ellipses().len(), 1);
}

#[then("those additions return")]
fn five_ellipses_return(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().ellipses().len(), 6);
}

#[then("the browser still contains only the two pre-existing circular pattern entries")]
fn browser_still_has_two_entries(world: &mut ApplicationWorld) {
    assert_eq!(browser_circular_patterns(world).len(), 2);
}

fn parse_mm(text: &str) -> Option<f64> {
    text.split_whitespace().next()?.parse::<f64>().ok()
}

fn parse_xyz_mm(text: &str) -> Option<[f64; 3]> {
    let cleaned = text.replace(['(', ')', ','], " ");
    let nums: Vec<f64> = cleaned
        .split_whitespace()
        .filter_map(|tok| tok.parse::<f64>().ok())
        .collect();
    if nums.len() >= 3 {
        Some([nums[0], nums[1], nums[2]])
    } else {
        None
    }
}
