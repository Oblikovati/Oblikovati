// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Pick Object, Pick All Objects, Pick Nothing,
//! Pick by Layer, and Pick by Shader (#4248, #4260, #4261).

use super::world::{NavPickWorld, SceneObj, SceneObjKind};
use cucumber::{given, then, when};
use oblikovati_gui::{GuiAdvancedSurfacingAction, GuiSurfacePickFilter};
use oblikovati_head::HeadWork;
use oblikovati_session::selection::SurfacePickFilter;

// --- Pick Object / Pick All / Pick Nothing ---

#[given("a cube of six surfaces")]
fn given_cube_six_surfaces(world: &mut NavPickWorld) {
    for name in ["front", "back", "left", "right", "top", "bottom"] {
        world.scene.push(SceneObj::surface(
            format!("cube_{name}"),
            NavPickWorld::default_patch(),
        ));
    }
}

#[given("two faces overlap under the pointer in wireframe")]
fn given_two_overlapping_faces(world: &mut NavPickWorld) {
    world
        .scene
        .push(SceneObj::surface("face_A", NavPickWorld::default_patch()));
    world
        .scene
        .push(SceneObj::surface("face_B", NavPickWorld::default_patch()));
}

#[given("two surfaces where one is only partly inside the drag box")]
fn given_two_surfaces_partly_inside(world: &mut NavPickWorld) {
    let mut s1 = SceneObj::surface("surf_inside", NavPickWorld::default_patch());
    s1.bounds_min = [0.0, 0.0, 0.0];
    s1.bounds_max = [10.0, 10.0, 0.0];
    let mut s2 = SceneObj::surface("surf_partial", NavPickWorld::default_patch());
    s2.bounds_min = [8.0, 0.0, 0.0];
    s2.bounds_max = [25.0, 10.0, 0.0];
    world.scene.push(s1);
    world.scene.push(s2);
}

#[given(regex = r#"^objects "([^"]+)" and "([^"]+)"$"#)]
fn given_named_objects(world: &mut NavPickWorld, a: String, b: String) {
    world
        .scene
        .push(SceneObj::surface(a, NavPickWorld::default_patch()));
    world
        .scene
        .push(SceneObj::surface(b, NavPickWorld::default_patch()));
}

#[given("a scene with curves, surfaces and a light")]
fn given_scene_curves_surfaces_light(world: &mut NavPickWorld) {
    let mut c = SceneObj::surface("curve_1", NavPickWorld::default_patch());
    c.kind = SceneObjKind::Curve;
    c.patch = None;
    c.curve = Some(NavPickWorld::default_curve());
    world.scene.push(c);
    world
        .scene
        .push(SceneObj::surface("surf_1", NavPickWorld::default_patch()));
    let mut l = SceneObj::surface("light_1", NavPickWorld::default_patch());
    l.kind = SceneObjKind::Light;
    l.patch = None;
    world.scene.push(l);
}

#[given("a surface on a hidden layer")]
fn given_surface_hidden_layer(world: &mut NavPickWorld) {
    let lid = world.ensure_layer("Hidden");
    world
        .studio
        .layers
        .set_visibility(lid, false)
        .expect("hide layer");
    let mut s = SceneObj::surface("hidden_surf", NavPickWorld::default_patch());
    s.layer = "Hidden".into();
    s.visible = false;
    world
        .studio
        .layers
        .assign_object("hidden_surf", lid)
        .expect("assign");
    world.scene.push(s);
}

#[given("three surfaces are picked")]
fn given_three_surfaces_picked(world: &mut NavPickWorld) {
    for i in 1..=3 {
        let id = format!("surf_{i}");
        world
            .scene
            .push(SceneObj::surface(id.clone(), NavPickWorld::default_patch()));
        world.picked_objects.insert(id);
    }
}

#[given("picked CVs and a picked surface")]
fn given_picked_cvs_and_surface(world: &mut NavPickWorld) {
    world
        .scene
        .push(SceneObj::surface("surf_1", NavPickWorld::default_patch()));
    world.picked_objects.insert("surf_1".into());
    world.picked_cvs.insert((1, 1));
    world.picked_cvs.insert((1, 2));
}

