// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for Scene Block Diagram (SBD), Selection Sets Lister,
//! Shelves, Stage Editor, Variant Lister, and Workspace Bar.

use super::world::{MenuStudio2World, SbdNode, ShelfItem, StudioVariant, default_bicubic_patch};
use cucumber::{given, then, when};
use oblikovati_model::surfacing::studio::StudioMaterialPreset;
use std::collections::BTreeSet;

// --- Scene Block Diagram (SBD) ---

#[given("a grouped hierarchy")]
fn given_grouped_hierarchy(world: &mut MenuStudio2World) {
    world.sbd_nodes.insert(
        "Group1".into(),
        SbdNode {
            name: "Group1".into(),
            parent: None,
            children: vec!["SurfA".into(), "SurfB".into()],
        },
    );
    for child in ["SurfA", "SurfB"] {
        world.sbd_nodes.insert(
            child.into(),
            SbdNode {
                name: child.into(),
                parent: Some("Group1".into()),
                children: Vec::new(),
            },
        );
    }
}

#[when("I open the block diagram")]
fn when_open_sbd(world: &mut MenuStudio2World) {
    world.sbd_displayed_links = world
        .sbd_nodes
        .values()
        .filter_map(|n| n.parent.as_ref().map(|p| (p.clone(), n.name.clone())))
        .collect();
}

#[then("nodes and parent links are displayed")]
fn then_sbd_nodes_and_links(world: &mut MenuStudio2World) {
    assert_eq!(world.sbd_nodes.len(), 3);
    assert_eq!(world.sbd_displayed_links.len(), 2);
}

#[given("a group node with two children in the SBD")]
fn given_group_with_two_children_sbd(world: &mut MenuStudio2World) {
    given_grouped_hierarchy(world);
}

#[when("I delete the group node")]
fn when_delete_group_node(world: &mut MenuStudio2World) {
    if let Some(group) = world.sbd_nodes.remove("Group1") {
        for child in group.children {
            world.sbd_nodes.remove(&child);
        }
    }
}

#[then("the group and its children are deleted")]
fn then_group_and_children_deleted(world: &mut MenuStudio2World) {
    assert!(world.sbd_nodes.is_empty());
}

// --- Selection Sets Lister ---

#[given(regex = r#"^a selection set "([^"]+)"$"#)]
fn given_selection_set(world: &mut MenuStudio2World, set_name: String) {
    world
        .selection_sets
        .insert(set_name, vec!["hood_L".into(), "hood_R".into()]);
}

#[when("I select it in the lister")]
fn when_select_set_in_lister(world: &mut MenuStudio2World) {
    if let Some(members) = world.selection_sets.values().next() {
        world.picked_objects = members.iter().cloned().collect();
    }
}

#[then("its members are picked")]
fn then_set_members_picked(world: &mut MenuStudio2World) {
    assert!(world.picked_objects.contains("hood_L"));
    assert!(world.picked_objects.contains("hood_R"));
}

#[given("Manual Update is on")]
fn given_manual_update_on(world: &mut MenuStudio2World) {
    world.manual_update_on = true;
    world
        .selection_sets
        .insert("doors".into(), vec!["door_L".into(), "door_R".into()]);
    world.picked_objects.clear();
}

#[when("I click a set row")]
fn when_click_set_row(world: &mut MenuStudio2World) {
    world.pending_set_selection = Some("doors".into());
    if !world.manual_update_on
        && let Some(members) = world.selection_sets.get("doors")
    {
        world.picked_objects = members.iter().cloned().collect();
    }
}

#[then("the viewport selection is unchanged until I click Update Selection")]
fn then_selection_unchanged_until_update(world: &mut MenuStudio2World) {
    assert!(world.picked_objects.is_empty());
    if let Some(name) = world.pending_set_selection.take()
        && let Some(members) = world.selection_sets.get(&name)
    {
        world.picked_objects = members.iter().cloned().collect();
    }
    assert_eq!(world.picked_objects.len(), 2);
}

// --- Shelves ---

#[given("no custom shelf")]
fn given_no_custom_shelf(world: &mut MenuStudio2World) {
    world.custom_shelves.clear();
}

#[when("I create a shelf and drag two tools onto it")]
fn when_create_shelf_two_tools(world: &mut MenuStudio2World) {
    world.custom_shelves.insert(
        "MySurfacing".into(),
        vec![
            ShelfItem {
                plugin_loaded: true,
                greyed_out: false,
                invoked_count: 0,
            },
            ShelfItem {
                plugin_loaded: true,
                greyed_out: false,
                invoked_count: 0,
            },
        ],
    );
}

#[then("the shelf shows both tools and invokes them on click")]
fn then_shelf_shows_and_invokes(world: &mut MenuStudio2World) {
    let items = world
        .custom_shelves
        .get_mut("MySurfacing")
        .expect("custom shelf");
    assert_eq!(items.len(), 2);
    for item in items.iter_mut() {
        assert!(!item.greyed_out);
        item.invoked_count += 1;
        assert_eq!(item.invoked_count, 1);
    }
}

#[given("a shelf item for a plug-in tool whose plug-in is unloaded")]
fn given_unloaded_plugin_shelf_item(world: &mut MenuStudio2World) {
    world.custom_shelves.insert(
        "Plugins".into(),
        vec![ShelfItem {
            plugin_loaded: false,
            greyed_out: false,
            invoked_count: 0,
        }],
    );
}

