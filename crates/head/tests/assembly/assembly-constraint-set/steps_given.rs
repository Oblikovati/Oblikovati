// SPDX-License-Identifier: GPL-2.0-only
//! Given step bindings for `assembly/assembly-constraint-set`.
use super::super::*;
use super::setup::*;
use cucumber::given;
use oblikovati_gui::{GuiAssemblyConstraintAction, GuiUcsAction};
use oblikovati_model::assembly_constraint::AssemblyConstraintTab;

#[given("the movable second occurrence and its planar top face are visible")]
fn given_second_occurrence_visible(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected assembly browser");
    assert!(
        browser
            .occurrences
            .iter()
            .any(|o| o.name == "LayoutComponent:2" && !o.hidden && !o.grounded),
        "expected movable visible LayoutComponent:2"
    );
}

#[given("the Place Constraint window is open on Constraint Set with selector 1 active")]
#[given("Place Constraint is open on Constraint Set with selector 1 active")]
#[given("Place Constraint is open on Constraint Set")]
fn given_place_constraint_on_constraint_set(world: &mut ApplicationWorld) {
    open_constraint_set_tab(world);
    let d = dialog_snap(world);
    assert_eq!(d.tab, AssemblyConstraintTab::ConstraintSet);
    assert_eq!(d.active_selector, 0);
}

#[given("the Place Constraint window is open on Constraint Set with preview enabled")]
fn given_place_constraint_set_preview_enabled(world: &mut ApplicationWorld) {
    open_constraint_set_tab(world);
    dispatch(world, GuiAssemblyConstraintAction::SetPreview(true));
    let d = dialog_snap(world);
    assert_eq!(d.tab, AssemblyConstraintTab::ConstraintSet);
    assert!(d.preview);
}

#[given("Place Constraint is open on Constraint Set with Suppress unchecked")]
fn given_place_constraint_set_suppress_unchecked(world: &mut ApplicationWorld) {
    open_constraint_set_tab(world);
    dispatch(world, GuiAssemblyConstraintAction::SetSuppress(false));
    let d = dialog_snap(world);
    assert_eq!(d.tab, AssemblyConstraintTab::ConstraintSet);
    assert!(!d.suppress);
}

#[given("the user creates a visible assembly coordinate system at the assembly origin")]
fn given_create_visible_assembly_ucs(world: &mut ApplicationWorld) {
    dispatch_ucs(
        world,
        GuiUcsAction::CreateAt {
            origin: [0.0, 0.0, 0.0],
            x_dir: [1.0, 0.0, 0.0],
            y_dir: [0.0, 1.0, 0.0],
        },
    );
    assert!(
        !world.state().ucs.triads.is_empty(),
        "expected visible assembly UCS triad"
    );
}

#[given(
    "the user creates a coordinate system at the staged component's local origin, rotated 90 degrees about local Z, and saves the component"
)]
fn given_create_rotated_component_ucs(world: &mut ApplicationWorld) {
    create_rotated_component_ucs_and_save(world);
}

#[given(
    "the user opens the staged assembly and creates an assembly coordinate system at its origin"
)]
fn given_open_staged_assembly_and_ucs(world: &mut ApplicationWorld) {
    open_staged_assembly_and_create_ucs(world);
}

#[given(
    "the assembly coordinate system and the movable second occurrence's coordinate system are visible"
)]
fn given_asm_and_occ2_ucs_visible(world: &mut ApplicationWorld) {
    let triads = world.state().ucs.triads;
    assert!(
        triads.iter().any(|t| t.occurrence.is_none()),
        "expected visible assembly UCS triad"
    );
    assert!(
        triads
            .iter()
            .any(|t| t.occurrence.as_deref() == Some("LayoutComponent:2")),
        "expected visible LayoutComponent:2 UCS triad"
    );
}

#[given(
    "the user creates a Constraint Set between the assembly coordinate system and the movable second occurrence's coordinate system"
)]
#[given(
    "the user creates a Constraint Set between the assembly coordinate system and the first occurrence coordinate system"
)]
fn given_create_asm_to_occ2_set(world: &mut ApplicationWorld) {
    create_assembly_to_occ2_set(world);
}

#[given("its three generated Flush relationships have zero offset")]
fn given_three_flushes_zero_offset(world: &mut ApplicationWorld) {
    let flushes = flush_entries_for_occurrence(world, "LayoutComponent:2");
    assert_eq!(flushes.len(), 3, "expected 3 generated Flush relationships");
    assert!(
        flushes.iter().all(|f| f.offset.abs() < 1e-6),
        "expected all 3 Flush relationships to have zero offset"
    );
}

#[given(
    "the movable `LayoutComponent:2` is the first occurrence and the grounded `LayoutComponent:1` is the second occurrence"
)]
fn given_occ2_movable_occ1_grounded(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    assert!(
        browser
            .occurrences
            .iter()
            .any(|o| o.name == "LayoutComponent:2" && !o.grounded),
        "expected movable LayoutComponent:2"
    );
    assert!(
        browser
            .occurrences
            .iter()
            .any(|o| o.name == "LayoutComponent:1" && o.grounded),
        "expected grounded LayoutComponent:1"
    );
}

#[given("both occurrence coordinate systems are visible")]
fn given_both_occ_ucs_visible(world: &mut ApplicationWorld) {
    let triads = world.state().ucs.triads;
    for name in ["LayoutComponent:1", "LayoutComponent:2"] {
        assert!(
            triads.iter().any(|t| t.occurrence.as_deref() == Some(name)),
            "expected visible UCS triad for {name}"
        );
    }
}

#[given(
    "the first occurrence has three existing Flush relationships to the assembly coordinate system"
)]
fn given_first_occ_three_flushes(world: &mut ApplicationWorld) {
    let flushes = flush_entries_for_occurrence(world, "LayoutComponent:2");
    assert_eq!(flushes.len(), 3, "expected 3 existing Flush relationships");
}

#[given(
    "the user creates a Constraint Set between the assembly coordinate system and the first occurrence coordinate system and sets its first Flush to 5 mm"
)]
fn given_create_asm_set_and_5mm(world: &mut ApplicationWorld) {
    create_assembly_to_occ2_set(world);
    set_first_flush_to_5mm(world);
}

#[given(
    "the user creates a suppressed Constraint Set between the two occurrence coordinate systems and restores its third Flush relationship"
)]
fn given_create_suppressed_occ_set_and_restore(world: &mut ApplicationWorld) {
    create_suppressed_occ_set_and_restore_third(world);
}

#[given("the two occurrences are already related by three Flush relationships")]
fn given_two_occs_related_by_three_flushes(world: &mut ApplicationWorld) {
    let both: Vec<_> = ac_state(world)
        .relationships
        .into_iter()
        .filter(|r| {
            r.occurrences.iter().any(|o| o == "LayoutComponent:1")
                && r.occurrences.iter().any(|o| o == "LayoutComponent:2")
        })
        .collect();
    assert_eq!(
        both.len(),
        3,
        "expected 3 existing Flush relationships between the two occurrences"
    );
}

#[given("each occurrence coordinate system is available in the browser")]
fn given_each_occ_ucs_in_browser(world: &mut ApplicationWorld) {
    let ac = ac_state(world);
    for name in ["LayoutComponent:1", "LayoutComponent:2"] {
        assert!(
            ac.occurrence_ucs
                .iter()
                .any(|entry| entry.occurrence.as_deref() == Some(name)),
            "expected {name} UCS in browser"
        );
    }
}
