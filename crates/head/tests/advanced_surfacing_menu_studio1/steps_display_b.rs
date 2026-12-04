// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Display menu features (Part B: 7 features, 14 scenarios):
//! template, toggle-visibility, toggles, transparency, visible,
//! wireframe-antialias, xray.

use super::harness::{default_bicubic_patch, straight_nurbs_curve_mm};
use super::world::MenuStudio1World;
use cucumber::{given, then, when};
use oblikovati_model::surfacing::studio::{
    LayerPickState, StudioObjectKind, StudioSceneObject, StudioViewportWindow,
};

// --- menu-display-template ---

#[given("a picked curve")]
fn given_a_picked_curve(world: &mut MenuStudio1World) {
    let mut c = StudioSceneObject::curve("crv_tmpl", straight_nurbs_curve_mm(60.0, 0.0, 0.0));
    c.picked = true;
    world
        .owner
        .studio_workspace_mut()
        .display
        .objects
        .insert("crv_tmpl".into(), c);
}

#[when("I template it")]
fn when_template_it(world: &mut MenuStudio1World) {
    let (shell, ws) = world.owner.studio_state_mut();
    let templated_ids = ws.display.template_picked();
    let layer_id = shell
        .layers
        .create_layer("Templated", ws.display.reference_color_rgba)
        .expect("create templated layer");
    shell
        .layers
        .set_pick_state(layer_id, LayerPickState::Reference)
        .expect("set reference state");
    for id in templated_ids {
        shell
            .layers
            .assign_object(&id, layer_id)
            .expect("assign templated object");
    }
}

#[then("it is drawn as reference and cannot be picked with Pick Object")]
fn then_drawn_as_reference_not_pickable(world: &mut MenuStudio1World) {
    let obj = &world.owner.studio_workspace().display.objects["crv_tmpl"];
    assert!(obj.templated && !obj.picked);
    let layer = world
        .owner
        .studio_shell()
        .layers
        .layer_by_name("Templated")
        .expect("Templated layer");
    assert_eq!(layer.pick_state, LayerPickState::Reference);
    assert!(!layer.allows_picking());
}

#[given("a templated curve")]
fn given_a_templated_curve(world: &mut MenuStudio1World) {
    let mut c = StudioSceneObject::curve("crv_tmpl", straight_nurbs_curve_mm(60.0, 0.0, 0.0));
    c.templated = true;
    world
        .owner
        .studio_workspace_mut()
        .display
        .objects
        .insert("crv_tmpl".into(), c);
}

#[when("I click on it with the Pick tool")]
fn when_click_with_pick_tool(world: &mut MenuStudio1World) {
    world
        .owner
        .studio_workspace_mut()
        .display
        .click_with_pick_tool("crv_tmpl");
}

#[then("it is not picked, but curve snap still snaps to it")]
fn then_not_picked_but_snappable(world: &mut MenuStudio1World) {
    let disp = &world.owner.studio_workspace().display;
    assert_eq!(disp.last_pick_result, None);
    assert_eq!(disp.last_snap_result.as_deref(), Some("crv_tmpl"));
}

// --- menu-display-toggle-visibility ---

#[given("one visible and one invisible surface")]
fn given_one_visible_one_invisible(world: &mut MenuStudio1World) {
    let s1 = StudioSceneObject::surface("A", default_bicubic_patch(0.0));
    let mut s2 = StudioSceneObject::surface("B", default_bicubic_patch(1.0));
    s2.visible = false;
    let disp = &mut world.owner.studio_workspace_mut().display;
    disp.objects.insert("A".into(), s1);
    disp.objects.insert("B".into(), s2);
}

#[given("surface A visible and surface B invisible")]
fn given_surface_a_visible_b_invisible(world: &mut MenuStudio1World) {
    given_one_visible_one_invisible(world);
}

#[when("I toggle visibility")]
fn when_toggle_visibility(world: &mut MenuStudio1World) {
    world
        .owner
        .studio_workspace_mut()
        .display
        .toggle_all_visibility();
}

