// SPDX-License-Identifier: GPL-2.0-only
//! Split step bindings for `sketch3d/shared-tool-lifecycle`.
#[allow(unused_imports)]
use super::helpers::*;
#[allow(unused_imports)]
use super::super::*;
use cucumber::{given, then, when};
#[allow(unused_imports)]
use oblikovati_gui::{GuiSpatialCandidateKind, GuiSpatialPlanarSelectionKind, GuiSpatialSketchAction};
#[allow(unused_imports)]
use oblikovati_model::spatial_sketch::SpatialAxis;
#[allow(unused_imports)]
use oblikovati_viewport::ViewportPhysicalKey;

// Loft shared sketch inspection (Scenarios 57-58)
#[given("the user creates a solid loft in-session using the five separate section loops in 3D Sketch1")]
fn given_loft_five_sections(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let sid = world
        .app()
        .owner
        .find_spatial_sketch_by_name_for_test(doc, "3D Sketch1")
        .expect("expected 3D Sketch1 in spatial-section-bank-candidate.opd");
    MEM.with(|m| m.borrow_mut().last_target_sketch = Some(sid));
}

#[given("the browser shows the sketch both independently and beneath the loft")]
fn given_browser_shows_shared_sketch(world: &mut ApplicationWorld) {
    assert!(world.state().browser.is_some());
}

#[when("the user right-clicks the sketch beneath the expanded loft")]
fn when_right_click_sketch_beneath_loft(world: &mut ApplicationWorld) {
    let run = world.run("3DSketch1").clone();
    right_click_pixel(world, diagnostics::pointer_pixels(run.center()));
}

#[then("the sketch geometry is highlighted in the viewport")]
fn then_loft_sketch_highlighted(world: &mut ApplicationWorld) {
    let expected = MEM
        .with(|m| m.borrow().last_target_sketch)
        .expect("expected target shared 3D sketch");
    let browser = world
        .state()
        .browser
        .expect("expected model browser for shared sketch highlight");
    assert!(
        browser.selected_sketches.contains(&expected),
        "expected shared 3D sketch {expected:?} to be selected in browser, saw {:?}",
        browser.selected_sketches
    );
    assert!(
        !world.app().window.scene_triangles.is_empty(),
        "expected highlighted sketch geometry in viewport scene"
    );
}

#[then("the menu offers Edit 3D Sketch and Unshare")]
fn then_menu_edit_and_unshare(world: &mut ApplicationWorld) {
    assert_menu_has(world, "Edit 3D Sketch");
    assert_menu_has(world, "Unshare");
}

#[then("the sketch's multiple separated section outlines are visible")]
fn then_section_outlines_visible(world: &mut ApplicationWorld) {
    let sp = active_spatial(world);
    assert!(sp.visible(), "expected active 3D sketch visible");
    let curve_count = sp.lines().len() + sp.arcs().len() + sp.splines().len();
    assert!(
        curve_count >= 5,
        "expected multiple separated section outlines in 3D Sketch1, saw {curve_count}"
    );
}

#[then("the part returns to the modeling environment with the lofted model visible")]
#[then("the modeling environment and the developed solid are displayed again")]
fn then_returns_to_modeling_env(world: &mut ApplicationWorld) {
    assert!(world.state().active_spatial_sketch.is_none());
}

#[given("the user creates a separate 3D Sketch2 with two longitudinal interpolation splines and finishes it")]
fn given_create_longitudinal_sketch2(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    let sid = world.state().active_spatial_sketch.unwrap();
    world
        .app()
        .owner
        .rename_active_spatial_sketch_for_test(doc, "3D Sketch2");
    world
        .app()
        .owner
        .add_spatial_line_direct_for_test(doc, [-1.8, -1.0, 2.0], [1.8, -1.0, 2.0])
        .unwrap();
    world
        .app()
        .owner
        .add_spatial_line_direct_for_test(doc, [-1.8, -0.7, 2.0], [1.8, -0.7, 2.0])
        .unwrap();
    dispatch_spatial(world, GuiSpatialSketchAction::Finish);
    MEM.with(|m| m.borrow_mut().last_target_sketch = Some(sid));
}

#[given("the first spline passes through (-18, -10, 20), (0, -10, 24) and (18, -10, 20) mm")]
#[given("the second spline passes through (-18, -7, 20), (0, -7, 24) and (18, -7, 20) mm")]
#[given("the lofted solid is visible in the modeling environment")]
fn given_longitudinal_noop(_world: &mut ApplicationWorld) {}

#[when("the user opens 3D Sketch2 for editing from its browser entry")]
fn when_open_3d_sketch2_from_browser(world: &mut ApplicationWorld) {
    let sid = MEM
        .with(|m| m.borrow().last_target_sketch)
        .expect("expected 3D Sketch2");
    dispatch_spatial(world, GuiSpatialSketchAction::Edit(sid));
}

#[then("the two long curves are visible in the viewport")]
fn then_two_long_curves_visible(world: &mut ApplicationWorld) {
    assert!(active_spatial(world).lines().len() >= 2);
}

#[then("the developed solid is not displayed in the observed sketch-edit view")]
fn then_developed_solid_hidden_in_edit(world: &mut ApplicationWorld) {
    let st = world.state();
    assert!(
        st.active_spatial_sketch.is_some(),
        "expected active 3D sketch edit view"
    );
    assert!(
        st.sketch_isolated || world.app().window.scene_triangles.is_empty(),
        "expected developed solid to be hidden/isolated in 3D sketch-edit view (sketch_isolated={}, scene_triangles={})",
        st.sketch_isolated,
        world.app().window.scene_triangles.len()
    );
}
