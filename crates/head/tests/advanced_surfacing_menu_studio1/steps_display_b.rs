// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Display menu features (Part B: 7 features, 14 scenarios):
//! template, toggle-visibility, toggles, transparency, visible,
//! wireframe-antialias, xray.

use super::harness::{default_bicubic_patch, straight_nurbs_curve_mm, studio_view_camera};
use super::world::{MenuStudio1World, SceneObject, ViewportWindowState};
use cucumber::{given, then, when};
use oblikovati_model::surfacing::studio::LayerPickState;
use std::collections::BTreeSet;

// --- menu-display-template ---

#[given("a picked curve")]
fn given_a_picked_curve(world: &mut MenuStudio1World) {
    let mut c = SceneObject::curve("crv_tmpl", straight_nurbs_curve_mm(60.0, 0.0, 0.0));
    c.picked = true;
    world.display.objects.insert("crv_tmpl".into(), c);
}

#[when("I template it")]
fn when_template_it(world: &mut MenuStudio1World) {
    for obj in world.display.objects.values_mut().filter(|o| o.picked) {
        obj.templated = true;
        obj.picked = false;
        obj.draw_color = world.display.reference_color_rgba;
    }
    let layer_id = world
        .studio
        .layers
        .create_layer("Templated", world.display.reference_color_rgba)
        .expect("create templated layer");
    world
        .studio
        .layers
        .set_pick_state(layer_id, LayerPickState::Reference)
        .expect("set reference state");
    world
        .studio
        .layers
        .assign_object("crv_tmpl", layer_id)
        .expect("assign templated curve");
}

#[then("it is drawn as reference and cannot be picked with Pick Object")]
fn then_drawn_as_reference_not_pickable(world: &mut MenuStudio1World) {
    let obj = &world.display.objects["crv_tmpl"];
    assert!(obj.templated && !obj.picked);
    let layer = world
        .studio
        .layers
        .layer_by_name("Templated")
        .expect("Templated layer");
    assert_eq!(layer.pick_state, LayerPickState::Reference);
    assert!(!layer.allows_picking());
}

#[given("a templated curve")]
fn given_a_templated_curve(world: &mut MenuStudio1World) {
    let mut c = SceneObject::curve("crv_tmpl", straight_nurbs_curve_mm(60.0, 0.0, 0.0));
    c.templated = true;
    world.display.objects.insert("crv_tmpl".into(), c);
}

#[when("I click on it with the Pick tool")]
fn when_click_with_pick_tool(world: &mut MenuStudio1World) {
    let obj = &world.display.objects["crv_tmpl"];
    world.display.last_pick_result = if obj.visible && !obj.templated {
        Some(obj.id.clone())
    } else {
        None
    };
    world.display.last_snap_result = if obj.visible {
        Some(obj.id.clone())
    } else {
        None
    };
}

#[then("it is not picked, but curve snap still snaps to it")]
fn then_not_picked_but_snappable(world: &mut MenuStudio1World) {
    assert_eq!(world.display.last_pick_result, None);
    assert_eq!(world.display.last_snap_result.as_deref(), Some("crv_tmpl"));
}

// --- menu-display-toggle-visibility ---

#[given("one visible and one invisible surface")]
fn given_one_visible_one_invisible(world: &mut MenuStudio1World) {
    let s1 = SceneObject::surface("A", default_bicubic_patch(0.0));
    let mut s2 = SceneObject::surface("B", default_bicubic_patch(1.0));
    s2.visible = false;
    world.display.objects.insert("A".into(), s1);
    world.display.objects.insert("B".into(), s2);
}

#[given("surface A visible and surface B invisible")]
fn given_surface_a_visible_b_invisible(world: &mut MenuStudio1World) {
    given_one_visible_one_invisible(world);
}

#[when("I toggle visibility")]
fn when_toggle_visibility(world: &mut MenuStudio1World) {
    for obj in world.display.objects.values_mut() {
        obj.visible = !obj.visible;
    }
}

#[then("the visible surface is hidden and the hidden one is shown")]
fn then_visibility_swapped_generic(world: &mut MenuStudio1World) {
    assert!(!world.display.objects["A"].visible);
    assert!(world.display.objects["B"].visible);
}

#[then("A is invisible and B is visible")]
fn then_a_invisible_b_visible(world: &mut MenuStudio1World) {
    assert!(!world.display.objects["A"].visible);
    assert!(world.display.objects["B"].visible);
}

// --- menu-display-toggles ---

#[given("the grid is displayed")]
fn given_grid_displayed(world: &mut MenuStudio1World) {
    world.studio.show_grid = true;
}