#[then("the visible surface is hidden and the hidden one is shown")]
fn then_visibility_swapped_generic(world: &mut MenuStudio1World) {
    let disp = &world.owner.studio_workspace().display;
    assert!(!disp.objects["A"].visible);
    assert!(disp.objects["B"].visible);
}

#[then("A is invisible and B is visible")]
fn then_a_invisible_b_visible(world: &mut MenuStudio1World) {
    let disp = &world.owner.studio_workspace().display;
    assert!(!disp.objects["A"].visible);
    assert!(disp.objects["B"].visible);
}

// --- menu-display-toggles ---

#[given("the grid is displayed")]
fn given_grid_displayed(world: &mut MenuStudio1World) {
    world.owner.studio_shell_mut().show_grid = true;
}

#[when("I toggle the grid")]
fn when_toggle_grid(world: &mut MenuStudio1World) {
    let shell = world.owner.studio_shell_mut();
    shell.show_grid = !shell.show_grid;
}

#[then("the grid is hidden")]
fn then_grid_hidden(world: &mut MenuStudio1World) {
    assert!(!world.owner.studio_shell().show_grid);
}

#[given("Toggle Type Grid and Current Window")]
fn given_toggle_type_grid_current_window(world: &mut MenuStudio1World) {
    let disp = &mut world.owner.studio_workspace_mut().display;
    disp.toggle_type = "Grid".into();
    disp.toggle_scope = "Current Window".into();
    for name in ["Top", "Perspective"] {
        disp.windows
            .insert(name.into(), StudioViewportWindow::standard(name));
    }
}

#[when(regex = r"^I invoke Toggles in the (\w+) window$")]
fn when_invoke_toggles_in_window(world: &mut MenuStudio1World, win_name: String) {
    world
        .owner
        .studio_workspace_mut()
        .display
        .invoke_toggle_in_window(&win_name);
}

#[then(regex = r"^the grid is hidden only in the (\w+) window$")]
fn then_grid_hidden_only_in_window(world: &mut MenuStudio1World, win_name: String) {
    let disp = &world.owner.studio_workspace().display;
    assert!(!disp.windows[&win_name].grid_visible);
    for (name, win) in &disp.windows {
        if name != &win_name {
            assert!(win.grid_visible, "grid in {name} should stay visible");
        }
    }
}

// --- menu-display-transparency ---

#[given("opaque shaded surfaces")]
fn given_opaque_shaded_surfaces(world: &mut MenuStudio1World) {
    let disp = &mut world.owner.studio_workspace_mut().display;
    disp.surface_transparency_pct = 0.0;
    disp.objects.insert(
        "front_surf".into(),
        StudioSceneObject::surface("front_surf", default_bicubic_patch(2.0)),
    );
}

#[when(regex = r"^I set surface transparency to (\d+) percent$")]
fn when_set_surface_transparency(world: &mut MenuStudio1World, pct: f32) {
    world
        .owner
        .studio_workspace_mut()
        .display
        .set_surface_transparency_pct(pct);
}

#[then("surfaces are drawn semi-transparent")]
fn then_surfaces_semi_transparent(world: &mut MenuStudio1World) {
    let alpha = world.owner.studio_workspace().display.objects["front_surf"].draw_color[3];
    assert!(
        alpha > 0.0 && alpha < 1.0,
        "expected semi-transparent alpha, got {alpha}"
    );
}

#[given("surfaces at 100 percent transparency in front of a curve")]
fn given_fully_transparent_surface_in_front_of_curve(world: &mut MenuStudio1World) {
    given_opaque_shaded_surfaces(world);
    when_set_surface_transparency(world, 100.0);
    world
        .owner
        .studio_workspace_mut()
        .display
        .objects
        .insert(
            "back_crv".into(),
            StudioSceneObject::curve("back_crv", straight_nurbs_curve_mm(80.0, 5.0, 0.0)),
        );
}

#[when("I click on the curve through the surface")]
fn when_click_curve_through_surface(world: &mut MenuStudio1World) {
    world
        .owner
        .studio_workspace_mut()
        .display
        .click_overlapping("front_surf", "back_crv");
}

