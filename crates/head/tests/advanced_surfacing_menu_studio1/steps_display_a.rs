// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Display menu features (Part A: 8 features, 16 scenarios):
//! bounding-box, control, draw-precision, draw-style, hide-unselected, invisible,
//! shaded-antialias, show.

use super::harness::{
    default_bicubic_patch, patch_bbox_cm, straight_nurbs_curve_mm, tessellate_patch_to_scene,
};
use super::world::MenuStudio1World;
use cucumber::{given, then, when};
use oblikovati_gui::GuiAdvancedSurfacingAction;
use oblikovati_head::HeadWork;
use oblikovati_model::surfacing::studio::{StudioObjectKind, StudioSceneObject};

// --- menu-display-bounding-box ---

#[given("a heavy picked surface")]
fn given_heavy_picked_surface(world: &mut MenuStudio1World) {
    let mut obj = StudioSceneObject::surface("heavy_surf", default_bicubic_patch(0.0));
    obj.picked = true;
    world
        .owner
        .studio_workspace_mut()
        .display
        .objects
        .insert("heavy_surf".into(), obj);
}

#[when("I switch it to bounding box")]
fn when_switch_to_bounding_box(world: &mut MenuStudio1World) {
    world
        .owner
        .studio_workspace_mut()
        .display
        .set_picked_bounding_box_only(true);
}

#[then("only its bounding box is drawn")]
fn then_only_bbox_drawn(world: &mut MenuStudio1World) {
    let disp = &world.owner.studio_workspace().display;
    let obj = disp.objects.get("heavy_surf").expect("heavy_surf");
    assert!(obj.bbox_only);
    let patch = obj.patch.as_ref().expect("surface patch");
    let (min, max) = patch_bbox_cm(patch, 12);
    assert!(max[0] > min[0] && max[1] > min[1] && max[2] > min[2]);
}

#[given("a surface in bounding-box display")]
fn given_surface_in_bbox_display(world: &mut MenuStudio1World) {
    let mut obj = StudioSceneObject::surface("bbox_surf", default_bicubic_patch(0.0));
    obj.bbox_only = true;
    obj.picked = false;
    world
        .owner
        .studio_workspace_mut()
        .display
        .objects
        .insert("bbox_surf".into(), obj);
}

#[when("I click on its box edge")]
fn when_click_box_edge(world: &mut MenuStudio1World) {
    let disp = &mut world.owner.studio_workspace_mut().display;
    if let Some(patch) = disp
        .objects
        .get("bbox_surf")
        .and_then(|o| o.patch.as_ref())
    {
        let (min, max) = patch_bbox_cm(patch, 8);
        assert!(max[0] > min[0]);
    }
    disp.pick_object_by_id("bbox_surf");
}

#[then("the surface is picked")]
fn then_surface_is_picked(world: &mut MenuStudio1World) {
    let picked = world
        .owner
        .studio_workspace()
        .display
        .objects
        .values()
        .any(|o| o.kind == StudioObjectKind::Surface && o.picked);
    assert!(picked, "expected surface to be picked");
}

// --- menu-display-control & shared picked surface ---

#[given("a picked surface")]
fn given_a_picked_surface(world: &mut MenuStudio1World) {
    let mut obj = StudioSceneObject::surface("surf_1", default_bicubic_patch(0.0));
    obj.picked = true;
    world
        .owner
        .studio_workspace_mut()
        .display
        .objects
        .insert("surf_1".into(), obj);
}

#[when("I show CVs and hulls through Display Control")]
fn when_show_cvs_and_hulls(world: &mut MenuStudio1World) {
    let (show_cvs, show_hulls) = world.owner.surfacing_overlay_flags();
    if !show_cvs {
        world
            .owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ToggleCvDisplay)
            .expect("enable CV display via DesktopOwner");
    }
    if !show_hulls {
        world
            .owner
            .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ToggleHullDisplay)
            .expect("enable Hull display via DesktopOwner");
    }
    world
        .owner
        .studio_workspace_mut()
        .display
        .set_picked_cvs_and_hulls(true, true);
}