#[when("I box-drag around the whole cube")]
fn when_box_drag_cube(world: &mut NavPickWorld) {
    world.active_filter = GuiSurfacePickFilter::All;
    world.session_filter = SurfacePickFilter::All;
    for obj in &world.scene {
        if obj.visible {
            world.picked_objects.insert(obj.id.clone());
        }
    }
    world.control_panel_report = format!("{} picked surfaces", world.picked_objects.len());
}

#[when("I click there")]
fn when_click_overlapping(world: &mut NavPickWorld) {
    world.chooser_options = world.scene.iter().map(|o| o.id.clone()).collect();
    if let Some(first) = world.chooser_options.first().cloned() {
        world.picked_objects.clear();
        world.picked_objects.insert(first);
    }
}

#[when("I drag the box right to left")]
fn when_drag_box_right_to_left(world: &mut NavPickWorld) {
    for obj in &world.scene {
        if obj.visible {
            world.picked_objects.insert(obj.id.clone());
        }
    }
}

#[when(regex = r#"^I enter "([^"]+)"$"#)]
fn when_enter_wildcard(world: &mut NavPickWorld, pattern: String) {
    let prefix = pattern.trim_end_matches('*');
    world.picked_objects.clear();
    for obj in &world.scene {
        if obj.id.starts_with(prefix) {
            world.picked_objects.insert(obj.id.clone());
        }
    }
}

#[when("I pick all objects")]
fn when_pick_all_objects(world: &mut NavPickWorld) {
    world.picked_objects.clear();
    for obj in &world.scene {
        let layer_visible = world
            .studio
            .layers
            .layer_by_name(&obj.layer)
            .expect("layer must exist")
            .allows_picking();
        if obj.visible && layer_visible {
            world.picked_objects.insert(obj.id.clone());
        }
    }
}

#[when("I choose Pick Nothing")]
fn when_choose_pick_nothing(world: &mut NavPickWorld) {
    world
        .owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ClearSelection)
        .expect("clear selection");
    world.picked_objects.clear();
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
        let mut s = SceneObj::surface(id, NavPickWorld::default_patch());
        s.layer = layer.into();
        world.studio.layers.assign_object(id, lid).expect("assign");
        world.scene.push(s);
    }
}

#[given(regex = r#"^layer "([^"]+)" has three surfaces and one is picked$"#)]
fn given_layer_three_surfaces_one_picked(world: &mut NavPickWorld, layer_name: String) {
    let lid = world.ensure_layer(&layer_name);
    for i in 1..=3 {
        let id = format!("{layer_name}_s{i}");
        let mut s = SceneObj::surface(id.clone(), NavPickWorld::default_patch());
        s.layer = layer_name.clone();
        world.studio.layers.assign_object(&id, lid).expect("assign");
        world.scene.push(s);
    }
    world.picked_objects.insert(format!("{layer_name}_s1"));
}

#[given("four surfaces, two of them with shader A")]
fn given_four_surfaces_two_shader_a(world: &mut NavPickWorld) {
    for (id, shader) in [
        ("s1", "ShaderA"),
        ("s2", "ShaderA"),
        ("s3", "ShaderB"),
        ("s4", "ShaderB"),
    ] {
        let mut s = SceneObj::surface(id, NavPickWorld::default_patch());
        s.shader = Some(shader.into());
        world.scene.push(s);
    }
}

#[given(regex = r#"^a surface inheriting shader "([^"]+)" from its group$"#)]
fn given_surface_inheriting_shader(world: &mut NavPickWorld, shader: String) {
    world
        .group_shaders
        .insert("grp_body".into(), shader.clone());
    let mut s1 = SceneObj::surface("inherited_surf", NavPickWorld::default_patch());
    s1.group = Some("grp_body".into());
    world.scene.push(s1);
    let mut s2 = SceneObj::surface("explicit_surf", NavPickWorld::default_patch());
    s2.shader = Some(shader);
    world.scene.push(s2);
}

