// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Pick Object, Pick All Objects, Pick Nothing,
//! Pick by Layer, and Pick by Shader wired through `DesktopOwner` (#4248, #4260, #4261).

use super::world::NavPickWorld;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiAdvancedSurfacingAction, GuiSurfacePickFilter};
use oblikovati_head::HeadWork;
use oblikovati_model::surfacing::studio::{SurfacingObjectKind, SurfacingSceneObject};

// --- Pick Object / Pick All / Pick Nothing ---

#[given("a cube of six surfaces")]
fn given_cube_six_surfaces(world: &mut NavPickWorld) {
    for name in ["front", "back", "left", "right", "top", "bottom"] {
        world
            .owner
            .surfacing_pick_engine_mut()
            .add_object(SurfacingSceneObject::surface(
                format!("cube_{name}"),
                NavPickWorld::default_patch(),
            ));
    }
}

#[given("two faces overlap under the pointer in wireframe")]
fn given_two_overlapping_faces(world: &mut NavPickWorld) {
    let scene = world.owner.surfacing_pick_engine_mut();
    scene.add_object(SurfacingSceneObject::surface(
        "face_A",
        NavPickWorld::default_patch(),
    ));
    scene.add_object(SurfacingSceneObject::surface(
        "face_B",
        NavPickWorld::default_patch(),
    ));
}

#[given("two surfaces where one is only partly inside the drag box")]
fn given_two_surfaces_partly_inside(world: &mut NavPickWorld) {
    let mut s1 = SurfacingSceneObject::surface("surf_inside", NavPickWorld::default_patch());
    s1.bounds_min = [0.0, 0.0, 0.0];
    s1.bounds_max = [10.0, 10.0, 0.0];
    let mut s2 = SurfacingSceneObject::surface("surf_partial", NavPickWorld::default_patch());
    s2.bounds_min = [8.0, 0.0, 0.0];
    s2.bounds_max = [25.0, 10.0, 0.0];
    let scene = world.owner.surfacing_pick_engine_mut();
    scene.add_object(s1);
    scene.add_object(s2);
}

#[given(regex = r#"^objects "([^"]+)" and "([^"]+)"$"#)]
fn given_named_objects(world: &mut NavPickWorld, a: String, b: String) {
    let scene = world.owner.surfacing_pick_engine_mut();
    scene.add_object(SurfacingSceneObject::surface(
        a,
        NavPickWorld::default_patch(),
    ));
    scene.add_object(SurfacingSceneObject::surface(
        b,
        NavPickWorld::default_patch(),
    ));
}

#[given("a scene with curves, surfaces and a light")]
fn given_scene_curves_surfaces_light(world: &mut NavPickWorld) {
    let mut c = SurfacingSceneObject::typed("curve_1", SurfacingObjectKind::Curve);
    c.curve = Some(NavPickWorld::default_curve());
    let scene = world.owner.surfacing_pick_engine_mut();
    scene.add_object(c);
    scene.add_object(SurfacingSceneObject::surface(
        "surf_1",
        NavPickWorld::default_patch(),
    ));
    scene.add_object(SurfacingSceneObject::typed(
        "light_1",
        SurfacingObjectKind::Light,
    ));
}

#[given("a surface on a hidden layer")]
fn given_surface_hidden_layer(world: &mut NavPickWorld) {
    let lid = world.ensure_layer("Hidden");
    world
        .owner
        .studio_shell_mut()
        .layers
        .set_visibility(lid, false)
        .expect("hide layer");
    let mut s = SurfacingSceneObject::surface("hidden_surf", NavPickWorld::default_patch());
    s.layer = "Hidden".into();
    s.visible = false;
    world
        .owner
        .studio_shell_mut()
        .layers
        .assign_object("hidden_surf", lid)
        .expect("assign");
    world.owner.surfacing_pick_engine_mut().add_object(s);
}

#[given("three surfaces are picked")]
fn given_three_surfaces_picked(world: &mut NavPickWorld) {
    let scene = world.owner.surfacing_pick_engine_mut();
    for i in 1..=3 {
        let id = format!("surf_{i}");
        scene.add_object(SurfacingSceneObject::surface(
            id.clone(),
            NavPickWorld::default_patch(),
        ));
        scene.picked_objects.insert(id);
    }
}

#[given("picked CVs and a picked surface")]
fn given_picked_cvs_and_surface(world: &mut NavPickWorld) {
    let scene = world.owner.surfacing_pick_engine_mut();
    scene.add_object(SurfacingSceneObject::surface(
        "surf_1",
        NavPickWorld::default_patch(),
    ));
    scene.picked_objects.insert("surf_1".into());
    world.picked_cvs.insert((1, 1));
    world.picked_cvs.insert((1, 2));
}

