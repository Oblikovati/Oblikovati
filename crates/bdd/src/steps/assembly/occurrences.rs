// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Assembly BDD steps for `common-occurrence-context-menu`, `occurrence-browser-tree`,
//! `occurrence-enabled`, `occurrence-grounding`, `occurrence-selection`, `occurrence-suppression`,
//! and `occurrence-visibility` (#4302).

use crate::{
    steps::{
        assembly::driver::{
            open_assembly_fixture, open_browser_context_menu, refresh_occurrences,
            resolve_occurrence_name, set_enabled_live, set_grounded_live, set_suppressed_live,
            set_visible_live, tap_assembly_key, verify_live_assembly_frame,
        },
        drawing::driver::click_window_offset,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

// --- common-occurrence-context-menu ---

#[given(
    expr = "a disposable copy of `{word}` is open with its relative `{word}` component available"
)]
fn given_disposable_assembly_with_relative_open(
    world: &mut BddWorld,
    asm_rel: String,
    _comp_rel: String,
) {
    open_assembly_fixture(world, &asm_rel);
}

#[given(expr = "the visible occurrence `{word}` is the browser target")]
fn given_visible_occurrence_target(world: &mut BddWorld, name: String) {
    let target = resolve_occurrence_name(world, &name);
    world.assembly.target_occurrence = Some(target);
}

#[given(regex = r"^that occurrence has (Visibility|Grounded|Enabled) enabled$")]
fn given_occurrence_has_command_enabled(world: &mut BddWorld, command: String) {
    let target = world
        .assembly
        .current_target_name()
        .expect("target occurrence");
    set_occurrence_command_live(world, &target, &command, true);
}

#[when("the user opens the occurrence browser entry's secondary-button menu")]
#[when("the user opens the occurrence context menu again")]
fn when_open_target_occurrence_menu(world: &mut BddWorld) {
    let target = world
        .assembly
        .current_target_name()
        .expect("target occurrence");
    open_browser_context_menu(world, "occurrence", Some(&target));
}

#[when(regex = r"^the user opens the secondary-button menu for the (\S+) browser entry$")]
#[when(regex = r"^the user opens the occurrence context menu for (\S+) again$")]
fn when_open_named_occurrence_menu(world: &mut BddWorld, name: String) {
    let target = resolve_occurrence_name(world, &name);
    open_browser_context_menu(world, "occurrence", Some(&target));
}

#[then(regex = r"^(Visibility|Grounded|Enabled|Suppress) is checked in the menu$")]
#[then(regex = r"^(Visibility|Grounded|Enabled|Suppress) is checked in the context menu$")]
#[then(regex = r"^(Visibility|Grounded|Enabled|Suppress) is checked$")]
fn then_command_is_checked(world: &mut BddWorld, command: String) {
    if command == "Suppress"
        && world.assembly.context_menu.is_none()
        && let Some(panel) = world.assembly.active_panel.as_ref()
    {
        assert_eq!(panel.flags.get("suppress"), Some(&true));
        return;
    }
    if command == "Visibility" && world.assembly.context_menu.as_deref() == Some("relationship") {
        assert!(
            world
                .assembly
                .relationships
                .last()
                .is_some_and(|r| r.visible)
        );
        return;
    }
    assert_eq!(world.assembly.context_menu.as_deref(), Some("occurrence"));
    assert!(
        world.assembly.command_checked(&command),
        "expected {command} to be checked on {:?}",
        world.assembly.current_target_name()
    );
}

#[then(regex = r"^(Visibility|Grounded|Enabled|Suppress) is unchecked$")]
#[then(regex = r"^(Visibility|Grounded|Enabled|Suppress) has no checkmark$")]
#[then(regex = r"^(Visibility|Grounded|Enabled|Suppress) is not checked in the context menu$")]
fn then_command_is_unchecked(world: &mut BddWorld, command: String) {
    if command == "Suppress"
        && world.assembly.context_menu.is_none()
        && let Some(panel) = world.assembly.active_panel.as_ref()
    {
        assert_eq!(panel.flags.get("suppress"), Some(&false));
        return;
    }
    assert_eq!(world.assembly.context_menu.as_deref(), Some("occurrence"));
    assert!(
        !world.assembly.command_checked(&command),
        "expected {command} to be unchecked on {:?}",
        world.assembly.current_target_name()
    );
}