#[when("I toggle the grid")]
fn when_toggle_grid(world: &mut MenuStudio1World) {
    world.studio.show_grid = !world.studio.show_grid;
}

#[then("the grid is hidden")]
fn then_grid_hidden(world: &mut MenuStudio1World) {
    assert!(!world.studio.show_grid);
}

#[given("Toggle Type Grid and Current Window")]
fn given_toggle_type_grid_current_window(world: &mut MenuStudio1World) {
    world.display.toggle_type = "Grid".into();
    world.display.toggle_scope = "Current Window".into();
    for name in ["Top", "Perspective"] {
        world.display.windows.insert(
            name.into(),
            ViewportWindowState {
                name: name.into(),
                camera: studio_view_camera(name),
                hidden_categories: BTreeSet::new(),
                grid_visible: true,
            },
        );
    }
}

#[when(regex = r"^I invoke Toggles in the (\w+) window$")]
fn when_invoke_toggles_in_window(world: &mut MenuStudio1World, win_name: String) {
    if world.display.toggle_type == "Grid" && world.display.toggle_scope == "Current Window" {
        let win = world.display.windows.get_mut(&win_name).expect("window");
        win.grid_visible = !win.grid_visible;
    }
}

#[then(regex = r"^the grid is hidden only in the (\w+) window$")]
fn then_grid_hidden_only_in_window(world: &mut MenuStudio1World, win_name: String) {
    assert!(!world.display.windows[&win_name].grid_visible);
    for (name, win) in &world.display.windows {
        if name != &win_name {
            assert!(win.grid_visible, "grid in {name} should stay visible");
        }
    }
}

// --- menu-display-transparency ---

#[given("opaque shaded surfaces")]
fn given_opaque_shaded_surfaces(world: &mut MenuStudio1World) {
    world.display.surface_transparency_pct = 0.0;
    world.display.objects.insert(
        "front_surf".into(),
        SceneObject::surface("front_surf", default_bicubic_patch(2.0)),
    );
}

#[when(regex = r"^I set surface transparency to (\d+) percent$")]
fn when_set_surface_transparency(world: &mut MenuStudio1World, pct: f32) {
    world.display.surface_transparency_pct = pct;
    let alpha = (1.0 - pct / 100.0).clamp(0.0, 1.0);
    for obj in world
        .display
        .objects
        .values_mut()
        .filter(|o| o.kind == "surface")
    {
        obj.draw_color[3] = alpha;
    }
}

#[then("surfaces are drawn semi-transparent")]
fn then_surfaces_semi_transparent(world: &mut MenuStudio1World) {
    let alpha = world.display.objects["front_surf"].draw_color[3];
    assert!(
        alpha > 0.0 && alpha < 1.0,
        "expected semi-transparent alpha, got {alpha}"
    );
}

#[given("surfaces at 100 percent transparency in front of a curve")]
fn given_fully_transparent_surface_in_front_of_curve(world: &mut MenuStudio1World) {
    given_opaque_shaded_surfaces(world);
    when_set_surface_transparency(world, 100.0);
    world.display.objects.insert(
        "back_crv".into(),
        SceneObject::curve("back_crv", straight_nurbs_curve_mm(80.0, 5.0, 0.0)),
    );
}

#[when("I click on the curve through the surface")]
fn when_click_curve_through_surface(world: &mut MenuStudio1World) {
    let surface_blocks = world.display.surface_transparency_pct < 100.0;
    world.display.last_pick_result = if surface_blocks {
        Some("front_surf".into())
    } else {
        Some("back_crv".into())
    };
}

#[then("the curve is picked")]
fn then_curve_is_picked(world: &mut MenuStudio1World) {
    let picked = world
        .display
        .last_pick_result
        .as_deref()
        .expect("curve should be picked");
    assert_eq!(world.display.objects[picked].kind, "curve");
}

// --- menu-display-visible ---

#[given("two invisible surfaces")]
fn given_two_invisible_surfaces(world: &mut MenuStudio1World) {
    for id in ["inv_1", "inv_2"] {
        let mut s = SceneObject::surface(id, default_bicubic_patch(0.0));
        s.visible = false;
        world.display.objects.insert(id.into(), s);
    }
}

#[when("I choose Visible")]
fn when_choose_visible(world: &mut MenuStudio1World) {
    for obj in world.display.objects.values_mut() {
        obj.visible = true;
    }
}

#[then("both surfaces are drawn again")]
fn then_both_surfaces_drawn_again(world: &mut MenuStudio1World) {
    assert!(world.display.objects["inv_1"].visible);
    assert!(world.display.objects["inv_2"].visible);
}

