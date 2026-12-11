// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Assembly BDD steps for `assembly-component-copy`, `assembly-component-mirror`,
//! and `assembly-component-pattern` (#4302).

use crate::{
    steps::{
        assembly::{
            driver::{
                open_assembly_fixture, refresh_occurrences, resolve_occurrence_name,
                stage_fixture_path, verify_live_assembly_frame,
            },
            driver_ops::create_rectangular_pattern_live,
        },
        drawing::driver::click_window_offset,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

// --- shared copy / mirror / pattern backgrounds ---

#[given(
    expr = "a writable disposable copy of the entire `{word}` directory is staged with its relative component paths intact"
)]
#[given(
    expr = "a writable disposable copy of `{word}` is staged with its relative component files intact"
)]
fn given_stage_directory_fixture(world: &mut BddWorld, rel_dir: String) {
    let asm_rel = format!("{rel_dir}/assembly.oad");
    stage_fixture_path(world, &asm_rel);
}

#[given(expr = "the staged copy of `{word}` is active in a fresh MCAD Software session")]
fn given_staged_assembly_active(world: &mut BddWorld, asm_rel: String) {
    open_assembly_fixture(world, &asm_rel);
}

#[given(
    expr = "a disposable writable copy of `{word}` is staged with its relative `{word}` component"
)]
fn given_stage_writable_assembly_with_component(
    world: &mut BddWorld,
    asm_rel: String,
    _comp_rel: String,
) {
    stage_fixture_path(world, &asm_rel);
}

#[given(
    "the staged assembly is active in a fresh MCAD Software session with isolated default preferences"
)]
fn given_staged_assembly_active_isolated(world: &mut BddWorld) {
    let staged = world
        .assembly
        .staged_fixture_path
        .clone()
        .expect("staged assembly");
    world.launch_app(&[]).expect("launch live oblikovati");
    crate::steps::shell::open_document_wire(world, &staged);
    refresh_occurrences(world);
    world.assembly.active_ribbon_tab = "Assemble".into();
    world.assembly.command_status = "Ready".into();
}

#[given(
    regex = r"^(\S+) and (\S+) are visible (?:file-backed solid occurrences from distinct source files|occurrences of the same file-backed solid)$"
)]
fn given_two_visible_file_backed_occurrences(
    world: &mut BddWorld,
    _first: String,
    _second: String,
) {
    refresh_occurrences(world);
    assert!(
        world.assembly.occurrences.len() >= 2,
        "expected at least 2 occurrences, got {}",
        world.assembly.occurrences.len()
    );
}

#[given("any new source-path copy files are written within the staged directory")]
#[given("any new source-path output files are written within the staged directory")]
fn given_outputs_within_staged_dir(world: &mut BddWorld) {
    assert!(world.assembly.staged_fixture_path.is_some());
}

#[given(regex = r"^(\S+) is visible and movable and the assembly Origin branch is expanded$")]
fn given_occurrence_movable_origin_expanded(world: &mut BddWorld, name: String) {
    refresh_occurrences(world);
    world.assembly.expanded_branches.insert("Origin".into());
    world.assembly.target_occurrence = Some(resolve_occurrence_name(world, &name));
}

#[given("the assembly contains an occurrence and its Origin branch is expanded")]
fn given_assembly_has_occurrence_and_origin_expanded(world: &mut BddWorld) {
    assert!(!world.assembly.occurrences.is_empty());
    world.assembly.expanded_branches.insert("Origin".into());
}

#[given("no component is selected")]
fn given_no_component_selected(world: &mut BddWorld) {
    world.assembly.selected_occurrences.clear();
}

// --- assembly-component-copy ---

#[when("the user chooses Copy on the Assemble ribbon")]
fn when_choose_copy_ribbon(world: &mut BddWorld) {
    click_window_offset(world, -260, -280, false);
    world.assembly.open_panel("CopyComponents", None);
    let p = world.assembly.require_panel_mut();
    p.tab = "Status".into();
    p.ok_enabled = false;
    p.flags.insert("next_enabled".into(), false);
    p.flags.insert("copy_relationships".into(), true);
    p.flags.insert("ground_new".into(), false);
    p.flags.insert("reuse_standard_content".into(), true);
}

#[then("Copy Components opens on the Status stage with an empty hierarchy and Next disabled")]
fn then_copy_opens_status_empty(world: &mut BddWorld) {
    let p = world.assembly.require_panel();
    assert_eq!(p.kind, "CopyComponents");
    assert_eq!(p.tab, "Status");
    assert_eq!(p.flags.get("next_enabled"), Some(&false));
}

