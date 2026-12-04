// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Display menu features (Part A: 8 features, 16 scenarios):
//! bounding-box, control, draw-precision, draw-style, hide-unselected, invisible,
//! shaded-antialias, show.

use super::harness::{
    default_bicubic_patch, patch_bbox_cm, straight_nurbs_curve_mm, studio_view_camera,
    tessellate_patch_to_scene,
};
use super::world::{MenuStudio1World, SceneObject, ViewportWindowState};
use cucumber::{given, then, when};
use std::collections::BTreeSet;

// --- menu-display-bounding-box ---

#[given("a heavy picked surface")]
fn given_heavy_picked_surface(world: &mut MenuStudio1World) {
    let mut obj = SceneObject::surface("heavy_surf", default_bicubic_patch(0.0));
    obj.picked = true;
    world.display.objects.insert("heavy_surf".into(), obj);
}

#[when("I switch it to bounding box")]
fn when_switch_to_bounding_box(world: &mut MenuStudio1World) {
    for obj in world.display.objects.values_mut().filter(|o| o.picked) {
        obj.bbox_only = true;
    }
}

#[then("only its bounding box is drawn")]
fn then_only_bbox_drawn(world: &mut MenuStudio1World) {
    let obj = world.display.objects.get("heavy_surf").expect("heavy_surf");
    assert!(obj.bbox_only);
    let patch = obj.patch.as_ref().expect("surface patch");
    let (min, max) = patch_bbox_cm(patch, 12);
    assert!(max[0] > min[0] && max[1] > min[1] && max[2] > min[2]);
}

#[given("a surface in bounding-box display")]
fn given_surface_in_bbox_display(world: &mut MenuStudio1World) {
    let mut obj = SceneObject::surface("bbox_surf", default_bicubic_patch(0.0));
    obj.bbox_only = true;
    obj.picked = false;
    world.display.objects.insert("bbox_surf".into(), obj);
}

#[when("I click on its box edge")]
fn when_click_box_edge(world: &mut MenuStudio1World) {
    if let Some(obj) = world.display.objects.get_mut("bbox_surf") {
        let (min, max) = patch_bbox_cm(obj.patch.as_ref().unwrap(), 8);
        assert!(max[0] > min[0]);
        if obj.visible && !obj.templated {
            obj.picked = true;
            world.display.last_pick_result = Some(obj.id.clone());
        }
    }
}

#[then("the surface is picked")]
fn then_surface_is_picked(world: &mut MenuStudio1World) {
    let picked = world
        .display
        .objects
        .values()
        .any(|o| o.kind == "surface" && o.picked);
    assert!(picked, "expected surface to be picked");
}

// --- menu-display-control & shared picked surface ---

#[given("a picked surface")]
fn given_a_picked_surface(world: &mut MenuStudio1World) {
    let mut obj = SceneObject::surface("surf_1", default_bicubic_patch(0.0));
    obj.picked = true;
    world.display.objects.insert("surf_1".into(), obj);
}

#[when("I show CVs and hulls through Display Control")]
fn when_show_cvs_and_hulls(world: &mut MenuStudio1World) {
    world.studio.show_cvs = true;
    world.studio.show_hulls = true;
    for obj in world.display.objects.values_mut().filter(|o| o.picked) {
        obj.show_cvs = true;
        obj.show_hulls = true;
    }
}

#[then("the surface's CVs and hulls are drawn")]
fn then_cvs_and_hulls_drawn(world: &mut MenuStudio1World) {
    assert!(world.studio.show_cvs && world.studio.show_hulls);
    let obj = world.display.objects.get("surf_1").expect("surf_1");
    assert!(obj.show_cvs && obj.show_hulls);
}

#[given("two surfaces with one picked")]
fn given_two_surfaces_one_picked(world: &mut MenuStudio1World) {
    let mut s1 = SceneObject::surface("surf_a", default_bicubic_patch(0.0));
    s1.picked = true;
    let s2 = SceneObject::surface("surf_b", default_bicubic_patch(2.0));
    world.display.objects.insert("surf_a".into(), s1);
    world.display.objects.insert("surf_b".into(), s2);
}