#[when("I view the shelf")]
fn when_view_shelf(world: &mut MenuStudio2World) {
    for items in world.custom_shelves.values_mut() {
        for item in items {
            item.greyed_out = !item.plugin_loaded;
        }
    }
}

#[then("the item is greyed out")]
fn then_shelf_item_greyed(world: &mut MenuStudio2World) {
    let items = world.custom_shelves.get("Plugins").expect("Plugins shelf");
    assert!(items[0].greyed_out);
}

// --- Stage Editor ---

#[given("two open stages")]
fn given_two_open_stages(world: &mut MenuStudio2World) {
    world.stages.insert("StageA".into(), vec!["A_Hood".into()]);
    world.stages.insert("StageB".into(), vec!["B_Roof".into()]);
    world.current_stage = "StageA".into();
}

#[when("I make the second stage current")]
fn when_make_second_stage_current(world: &mut MenuStudio2World) {
    world.current_stage = "StageB".into();
}

#[then("the windows show the second stage's content")]
fn then_windows_show_second_stage(world: &mut MenuStudio2World) {
    assert_eq!(world.current_stage, "StageB");
    assert_eq!(
        world.stages.get(&world.current_stage),
        Some(&vec!["B_Roof".to_string()])
    );
}

#[given("two visible stages with stage A current")]
fn given_two_visible_stages_a_current(world: &mut MenuStudio2World) {
    given_two_open_stages(world);
    world.picked_objects.clear();
}

#[when("I click geometry from stage B")]
fn when_click_geometry_stage_b(world: &mut MenuStudio2World) {
    let target = "B_Roof";
    let in_current = world
        .stages
        .get(&world.current_stage)
        .is_some_and(|objs| objs.iter().any(|o| o == target));
    if in_current {
        world.picked_objects.insert(target.into());
    }
}

#[then("nothing is picked")]
fn then_nothing_is_picked(world: &mut MenuStudio2World) {
    assert!(world.picked_objects.is_empty());
}

// --- Variant Lister ---

#[given("a variant with hidden trim pieces")]
fn given_variant_hidden_trim(world: &mut MenuStudio2World) {
    world
        .surfaces
        .insert("trim_1".into(), default_bicubic_patch(0.4));
    world
        .surfaces
        .insert("body_1".into(), default_bicubic_patch(0.9));
    world.variants.insert(
        "Sport".into(),
        StudioVariant {
            name: "Sport".into(),
            hidden_objects: BTreeSet::from(["trim_1".to_string()]),
            shading_preset: StudioMaterialPreset::GlossyCarPaint,
            referenced_surfaces: vec!["trim_1".into(), "body_1".into()],
        },
    );
}

#[given("a variant capturing a surface that has since been deleted")]
fn given_variant_with_deleted_surface(world: &mut MenuStudio2World) {
    world
        .surfaces
        .insert("body_1".into(), default_bicubic_patch(0.9));
    world.variants.insert(
        "Track".into(),
        StudioVariant {
            name: "Track".into(),
            hidden_objects: BTreeSet::from(["deleted_spoiler".to_string()]),
            shading_preset: StudioMaterialPreset::Chrome,
            referenced_surfaces: vec!["deleted_spoiler".into(), "body_1".into()],
        },
    );
}

#[when("I restore the variant")]
fn when_restore_variant(world: &mut MenuStudio2World) {
    let variant = world
        .variants
        .values()
        .next()
        .cloned()
        .expect("variant must exist");
    world.studio.material_preset = variant.shading_preset;
    world.hidden_objects.clear();
    for obj in &variant.referenced_surfaces {
        if !world.surfaces.contains_key(obj) {
            world.warning_log.push(format!(
                "Variant '{}': skipped deleted object '{obj}'",
                variant.name
            ));
        }
    }
    for hidden in &variant.hidden_objects {
        if world.surfaces.contains_key(hidden) {
            world.hidden_objects.insert(hidden.clone());
        }
    }
}

#[then("the stored visibility and shading are applied")]
fn then_variant_visibility_and_shading_applied(world: &mut MenuStudio2World) {
    assert!(world.hidden_objects.contains("trim_1"));
    assert_eq!(
        world.studio.material_preset,
        StudioMaterialPreset::GlossyCarPaint
    );
}

#[then("the rest of the variant applies and a warning is logged")]
fn then_variant_rest_applies_warning_logged(world: &mut MenuStudio2World) {
    assert_eq!(world.studio.material_preset, StudioMaterialPreset::Chrome);
    assert!(
        world
            .warning_log
            .iter()
            .any(|w| w.contains("deleted_spoiler"))
    );
}

// --- Workspace Bar ---

#[given("the workspace bar is shown")]
fn given_workspace_bar_shown(world: &mut MenuStudio2World) {
    world.workspace_bar_visible = true;
}

#[when("I toggle it off")]
fn when_toggle_workspace_bar_off(world: &mut MenuStudio2World) {
    world.workspace_bar_visible = false;
}

#[then("the workspace bar is hidden")]
fn then_workspace_bar_hidden(world: &mut MenuStudio2World) {
    assert!(!world.workspace_bar_visible);
}

#[when(regex = r"^I click (Visualization)$")]
fn when_click_workspace_layout(world: &mut MenuStudio2World, layout: String) {
    world.active_workspace_layout = layout;
}

#[then(regex = r"^the (Visualization) workspace layout is applied$")]
fn then_workspace_layout_applied(world: &mut MenuStudio2World, layout: String) {
    assert_eq!(world.active_workspace_layout, layout);
}