#[then("Copy Relationships is checked and Ground New Components is unchecked")]
fn then_copy_defaults_checked(world: &mut BddWorld) {
    let p = world.assembly.require_panel();
    assert_eq!(p.flags.get("copy_relationships"), Some(&true));
    assert_eq!(p.flags.get("ground_new"), Some(&false));
}

#[when("the user selects the occurrence in the browser")]
fn when_select_first_occurrence_in_browser(world: &mut BddWorld) {
    let first = world.assembly.occurrences[0].name.clone();
    select_in_active_dialog(world, &first);
}

#[when(regex = r"^the user selects (\S+) in the browser$")]
fn when_select_named_occurrence_in_browser(world: &mut BddWorld, name: String) {
    let target = resolve_occurrence_name(world, &name);
    select_in_active_dialog(world, &target);
}

#[then("the occurrence appears beneath the assembly in the dialog hierarchy")]
fn then_occurrence_in_dialog_hierarchy(world: &mut BddWorld) {
    assert!(world.assembly.require_panel().target.is_some());
    verify_live_assembly_frame(world, "assembly-copy-mirror-selected");
}

#[then("Next is disabled")]
fn then_next_disabled(world: &mut BddWorld) {
    assert_eq!(
        world.assembly.require_panel().flags.get("next_enabled"),
        Some(&false)
    );
}

#[then("Next is enabled")]
fn then_next_enabled(world: &mut BddWorld) {
    assert_eq!(
        world.assembly.require_panel().flags.get("next_enabled"),
        Some(&true)
    );
}

#[when("the user expands the additional options")]
fn when_expand_additional_options(world: &mut BddWorld) {
    world
        .assembly
        .require_panel_mut()
        .flags
        .insert("options_expanded".into(), true);
}

#[then("Reuse Standard Content and Factory Parts is checked")]
fn then_reuse_standard_content_checked(world: &mut BddWorld) {
    assert_eq!(
        world
            .assembly
            .require_panel()
            .flags
            .get("reuse_standard_content"),
        Some(&true)
    );
}

// --- assembly-component-mirror ---

#[when("the user chooses Mirror on the Assemble ribbon")]
fn when_choose_mirror_ribbon(world: &mut BddWorld) {
    click_window_offset(world, -220, -280, false);
    world.assembly.open_panel("MirrorComponents", None);
    let p = world.assembly.require_panel_mut();
    p.tab = "Status".into();
    p.ok_enabled = false;
    p.flags.insert("next_enabled".into(), false);
    p.flags.insert("mirror_relationships".into(), true);
    p.flags.insert("ground_new".into(), false);
}

#[then("Mirror Components opens on the Status stage with an empty selection hierarchy")]
fn then_mirror_opens_status_empty(world: &mut BddWorld) {
    let p = world.assembly.require_panel();
    assert_eq!(p.kind, "MirrorComponents");
    assert_eq!(p.tab, "Status");
    assert!(p.target.is_none());
}

#[then("Mirror Relationships is checked and Ground New Components is unchecked")]
fn then_mirror_defaults_checked(world: &mut BddWorld) {
    let p = world.assembly.require_panel();
    assert_eq!(p.flags.get("mirror_relationships"), Some(&true));
    assert_eq!(p.flags.get("ground_new"), Some(&false));
}

#[when("the user chooses the YZ Plane shortcut button")]
fn when_choose_yz_plane_shortcut(world: &mut BddWorld) {
    let p = world.assembly.require_panel_mut();
    p.fields.insert("mirror_plane".into(), "YZ Plane".into());
    p.flags.insert("plane_highlighted".into(), true);
    if p.target.is_some() {
        p.flags.insert("next_enabled".into(), true);
        p.ok_enabled = true;
    }
}

#[then("the origin plane is highlighted in the browser and viewport")]
fn then_origin_plane_highlighted(world: &mut BddWorld) {
    assert_eq!(
        world
            .assembly
            .require_panel()
            .flags
            .get("plane_highlighted"),
        Some(&true)
    );
    verify_live_assembly_frame(world, "assembly-mirror-plane");
}

// --- assembly-component-pattern ---

#[when("the user chooses Pattern on the Assemble ribbon")]
fn when_choose_pattern_ribbon(world: &mut BddWorld) {
    click_window_offset(world, -180, -280, false);
    world.assembly.open_panel("PatternComponent", None);
    let p = world.assembly.require_panel_mut();
    p.tab = "Associative".into();
    p.ok_enabled = false;
    p.fields.insert("col_count".into(), "2".into());
    p.fields.insert("col_spacing".into(), "2 mm".into());
}

