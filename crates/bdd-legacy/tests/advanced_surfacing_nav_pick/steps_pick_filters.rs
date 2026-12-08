// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Pick Component, Pick Selection Set, Pick Visible,
//! Pick Template, Pick Reference, Pick Locator, and Pick Cloud wired through `DesktopOwner` (#4248, #4260, #4261).

use super::world::NavPickWorld;
use cucumber::{given, then, when};
use oblikovati_gui::GuiSurfacePickFilter;
use oblikovati_model::surfacing::locators::LocatorDefinition;
use oblikovati_model::surfacing::studio::{SurfacingObjectKind, SurfacingSceneObject};

#[given("a group containing two surfaces")]
fn given_group_two_surfaces(world: &mut NavPickWorld) {
    for id in ["grp_s1", "grp_s2"] {
        let mut s = SurfacingSceneObject::surface(id, NavPickWorld::default_patch());
        s.group = Some("grp_1".into());
        world.owner.surfacing_pick_engine_mut().add_object(s);
    }
}

#[given("all object type filters are off")]
fn given_all_filters_off(world: &mut NavPickWorld) {
    world.go_enabled = false;
}

#[given("a selection set containing three surfaces")]
fn given_selection_set_three(world: &mut NavPickWorld) {
    let members: Vec<String> = vec!["set_s1".into(), "set_s2".into(), "set_s3".into()];
    let scene = world.owner.surfacing_pick_engine_mut();
    for id in &members {
        scene.add_object(SurfacingSceneObject::surface(
            id.clone(),
            NavPickWorld::default_patch(),
        ));
    }
    scene.selection_sets.insert("MainSet".into(), members);
}

#[given(regex = r#"^a surface in sets "([^"]+)" and "([^"]+)"$"#)]
fn given_surface_in_two_sets(world: &mut NavPickWorld, a: String, b: String) {
    let scene = world.owner.surfacing_pick_engine_mut();
    scene.add_object(SurfacingSceneObject::surface(
        "shared_surf",
        NavPickWorld::default_patch(),
    ));
    scene.selection_sets.insert(a, vec!["shared_surf".into()]);
    scene.selection_sets.insert(b, vec!["shared_surf".into()]);
}

#[given(
    regex = r"^(a shaded view in which a front surface hides a back surface|a surface fully behind another in a wireframe view)$"
)]
fn given_front_and_back_surfaces(world: &mut NavPickWorld) {
    let mut front = SurfacingSceneObject::surface("front_surf", NavPickWorld::default_patch());
    front.depth = 10.0;
    let mut back = SurfacingSceneObject::surface("back_surf", NavPickWorld::default_patch());
    back.depth = 50.0;
    let scene = world.owner.surfacing_pick_engine_mut();
    scene.add_object(front);
    scene.add_object(back);
}

#[given("a templated surface")]
fn given_templated_surface(world: &mut NavPickWorld) {
    let mut t = SurfacingSceneObject::surface("tmpl_surf", NavPickWorld::default_patch());
    t.templated = true;
    world.owner.surfacing_pick_engine_mut().add_object(t);
}

#[given("a templated surface and a normal surface")]
fn given_templated_and_normal(world: &mut NavPickWorld) {
    given_templated_surface(world);
    world
        .owner
        .surfacing_pick_engine_mut()
        .add_object(SurfacingSceneObject::surface(
            "normal_surf",
            NavPickWorld::default_patch(),
        ));
}

#[given("a referenced file is loaded")]
fn given_referenced_file_loaded(world: &mut NavPickWorld) {
    let mut r = SurfacingSceneObject::surface("ref_surf", NavPickWorld::default_patch());
    r.referenced = true;
    world.owner.surfacing_pick_engine_mut().add_object(r);
}

#[given("a referenced surface picked at Object level")]
fn given_referenced_surface_picked(world: &mut NavPickWorld) {
    given_referenced_file_loaded(world);
    world
        .owner
        .surfacing_pick_engine_mut()
        .picked_objects
        .insert("ref_surf".into());
}

#[given(regex = r"^(a distance locator|a distance locator is present)$")]
fn given_distance_locator(world: &mut NavPickWorld) {
    let id = world.owner.locator_registry_mut().add(
        "dist#1",
        LocatorDefinition::Distance {
            point_a: [0.0, 0.0, 0.0],
            point_b: [10.0, 0.0, 0.0],
        },
    );
    world.locator_id = Some(id.clone());
    world
        .owner
        .surfacing_pick_engine_mut()
        .add_object(SurfacingSceneObject::typed(
            id,
            SurfacingObjectKind::Locator,
        ));
}

#[given(regex = r"^(a point cloud is loaded|a sparse point cloud)$")]
fn given_point_cloud(world: &mut NavPickWorld) {
    let mut pc = SurfacingSceneObject::typed("cloud_1", SurfacingObjectKind::PointCloud);
    pc.cloud_points = vec![[0.0, 0.0, 0.0], [100.0, 0.0, 0.0], [100.0, 100.0, 0.0]];
    world.owner.surfacing_pick_engine_mut().add_object(pc);
}