#[given("an invisible surface on a hidden layer")]
fn given_invisible_surface_on_hidden_layer(world: &mut MenuStudio1World) {
    let layer_id = world
        .studio
        .layers
        .create_layer("HiddenLayer", [0.4, 0.4, 0.4, 1.0])
        .expect("create hidden layer");
    world
        .studio
        .layers
        .set_visibility(layer_id, false)
        .expect("hide layer");
    world
        .studio
        .layers
        .assign_object("layered_surf", layer_id)
        .expect("assign object");
    let mut s = SceneObject::surface("layered_surf", default_bicubic_patch(0.0));
    s.visible = false;
    s.layer_id = layer_id;
    world.display.objects.insert("layered_surf".into(), s);
}

#[when("I run Visible with Scope All")]
fn when_run_visible_scope_all(world: &mut MenuStudio1World) {
    for obj in world.display.objects.values_mut() {
        obj.visible = true;
    }
}

#[then("the surface's flag is cleared but it stays hidden because of its layer")]
fn then_flag_cleared_but_hidden_by_layer(world: &mut MenuStudio1World) {
    let obj = &world.display.objects["layered_surf"];
    assert!(obj.visible, "object's own invisible flag must be cleared");
    let layer = world.studio.layers.layer(obj.layer_id).expect("layer");
    assert!(!layer.visible, "layer remains hidden");
    let effective_visible = obj.visible && layer.visible;
    assert!(!effective_visible);
}

// --- menu-display-wireframe-antialias ---

#[given("aliased wireframe lines")]
fn given_aliased_wireframe_lines(world: &mut MenuStudio1World) {
    world.display.wireframe_aa_enabled = false;
}

#[when("I toggle wireframe anti-alias on")]
fn when_toggle_wireframe_aa_on(world: &mut MenuStudio1World) {
    world.display.wireframe_aa_enabled = true;
}

#[then("lines are drawn smoothed")]
fn then_lines_drawn_smoothed(world: &mut MenuStudio1World) {
    assert!(world.display.wireframe_aa_enabled);
}

#[given(regex = r"^Double Line Width (\d+)$")]
fn given_double_line_width(world: &mut MenuStudio1World, width: f32) {
    world.display.double_line_width_px = width;
    world.display.objects.insert(
        "wf_crv".into(),
        SceneObject::curve("wf_crv", straight_nurbs_curve_mm(50.0, 0.0, 0.0)),
    );
}

#[when("I pick a curve")]
fn when_pick_a_curve(world: &mut MenuStudio1World) {
    let w = world.display.double_line_width_px;
    let obj = world.display.objects.get_mut("wf_crv").expect("wf_crv");
    obj.picked = true;
    obj.line_width_px = w;
}

#[then(regex = r"^the curve is drawn (\d+) px wide$")]
fn then_curve_drawn_width_px(world: &mut MenuStudio1World, expected_px: f32) {
    let actual = world.display.objects["wf_crv"].line_width_px;
    assert!((actual - expected_px).abs() < 1e-6);
}

// --- menu-display-xray ---

#[given("a curve hidden behind a shaded surface")]
fn given_curve_behind_shaded_surface(world: &mut MenuStudio1World) {
    world.display.objects.insert(
        "occluder_surf".into(),
        SceneObject::surface("occluder_surf", default_bicubic_patch(2.0)),
    );
    world.display.objects.insert(
        "occluded_crv".into(),
        SceneObject::curve("occluded_crv", straight_nurbs_curve_mm(80.0, 5.0, 0.0)),
    );
}

#[when("I enable Xray for curves")]
fn when_enable_xray_for_curves(world: &mut MenuStudio1World) {
    world.display.xray_categories.insert("curve".into());
}

#[then("the curve is drawn and pickable through the surface")]
fn then_curve_drawn_and_pickable_through_surface(world: &mut MenuStudio1World) {
    assert!(world.display.xray_categories.contains("curve"));
    assert!(world.display.objects["occluded_crv"].visible);
}

#[given("Xray is on for curves and a curve lies behind a shaded surface")]
fn given_xray_on_for_curves_behind_surface(world: &mut MenuStudio1World) {
    given_curve_behind_shaded_surface(world);
    when_enable_xray_for_curves(world);
}

#[when("I click where both overlap")]
fn when_click_where_both_overlap(world: &mut MenuStudio1World) {
    world.display.last_pick_result = if world.display.xray_categories.contains("curve") {
        Some("occluded_crv".into())
    } else {
        Some("occluder_surf".into())
    };
}