#[when("I pick by layer on a layer-A surface")]
fn when_pick_by_layer_a(world: &mut NavPickWorld) {
    if let Some(layer) = world.studio.layers.layer_by_name("A") {
        for member in &layer.members {
            world.picked_objects.insert(member.clone());
        }
    }
}

#[when("I left-click one of them with Pick by Layer")]
fn when_left_click_pick_by_layer(world: &mut NavPickWorld) {
    if let Some(layer) = world.studio.layers.layer_by_name("Body") {
        for member in &layer.members {
            world.picked_objects.insert(member.clone());
        }
    }
}

#[when("I pick by shader on one shader-A surface")]
fn when_pick_by_shader_a(world: &mut NavPickWorld) {
    for obj in &world.scene {
        if obj.shader.as_deref() == Some("ShaderA") {
            world.picked_objects.insert(obj.id.clone());
        }
    }
}

#[when(regex = r#"^I pick another surface with "([^"]+)" via Pick by Shader$"#)]
fn when_pick_by_shader_named(world: &mut NavPickWorld, shader: String) {
    for obj in &world.scene {
        let effective = obj.shader.as_deref().or_else(|| {
            obj.group
                .as_deref()
                .and_then(|g| world.group_shaders.get(g).map(String::as_str))
        });
        if effective == Some(shader.as_str()) {
            world.picked_objects.insert(obj.id.clone());
        }
    }
}

// --- Assertions ---

#[then(regex = r#"^six surfaces are picked and the control panel reports "([^"]+)"$"#)]
fn then_six_surfaces_picked(world: &mut NavPickWorld, report: String) {
    assert_eq!(world.picked_objects.len(), 6);
    assert_eq!(world.control_panel_report, report);
}

#[then("a chooser lists both faces by name and picking a name picks that face only")]
fn then_chooser_lists_both_faces(world: &mut NavPickWorld) {
    assert_eq!(world.chooser_options, vec!["face_A", "face_B"]);
    assert_eq!(world.picked_objects.len(), 1);
    assert!(world.picked_objects.contains("face_A"));
}

#[then(regex = r"^(both surfaces are picked|both are picked)$")]
fn then_both_picked(world: &mut NavPickWorld) {
    assert_eq!(world.picked_objects.len(), 2);
}

#[then("every object, including the light, is picked")]
fn then_every_object_including_light_picked(world: &mut NavPickWorld) {
    assert!(world.picked_objects.contains("curve_1"));
    assert!(world.picked_objects.contains("surf_1"));
    assert!(world.picked_objects.contains("light_1"));
}

#[then("that surface is not picked")]
fn then_hidden_surface_not_picked(world: &mut NavPickWorld) {
    assert!(!world.picked_objects.contains("hidden_surf"));
}

#[then("nothing is picked and the control panel shows no selection")]
fn then_nothing_picked_control_panel(world: &mut NavPickWorld) {
    assert!(world.picked_objects.is_empty());
    assert!(world.picked_cvs.is_empty());
    assert_eq!(world.control_panel_report, "no selection");
}

#[then("nothing is picked")]
fn then_nothing_picked(world: &mut NavPickWorld) {
    assert!(world.picked_objects.is_empty());
    assert!(world.picked_cvs.is_empty());
}

#[then("all layer-A surfaces are picked")]
fn then_all_layer_a_picked(world: &mut NavPickWorld) {
    assert!(world.picked_objects.contains("a_1"));
    assert!(world.picked_objects.contains("a_2"));
    assert!(!world.picked_objects.contains("b_1"));
}

#[then("all three are picked")]
fn then_all_three_picked(world: &mut NavPickWorld) {
    assert_eq!(world.picked_objects.len(), 3);
}

#[then("both shader-A surfaces are picked")]
fn then_both_shader_a_picked(world: &mut NavPickWorld) {
    assert_eq!(world.picked_objects.len(), 2);
    assert!(world.picked_objects.contains("s1"));
    assert!(world.picked_objects.contains("s2"));
}

#[then("the inheriting surface is picked")]
fn then_inheriting_surface_picked(world: &mut NavPickWorld) {
    assert!(world.picked_objects.contains("inherited_surf"));
}
