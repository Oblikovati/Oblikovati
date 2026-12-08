// SPDX-License-Identifier: GPL-2.0-only
//! `features/sketch/construction`: scenarios 01–05 (conversion, creation, undo/redo, Extrude).
use super::super::ApplicationWorld;
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

#[path = "ellipse.rs"]
mod ellipse;
#[path = "helpers.rs"]
mod helpers;
#[path = "measure_fix.rs"]
mod measure_fix;
#[path = "selection.rs"]
mod selection;

use helpers::*;

// construction-01
#[given("the regular circle is selected")]
fn regular_circle_selected(world: &mut ApplicationWorld) {
    fit_view(world);
    let circle = first_circle_id(world);
    expect_circle_construction(world, false);
    for _ in 0..3 {
        let at = circle_circumference_pixel(world, -std::f64::consts::FRAC_PI_2);
        synthetic_click(world, at);
        if !selected_picks(world).is_empty() {
            break;
        }
    }
    expect_only_entity_selected(world, circle);
}

#[when("the user choose Construction from its context menu and clear selection")]
fn choose_construction_from_menu_and_clear(world: &mut ApplicationWorld) {
    open_circle_context_menu(world);
    click_popup_label(world, "Construction");
    clear_selection(world);
}

#[then("the circle uses a broken construction outline")]
#[then("the circle uses a broken outline")]
fn circle_uses_broken_outline(world: &mut ApplicationWorld) {
    expect_circle_construction(world, true);
}

// construction-02
#[given("no geometry is selected and Construction is off")]
fn no_selection_and_construction_off(world: &mut ApplicationWorld) {
    fit_view(world);
    assert!(selected_picks(world).is_empty());
    assert!(!world.state().sketch_formats.construction);
}

#[when("the user enable Construction and create a line")]
fn enable_construction_and_create_line(world: &mut ApplicationWorld) {
    click_ribbon_construction(world);
    assert!(world.state().sketch_formats.construction);
    // Dismiss the temporary Format panel if it is still open before clicking Line.
    world.escape();
    world.pump(Vec::new());
    for _ in 0..3 {
        let line_btn = super::super::diagnostics::pointer_pixels(world.run("Line").center());
        synthetic_click(world, line_btn);
        if world.state().sketch_tool_keyboard {
            break;
        }
    }
    assert!(
        world.state().sketch_tool_keyboard,
        "expected Line tool to become active"
    );
    // Place down-left so the second click never lands under the right-hand Line HUD.
    let start = world.sketch_pixel_of([0.2, 0.25]);
    let end = world.sketch_pixel_of([-0.2, -0.25]);
    synthetic_click(world, start);
    synthetic_click(world, end);
    world.escape();
    world.pump(Vec::new());
    assert!(
        !world.edited_geometry().lines().is_empty(),
        "expected construction line to be created"
    );
}

#[then("the new line uses construction geometry")]
fn new_line_is_construction(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let line = geometry.lines().last().expect("expected created line");
    assert!(geometry.is_construction(line.id).unwrap());
}

#[then("pre-existing regular curves remain regular")]
fn preexisting_curves_remain_regular(world: &mut ApplicationWorld) {
    expect_circle_construction(world, false);
}

// construction-03
#[given("the circle has been converted to Construction and is selected")]
fn circle_converted_and_selected(world: &mut ApplicationWorld) {
    regular_circle_selected(world);
    open_circle_context_menu(world);
    click_popup_label(world, "Construction");
    expect_circle_construction(world, true);
    let circle = first_circle_id(world);
    if selected_picks(world).is_empty() {
        let at = circle_circumference_pixel(world, 0.0);
        synthetic_click(world, at);
    }
    expect_only_entity_selected(world, circle);
}

#[when("the user toggle Construction and clear selection")]
fn toggle_construction_and_clear(world: &mut ApplicationWorld) {
    click_ribbon_construction(world);
    clear_selection(world);
}

#[then("the curve returns to regular sketch geometry")]
#[then("the circle returns to a continuous regular outline")]
fn circle_returns_to_regular(world: &mut ApplicationWorld) {
    expect_circle_construction(world, false);
}

// construction-04
#[given("the user converts the circle to Construction in this session as the last committed edit")]
fn convert_circle_as_last_edit(world: &mut ApplicationWorld) {
    regular_circle_selected(world);
    open_circle_context_menu(world);
    click_popup_label(world, "Construction");
    expect_circle_construction(world, true);
}

#[when("the user undo and redo the conversion")]
fn undo_and_redo_conversion(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
    let after_undo = world
        .edited_geometry()
        .is_construction(first_circle_id(world))
        .unwrap();
    world.redo();
    world.pump(Vec::new());
    let after_redo = world
        .edited_geometry()
        .is_construction(first_circle_id(world))
        .unwrap();
    world.observed_counts = vec![usize::from(after_undo), usize::from(after_redo)];
}