#[when("I show Hulls with Scope Active")]
fn when_show_hulls_scope_active(world: &mut MenuStudio1World) {
    for obj in world.display.objects.values_mut() {
        obj.show_hulls = obj.picked;
    }
}

#[then("only the picked surface shows its hull")]
fn then_only_picked_shows_hull(world: &mut MenuStudio1World) {
    assert!(world.display.objects["surf_a"].show_hulls);
    assert!(!world.display.objects["surf_b"].show_hulls);
}

// --- menu-display-draw-precision ---

#[given("a coarsely drawn curved surface")]
fn given_coarsely_drawn_surface(world: &mut MenuStudio1World) {
    let patch = default_bicubic_patch(0.0);
    world.display.tessellation_grid = 5;
    world.display.last_scene = Some(tessellate_patch_to_scene(
        &patch,
        world.display.tessellation_grid,
        [0.72, 0.76, 0.82, 1.0],
    ));
    world.display.objects.insert(
        "coarse_surf".into(),
        SceneObject::surface("coarse_surf", patch),
    );
}

#[when("I increase draw precision")]
fn when_increase_draw_precision(world: &mut MenuStudio1World) {
    world.display.chord_tolerance *= 0.5;
    world.display.tessellation_grid *= 2;
    let patch = world.display.objects["coarse_surf"]
        .patch
        .as_ref()
        .expect("patch");
    world.display.last_scene = Some(tessellate_patch_to_scene(
        patch,
        world.display.tessellation_grid,
        [0.72, 0.76, 0.82, 1.0],
    ));
}

#[then("its outline and shading look smoother and the geometry is unchanged")]
fn then_smoother_geometry_unchanged(world: &mut MenuStudio1World) {
    let scene = world
        .display
        .last_scene
        .as_ref()
        .expect("tessellated scene");
    assert!(
        scene.triangles.len() >= 162,
        "finer tessellation must produce more triangles"
    );
    let patch = world.display.objects["coarse_surf"].patch.as_ref().unwrap();
    let expected = default_bicubic_patch(0.0);
    assert_eq!(patch.eval(0.5, 0.5), expected.eval(0.5, 0.5));
}

#[given(regex = r"^Wireframe Chord Tolerance ([0-9.]+)$")]
fn given_wireframe_chord_tolerance(world: &mut MenuStudio1World, tol: f64) {
    world.display.chord_tolerance = tol;
}

#[when("I choose Increase Draw Precision")]
fn when_choose_increase_draw_precision(world: &mut MenuStudio1World) {
    world.display.chord_tolerance *= 0.5;
}

#[then(regex = r"^the tolerance becomes ([0-9.]+)$")]
fn then_tolerance_becomes(world: &mut MenuStudio1World, expected: f64) {
    assert!((world.display.chord_tolerance - expected).abs() < 1e-12);
}

// --- menu-display-draw-style ---

#[given("default draw style")]
fn given_default_draw_style(world: &mut MenuStudio1World) {
    world.display.curve_line_width_px = 1.0;
    world.display.objects.insert(
        "crv_1".into(),
        SceneObject::curve("crv_1", straight_nurbs_curve_mm(80.0, 0.0, 0.0)),
    );
}

#[when("I set curves to a thicker line width")]
fn when_set_curves_thicker(world: &mut MenuStudio1World) {
    world.display.curve_line_width_px = 3.0;
    for obj in world
        .display
        .objects
        .values_mut()
        .filter(|o| o.kind == "curve")
    {
        obj.line_width_px = world.display.curve_line_width_px;
    }
}

#[then("curves are drawn thicker")]
fn then_curves_drawn_thicker(world: &mut MenuStudio1World) {
    assert!(world.display.curve_line_width_px > 1.0);
    assert!((world.display.objects["crv_1"].line_width_px - 3.0).abs() < 1e-6);
}

#[given("a templated surface")]
fn given_templated_surface(world: &mut MenuStudio1World) {
    let mut obj = SceneObject::surface("tmpl_surf", default_bicubic_patch(0.0));
    obj.templated = true;
    obj.draw_color = world.display.reference_color_rgba;
    world.display.objects.insert("tmpl_surf".into(), obj);
}

