// SPDX-License-Identifier: GPL-2.0-only
//! Selection, context/marking menus, candidate disambiguation, and F8/F9 steps for Helical Curve (#4303).

use crate::steps::expect;
use crate::{
    steps::sketch3d::arc::live::{
        a11y_text, assert_a11y_absent, assert_a11y_contains, assert_widget_visible, click_control,
        click_viewport, count_kind, ensure_active_sketch3d, pts3, record_entity_baseline,
        right_click_viewport, tap_key_checked, verify_frame,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{types::SKETCH3_D_ENTITY_HELICAL, wire::AddSketch3DEntityArgs};

fn add_default_helix(world: &mut BddWorld) {
    let idx = ensure_active_sketch3d(world);
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_entity(&AddSketch3DEntityArgs {
            sketch_index: idx,
            kind: SKETCH3_D_ENTITY_HELICAL.0.into_owned(),
            points: pts3(&[[0.0, 0.0, 0.0]]),
            axis: Some(vec![0.0, 0.0, 1.0]),
            radius: "5 mm".into(),
            mode: "pitchRevolution".into(),
            pitch: "10 mm".into(),
            revolutions: 1.0,
            ..Default::default()
        })
        .expect("sketch3d.addEntity(helical)");
    record_entity_baseline(world);
}

#[given("the user starts Helical Curve in 3D Sketch1")]
fn start_helical_curve_in_sketch1(world: &mut BddWorld) {
    ensure_active_sketch3d(world);
    click_control(world, "Helical Curve");
}

#[given("the user places two axis points and a helix start point")]
fn place_two_axis_points_and_start(world: &mut BddWorld) {
    click_viewport(world, -120, 40);
    click_viewport(world, -120, -40);
    click_viewport(world, -90, 40);
}

#[given("the user accepts the preview and no sketch command is active")]
#[given("the user accepts the preview and the helix diameter annotation is visible")]
fn accept_preview_no_command_active(world: &mut BddWorld) {
    if world.find_widget("OK").is_ok() {
        click_control(world, "OK");
    } else {
        add_default_helix(world);
    }
    tap_key_checked(world, "Escape");
    record_entity_baseline(world);
}

#[when("the user right-clicks an unobstructed interior portion of the helical curve")]
fn right_click_interior_helical_curve(world: &mut BddWorld) {
    right_click_viewport(world, 30, 0);
}

#[then("the entire helical curve appears in the selection color")]
fn entire_helical_curve_selected(_world: &mut BddWorld) {
    expect::not_implemented("the entire helical curve appears in the selection color");
}

#[then("its dotted axis remains visible in its unselected color")]
#[then("its dotted axis remains in the unselected color")]
#[then("the dotted axis returns to its unselected color")]
fn dotted_axis_unselected(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the marking menu offers Edit Helical Curve, Construction and Delete")]
fn marking_menu_offers_edit_construction_delete(world: &mut BddWorld) {
    assert_a11y_contains(world, "Edit Helical Curve");
    assert_a11y_contains(world, "Construction");
    assert_a11y_contains(world, "Delete");
}

#[then("the marking menu offers Edit Helical Curve and Construction")]
fn marking_menu_offers_edit_and_construction(world: &mut BddWorld) {
    assert_a11y_contains(world, "Edit Helical Curve");
    assert_a11y_contains(world, "Construction");
}

#[then("the context menu offers Copy, Display Curvature and Export Object")]
fn context_menu_offers_copy_curvature_export(world: &mut BddWorld) {
    assert_a11y_contains(world, "Copy");
    assert_a11y_contains(world, "Display Curvature");
    assert_a11y_contains(world, "Export Object");
}

#[when("the user clicks an unobstructed endpoint of the helical curve")]
fn click_unobstructed_helix_endpoint(world: &mut BddWorld) {
    click_viewport(world, 30, 40);
}

#[then("the list includes Point and Curve for 3D Sketch1")]
fn list_includes_point_and_curve(world: &mut BddWorld) {
    let text = a11y_text(world);
    assert!(text.contains("Point"), "missing Point entry:\n{text}");
    assert!(text.contains("Curve"), "missing Curve entry:\n{text}");
}

#[when("the user right-clicks an unobstructed interior portion of the dotted helix axis")]
fn right_click_interior_dotted_axis(world: &mut BddWorld) {
    right_click_viewport(world, 0, 0);
}

#[then("the dotted axis appears in the selection color and the helix remains unselected")]
fn dotted_axis_selected_helix_unselected(_world: &mut BddWorld) {
    expect::not_implemented(
        "the dotted axis appears in the selection color and the helix remains unselected",
    );
}

#[then("the marking menu offers Delete and Finish 3D Sketch")]
fn marking_menu_offers_delete_and_finish(world: &mut BddWorld) {
    assert_a11y_contains(world, "Delete");
    assert_a11y_contains(world, "Finish 3D Sketch");
}

#[then("the marking menu does not offer Edit Helical Curve")]
fn marking_menu_omits_edit_helical_curve(world: &mut BddWorld) {
    assert_a11y_absent(world, "Edit Helical Curve");
}

#[when("the user right-clicks the diameter annotation text")]
fn right_click_diameter_annotation(world: &mut BddWorld) {
    right_click_viewport(world, 45, -20);
}

#[then("the annotation is highlighted in the selection color")]
fn diameter_annotation_highlighted(_world: &mut BddWorld) {
    expect::not_implemented("the annotation is highlighted in the selection color");
}

#[then("the context menu offers Dimension Properties")]
fn context_menu_offers_dimension_properties(world: &mut BddWorld) {
    assert_widget_visible(world, "Dimension Properties");
}

#[then("the helical curve and dotted axis remain in their unselected colors")]
fn helix_and_axis_unselected(_world: &mut BddWorld) {
    expect::not_implemented("the helical curve and dotted axis remain in their unselected colors");
}

#[when(
    "the user clicks an unobstructed helix endpoint and chooses Point from the selection candidate list"
)]
fn click_endpoint_and_choose_point(world: &mut BddWorld) {
    click_viewport(world, 30, 40);
    click_control(world, "Select Other");
    click_control(world, "Point");
}

#[then(
    "the endpoint appears in the selection color while the helix and its dotted axis remain unselected"
)]
fn endpoint_selected_helix_and_axis_unselected(_world: &mut BddWorld) {
    expect::not_implemented(
        "the endpoint appears in the selection color while the helix and its dotted axis remain unselected",
    );
}