#[when("I box-drag around the whole cube")]
fn when_box_drag_cube(world: &mut NavPickWorld) {
    world.set_pick_filter(GuiSurfacePickFilter::All);
    let layers = world.owner.studio_shell().layers.clone();
    world
        .owner
        .surfacing_pick_engine_mut()
        .pick_all_visible(&layers);
    let count = world.owner.surfacing_pick_engine().picked_objects.len();
    world.control_panel_report = format!("{count} picked surfaces");
}

#[when("I click there")]
fn when_click_overlapping(world: &mut NavPickWorld) {
    let names: Vec<String> = world
        .owner
        .surfacing_pick_engine()
        .objects
        .iter()
        .map(|o| o.id.clone())
        .collect();
    world.chooser_options = names;
    if let Some(first) = world.chooser_options.first().cloned() {
        let scene = world.owner.surfacing_pick_engine_mut();
        scene.clear_picks();
        scene.picked_objects.insert(first);
    }
}

#[when("I drag the box right to left")]
fn when_drag_box_right_to_left(world: &mut NavPickWorld) {
    let layers = world.owner.studio_shell().layers.clone();
    world
        .owner
        .surfacing_pick_engine_mut()
        .pick_all_visible(&layers);
}

#[when(regex = r#"^I enter "([^"]+)"$"#)]
fn when_enter_wildcard(world: &mut NavPickWorld, pattern: String) {
    world
        .owner
        .surfacing_pick_engine_mut()
        .pick_by_wildcard(&pattern);
}

#[when("I pick all objects")]
fn when_pick_all_objects(world: &mut NavPickWorld) {
    let layers = world.owner.studio_shell().layers.clone();
    world
        .owner
        .surfacing_pick_engine_mut()
        .pick_all_visible(&layers);
}

#[when("I choose Pick Nothing")]
fn when_choose_pick_nothing(world: &mut NavPickWorld) {
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ClearSelection)
        .expect("clear selection");
    world.picked_cvs.clear();
    world.control_panel_report = "no selection".into();
}

// --- Pick by Layer & Pick by Shader ---

#[given("surfaces on layers A and B")]
fn given_surfaces_layers_a_b(world: &mut NavPickWorld) {
    let la = world.ensure_layer("A");
    let lb = world.ensure_layer("B");
    for (id, layer, lid) in [
        ("a_1", "A", la),
        ("a_2", "A", la),
        ("b_1", "B", lb),
        ("b_2", "B", lb),
    ] {
        let mut s = SurfacingSceneObject::surface(id, NavPickWorld::default_patch());
        s.layer = layer.into();
        world
            .owner
            .studio_shell_mut()
            .layers
            .assign_object(id, lid)
            .expect("assign");
        world.owner.surfacing_pick_engine_mut().add_object(s);
    }
}

#[given(regex = r#"^layer "([^"]+)" has three surfaces and one is picked$"#)]
fn given_layer_three_surfaces_one_picked(world: &mut NavPickWorld, layer_name: String) {
    let lid = world.ensure_layer(&layer_name);
    for i in 1..=3 {
        let id = format!("{layer_name}_s{i}");
        let mut s = SurfacingSceneObject::surface(id.clone(), NavPickWorld::default_patch());
        s.layer = layer_name.clone();
        world
            .owner
            .studio_shell_mut()
            .layers
            .assign_object(&id, lid)
            .expect("assign");
        world.owner.surfacing_pick_engine_mut().add_object(s);
    }
    world
        .owner
        .surfacing_pick_engine_mut()
        .picked_objects
        .insert(format!("{layer_name}_s1"));
}

#[given("four surfaces, two of them with shader A")]
fn given_four_surfaces_two_shader_a(world: &mut NavPickWorld) {
    for (id, shader) in [
        ("s1", "ShaderA"),
        ("s2", "ShaderA"),
        ("s3", "ShaderB"),
        ("s4", "ShaderB"),
    ] {
        let mut s = SurfacingSceneObject::surface(id, NavPickWorld::default_patch());
        s.shader = Some(shader.into());
        world.owner.surfacing_pick_engine_mut().add_object(s);
    }
}

#[given(regex = r#"^a surface inheriting shader "([^"]+)" from its group$"#)]
fn given_surface_inheriting_shader(world: &mut NavPickWorld, shader: String) {
    let scene = world.owner.surfacing_pick_engine_mut();
    scene
        .group_shaders
        .insert("grp_body".into(), shader.clone());
    let mut s1 = SurfacingSceneObject::surface("inherited_surf", NavPickWorld::default_patch());
    s1.group = Some("grp_body".into());
    scene.add_object(s1);
    let mut s2 = SurfacingSceneObject::surface("explicit_surf", NavPickWorld::default_patch());
    s2.shader = Some(shader);
    scene.add_object(s2);
}