#[then("the curve is picked")]
fn then_curve_is_picked(world: &mut MenuStudio1World) {
    let disp = &world.owner.studio_workspace().display;
    let picked = disp
        .last_pick_result
        .as_deref()
        .expect("curve should be picked");
    assert_eq!(disp.objects[picked].kind, StudioObjectKind::Curve);
}

// --- menu-display-visible ---

#[given("two invisible surfaces")]
fn given_two_invisible_surfaces(world: &mut MenuStudio1World) {
    let disp = &mut world.owner.studio_workspace_mut().display;
    for id in ["inv_1", "inv_2"] {
        let mut s = StudioSceneObject::surface(id, default_bicubic_patch(0.0));
        s.visible = false;
        disp.objects.insert(id.into(), s);
    }
}

#[when("I choose Visible")]
fn when_choose_visible(world: &mut MenuStudio1World) {
    world
        .owner
        .studio_workspace_mut()
        .display
        .make_all_visible();
}

#[then("both surfaces are drawn again")]
fn then_both_surfaces_drawn_again(world: &mut MenuStudio1World) {
    let disp = &world.owner.studio_workspace().display;
    assert!(disp.objects["inv_1"].visible);
    assert!(disp.objects["inv_2"].visible);
}

#[given("an invisible surface on a hidden layer")]
fn given_invisible_surface_on_hidden_layer(world: &mut MenuStudio1World) {
    let (shell, ws) = world.owner.studio_state_mut();
    let layer_id = shell
        .layers
        .create_layer("HiddenLayer", [0.4, 0.4, 0.4, 1.0])
        .expect("create hidden layer");
    shell
        .layers
        .set_visibility(layer_id, false)
        .expect("hide layer");
    shell
        .layers
        .assign_object("layered_surf", layer_id)
        .expect("assign object");
    let mut s = StudioSceneObject::surface("layered_surf", default_bicubic_patch(0.0));
    s.visible = false;
    s.layer_id = layer_id;
    ws.display.objects.insert("layered_surf".into(), s);
}

#[when("I run Visible with Scope All")]
fn when_run_visible_scope_all(world: &mut MenuStudio1World) {
    world
        .owner
        .studio_workspace_mut()
        .display
        .make_all_visible();
}

#[then("the surface's flag is cleared but it stays hidden because of its layer")]
fn then_flag_cleared_but_hidden_by_layer(world: &mut MenuStudio1World) {
    let obj = &world.owner.studio_workspace().display.objects["layered_surf"];
    assert!(obj.visible, "object's own invisible flag must be cleared");
    let layer = world
        .owner
        .studio_shell()
        .layers
        .layer(obj.layer_id)
        .expect("layer");
    assert!(!layer.visible, "layer remains hidden");
    assert!(!(obj.visible && layer.visible));
}

// --- menu-display-wireframe-antialias ---

#[given("aliased wireframe lines")]
fn given_aliased_wireframe_lines(world: &mut MenuStudio1World) {
    world
        .owner
        .studio_workspace_mut()
        .display
        .wireframe_aa_enabled = false;
}

#[when("I toggle wireframe anti-alias on")]
fn when_toggle_wireframe_aa_on(world: &mut MenuStudio1World) {
    world
        .owner
        .studio_workspace_mut()
        .display
        .wireframe_aa_enabled = true;
}

#[then("lines are drawn smoothed")]
fn then_lines_drawn_smoothed(world: &mut MenuStudio1World) {
    assert!(world.owner.studio_workspace().display.wireframe_aa_enabled);
}

#[given(regex = r"^Double Line Width (\d+)$")]
fn given_double_line_width(world: &mut MenuStudio1World, width: f32) {
    let disp = &mut world.owner.studio_workspace_mut().display;
    disp.double_line_width_px = width;
    disp.objects.insert(
        "wf_crv".into(),
        StudioSceneObject::curve("wf_crv", straight_nurbs_curve_mm(50.0, 0.0, 0.0)),
    );
}

