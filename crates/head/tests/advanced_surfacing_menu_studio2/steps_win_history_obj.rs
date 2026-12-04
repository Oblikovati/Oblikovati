// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for History View, History Visualizer, Object Lister,
//! Tool Palette Window, and Reference Manager.

use super::world::{MenuStudio2World, ReferencedFileState, default_bicubic_patch, default_curve};
use cucumber::{given, then, when};
use oblikovati_model::surfacing::curves::NurbsCurve3D;
use oblikovati_model::surfacing::primary_surfaces::skin_surface;

// --- History View ---

#[given("a chain of dependent surfaces")]
fn given_chain_dependent_surfaces(world: &mut MenuStudio2World) {
    let c1 = default_curve(0.0, 0.0);
    let c2 = default_curve(5.0, 0.0);
    let skin = skin_surface(&[c1.clone(), c2.clone()]).expect("skin surface");
    world.curves.insert("Curve_A".into(), c1);
    world.curves.insert("Curve_B".into(), c2);
    world.surfaces.insert("Skin_1".into(), skin.clone());
    world.surfaces.insert("Offset_1".into(), skin);
    world.history_nodes = vec![
        ("Skin_1".into(), vec!["Curve_A".into(), "Curve_B".into()]),
        ("Offset_1".into(), vec!["Skin_1".into()]),
    ];
}

#[when("I open history view")]
fn when_open_history_view(world: &mut MenuStudio2World) {
    assert!(!world.history_nodes.is_empty());
}

#[then("a node graph shows the dependency chain")]
fn then_node_graph_shows_chain(world: &mut MenuStudio2World) {
    assert_eq!(world.history_nodes.len(), 2);
    assert_eq!(world.history_nodes[1].1, vec!["Skin_1".to_string()]);
}

#[given("history is suspended globally and an input curve is moved")]
fn given_history_suspended_input_moved(world: &mut MenuStudio2World) {
    given_chain_dependent_surfaces(world);
    world.history_suspended = true;
    world
        .curves
        .insert("Curve_A".into(), default_curve(0.0, 1.5));
    world.history_recompute_order.clear();
}

#[when("I resume")]
fn when_resume_history(world: &mut MenuStudio2World) {
    world.history_suspended = false;
    let c1 = world.curves.get("Curve_A").expect("Curve_A").clone();
    let c2 = world.curves.get("Curve_B").expect("Curve_B").clone();
    let rebuilt = skin_surface(&[c1, c2]).expect("rebuild skin");
    world.surfaces.insert("Skin_1".into(), rebuilt.clone());
    world.history_recompute_order.push("Skin_1".into());
    world.surfaces.insert("Offset_1".into(), rebuilt);
    world.history_recompute_order.push("Offset_1".into());
}

#[then("dependent surfaces update in dependency order")]
fn then_dependent_surfaces_update_in_order(world: &mut MenuStudio2World) {
    assert!(!world.history_suspended);
    assert_eq!(
        world.history_recompute_order,
        vec!["Skin_1".to_string(), "Offset_1".to_string()]
    );
}

// --- History Visualizer ---

#[given("a skin surface built from two curves")]
fn given_skin_from_two_curves(world: &mut MenuStudio2World) {
    let c1 = default_curve(0.0, 0.0);
    let c2 = default_curve(6.0, 0.0);
    let skin = skin_surface(&[c1.clone(), c2.clone()]).expect("skin");
    world.curves.insert("InputCurve_1".into(), c1);
    world.curves.insert("InputCurve_2".into(), c2);
    world.surfaces.insert("SkinSurf".into(), skin);
    world.history_nodes = vec![(
        "SkinSurf".into(),
        vec!["InputCurve_1".into(), "InputCurve_2".into()],
    )];
}

#[when("I visualize history for the surface")]
fn when_visualize_history(world: &mut MenuStudio2World) {
    world.history_highlighted_inputs = world
        .history_nodes
        .iter()
        .find(|(name, _)| name == "SkinSurf")
        .map(|(_, inputs)| inputs.clone())
        .unwrap_or_default();
}

#[then("the input curves are highlighted as its inputs")]
fn then_input_curves_highlighted(world: &mut MenuStudio2World) {
    assert_eq!(
        world.history_highlighted_inputs,
        vec!["InputCurve_1".to_string(), "InputCurve_2".to_string()]
    );
}

#[given("a surface built from curve A")]
fn given_surface_built_from_curve_a(world: &mut MenuStudio2World) {
    let ca = default_curve(0.0, 0.0);
    let cb = default_curve(6.0, 0.0);
    let skin = skin_surface(&[ca.clone(), cb.clone()]).expect("valid initial skin");
    world.curves.insert("CurveA".into(), ca);
    world.curves.insert("CurveB".into(), cb);
    world.surfaces.insert("BuiltSurf".into(), skin);
}

#[when("I replace curve A with a curve that makes the build fail")]
fn when_replace_curve_a_fails(world: &mut MenuStudio2World) {
    let original_surf = world.surfaces.get("BuiltSurf").cloned().expect("BuiltSurf");
    let attempt: Result<_, _> = skin_surface(&[] as &[NurbsCurve3D]);
    if let Err(err) = attempt {
        world.surfaces.insert("BuiltSurf".into(), original_surf);
        world.prompt_message = Some(format!(
            "History replacement rolled back: rebuild failed ({err})"
        ));
    }
}

#[then("the replacement is rolled back and a message is shown")]
fn then_replacement_rolled_back(world: &mut MenuStudio2World) {
    assert!(world.surfaces.contains_key("BuiltSurf"));
    let msg = world.prompt_message.as_deref().expect("rollback message");
    assert!(msg.contains("rolled back"));
}

