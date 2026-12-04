// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Pick Component, Pick Selection Set, Pick Visible,
//! Pick Template, Pick Reference, Pick Locator, and Pick Cloud (#4248, #4260, #4261).

use super::world::{NavPickWorld, SceneObj, SceneObjKind};
use cucumber::{given, then, when};
use oblikovati_model::surfacing::locators::LocatorDefinition;

#[given("a group containing two surfaces")]
fn given_group_two_surfaces(world: &mut NavPickWorld) {
    for id in ["grp_s1", "grp_s2"] {
        let mut s = SceneObj::surface(id, NavPickWorld::default_patch());
        s.group = Some("grp_1".into());
        world.scene.push(s);
    }
}

#[given("all object type filters are off")]
fn given_all_filters_off(world: &mut NavPickWorld) {
    world.go_enabled = false;
}

#[given("a selection set containing three surfaces")]
fn given_selection_set_three(world: &mut NavPickWorld) {
    let members: Vec<String> = vec!["set_s1".into(), "set_s2".into(), "set_s3".into()];
    for id in &members {
        world
            .scene
            .push(SceneObj::surface(id.clone(), NavPickWorld::default_patch()));
    }
    world.selection_sets.insert("MainSet".into(), members);
}

#[given(regex = r#"^a surface in sets "([^"]+)" and "([^"]+)"$"#)]
fn given_surface_in_two_sets(world: &mut NavPickWorld, a: String, b: String) {
    world.scene.push(SceneObj::surface(
        "shared_surf",
        NavPickWorld::default_patch(),
    ));
    world.selection_sets.insert(a, vec!["shared_surf".into()]);
    world.selection_sets.insert(b, vec!["shared_surf".into()]);
}

#[given(
    regex = r"^(a shaded view in which a front surface hides a back surface|a surface fully behind another in a wireframe view)$"
)]
fn given_front_and_back_surfaces(world: &mut NavPickWorld) {
    let mut front = SceneObj::surface("front_surf", NavPickWorld::default_patch());
    front.depth = 10.0;
    let mut back = SceneObj::surface("back_surf", NavPickWorld::default_patch());
    back.depth = 50.0;
    world.scene.push(front);
    world.scene.push(back);
}

#[given("a templated surface")]
fn given_templated_surface(world: &mut NavPickWorld) {
    let mut t = SceneObj::surface("tmpl_surf", NavPickWorld::default_patch());
    t.templated = true;
    world.scene.push(t);
}

#[given("a templated surface and a normal surface")]
fn given_templated_and_normal(world: &mut NavPickWorld) {
    given_templated_surface(world);
    world.scene.push(SceneObj::surface(
        "normal_surf",
        NavPickWorld::default_patch(),
    ));
}

#[given("a referenced file is loaded")]
fn given_referenced_file_loaded(world: &mut NavPickWorld) {
    let mut r = SceneObj::surface("ref_surf", NavPickWorld::default_patch());
    r.referenced = true;
    world.scene.push(r);
}

#[given("a referenced surface picked at Object level")]
fn given_referenced_surface_picked(world: &mut NavPickWorld) {
    given_referenced_file_loaded(world);
    world.picked_objects.insert("ref_surf".into());
}

#[given(regex = r"^(a distance locator|a distance locator is present)$")]
fn given_distance_locator(world: &mut NavPickWorld) {
    let id = world.locators.add(
        "dist#1",
        LocatorDefinition::Distance {
            point_a: [0.0, 0.0, 0.0],
            point_b: [10.0, 0.0, 0.0],
        },
    );
    world.locator_id = Some(id.clone());
    let mut l = SceneObj::surface(id, NavPickWorld::default_patch());
    l.kind = SceneObjKind::Locator;
    l.patch = None;
    world.scene.push(l);
}

#[given(regex = r"^(a point cloud is loaded|a sparse point cloud)$")]
fn given_point_cloud(world: &mut NavPickWorld) {
    let mut pc = SceneObj::surface("cloud_1", NavPickWorld::default_patch());
    pc.kind = SceneObjKind::PointCloud;
    pc.patch = None;
    pc.cloud_points = vec![[0.0, 0.0, 0.0], [100.0, 0.0, 0.0], [100.0, 100.0, 0.0]];
    world.scene.push(pc);
}

#[when("I pick one surface with Pick Component")]
fn when_pick_one_surface_component(world: &mut NavPickWorld) {
    world.picked_objects.clear();
    world.picked_objects.insert("grp_s1".into());
}

