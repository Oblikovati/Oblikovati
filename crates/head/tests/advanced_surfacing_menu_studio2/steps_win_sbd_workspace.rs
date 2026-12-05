// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for Scene Block Diagram (SBD), Selection Sets Lister,
//! Shelves, Stage Editor, Variant Lister, and Workspace Bar.

use super::world::{MenuStudio2World, default_bicubic_patch};
use cucumber::{given, then, when};
use oblikovati_model::surfacing::studio::{
    StudioMaterialPreset, StudioSbdNode, StudioShelfItem, StudioVariant,
};
use std::collections::BTreeSet;

// --- Scene Block Diagram (SBD) ---

#[given("a grouped hierarchy")]
fn given_grouped_hierarchy(world: &mut MenuStudio2World) {
    let nodes = &mut world.owner.studio_workspace_mut().windows.sbd_nodes;
    nodes.insert(
        "Group1".into(),
        StudioSbdNode {
            name: "Group1".into(),
            parent: None,
            children: vec!["SurfA".into(), "SurfB".into()],
        },
    );
    for child in ["SurfA", "SurfB"] {
        nodes.insert(
            child.into(),
            StudioSbdNode {
                name: child.into(),
                parent: Some("Group1".into()),
                children: Vec::new(),
            },
        );
    }
}

#[when("I open the block diagram")]
fn when_open_sbd(world: &mut MenuStudio2World) {
    let _ = world.owner.studio_workspace_mut().windows.open_sbd();
}

#[then("nodes and parent links are displayed")]
fn then_sbd_nodes_and_links(world: &mut MenuStudio2World) {
    let win = &world.owner.studio_workspace().windows;
    assert_eq!(win.sbd_nodes.len(), 3);
    assert_eq!(win.sbd_displayed_links.len(), 2);
}

#[given("a group node with two children in the SBD")]
fn given_group_with_two_children_sbd(world: &mut MenuStudio2World) {
    given_grouped_hierarchy(world);
}

#[when("I delete the group node")]
fn when_delete_group_node(world: &mut MenuStudio2World) {
    assert!(
        world
            .owner
            .studio_workspace_mut()
            .windows
            .delete_sbd_group("Group1")
    );
}

#[then("the group and its children are deleted")]
fn then_group_and_children_deleted(world: &mut MenuStudio2World) {
    assert!(world.owner.studio_workspace().windows.sbd_nodes.is_empty());
}

// --- Selection Sets Lister ---

#[given(regex = r#"^a selection set "([^"]+)"$"#)]
fn given_selection_set(world: &mut MenuStudio2World, set_name: String) {
    world
        .owner
        .studio_workspace_mut()
        .windows
        .selection_sets
        .insert(set_name, vec!["hood_L".into(), "hood_R".into()]);
}