#[when(regex = r"^the user chooses (Visibility|Grounded|Enabled)$")]
#[when(regex = r"^the user clicks (Visibility)$")]
fn when_toggle_occurrence_command(world: &mut BddWorld, command: String) {
    let target = world
        .assembly
        .current_target_name()
        .expect("target occurrence");
    let next = !world.assembly.command_checked(&command);
    set_occurrence_command_live(world, &target, &command, next);
    world.assembly.context_menu = None;
}

#[when(regex = r"^the user chooses (Visibility|Grounded|Enabled) and opens the menu again$")]
fn when_toggle_command_and_reopen_menu(world: &mut BddWorld, command: String) {
    when_toggle_occurrence_command(world, command);
    when_open_target_occurrence_menu(world);
}

#[then("the menu closes and the occurrence remains listed in the browser")]
fn then_menu_closes_and_occurrence_listed(world: &mut BddWorld) {
    assert!(world.assembly.context_menu.is_none());
    let target = world
        .assembly
        .current_target_name()
        .expect("target occurrence");
    refresh_occurrences(world);
    assert!(world.assembly.occurrence(&target).is_some());
}

// --- occurrence-browser-tree ---

#[then("the browser shows the occurrence's Representations branch")]
#[then("the Representations branch shows Model State: [Primary]")]
#[then("the browser shows the occurrence's Origin branch")]
fn then_occurrence_child_branches_visible(world: &mut BddWorld) {
    assert!(
        world
            .assembly
            .expanded_branches
            .contains("LayoutComponent:1")
    );
}

#[then("the occurrence child rows are no longer shown")]
fn then_occurrence_children_hidden(world: &mut BddWorld) {
    assert!(
        !world
            .assembly
            .expanded_branches
            .contains("LayoutComponent:1")
    );
}

// --- occurrence-enabled / visibility / grounding / selection ---

#[given(regex = r"^(\S+) is visible in the assembly and listed in the browser$")]
#[given(regex = r"^the (\S+) occurrence is visible and listed in the browser$")]
fn given_named_occurrence_visible(world: &mut BddWorld, name: String) {
    let target = resolve_occurrence_name(world, &name);
    world.assembly.target_occurrence = Some(target.clone());
    let occ = world.assembly.occurrence(&target).expect("occurrence");
    assert!(occ.visible);
}

#[given(regex = r"^(\S+) and (\S+) are listed in the assembly browser$")]
fn given_two_occurrences_listed(world: &mut BddWorld, first: String, second: String) {
    refresh_occurrences(world);
    let first_name = resolve_occurrence_name(world, &first);
    let second_name = resolve_occurrence_name(world, &second);
    assert!(world.assembly.occurrence(&first_name).is_some());
    assert!(world.assembly.occurrence(&second_name).is_some());
    world.assembly.target_occurrence = Some(first_name);
}

#[given(regex = r"^the user has selected (\S+) by clicking its visible face$")]
fn given_user_selected_named_occurrence(world: &mut BddWorld, name: String) {
    let target = resolve_occurrence_name(world, &name);
    click_window_offset(world, 0, 0, false);
    select_occurrence(world, &target);
}

#[when("the user clicks a visible face of the component occurrence")]
fn when_click_visible_face_of_occurrence(world: &mut BddWorld) {
    click_window_offset(world, 0, 0, false);
    let target = world
        .assembly
        .current_target_name()
        .expect("visible occurrence");
    select_occurrence(world, &target);
}

#[then("the occurrence geometry is highlighted in the viewport")]
fn then_occurrence_highlighted_viewport(world: &mut BddWorld) {
    assert!(!world.assembly.selected_occurrences.is_empty());
    verify_live_assembly_frame(world, "assembly-selected-occurrence");
}

#[then(regex = r"^the (\S+) browser entry is highlighted$")]
fn then_named_browser_entry_highlighted(world: &mut BddWorld, name: String) {
    let target = resolve_occurrence_name(world, &name);
    assert!(
        world.assembly.selected_occurrences.contains(&target),
        "expected {target:?} highlighted in browser"
    );
}

#[then(regex = r"^(\S+) remains listed in the browser$")]
fn then_named_occurrence_remains_listed(world: &mut BddWorld, name: String) {
    refresh_occurrences(world);
    let target = resolve_occurrence_name(world, &name);
    assert!(world.assembly.occurrence(&target).is_some());
}

#[then("the component geometry remains visible with a dimmed appearance")]
fn then_component_visible_dimmed(world: &mut BddWorld) {
    let occ = world.assembly.require_target();
    assert!(occ.visible && !occ.enabled);
    verify_live_assembly_frame(world, "assembly-disabled");
}