#[given("the user creates and accepts a helical curve in the same sketch")]
fn create_and_accept_helix_in_same_sketch(world: &mut BddWorld) {
    add_default_helix(world);
}

#[given(
    regex = r"^no sketch command is active and the separate line's constraint glyph is (hidden|visible)$"
)]
fn set_initial_constraint_glyph_visibility(world: &mut BddWorld, vis: String) {
    tap_key_checked(world, "Escape");
    let label = if vis == "visible" {
        "Show All Constraints"
    } else {
        "Hide All Constraints"
    };
    click_control(world, label);
}

#[given("the user right-clicks the helix body and dismisses its context menu with Escape")]
fn right_click_helix_and_dismiss_menu(world: &mut BddWorld) {
    right_click_viewport(world, 30, 0);
    tap_key_checked(world, "Escape");
}

#[then("the helical curve loses its selection highlight but remains in place")]
fn helix_loses_selection_remains_in_place(world: &mut BddWorld) {
    verify_frame(world, "helix-unselected-after-f8-f9");
    assert_eq!(count_kind(world, SKETCH3_D_ENTITY_HELICAL.0.as_ref()), 1);
}

#[then("the dotted helix axis and diameter annotation remain visible")]
fn axis_and_diameter_remain_visible(_world: &mut BddWorld) {
    expect::not_implemented("the dotted helix axis and diameter annotation remain visible");
}

#[given(
    "the view shows an interior portion of the helical curve crossing its dotted axis on screen"
)]
fn view_shows_helix_crossing_axis(world: &mut BddWorld) {
    verify_frame(world, "helix-crossing-axis");
}

#[when("the user clicks that crossing and opens the selection candidate list")]
fn click_crossing_and_open_candidates(world: &mut BddWorld) {
    click_viewport(world, 0, 10);
    click_control(world, "Select Other");
}

#[then("the list contains two Curve entries for 3D Sketch1")]
fn list_contains_two_curve_entries(world: &mut BddWorld) {
    let text = a11y_text(world);
    assert!(
        text.matches("Curve").count() >= 2,
        "expected >= 2 Curve entries for 3D Sketch1:\n{text}"
    );
}

#[when("the user chooses the candidate corresponding to the dotted axis")]
fn choose_dotted_axis_candidate(world: &mut BddWorld) {
    click_control(world, "Curve");
}

#[then("the dotted axis appears in the selection color")]
#[then("the dotted axis remains in the selection color")]
fn dotted_axis_in_selection_color(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the helical curve remains in its unselected color")]
#[then("the helical curve returns to its unselected color")]
fn helical_curve_unselected(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("the user selects the dotted axis using its Curve candidate at a screen-space crossing")]
fn select_dotted_axis_at_crossing(world: &mut BddWorld) {
    click_crossing_and_open_candidates(world);
    choose_dotted_axis_candidate(world);
}

#[then("the helix is highlighted in the preselection color under the pointer")]
fn helix_preselected_under_pointer(_world: &mut BddWorld) {
    expect::not_implemented("the helix is highlighted in the preselection color under the pointer");
}

#[when("the user clicks an unobstructed interior portion of the helical curve without a modifier")]
fn click_interior_helical_curve(world: &mut BddWorld) {
    click_viewport(world, 30, 0);
}

#[given("the helical curve is selected")]
fn helical_curve_is_selected(world: &mut BddWorld) {
    click_interior_helical_curve(world);
}

#[when("the user clicks an unobstructed interior portion of the dotted axis without a modifier")]
fn click_interior_dotted_axis(world: &mut BddWorld) {
    click_viewport(world, 0, 0);
}