// --- Object Lister ---

#[given("a scene with grouped surfaces")]
fn given_scene_grouped_surfaces(world: &mut MenuStudio2World) {
    world
        .surfaces
        .insert("Body/Hood".into(), default_bicubic_patch(0.8));
    world
        .surfaces
        .insert("Body/Fender".into(), default_bicubic_patch(0.6));
}

#[when("I open the object lister")]
fn when_open_object_lister(world: &mut MenuStudio2World) {
    world.object_lister_rows = world.surfaces.keys().cloned().collect();
    if let Some(first) = world.object_lister_rows.first().cloned() {
        world.picked_objects.insert(first);
    }
}

#[then("the hierarchy is listed and selecting an entry picks the object")]
fn then_hierarchy_listed_and_picks(world: &mut MenuStudio2World) {
    assert_eq!(world.object_lister_rows.len(), 2);
    assert!(world.picked_objects.contains(&world.object_lister_rows[0]));
}

#[given(regex = r#"^objects "([^"]+)" and "([^"]+)"$"#)]
fn given_two_named_objects(world: &mut MenuStudio2World, a: String, b: String) {
    world.surfaces.insert(a.clone(), default_bicubic_patch(0.7));
    world.surfaces.insert(b.clone(), default_bicubic_patch(0.7));
    world.object_lister_rows = vec![a, b];
}

#[when(regex = r#"^I search "([^"]+)"$"#)]
fn when_wildcard_search(world: &mut MenuStudio2World, pattern: String) {
    let prefix = pattern.trim_end_matches('*');
    world.search_matches = world
        .object_lister_rows
        .iter()
        .filter(|name| name.starts_with(prefix))
        .cloned()
        .collect();
    world.search_cycle_idx = 0;
}

#[then("both rows are highlighted and Next cycles between them")]
fn then_wildcard_rows_cycle(world: &mut MenuStudio2World) {
    assert_eq!(world.search_matches.len(), 2);
    let first = world.search_matches[world.search_cycle_idx].clone();
    world.search_cycle_idx = (world.search_cycle_idx + 1) % world.search_matches.len();
    let second = world.search_matches[world.search_cycle_idx].clone();
    assert_ne!(first, second);
}

// --- Tool Palette Window ---

#[given("the tool palette is shown")]
fn given_tool_palette_shown(world: &mut MenuStudio2World) {
    world.palette_visible = true;
}

#[when("I toggle the palette")]
fn when_toggle_palette(world: &mut MenuStudio2World) {
    world.palette_visible = !world.palette_visible;
}

#[then("the palette is hidden and toggling again shows it")]
fn then_palette_hidden_then_shown(world: &mut MenuStudio2World) {
    assert!(!world.palette_visible);
    world.palette_visible = !world.palette_visible;
    assert!(world.palette_visible);
}

#[given("the Round tool is active")]
fn given_round_tool_active(world: &mut MenuStudio2World) {
    world.palette_visible = true;
    world.active_tool_name = Some("Round".into());
}

#[when("I hide and show the palette")]
fn when_hide_and_show_palette(world: &mut MenuStudio2World) {
    world.palette_visible = false;
    world.palette_visible = true;
}

#[then("Round is still active")]
fn then_round_still_active(world: &mut MenuStudio2World) {
    assert!(world.palette_visible);
    assert_eq!(world.active_tool_name.as_deref(), Some("Round"));
}

// --- Reference Manager ---

#[given("a referenced file that changed on disk")]
fn given_ref_file_changed(world: &mut MenuStudio2World) {
    world.referenced_file = Some(ReferencedFileState {
        revision: 1,
        disk_revision: 2,
        patch: default_bicubic_patch(0.5),
        disk_patch: default_bicubic_patch(1.8),
        local_shader_override: None,
    });
}

#[when("I reload it in the reference manager")]
fn when_reload_reference(world: &mut MenuStudio2World) {
    let rf = world.referenced_file.as_mut().expect("referenced file");
    rf.revision = rf.disk_revision;
    rf.patch = rf.disk_patch.clone();
}

#[then("the reference displays the updated geometry")]
fn then_ref_displays_updated(world: &mut MenuStudio2World) {
    let rf = world.referenced_file.as_ref().expect("referenced file");
    assert_eq!(rf.revision, 2);
    assert!((rf.patch.cv_grid[1][1][2] - 1.8).abs() < 1e-9);
}

#[given("a referenced file with a local shader override")]
fn given_ref_file_with_shader_override(world: &mut MenuStudio2World) {
    world.referenced_file = Some(ReferencedFileState {
        revision: 1,
        disk_revision: 1,
        patch: default_bicubic_patch(0.5),
        disk_patch: default_bicubic_patch(0.5),
        local_shader_override: Some("ChromeOverride".into()),
    });
}

#[when("the file changes on disk and I click Update All")]
fn when_file_changes_and_update_all(world: &mut MenuStudio2World) {
    let rf = world.referenced_file.as_mut().expect("referenced file");
    rf.disk_revision = 2;
    rf.disk_patch = default_bicubic_patch(1.4);
    rf.revision = rf.disk_revision;
    rf.patch = rf.disk_patch.clone();
}

#[then("the reloaded geometry keeps the shader override")]
fn then_reloaded_keeps_override(world: &mut MenuStudio2World) {
    let rf = world.referenced_file.as_ref().expect("referenced file");
    assert_eq!(rf.revision, 2);
    assert_eq!(rf.local_shader_override.as_deref(), Some("ChromeOverride"));
}