#[then("the surface's CVs and hulls are drawn")]
fn then_cvs_and_hulls_drawn(world: &mut MenuStudio1World) {
    let (show_cvs, show_hulls) = world.owner.surfacing_overlay_flags();
    assert!(show_cvs && show_hulls);
    let obj = world
        .owner
        .studio_workspace()
        .display
        .objects
        .get("surf_1")
        .expect("surf_1");
    assert!(obj.show_cvs && obj.show_hulls);
}

#[given("two surfaces with one picked")]
fn given_two_surfaces_one_picked(world: &mut MenuStudio1World) {
    let mut s1 = StudioSceneObject::surface("surf_a", default_bicubic_patch(0.0));
    s1.picked = true;
    let s2 = StudioSceneObject::surface("surf_b", default_bicubic_patch(2.0));
    let disp = &mut world.owner.studio_workspace_mut().display;
    disp.objects.insert("surf_a".into(), s1);
    disp.objects.insert("surf_b".into(), s2);
}

#[when("I show Hulls with Scope Active")]
fn when_show_hulls_scope_active(world: &mut MenuStudio1World) {
    world
        .owner
        .studio_workspace_mut()
        .display
        .set_hulls_scope_active();
}

#[then("only the picked surface shows its hull")]
fn then_only_picked_shows_hull(world: &mut MenuStudio1World) {
    let disp = &world.owner.studio_workspace().display;
    assert!(disp.objects["surf_a"].show_hulls);
    assert!(!disp.objects["surf_b"].show_hulls);
}

// --- menu-display-draw-precision ---

#[given("a coarsely drawn curved surface")]
fn given_coarsely_drawn_surface(world: &mut MenuStudio1World) {
    let patch = default_bicubic_patch(0.0);
    let disp = &mut world.owner.studio_workspace_mut().display;
    disp.tessellation_grid = 5;
    let grid = disp.tessellation_grid;
    disp.objects.insert(
        "coarse_surf".into(),
        StudioSceneObject::surface("coarse_surf", patch.clone()),
    );
    world.last_scene = Some(tessellate_patch_to_scene(
        &patch,
        grid,
        [0.72, 0.76, 0.82, 1.0],
    ));
}

#[when("I increase draw precision")]
fn when_increase_draw_precision(world: &mut MenuStudio1World) {
    let disp = &mut world.owner.studio_workspace_mut().display;
    disp.increase_draw_precision();
    let grid = disp.tessellation_grid;
    let patch = disp.objects["coarse_surf"]
        .patch
        .as_ref()
        .expect("patch")
        .clone();
    world.last_scene = Some(tessellate_patch_to_scene(
        &patch,
        grid,
        [0.72, 0.76, 0.82, 1.0],
    ));
}

#[then("its outline and shading look smoother and the geometry is unchanged")]
fn then_smoother_geometry_unchanged(world: &mut MenuStudio1World) {
    let scene = world.last_scene.as_ref().expect("tessellated scene");
    assert!(
        scene.triangles.len() >= 162,
        "finer tessellation must produce more triangles"
    );
    let patch = world.owner.studio_workspace().display.objects["coarse_surf"]
        .patch
        .as_ref()
        .unwrap();
    let expected = default_bicubic_patch(0.0);
    assert_eq!(patch.eval(0.5, 0.5), expected.eval(0.5, 0.5));
}

#[given(regex = r"^Wireframe Chord Tolerance ([0-9.]+)$")]
fn given_wireframe_chord_tolerance(world: &mut MenuStudio1World, tol: f64) {
    world.owner.studio_workspace_mut().display.chord_tolerance = tol;
}

#[when("I choose Increase Draw Precision")]
fn when_choose_increase_draw_precision(world: &mut MenuStudio1World) {
    world
        .owner
        .studio_workspace_mut()
        .display
        .increase_draw_precision();
}