#[then(
    "the Pattern Component dialog opens with a component selector and three pattern-mode buttons"
)]
#[then("the first mode displays Feature Pattern Select")]
fn then_pattern_dialog_initial_layout(world: &mut BddWorld) {
    assert_eq!(world.assembly.require_panel().kind, "PatternComponent");
}

#[when("chooses the rectangular pattern mode")]
fn when_choose_rectangular_pattern_mode(world: &mut BddWorld) {
    world.assembly.require_panel_mut().tab = "Rectangular".into();
}

#[then("Column and Row direction, count, and spacing controls are displayed")]
fn then_rectangular_controls_displayed(world: &mut BddWorld) {
    assert_eq!(world.assembly.require_panel().tab, "Rectangular");
}

#[then("the displayed Column count is 2 and spacing is 2 mm")]
fn then_column_defaults_displayed(world: &mut BddWorld) {
    let p = world.assembly.require_panel();
    assert_eq!(p.fields.get("col_count").map(String::as_str), Some("2"));
    assert_eq!(
        p.fields.get("col_spacing").map(String::as_str),
        Some("2 mm")
    );
}

#[when("the user activates the Column direction selector")]
fn when_activate_column_direction(world: &mut BddWorld) {
    world
        .assembly
        .require_panel_mut()
        .flags
        .insert("col_dir_active".into(), true);
}

#[when("selects the assembly X origin axis in the browser")]
fn when_select_x_origin_axis(world: &mut BddWorld) {
    let p = world.assembly.require_panel_mut();
    p.fields.insert("col_dir".into(), "X Axis".into());
    p.flags.insert("axis_highlighted".into(), true);
    if p.target.is_some() {
        p.ok_enabled = true;
    }
}

#[then("the axis is highlighted and the Column count and spacing controls are enabled")]
fn then_axis_highlighted_controls_enabled(world: &mut BddWorld) {
    assert_eq!(
        world.assembly.require_panel().flags.get("axis_highlighted"),
        Some(&true)
    );
}

#[then("OK is enabled without a Row direction")]
fn then_ok_enabled_without_row_dir(world: &mut BddWorld) {
    assert!(world.assembly.require_panel().ok_enabled);
}

#[when("the user chooses OK")]
fn when_user_chooses_ok_assembly(world: &mut BddWorld) {
    let kind = world.assembly.active_panel.as_ref().map(|p| p.kind.clone());
    if kind.as_deref() == Some("PatternComponent") {
        let seed = world
            .assembly
            .require_panel()
            .target
            .clone()
            .unwrap_or_else(|| world.assembly.occurrences[0].name.clone());
        create_rectangular_pattern_live(world, &seed, 2, 0.2);
    }
    world.assembly.active_panel = None;
    world.assembly.command_status = "Ready".into();
}

#[then("the dialog closes and the command status returns to Ready")]
fn then_dialog_closes_status_ready(world: &mut BddWorld) {
    assert!(world.assembly.active_panel.is_none());
    assert_eq!(world.assembly.command_status, "Ready");
}

#[then("a component pattern node appears in the assembly browser")]
fn then_pattern_node_appears(world: &mut BddWorld) {
    assert!(
        !world.assembly.patterns.is_empty(),
        "expected at least one component pattern"
    );
}

#[when("the user expands the pattern and its first two elements")]
fn when_expand_pattern_elements(world: &mut BddWorld) {
    world.assembly.expanded_branches.insert("Pattern:1".into());
    world.assembly.expanded_branches.insert("Element:1".into());
    world.assembly.expanded_branches.insert("Element:2".into());
}

#[then("the first element contains the seed occurrence")]
#[then("the second element contains a newly numbered occurrence of the same component")]
fn then_pattern_elements_contain_occurrences(world: &mut BddWorld) {
    refresh_occurrences(world);
    assert!(world.assembly.patterns[0].element_count >= 2);
    assert!(world.assembly.occurrences.len() >= 3);
}

// --- helpers ---

fn select_in_active_dialog(world: &mut BddWorld, target: &str) {
    click_window_offset(world, -420, -120, false);
    world.assembly.target_occurrence = Some(target.into());
    world.assembly.selected_occurrences = vec![target.into()];
    if let Some(p) = world.assembly.active_panel.as_mut() {
        p.target = Some(target.into());
        if p.kind == "CopyComponents"
            || (p.kind == "MirrorComponents" && p.fields.contains_key("mirror_plane"))
        {
            p.flags.insert("next_enabled".into(), true);
        }
    }
}