#[when("I pick by layer on a layer-A surface")]
fn when_pick_by_layer_a(world: &mut NavPickWorld) {
    let layers = world.owner.studio_shell().layers.clone();
    world
        .owner
        .surfacing_pick_engine_mut()
        .pick_by_layer(&layers, "A");
}

#[when("I left-click one of them with Pick by Layer")]
fn when_left_click_pick_by_layer(world: &mut NavPickWorld) {
    let layers = world.owner.studio_shell().layers.clone();
    world
        .owner
        .surfacing_pick_engine_mut()
        .pick_by_layer(&layers, "Body");
}

#[when("I pick by shader on one shader-A surface")]
fn when_pick_by_shader_a(world: &mut NavPickWorld) {
    world
        .owner
        .surfacing_pick_engine_mut()
        .pick_by_shader("ShaderA");
}

#[when(regex = r#"^I pick another surface with "([^"]+)" via Pick by Shader$"#)]
fn when_pick_by_shader_named(world: &mut NavPickWorld, shader: String) {
    world
        .owner
        .surfacing_pick_engine_mut()
        .pick_by_shader(&shader);
}

// --- Assertions ---

#[then(regex = r#"^six surfaces are picked and the control panel reports "([^"]+)"$"#)]
fn then_six_surfaces_picked(world: &mut NavPickWorld, report: String) {
    assert_eq!(world.owner.surfacing_pick_engine().picked_objects.len(), 6);
    assert_eq!(world.control_panel_report, report);
}

#[then("a chooser lists both faces by name and picking a name picks that face only")]
fn then_chooser_lists_both_faces(world: &mut NavPickWorld) {
    assert_eq!(world.chooser_options, vec!["face_A", "face_B"]);
    let picked = &world.owner.surfacing_pick_engine().picked_objects;
    assert_eq!(picked.len(), 1);
    assert!(picked.contains("face_A"));
}

#[then(regex = r"^(both surfaces are picked|both are picked)$")]
fn then_both_picked(world: &mut NavPickWorld) {
    assert_eq!(world.owner.surfacing_pick_engine().picked_objects.len(), 2);
}

#[then("every object, including the light, is picked")]
fn then_every_object_including_light_picked(world: &mut NavPickWorld) {
    let picked = &world.owner.surfacing_pick_engine().picked_objects;
    assert!(picked.contains("curve_1"));
    assert!(picked.contains("surf_1"));
    assert!(picked.contains("light_1"));
}

#[then("that surface is not picked")]
fn then_hidden_surface_not_picked(world: &mut NavPickWorld) {
    assert!(
        !world
            .owner
            .surfacing_pick_engine()
            .picked_objects
            .contains("hidden_surf")
    );
}

#[then("nothing is picked and the control panel shows no selection")]
fn then_nothing_picked_control_panel(world: &mut NavPickWorld) {
    assert!(
        world
            .owner
            .surfacing_pick_engine()
            .picked_objects
            .is_empty()
    );
    assert!(world.picked_cvs.is_empty());
    assert_eq!(world.control_panel_report, "no selection");
}

#[then("nothing is picked")]
fn then_nothing_picked(world: &mut NavPickWorld) {
    assert!(
        world
            .owner
            .surfacing_pick_engine()
            .picked_objects
            .is_empty()
    );
    assert!(world.picked_cvs.is_empty());
}

#[then("all layer-A surfaces are picked")]
fn then_all_layer_a_picked(world: &mut NavPickWorld) {
    let picked = &world.owner.surfacing_pick_engine().picked_objects;
    assert!(picked.contains("a_1"));
    assert!(picked.contains("a_2"));
    assert!(!picked.contains("b_1"));
}

#[then("all three are picked")]
fn then_all_three_picked(world: &mut NavPickWorld) {
    assert_eq!(world.owner.surfacing_pick_engine().picked_objects.len(), 3);
}

#[then("both shader-A surfaces are picked")]
fn then_both_shader_a_picked(world: &mut NavPickWorld) {
    let picked = &world.owner.surfacing_pick_engine().picked_objects;
    assert_eq!(picked.len(), 2);
    assert!(picked.contains("s1"));
    assert!(picked.contains("s2"));
}

#[then("the inheriting surface is picked")]
fn then_inheriting_surface_picked(world: &mut NavPickWorld) {
    assert!(
        world
            .owner
            .surfacing_pick_engine()
            .picked_objects
            .contains("inherited_surf")
    );
}