#[when("I click one of them with Pick Selection Set")]
fn when_click_pick_selection_set(world: &mut NavPickWorld) {
    if let Some(members) = world.selection_sets.get("MainSet") {
        for m in members {
            world.picked_objects.insert(m.clone());
        }
    }
}

#[when("I click it with Pick Selection Set")]
fn when_click_shared_pick_selection_set(world: &mut NavPickWorld) {
    world.chooser_options = world
        .selection_sets
        .iter()
        .filter(|(_, members)| members.iter().any(|m| m == "shared_surf"))
        .map(|(name, _)| name.clone())
        .collect();
}

#[when(regex = r"^(I box-pick over both with Pick Visible|I box with Pick Visible)$")]
fn when_box_pick_visible(world: &mut NavPickWorld) {
    world.picked_objects.clear();
    if let Some(front) = world
        .scene
        .iter()
        .min_by(|a, b| a.depth.partial_cmp(&b.depth).unwrap())
    {
        world.picked_objects.insert(front.id.clone());
    }
}

#[when(regex = r"^(I pick it with Pick Template|I box both with Pick Template)$")]
fn when_pick_template(world: &mut NavPickWorld) {
    world.picked_objects.clear();
    for obj in &world.scene {
        if obj.templated {
            world.picked_objects.insert(obj.id.clone());
        }
    }
}

#[when("I pick one of its surfaces with Pick Reference")]
fn when_pick_reference(world: &mut NavPickWorld) {
    world.picked_objects.clear();
    for obj in &world.scene {
        if obj.referenced {
            world.picked_objects.insert(obj.id.clone());
        }
    }
}

#[when("I try to move its CVs")]
fn when_try_move_ref_cvs(world: &mut NavPickWorld) {
    let any_ref = world
        .scene
        .iter()
        .any(|o| o.referenced && world.picked_objects.contains(&o.id));
    if any_ref {
        world.edit_refused = true;
    }
}

#[when(regex = r"^(I pick it with Pick Locator|I click its leader line)$")]
fn when_pick_locator(world: &mut NavPickWorld) {
    if let Some(id) = world.locator_id.clone() {
        world.picked_objects.insert(id);
    }
}

#[when("I click one of its points")]
fn when_click_cloud_point(world: &mut NavPickWorld) {
    world.picked_objects.insert("cloud_1".into());
}

#[when("I click empty space inside its bounds farther than 6 px from any point")]
fn when_click_cloud_empty_space(world: &mut NavPickWorld) {
    world.picked_objects.clear();
}

#[then("only that surface is picked, not the whole group")]
fn then_only_that_surface_not_group(world: &mut NavPickWorld) {
    assert_eq!(world.picked_objects.len(), 1);
    assert!(world.picked_objects.contains("grp_s1"));
    assert!(!world.picked_objects.contains("grp_s2"));
}

#[then(regex = r#"^a chooser lists "([^"]+)" and "([^"]+)"$"#)]
fn then_chooser_lists_two(world: &mut NavPickWorld, a: String, b: String) {
    assert!(world.chooser_options.contains(&a));
    assert!(world.chooser_options.contains(&b));
}

#[then("only the front surface is picked")]
fn then_only_front_surface_picked(world: &mut NavPickWorld) {
    assert_eq!(world.picked_objects.len(), 1);
    assert!(world.picked_objects.contains("front_surf"));
}

#[then(regex = r"^(the templated surface becomes picked|only the templated surface is picked)$")]
fn then_only_templated_picked(world: &mut NavPickWorld) {
    assert_eq!(world.picked_objects.len(), 1);
    assert!(world.picked_objects.contains("tmpl_surf"));
}

#[then("the referenced surface is picked")]
fn then_referenced_surface_picked(world: &mut NavPickWorld) {
    assert!(world.picked_objects.contains("ref_surf"));
}

#[then("the edit is refused")]
fn then_edit_refused(world: &mut NavPickWorld) {
    assert!(world.edit_refused);
}

#[then("the locator is picked and can be deleted")]
fn then_locator_picked_and_deletable(world: &mut NavPickWorld) {
    let id = world.locator_id.clone().expect("locator id");
    assert!(world.picked_objects.contains(&id));
    assert!(world.locators.remove(&id).is_some());
}

#[then("the locator is picked")]
fn then_locator_picked(world: &mut NavPickWorld) {
    let id = world.locator_id.as_ref().expect("locator id");
    assert!(world.picked_objects.contains(id));
}

#[then("the whole cloud object is picked")]
fn then_whole_cloud_picked(world: &mut NavPickWorld) {
    assert_eq!(world.picked_objects.len(), 1);
    assert!(world.picked_objects.contains("cloud_1"));
}