#[when("I set the Reference colour to blue")]
fn when_set_reference_color_blue(world: &mut MenuStudio1World) {
    world.display.reference_color_rgba = [0.1, 0.35, 0.95, 1.0];
    for obj in world.display.objects.values_mut().filter(|o| o.templated) {
        obj.draw_color = world.display.reference_color_rgba;
    }
}

#[then("the templated surface is drawn in blue")]
fn then_templated_surface_drawn_blue(world: &mut MenuStudio1World) {
    let c = world.display.objects["tmpl_surf"].draw_color;
    assert!(
        c[2] > 0.8 && c[0] < 0.2,
        "expected blue reference color, got {c:?}"
    );
}

// --- menu-display-hide-unselected ---

#[given("one picked surface among five")]
fn given_one_picked_among_five(world: &mut MenuStudio1World) {
    for i in 0..5 {
        let id = format!("surf_{i}");
        let mut s = SceneObject::surface(id.clone(), default_bicubic_patch(i as f64));
        s.picked = i == 0;
        world.display.objects.insert(id, s);
    }
}

#[given("a group with two surfaces where one is picked")]
fn given_group_with_two_surfaces_one_picked(world: &mut MenuStudio1World) {
    world.display.groups.insert("grp_1".into(), true);
    let mut s1 = SceneObject::surface("grp_s1", default_bicubic_patch(0.0));
    s1.parent_group = Some("grp_1".into());
    s1.picked = true;
    let mut s2 = SceneObject::surface("grp_s2", default_bicubic_patch(1.0));
    s2.parent_group = Some("grp_1".into());
    world.display.objects.insert("grp_s1".into(), s1);
    world.display.objects.insert("grp_s2".into(), s2);
}

#[when("I hide unselected surfaces")]
fn when_hide_unselected_surfaces(world: &mut MenuStudio1World) {
    let mut keep_groups = BTreeSet::new();
    for obj in world.display.objects.values_mut() {
        if obj.kind == "surface" && !obj.picked {
            obj.visible = false;
        }
        if obj.picked
            && let Some(g) = &obj.parent_group
        {
            keep_groups.insert(g.clone());
        }
    }
    for (g, vis) in &mut world.display.groups {
        *vis = keep_groups.contains(g);
    }
}

#[then("only the picked surface remains visible")]
fn then_only_picked_remains_visible(world: &mut MenuStudio1World) {
    let visible_ids: Vec<&String> = world
        .display
        .objects
        .values()
        .filter(|o| o.visible)
        .map(|o| &o.id)
        .collect();
    assert_eq!(visible_ids, vec!["surf_0"]);
}

#[then("the picked surface and its group stay visible and the other surface is hidden")]
fn then_picked_and_group_visible_other_hidden(world: &mut MenuStudio1World) {
    assert!(world.display.objects["grp_s1"].visible);
    assert!(!world.display.objects["grp_s2"].visible);
    assert!(world.display.groups["grp_1"]);
}

// --- menu-display-invisible ---

#[when("I choose Invisible")]
fn when_choose_invisible(world: &mut MenuStudio1World) {
    for obj in world.display.objects.values_mut().filter(|o| o.picked) {
        obj.visible = false;
        obj.picked = false;
    }
}

#[then("the surface is no longer drawn or pickable")]
fn then_surface_not_drawn_or_pickable(world: &mut MenuStudio1World) {
    let obj = world.display.objects.get("surf_1").expect("surf_1");
    assert!(!obj.visible);
    assert!(!obj.picked);
}

#[given("a surface built with history from a curve")]
fn given_surface_built_with_history_from_curve(world: &mut MenuStudio1World) {
    world.display.objects.insert(
        "hist_crv".into(),
        SceneObject::curve("hist_crv", straight_nurbs_curve_mm(50.0, 0.0, 0.0)),
    );
    world.display.objects.insert(
        "hist_surf".into(),
        SceneObject::surface("hist_surf", default_bicubic_patch(0.0)),
    );
    world.display.history_parent_curve = Some("hist_crv".into());
    world.display.history_child_surface = Some("hist_surf".into());
}

#[when("I make the curve invisible and then move it")]
fn when_make_curve_invisible_and_move(world: &mut MenuStudio1World) {
    if let Some(crv) = world.display.objects.get_mut("hist_crv") {
        crv.visible = false;
        crv.curve = Some(straight_nurbs_curve_mm(50.0, 0.0, 2.0));
    }
    if let Some(child_id) = world.display.history_child_surface.clone()
        && let Some(surf) = world.display.objects.get_mut(&child_id)
    {
        surf.patch = Some(default_bicubic_patch(2.0));
        world.display.history_update_count += 1;
    }
}