#[then("regular and construction appearances are restored respectively")]
fn regular_and_construction_restored(world: &mut ApplicationWorld) {
    assert_eq!(world.observed_counts, vec![0, 1]);
    expect_circle_construction(world, true);
}

// construction-05
#[given("the circle is regular sketch geometry")]
fn circle_is_regular(world: &mut ApplicationWorld) {
    fit_view(world);
    expect_circle_construction(world, false);
}

#[when("the user finish the sketch, return to Ready and start Extrude")]
#[when("finish the sketch, return to Ready and start Extrude again")]
fn finish_sketch_and_start_extrude(world: &mut ApplicationWorld) {
    let at = circle_interior_pixel(world);
    world.observed_view = Some(at);
    let finish = super::super::diagnostics::pointer_pixels(world.run("Finish Sketch").center());
    synthetic_click(world, finish);
    world.pump(Vec::new());
    assert!(
        world.app().owner.active_sketch_edit().is_none(),
        "expected sketch edit to finish"
    );
    for _ in 0..3 {
        if super::super::diagnostics::window_geometry("Extrude").is_some() {
            break;
        }
        let extrude = super::super::diagnostics::pointer_pixels(world.run("Extrude").center());
        synthetic_click(world, extrude);
        world.pump(Vec::new());
    }
    assert!(
        super::super::diagnostics::window_geometry("Extrude").is_some(),
        "expected Extrude panel to open"
    );
}

#[when("click the circle interior")]
#[when("click the same interior location")]
fn click_circle_interior(world: &mut ApplicationWorld) {
    let at = world
        .observed_view
        .expect("expected recorded circle interior pixel");
    synthetic_click(world, at);
    world.pump(Vec::new());
}

#[when("the user sets the extrusion distance to 10 mm")]
fn set_extrusion_distance_10mm(world: &mut ApplicationWorld) {
    let text = world.window_text("Extrude");
    if !text.contains("10") {
        let field = world.run_in_window("Extrude", "mm").center();
        let target = super::super::diagnostics::pointer_pixels([field[0] - 30., field[1]]);
        synthetic_click(world, target);
        world.key(ViewportPhysicalKey::A, true);
        world.type_text("10 mm");
        world.key(ViewportPhysicalKey::Enter, false);
        world.pump(Vec::new());
    }
}

#[then("1 Profile from 1 Sketch Plane is selected with a 10 mm cylindrical preview and OK enabled")]
fn extrude_profile_selected_and_preview_active(world: &mut ApplicationWorld) {
    assert!(
        world.state().extrude_preview_active,
        "expected active cylindrical extrusion preview"
    );
    let ok = world.run_in_window("Extrude", "OK");
    assert_eq!(ok.alpha, u8::MAX, "expected Extrude OK enabled");
}

fn cancel_extrude_panel(world: &mut ApplicationWorld) {
    for _ in 0..3 {
        if super::super::diagnostics::window_geometry("Extrude").is_none() {
            break;
        }
        let cancel = super::super::diagnostics::pointer_pixels(
            world.run_in_window("Extrude", "Cancel").center(),
        );
        synthetic_click(world, cancel);
    }
    assert!(
        super::super::diagnostics::window_geometry("Extrude").is_none(),
        "expected Extrude panel to close"
    );
}

#[when("the user cancel Extrude, edit the sketch and convert that circle to Construction")]
fn cancel_extrude_and_convert_circle(world: &mut ApplicationWorld) {
    cancel_extrude_panel(world);
    edit_sketch1(world);
    regular_circle_selected(world);
    open_circle_context_menu(world);
    click_popup_label(world, "Construction");
    expect_circle_construction(world, true);
}

#[then("Select Profiles remains unchanged with no solid preview and OK disabled")]
fn extrude_no_profile_and_ok_disabled(world: &mut ApplicationWorld) {
    assert!(
        !world.state().extrude_preview_active,
        "expected no solid preview for construction circle"
    );
    let ok = world.run_in_window("Extrude", "OK");
    assert!(ok.alpha < u8::MAX, "expected Extrude OK disabled");
}

#[when("the user cancel Extrude and edit the sketch")]
fn cancel_extrude_and_edit_sketch(world: &mut ApplicationWorld) {
    cancel_extrude_panel(world);
    edit_sketch1(world);
}

#[then("the circle context menu shows Construction checked")]
fn circle_menu_shows_construction_checked(world: &mut ApplicationWorld) {
    open_circle_context_menu(world);
    assert!(
        world
            .state()
            .sketch_context
            .as_ref()
            .is_some_and(|ctx| ctx.construction),
        "expected Construction checked in circle context menu"
    );
    world.expect_text("Construction");
}

#[when("the user toggle Construction off")]
fn toggle_construction_off(world: &mut ApplicationWorld) {
    click_popup_label(world, "Construction");
    clear_selection(world);
}