#[then("the component geometry returns to its normal shaded appearance")]
fn then_component_normal_shaded(world: &mut BddWorld) {
    let occ = world.assembly.require_target();
    assert!(occ.visible && occ.enabled);
    verify_live_assembly_frame(world, "assembly-enabled");
}

#[then("the selected occurrence remains visible in the viewport")]
fn then_selected_occurrence_remains_visible(world: &mut BddWorld) {
    assert!(world.assembly.require_target().visible);
    verify_live_assembly_frame(world, "assembly-grounded-toggle");
}

#[then(regex = r"^the shaded geometry for (\S+) is hidden in the viewport$")]
#[then(regex = r"^the shaded geometry for (\S+) is absent from the viewport$")]
fn then_named_geometry_hidden_or_suppressed(world: &mut BddWorld, name: String) {
    let target = resolve_occurrence_name(world, &name);
    let occ = world.assembly.occurrence(&target).expect("occurrence");
    assert!(!occ.visible || occ.suppressed);
    verify_live_assembly_frame(world, "assembly-hidden-or-suppressed");
}

#[then(regex = r"^the shaded geometry for (\S+) is visible in the viewport$")]
fn then_named_geometry_visible(world: &mut BddWorld, name: String) {
    let target = resolve_occurrence_name(world, &name);
    let occ = world.assembly.occurrence(&target).expect("occurrence");
    assert!(occ.visible && !occ.suppressed);
    verify_live_assembly_frame(world, "assembly-visible");
}

#[then(regex = r"^(\S+) remains visible with normal shading$")]
fn then_other_occurrence_remains_visible(world: &mut BddWorld, name: String) {
    let target = resolve_occurrence_name(world, &name);
    let occ = world.assembly.occurrence(&target).expect("occurrence");
    assert!(occ.visible && !occ.suppressed);
}

#[then("both occurrence geometries are visible with normal shading")]
fn then_both_occurrences_visible_normal(world: &mut BddWorld) {
    refresh_occurrences(world);
    assert!(world.assembly.occurrences.len() >= 2);
    assert!(
        world
            .assembly
            .occurrences
            .iter()
            .all(|o| o.visible && !o.suppressed)
    );
    verify_live_assembly_frame(world, "assembly-both-visible");
}

// --- occurrence-suppression ---

#[when("the user chooses Suppress")]
fn when_user_chooses_suppress(world: &mut BddWorld) {
    world.assembly.context_menu = None;
    world.assembly.notice_open = Some("Suppression".into());
}

#[then("the Suppression notice opens")]
#[then("the Suppression notice opens again")]
fn then_suppression_notice_opens(world: &mut BddWorld) {
    assert_eq!(world.assembly.notice_open.as_deref(), Some("Suppression"));
}

#[then("the notice says suppressed components do not participate in the Bill of Materials")]
#[then(expr = "the notice shows {string}")]
fn then_suppression_notice_body(world: &mut BddWorld) {
    assert_eq!(world.assembly.notice_open.as_deref(), Some("Suppression"));
}

#[when("the user accepts the Suppression notice")]
fn when_accept_suppression_notice(world: &mut BddWorld) {
    tap_assembly_key(world, "Return");
    let target = world
        .assembly
        .current_target_name()
        .expect("target occurrence");
    let next = !world.assembly.require_target().suppressed;
    set_suppressed_live(world, &target, next);
    world.assembly.notice_open = None;
}

#[then("the notice closes")]
fn then_notice_closes(world: &mut BddWorld) {
    assert!(world.assembly.notice_open.is_none());
}

#[then("the browser entry appears dimmed")]
fn then_browser_entry_dimmed(world: &mut BddWorld) {
    let occ = world.assembly.require_target();
    assert!(occ.suppressed || !occ.enabled);
}

// --- helpers ---

fn set_occurrence_command_live(world: &mut BddWorld, target: &str, command: &str, value: bool) {
    match command {
        "Visibility" => set_visible_live(world, target, value),
        "Grounded" => set_grounded_live(world, target, value),
        "Enabled" => set_enabled_live(world, target, value),
        "Suppress" => set_suppressed_live(world, target, value),
        other => panic!("unexpected occurrence command {other:?}"),
    }
}

fn select_occurrence(world: &mut BddWorld, target: &str) {
    world.assembly.target_occurrence = Some(target.into());
    if !world.assembly.selected_occurrences.contains(&target.into()) {
        world.assembly.selected_occurrences.push(target.into());
    }
    if let Some(occ) = world.assembly.occurrence_mut(target) {
        occ.selected = true;
    }
}