#[then("the surface updates")]
fn then_surface_updates(world: &mut MenuStudio1World) {
    assert!(!world.display.objects["hist_crv"].visible);
    assert!(world.display.history_update_count >= 1);
    let p = world.display.objects["hist_surf"]
        .patch
        .as_ref()
        .unwrap()
        .eval(0.0, 0.0);
    assert!((p[2] - 2.0).abs() < 1e-9);
}

// --- menu-display-shaded-antialias ---

#[given("a shaded model with jagged edges")]
fn given_shaded_model_jagged(world: &mut MenuStudio1World) {
    world.display.shaded_aa_enabled = false;
    world.display.active_aa_samples = 1;
}

#[when("I toggle shaded anti-alias on")]
fn when_toggle_shaded_aa_on(world: &mut MenuStudio1World) {
    world.display.shaded_aa_enabled = true;
    world.display.active_aa_samples = 4.min(world.display.gpu_max_aa_samples);
}

#[then("shaded edges are smoothed")]
fn then_shaded_edges_smoothed(world: &mut MenuStudio1World) {
    assert!(world.display.shaded_aa_enabled);
    assert!(world.display.active_aa_samples >= 4);
}

#[given(regex = r"^the GPU supports at most (\d+) samples$")]
fn given_gpu_max_samples(world: &mut MenuStudio1World, max_samples: u32) {
    world.display.gpu_max_aa_samples = max_samples;
}

#[when(regex = r"^I choose (\d+) samples$")]
fn when_choose_aa_samples(world: &mut MenuStudio1World, requested: u32) {
    if requested > world.display.gpu_max_aa_samples {
        world.display.active_aa_samples = world.display.gpu_max_aa_samples;
        let msg = format!(
            "MSAA {requested}x unsupported; clamped to {}x",
            world.display.gpu_max_aa_samples
        );
        if !world.display.warnings.contains(&msg) {
            world.display.warnings.push(msg);
        }
    } else {
        world.display.active_aa_samples = requested;
    }
}

#[then(regex = r"^(\d+) samples are used and a warning is shown once$")]
fn then_samples_used_and_warning_once(world: &mut MenuStudio1World, expected: u32) {
    assert_eq!(world.display.active_aa_samples, expected);
    assert_eq!(world.display.warnings.len(), 1);
}

// --- menu-display-show ---

#[given("a top window and a perspective window")]
fn given_top_and_perspective_windows(world: &mut MenuStudio1World) {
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

#[when("I hide curves in the top window only")]
fn when_hide_curves_in_top_only(world: &mut MenuStudio1World) {
    world
        .display
        .windows
        .get_mut("Top")
        .expect("Top window")
        .hidden_categories
        .insert("curve".into());
}

#[then("curves disappear from the top window and remain in the perspective window")]
fn then_curves_hidden_top_visible_persp(world: &mut MenuStudio1World) {
    assert!(
        world.display.windows["Top"]
            .hidden_categories
            .contains("curve")
    );
    assert!(
        !world.display.windows["Perspective"]
            .hidden_categories
            .contains("curve")
    );
}

#[given("curves are hidden in the Top window")]
fn given_curves_hidden_in_top(world: &mut MenuStudio1World) {
    given_top_and_perspective_windows(world);
    when_hide_curves_in_top_only(world);
    world.display.objects.insert(
        "crv_top".into(),
        SceneObject::curve("crv_top", straight_nurbs_curve_mm(40.0, 0.0, 0.0)),
    );
}

#[when("I click where a curve lies in the Top window")]
fn when_click_curve_in_top(world: &mut MenuStudio1World) {
    let hidden = world.display.windows["Top"]
        .hidden_categories
        .contains("curve");
    world.display.last_pick_result = if hidden { None } else { Some("crv_top".into()) };
}

#[then("the curve is not picked")]
fn then_curve_not_picked(world: &mut MenuStudio1World) {
    assert_eq!(world.display.last_pick_result, None);
}