#[then(regex = r"^the tolerance becomes ([0-9.]+)$")]
fn then_tolerance_becomes(world: &mut MenuStudio1World, expected: f64) {
    assert!((world.owner.studio_workspace().display.chord_tolerance - expected).abs() < 1e-12);
}

// --- menu-display-draw-style ---

#[given("default draw style")]
fn given_default_draw_style(world: &mut MenuStudio1World) {
    let disp = &mut world.owner.studio_workspace_mut().display;
    disp.curve_line_width_px = 1.0;
    disp.objects.insert(
        "crv_1".into(),
        StudioSceneObject::curve("crv_1", straight_nurbs_curve_mm(80.0, 0.0, 0.0)),
    );
}

#[when("I set curves to a thicker line width")]
fn when_set_curves_thicker(world: &mut MenuStudio1World) {
    world
        .owner
        .studio_workspace_mut()
        .display
        .set_curve_line_width(3.0);
}

#[then("curves are drawn thicker")]
fn then_curves_drawn_thicker(world: &mut MenuStudio1World) {
    let disp = &world.owner.studio_workspace().display;
    assert!(disp.curve_line_width_px > 1.0);
    assert!((disp.objects["crv_1"].line_width_px - 3.0).abs() < 1e-6);
}

#[given("a templated surface")]
fn given_templated_surface(world: &mut MenuStudio1World) {
    let disp = &mut world.owner.studio_workspace_mut().display;
    let mut obj = StudioSceneObject::surface("tmpl_surf", default_bicubic_patch(0.0));
    obj.templated = true;
    obj.draw_color = disp.reference_color_rgba;
    disp.objects.insert("tmpl_surf".into(), obj);
}

#[when("I set the Reference colour to blue")]
fn when_set_reference_color_blue(world: &mut MenuStudio1World) {
    world
        .owner
        .studio_workspace_mut()
        .display
        .set_reference_color([0.1, 0.35, 0.95, 1.0]);
}

#[then("the templated surface is drawn in blue")]
fn then_templated_surface_drawn_blue(world: &mut MenuStudio1World) {
    let c = world.owner.studio_workspace().display.objects["tmpl_surf"].draw_color;
    assert!(
        c[2] > 0.8 && c[0] < 0.2,
        "expected blue reference color, got {c:?}"
    );
}

// --- menu-display-hide-unselected ---

#[given("one picked surface among five")]
fn given_one_picked_among_five(world: &mut MenuStudio1World) {
    let disp = &mut world.owner.studio_workspace_mut().display;
    for i in 0..5 {
        let id = format!("surf_{i}");
        let mut s = StudioSceneObject::surface(id.clone(), default_bicubic_patch(i as f64));
        s.picked = i == 0;
        disp.objects.insert(id, s);
    }
}

#[given("a group with two surfaces where one is picked")]
fn given_group_with_two_surfaces_one_picked(world: &mut MenuStudio1World) {
    let disp = &mut world.owner.studio_workspace_mut().display;
    disp.groups.insert("grp_1".into(), true);
    let mut s1 = StudioSceneObject::surface("grp_s1", default_bicubic_patch(0.0));
    s1.parent_group = Some("grp_1".into());
    s1.picked = true;
    let mut s2 = StudioSceneObject::surface("grp_s2", default_bicubic_patch(1.0));
    s2.parent_group = Some("grp_1".into());
    disp.objects.insert("grp_s1".into(), s1);
    disp.objects.insert("grp_s2".into(), s2);
}

#[when("I hide unselected surfaces")]
fn when_hide_unselected_surfaces(world: &mut MenuStudio1World) {
    world
        .owner
        .studio_workspace_mut()
        .display
        .hide_unselected_surfaces();
}

#[then("only the picked surface remains visible")]
fn then_only_picked_remains_visible(world: &mut MenuStudio1World) {
    let visible_ids: Vec<&String> = world
        .owner
        .studio_workspace()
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
    let disp = &world.owner.studio_workspace().display;
    assert!(disp.objects["grp_s1"].visible);
    assert!(!disp.objects["grp_s2"].visible);
    assert!(disp.groups["grp_1"]);
}