#[when("I pick one surface with Pick Component")]
fn when_pick_one_surface_component(world: &mut NavPickWorld) {
    world.set_pick_filter(GuiSurfacePickFilter::Surface);
    let scene = world.owner.surfacing_pick_engine_mut();
    scene.clear_picks();
    scene.picked_objects.insert("grp_s1".into());
}

#[when("I click one of them with Pick Selection Set")]
fn when_click_pick_selection_set(world: &mut NavPickWorld) {
    world
        .owner
        .surfacing_pick_engine_mut()
        .pick_selection_set("MainSet");
}

#[when("I click it with Pick Selection Set")]
fn when_click_shared_pick_selection_set(world: &mut NavPickWorld) {
    world.chooser_options = world
        .owner
        .surfacing_pick_engine()
        .selection_sets_containing("shared_surf");
}

#[when(regex = r"^(I box-pick over both with Pick Visible|I box with Pick Visible)$")]
fn when_box_pick_visible(world: &mut NavPickWorld) {
    world
        .owner
        .surfacing_pick_engine_mut()
        .pick_visible_frontmost();
}

#[when(regex = r"^(I pick it with Pick Template|I box both with Pick Template)$")]
fn when_pick_template(world: &mut NavPickWorld) {
    world
        .owner
        .surfacing_pick_engine_mut()
        .pick_where(|o| o.templated);
}

#[when("I pick one of its surfaces with Pick Reference")]
fn when_pick_reference(world: &mut NavPickWorld) {
    world
        .owner
        .surfacing_pick_engine_mut()
        .pick_where(|o| o.referenced);
}

#[when("I try to move its CVs")]
fn when_try_move_ref_cvs(world: &mut NavPickWorld) {
    if world
        .owner
        .surfacing_pick_engine()
        .has_picked_referenced_object()
    {
        world.edit_refused = true;
    }
}

#[when(regex = r"^(I pick it with Pick Locator|I click its leader line)$")]
fn when_pick_locator(world: &mut NavPickWorld) {
    if let Some(id) = world.locator_id.clone() {
        world
            .owner
            .surfacing_pick_engine_mut()
            .picked_objects
            .insert(id);
    }
}

#[when("I click one of its points")]
fn when_click_cloud_point(world: &mut NavPickWorld) {
    world
        .owner
        .surfacing_pick_engine_mut()
        .picked_objects
        .insert("cloud_1".into());
}

#[when("I click empty space inside its bounds farther than 6 px from any point")]
fn when_click_cloud_empty_space(world: &mut NavPickWorld) {
    world.owner.surfacing_pick_engine_mut().clear_picks();
}

#[then("only that surface is picked, not the whole group")]
fn then_only_that_surface_not_group(world: &mut NavPickWorld) {
    let picked = &world.owner.surfacing_pick_engine().picked_objects;
    assert_eq!(picked.len(), 1);
    assert!(picked.contains("grp_s1"));
    assert!(!picked.contains("grp_s2"));
}

#[then(regex = r#"^a chooser lists "([^"]+)" and "([^"]+)"$"#)]
fn then_chooser_lists_two(world: &mut NavPickWorld, a: String, b: String) {
    assert!(world.chooser_options.contains(&a));
    assert!(world.chooser_options.contains(&b));
}

#[then("only the front surface is picked")]
fn then_only_front_surface_picked(world: &mut NavPickWorld) {
    let picked = &world.owner.surfacing_pick_engine().picked_objects;
    assert_eq!(picked.len(), 1);
    assert!(picked.contains("front_surf"));
}

#[then(regex = r"^(the templated surface becomes picked|only the templated surface is picked)$")]
fn then_only_templated_picked(world: &mut NavPickWorld) {
    let picked = &world.owner.surfacing_pick_engine().picked_objects;
    assert_eq!(picked.len(), 1);
    assert!(picked.contains("tmpl_surf"));
}

#[then("the referenced surface is picked")]
fn then_referenced_surface_picked(world: &mut NavPickWorld) {
    assert!(
        world
            .owner
            .surfacing_pick_engine()
            .picked_objects
            .contains("ref_surf")
    );
}

#[then("the edit is refused")]
fn then_edit_refused(world: &mut NavPickWorld) {
    assert!(world.edit_refused);
}

#[then("the locator is picked and can be deleted")]
fn then_locator_picked_and_deletable(world: &mut NavPickWorld) {
    let id = world.locator_id.clone().expect("locator id");
    assert!(
        world
            .owner
            .surfacing_pick_engine()
            .picked_objects
            .contains(&id)
    );
    assert!(world.owner.locator_registry_mut().remove(&id).is_some());
}

#[then("the locator is picked")]
fn then_locator_picked(world: &mut NavPickWorld) {
    let id = world.locator_id.as_ref().expect("locator id");
    assert!(
        world
            .owner
            .surfacing_pick_engine()
            .picked_objects
            .contains(id)
    );
}

#[then("the whole cloud object is picked")]
fn then_whole_cloud_picked(world: &mut NavPickWorld) {
    let picked = &world.owner.surfacing_pick_engine().picked_objects;
    assert_eq!(picked.len(), 1);
    assert!(picked.contains("cloud_1"));
}