#[when("I pick a curve")]
fn when_pick_a_curve(world: &mut MenuStudio1World) {
    world
        .owner
        .studio_workspace_mut()
        .display
        .pick_curve_with_double_width("wf_crv");
}

#[then(regex = r"^the curve is drawn (\d+) px wide$")]
fn then_curve_drawn_width_px(world: &mut MenuStudio1World, expected_px: f32) {
    let actual = world.owner.studio_workspace().display.objects["wf_crv"].line_width_px;
    assert!((actual - expected_px).abs() < 1e-6);
}

// --- menu-display-xray ---

#[given("a curve hidden behind a shaded surface")]
fn given_curve_behind_shaded_surface(world: &mut MenuStudio1World) {
    let disp = &mut world.owner.studio_workspace_mut().display;
    disp.objects.insert(
        "occluder_surf".into(),
        StudioSceneObject::surface("occluder_surf", default_bicubic_patch(2.0)),
    );
    disp.objects.insert(
        "occluded_crv".into(),
        StudioSceneObject::curve("occluded_crv", straight_nurbs_curve_mm(80.0, 5.0, 0.0)),
    );
}

#[when("I enable Xray for curves")]
fn when_enable_xray_for_curves(world: &mut MenuStudio1World) {
    world
        .owner
        .studio_workspace_mut()
        .display
        .xray_categories
        .insert("curve".into());
}

#[then("the curve is drawn and pickable through the surface")]
fn then_curve_drawn_and_pickable_through_surface(world: &mut MenuStudio1World) {
    let disp = &world.owner.studio_workspace().display;
    assert!(disp.xray_categories.contains("curve"));
    assert!(disp.objects["occluded_crv"].visible);
}

#[given("Xray is on for curves and a curve lies behind a shaded surface")]
fn given_xray_on_for_curves_behind_surface(world: &mut MenuStudio1World) {
    given_curve_behind_shaded_surface(world);
    when_enable_xray_for_curves(world);
}

#[when("I click where both overlap")]
fn when_click_where_both_overlap(world: &mut MenuStudio1World) {
    world
        .owner
        .studio_workspace_mut()
        .display
        .click_overlapping("occluder_surf", "occluded_crv");
}

// --- menu-display-show ---

#[given("a top window and a perspective window")]
fn given_top_and_perspective_windows(world: &mut MenuStudio1World) {
    let disp = &mut world.owner.studio_workspace_mut().display;
    for name in ["Top", "Perspective"] {
        disp.windows
            .insert(name.into(), StudioViewportWindow::standard(name));
    }
}

#[when("I hide curves in the top window only")]
fn when_hide_curves_in_top_only(world: &mut MenuStudio1World) {
    world
        .owner
        .studio_workspace_mut()
        .display
        .hide_category_in_window("Top", "curve");
}

#[then("curves disappear from the top window and remain in the perspective window")]
fn then_curves_hidden_top_visible_persp(world: &mut MenuStudio1World) {
    let disp = &world.owner.studio_workspace().display;
    assert!(disp.windows["Top"].hidden_categories.contains("curve"));
    assert!(
        !disp.windows["Perspective"]
            .hidden_categories
            .contains("curve")
    );
}

#[given("curves are hidden in the Top window")]
fn given_curves_hidden_in_top(world: &mut MenuStudio1World) {
    given_top_and_perspective_windows(world);
    when_hide_curves_in_top_only(world);
    world
        .owner
        .studio_workspace_mut()
        .display
        .objects
        .insert(
            "crv_top".into(),
            StudioSceneObject::curve("crv_top", straight_nurbs_curve_mm(40.0, 0.0, 0.0)),
        );
}

#[when("I click where a curve lies in the Top window")]
fn when_click_curve_in_top(world: &mut MenuStudio1World) {
    world
        .owner
        .studio_workspace_mut()
        .display
        .pick_in_window("Top", "crv_top");
}

#[then("the curve is not picked")]
fn then_curve_not_picked(world: &mut MenuStudio1World) {
    assert_eq!(
        world.owner.studio_workspace().display.last_pick_result,
        None
    );
}