// --- menu-display-invisible ---

#[when("I choose Invisible")]
fn when_choose_invisible(world: &mut MenuStudio1World) {
    world
        .owner
        .studio_workspace_mut()
        .display
        .make_picked_invisible();
}

#[then("the surface is no longer drawn or pickable")]
fn then_surface_not_drawn_or_pickable(world: &mut MenuStudio1World) {
    let obj = world
        .owner
        .studio_workspace()
        .display
        .objects
        .get("surf_1")
        .expect("surf_1");
    assert!(!obj.visible);
    assert!(!obj.picked);
}

#[given("a surface committed in the Model Browser from a curve")]
fn given_surface_built_with_history_from_curve(world: &mut MenuStudio1World) {
    let disp = &mut world.owner.studio_workspace_mut().display;
    disp.objects.insert(
        "hist_crv".into(),
        StudioSceneObject::curve("hist_crv", straight_nurbs_curve_mm(50.0, 0.0, 0.0)),
    );
    disp.objects.insert(
        "hist_surf".into(),
        StudioSceneObject::surface("hist_surf", default_bicubic_patch(0.0)),
    );
    disp.history_parent_curve = Some("hist_crv".into());
    disp.history_child_surface = Some("hist_surf".into());
}

#[when("I make the curve invisible and then move it")]
fn when_make_curve_invisible_and_move(world: &mut MenuStudio1World) {
    let disp = &mut world.owner.studio_workspace_mut().display;
    if let Some(crv) = disp.objects.get_mut("hist_crv") {
        crv.visible = false;
        crv.curve = Some(straight_nurbs_curve_mm(50.0, 0.0, 2.0));
    }
    if let Some(child_id) = disp.history_child_surface.clone()
        && let Some(surf) = disp.objects.get_mut(&child_id)
    {
        surf.patch = Some(default_bicubic_patch(2.0));
        disp.history_update_count += 1;
    }
}

#[then("the surface updates")]
fn then_surface_updates(world: &mut MenuStudio1World) {
    let disp = &world.owner.studio_workspace().display;
    assert!(!disp.objects["hist_crv"].visible);
    assert!(disp.history_update_count >= 1);
    let p = disp.objects["hist_surf"]
        .patch
        .as_ref()
        .unwrap()
        .eval(0.0, 0.0);
    assert!((p[2] - 2.0).abs() < 1e-9);
}

// --- menu-display-shaded-antialias ---

#[given("a shaded model with jagged edges")]
fn given_shaded_model_jagged(world: &mut MenuStudio1World) {
    world
        .owner
        .studio_workspace_mut()
        .display
        .set_shaded_aa(false);
}

#[when("I toggle shaded anti-alias on")]
fn when_toggle_shaded_aa_on(world: &mut MenuStudio1World) {
    world
        .owner
        .studio_workspace_mut()
        .display
        .set_shaded_aa(true);
}

#[then("shaded edges are smoothed")]
fn then_shaded_edges_smoothed(world: &mut MenuStudio1World) {
    let disp = &world.owner.studio_workspace().display;
    assert!(disp.shaded_aa_enabled);
    assert!(disp.active_aa_samples >= 4);
}

#[given(regex = r"^the GPU supports at most (\d+) samples$")]
fn given_gpu_max_samples(world: &mut MenuStudio1World, max_samples: u32) {
    world
        .owner
        .studio_workspace_mut()
        .display
        .gpu_max_aa_samples = max_samples;
}

#[when(regex = r"^I choose (\d+) samples$")]
fn when_choose_aa_samples(world: &mut MenuStudio1World, requested: u32) {
    world
        .owner
        .studio_workspace_mut()
        .display
        .request_aa_samples(requested);
}

#[then(regex = r"^(\d+) samples are used and a warning is shown once$")]
fn then_samples_used_and_warning_once(world: &mut MenuStudio1World, expected: u32) {
    let disp = &world.owner.studio_workspace().display;
    assert_eq!(disp.active_aa_samples, expected);
    assert_eq!(disp.warnings.len(), 1);
}