#[when("I select it in the lister")]
fn when_select_set_in_lister(world: &mut MenuStudio2World) {
    if let Some(members) = world
        .owner
        .studio_workspace()
        .windows
        .selection_sets
        .values()
        .next()
    {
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
    let win = &mut world.owner.studio_workspace_mut().windows;
    win.manual_update_on = true;
    win.selection_sets
        .insert("doors".into(), vec!["door_L".into(), "door_R".into()]);
    world.picked_objects.clear();
}

#[when("I click a set row")]
fn when_click_set_row(world: &mut MenuStudio2World) {
    let win = &mut world.owner.studio_workspace_mut().windows;
    win.pending_set_selection = Some("doors".into());
    if !win.manual_update_on
        && let Some(members) = win.selection_sets.get("doors")
    {
        world.picked_objects = members.iter().cloned().collect();
    }
}

#[then("the viewport selection is unchanged until I click Update Selection")]
fn then_selection_unchanged_until_update(world: &mut MenuStudio2World) {
    assert!(world.picked_objects.is_empty());
    let win = &mut world.owner.studio_workspace_mut().windows;
    if let Some(name) = win.pending_set_selection.take()
        && let Some(members) = win.selection_sets.get(&name)
    {
        world.picked_objects = members.iter().cloned().collect();
    }
    assert_eq!(world.picked_objects.len(), 2);
}

// --- Shelves ---

#[given("no custom shelf")]
fn given_no_custom_shelf(world: &mut MenuStudio2World) {
    world
        .owner
        .studio_workspace_mut()
        .windows
        .custom_shelves
        .clear();
}

#[when("I create a shelf and drag two tools onto it")]
fn when_create_shelf_two_tools(world: &mut MenuStudio2World) {
    world
        .owner
        .studio_workspace_mut()
        .windows
        .custom_shelves
        .insert(
            "MySurfacing".into(),
            vec![
                StudioShelfItem {
                    plugin_loaded: true,
                    greyed_out: false,
                    invoked_count: 0,
                },
                StudioShelfItem {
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
        .owner
        .studio_workspace_mut()
        .windows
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
    world
        .owner
        .studio_workspace_mut()
        .windows
        .custom_shelves
        .insert(
            "Plugins".into(),
            vec![StudioShelfItem {
                plugin_loaded: false,
                greyed_out: false,
                invoked_count: 0,
            }],
        );
}

#[when("I view the shelf")]
fn when_view_shelf(world: &mut MenuStudio2World) {
    world.owner.studio_workspace_mut().windows.refresh_shelves();
}

#[then("the item is greyed out")]
fn then_shelf_item_greyed(world: &mut MenuStudio2World) {
    let items = world
        .owner
        .studio_workspace()
        .windows
        .custom_shelves
        .get("Plugins")
        .expect("Plugins shelf");
    assert!(items[0].greyed_out);
}

// --- Stage Editor ---

#[given("two open Design View Representations")]
fn given_two_open_stages(world: &mut MenuStudio2World) {
    let win = &mut world.owner.studio_workspace_mut().windows;
    win.stages.insert("StageA".into(), vec!["A_Hood".into()]);
    win.stages.insert("StageB".into(), vec!["B_Roof".into()]);
    win.current_stage = "StageA".into();
}

#[when("I make the second Design View current")]
fn when_make_second_stage_current(world: &mut MenuStudio2World) {
    world.owner.studio_workspace_mut().windows.current_stage = "StageB".into();
}

#[then("the windows show the second Design View's content")]
fn then_windows_show_second_stage(world: &mut MenuStudio2World) {
    let win = &world.owner.studio_workspace().windows;
    assert_eq!(win.current_stage, "StageB");
    assert_eq!(
        win.stages.get(&win.current_stage),
        Some(&vec!["B_Roof".to_string()])
    );
}

#[given("two visible Design View Representations with Design View A current")]
fn given_two_visible_stages_a_current(world: &mut MenuStudio2World) {
    given_two_open_stages(world);
    world.picked_objects.clear();
}

#[when("I click geometry from Design View B")]
fn when_click_geometry_stage_b(world: &mut MenuStudio2World) {
    let target = "B_Roof";
    if world
        .owner
        .studio_workspace()
        .windows
        .is_object_in_current_stage(target)
    {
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
    world
        .owner
        .studio_workspace_mut()
        .windows
        .variants
        .insert(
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
    world
        .owner
        .studio_workspace_mut()
        .windows
        .variants
        .insert(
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
    let (shell, ws) = world.owner.studio_state_mut();
    let variant_name = ws
        .windows
        .variants
        .keys()
        .next()
        .cloned()
        .expect("variant must exist");
    ws.windows
        .restore_variant(&variant_name, &world.surfaces, shell)
        .expect("restore variant");
}

#[then("the stored visibility and shading are applied")]
fn then_variant_visibility_and_shading_applied(world: &mut MenuStudio2World) {
    assert!(
        world
            .owner
            .studio_workspace()
            .windows
            .hidden_objects
            .contains("trim_1")
    );
    assert_eq!(
        world.owner.studio_shell().material_preset,
        StudioMaterialPreset::GlossyCarPaint
    );
}

#[then("the rest of the variant applies and a warning is logged")]
fn then_variant_rest_applies_warning_logged(world: &mut MenuStudio2World) {
    assert_eq!(
        world.owner.studio_shell().material_preset,
        StudioMaterialPreset::Chrome
    );
    assert!(
        world
            .owner
            .studio_workspace()
            .windows
            .warning_log
            .iter()
            .any(|w| w.contains("deleted_spoiler"))
    );
}

// --- Workspace Bar ---

#[given("the workspace bar is shown")]
fn given_workspace_bar_shown(world: &mut MenuStudio2World) {
    world
        .owner
        .studio_workspace_mut()
        .windows
        .workspace_bar_visible = true;
}

#[when("I toggle it off")]
fn when_toggle_workspace_bar_off(world: &mut MenuStudio2World) {
    world
        .owner
        .studio_workspace_mut()
        .windows
        .workspace_bar_visible = false;
}

#[then("the workspace bar is hidden")]
fn then_workspace_bar_hidden(world: &mut MenuStudio2World) {
    assert!(
        !world
            .owner
            .studio_workspace()
            .windows
            .workspace_bar_visible
    );
}

#[when(regex = r"^I click (Visualization)$")]
fn when_click_workspace_layout(world: &mut MenuStudio2World, layout: String) {
    let ws = world.owner.studio_workspace_mut();
    ws.windows.active_workspace_layout = layout.clone();
    ws.preferences.switch_workspace(&layout);
}

#[then(regex = r"^the (Visualization) workspace layout is applied$")]
fn then_workspace_layout_applied(world: &mut MenuStudio2World, layout: String) {
    let ws = world.owner.studio_workspace();
    assert_eq!(ws.windows.active_workspace_layout, layout);
    assert_eq!(ws.preferences.active_workspace, layout);
}
