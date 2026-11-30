// SPDX-License-Identifier: GPL-2.0-only
//! Given step bindings for `assembly/assembly-constraint-dialog`.
use super::super::*;
use super::setup::*;
use cucumber::given;
use oblikovati_gui::GuiAssemblyConstraintAction;
use oblikovati_model::assembly_constraint::AssemblyConstraintTab;

#[given("no assembly geometry is selected")]
#[given("no geometry has been selected for the constraint")]
#[given("the assembly Origin branch is expanded in the model browser")]
#[given("an ungrounded component occurrence and the assembly each have an expanded Origin branch")]
#[given("the assembly and component Origin branches are expanded")]
#[given("the assembly and an ungrounded occurrence have expanded Origin branches")]
#[given("its Relationships branch is expanded")]
#[given("the relationship is listed in the expanded Relationships branch")]
#[given("the relationship is listed under Relationships and beneath its component occurrence")]
#[given("the relationship is listed under the expanded Relationships branch")]
#[given("Bore:1 is grounded and Bore:2 is movable, with both circular openings visible")]
#[given(
    "the curved face on the movable Component:2 and a planar face on grounded Component:1 are visible"
)]
#[given("it has a selectable curved face and a selectable face on another occurrence")]
#[given("it contains two visible occurrences with the captured selectable curved references")]
#[given("the facing planar sides of the grounded first and movable second occurrences are visible")]
#[given("its relationship entries are visible under both connected occurrences")]
#[given("both connected occurrence relationship entries are visible in the browser")]
#[given("the Tangent relationship is listed under Relationships")]
#[given("one occurrence's Symmetry entry is visible in the browser")]
#[given("the first geometry selector is active")]
#[given("the first solution is selected")]
fn given_precondition_ok(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
}

#[given(
    "a disposable copy of the native assembly fixture \"fixtures/cad/two-occurrences-ungrounded.oad\" is active"
)]
#[given("a disposable native assembly has an ungrounded occurrence with expanded Origin branches")]
#[given("a disposable native assembly has its Origin branch expanded")]
fn given_two_ungrounded(world: &mut ApplicationWorld) {
    stage_and_open_two_ungrounded(world);
}

#[given(
    "a disposable copy of `fixtures/cad/rigid-assembly-separated-relative-candidate.oad` is open with its relative `extrusion/extrusion-rect-8mm.opd` component available"
)]
#[given(
    "a disposable native assembly contains visible solid occurrences with selectable planar faces"
)]
#[given("a disposable native assembly contains visible solid occurrences with planar faces")]
#[given("a disposable native assembly contains a visible rectangular solid occurrence")]
fn given_rigid_separated(world: &mut ApplicationWorld) {
    stage_and_open_rigid_separated(world);
}

#[given(
    "a disposable copy of `fixtures/cad/assembly-insert-through-hole-candidate/insert-openings-relative.oad` is open with its relative `hole/hole1-through-unique-candidate.opd` component available"
)]
fn given_insert_openings(world: &mut ApplicationWorld) {
    stage_and_open_insert_openings(world);
}

#[given(
    "a disposable copy of `fixtures/cad/assembly-constraint-curved-unique-candidate/assembly.oad` is open with its native components staged at their relative paths"
)]
fn given_curved_unique(world: &mut ApplicationWorld) {
    stage_and_open_curved_unique(world);
}

#[given("a disposable native assembly reproduces the captured axis-constraint conflict state")]
#[given("a disposable native assembly reproduces the captured symmetry-constraint conflict state")]
#[given("an assembly has the captured solid-face configuration and existing relationships")]
fn given_rigid_conflict_state(world: &mut ApplicationWorld) {
    stage_and_open_rigid_separated(world);
    let doc = world.state().document.expect("active assembly");
    let browser = world.state().browser.expect("assembly browser");
    let first = browser.occurrences[0].path.clone();
    let second = browser.occurrences[1].path.clone();
    let _ = world.app().owner.browser_choice_from_gui(
        doc,
        &oblikovati_gui::GuiBrowserChoice::AddRigidRelationship { first, second },
    );
    world.pump(Vec::new());
}

#[given("a disposable native assembly has the captured conflicting relationship state")]
fn given_curved_conflict_state(world: &mut ApplicationWorld) {
    stage_and_open_curved_unique(world);
    let doc = world.state().document.expect("active assembly");
    let browser = world.state().browser.expect("assembly browser");
    let first = browser.occurrences[0].path.clone();
    let second = browser.occurrences[1].path.clone();
    world
        .app()
        .owner
        .browser_choice_from_gui(
            doc,
            &oblikovati_gui::GuiBrowserChoice::AddRigidRelationship { first, second },
        )
        .expect("add rigid relationship for conflict state");
    world.pump(Vec::new());
}

#[given("a disposable native assembly has the captured Tangent drive solver state")]
fn given_tangent_drive_state(world: &mut ApplicationWorld) {
    stage_and_open_curved_unique(world);
}

#[given(
    "a disposable native assembly reproduces the captured warning-marked Transitional constraint"
)]
fn given_warning_transitional(world: &mut ApplicationWorld) {
    stage_and_open_curved_unique(world);
    let first = first_occurrence(world);
    let second = movable_occurrence(world);
    dispatch(
        world,
        GuiAssemblyConstraintAction::SeedInconsistentTransitional {
            first_occ: first,
            second_occ: second,
        },
    );
}

#[given(
    "a disposable native assembly reproduces the captured suppressed Transitional constraint with two opening references"
)]
fn given_suppressed_transitional(world: &mut ApplicationWorld) {
    given_warning_transitional(world);
    let id = last_relationship(world).id;
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetSuppressed {
            id,
            suppressed: true,
        },
    );
}

#[given("its Edit Constraint window is open with Suppress checked")]
fn given_edit_open_suppressed(world: &mut ApplicationWorld) {
    let id = last_relationship(world).id;
    dispatch(world, GuiAssemblyConstraintAction::OpenEdit(id));
    assert!(dialog_snap(world).suppress);
}

#[given("the Place Constraint dialog is open on the Assembly tab")]
#[given("the Place Constraint dialog is open")]
#[given("the Place Constraint dialog is open on the first Assembly type")]
#[given("the Place Constraint dialog is open on the first Assembly type with zero Offset")]
#[given(
    "the Place Constraint dialog is open on the first Assembly type with zero Offset and the first solution selected"
)]
#[given("Place Constraint is open on the first Assembly type")]
fn given_place_open_default(world: &mut ApplicationWorld) {
    open_place_on(world, AssemblyConstraintTab::Assembly, 0, 0);
}

#[given("the Place Constraint dialog is open in compact form")]
fn given_place_open_compact(world: &mut ApplicationWorld) {
    open_place_on(world, AssemblyConstraintTab::Assembly, 0, 0);
    dispatch(world, GuiAssemblyConstraintAction::SetExpanded(false));
}

#[given("the Place Constraint dialog is open on the Angle type with the first solution selected")]
fn given_place_open_angle_first(world: &mut ApplicationWorld) {
    open_place_on(world, AssemblyConstraintTab::Assembly, 1, 0);
}

#[given("Place Constraint is open on the third Assembly type")]
fn given_place_open_tangent_first(world: &mut ApplicationWorld) {
    open_place_on(world, AssemblyConstraintTab::Assembly, 2, 0);
}

#[given("Place Constraint is open on the third Assembly type with its second solution selected")]
fn given_place_open_tangent_second(world: &mut ApplicationWorld) {
    open_place_on(world, AssemblyConstraintTab::Assembly, 2, 1);
}

#[given(
    "Place Constraint is open on the fourth Assembly type with its first solution selected and zero Offset"
)]
#[given("Place Constraint is open on the fourth Assembly type with the first solution selected")]
fn given_place_open_insert_first(world: &mut ApplicationWorld) {
    open_place_on(world, AssemblyConstraintTab::Assembly, 3, 0);
}

#[given("Place Constraint is open on the fifth Assembly type with the first solution selected")]
fn given_place_open_symmetry_first(world: &mut ApplicationWorld) {
    open_place_on(world, AssemblyConstraintTab::Assembly, 4, 0);
}

#[given("Place Constraint is open on the first Motion type")]
fn given_place_open_motion_first(world: &mut ApplicationWorld) {
    open_place_on(world, AssemblyConstraintTab::Motion, 0, 0);
}

#[given("Place Constraint is open on the second Motion type with its first solution selected")]
fn given_place_open_motion_second(world: &mut ApplicationWorld) {
    open_place_on(world, AssemblyConstraintTab::Motion, 1, 0);
}

#[given("Place Constraint is open on the Transitional tab with selector 1 active")]
fn given_place_open_transitional(world: &mut ApplicationWorld) {
    open_place_on(world, AssemblyConstraintTab::Transitional, 0, 0);
}

#[given("Place Constraint contains one first face and two second faces in Multiselect mode")]
fn given_place_multiselect_two_faces(world: &mut ApplicationWorld) {
    let first = first_occurrence(world);
    let second = movable_occurrence(world);
    open_place_on(world, AssemblyConstraintTab::Assembly, 0, 0);
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(planar_face(&first, "Face:1", 0.0, 1.0)),
    );
    dispatch(world, GuiAssemblyConstraintAction::SetMultiselect(true));
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(planar_face(&second, "Face:2", 30.0, -1.0)),
    );
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(planar_face(&second, "Face:3", 60.0, -1.0)),
    );
}

#[given("a planar face has been accepted as the first reference")]
fn given_planar_face_first_ref(world: &mut ApplicationWorld) {
    let first = first_occurrence(world);
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(planar_face(&first, "Face:1", 0.0, 1.0)),
    );
}

#[given(
    "the user creates a zero-offset Flush between the assembly YZ plane and the movable second occurrence's YZ plane"
)]
fn given_create_zero_flush(world: &mut ApplicationWorld) {
    create_origin_constraint(world, 0, 1, "YZ Plane", "0.000 mm");
}

#[given(
    "the user creates a zero-offset Mate between the assembly XZ plane and the movable second occurrence's XZ plane"
)]
fn given_create_zero_mate(world: &mut ApplicationWorld) {
    create_origin_constraint(world, 0, 0, "XZ Plane", "0.000 mm");
}

#[given(
    "the user creates a 15 mm Flush between the assembly YZ plane and that occurrence's YZ plane"
)]
fn given_create_15mm_flush(world: &mut ApplicationWorld) {
    create_origin_constraint(world, 0, 1, "YZ Plane", "15 mm");
}

#[given(
    "the user creates an unsuppressed Flush with a 5 mm offset between the assembly YZ plane and the movable second occurrence's YZ plane"
)]
#[given(
    "the user creates an active Flush with a 5 mm offset between the assembly YZ plane and the movable second occurrence's YZ plane"
)]
fn given_create_5mm_flush(world: &mut ApplicationWorld) {
    create_origin_constraint(world, 0, 1, "YZ Plane", "5 mm");
}

#[given("the user suppresses both relationships")]
fn given_suppress_both(world: &mut ApplicationWorld) {
    let ids: Vec<u64> = ac_state(world).relationships.iter().map(|r| r.id).collect();
    for id in ids {
        dispatch(
            world,
            GuiAssemblyConstraintAction::SetSuppressed {
                id,
                suppressed: true,
            },
        );
    }
}

#[given("the Drive dialog is open with Start 5 mm, End 15 mm and Start/End repetition")]
fn given_drive_open_5_15(world: &mut ApplicationWorld) {
    let id = last_relationship(world).id;
    dispatch(world, GuiAssemblyConstraintAction::OpenDrive(id));
}

#[given(
    "the user creates an Insert between the opening edges of Bore:1 and Bore:2 with the first solution and zero offset"
)]
fn given_create_insert_sol1_zero(world: &mut ApplicationWorld) {
    open_place_on(world, AssemblyConstraintTab::Assembly, 3, 0);
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(circular_edge("Bore:1", "Opening:1")),
    );
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(circular_edge("Bore:2", "Opening:2")),
    );
    dispatch(world, GuiAssemblyConstraintAction::Accept);
}

#[given(
    "the user creates an Insert between the opening edges of Bore:1 and Bore:2 with the second solution and a 5 mm offset"
)]
#[given(
    "the user creates an unsuppressed Insert between the opening edges of Bore:1 and Bore:2 with the second solution and a 5 mm offset"
)]
fn given_create_insert_sol2_5mm(world: &mut ApplicationWorld) {
    open_place_on(world, AssemblyConstraintTab::Assembly, 3, 1);
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(circular_edge("Bore:1", "Opening:1")),
    );
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(circular_edge("Bore:2", "Opening:2")),
    );
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetValueText("5 mm".into()),
    );
    dispatch(world, GuiAssemblyConstraintAction::Accept);
}

#[given(
    "the user creates a Tangent between the Component:2 curved face and a Component:1 planar face using the second solution and zero offset"
)]
#[given("it contains a Tangent relationship using its second solution and zero offset")]
fn given_create_tangent_zero(world: &mut ApplicationWorld) {
    open_place_on(world, AssemblyConstraintTab::Assembly, 2, 1);
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(curved_face("Component:2", "Cylinder:1")),
    );
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(planar_face("Component:1", "Face:1", 0.0, 1.0)),
    );
    dispatch(world, GuiAssemblyConstraintAction::Accept);
    if ac_state(world).conflict.is_some() {
        dispatch(
            world,
            GuiAssemblyConstraintAction::ConflictChoice(oblikovati_gui::GuiConflictChoice::Accept),
        );
    }
}

#[given(
    "the user creates a Tangent between the Component:2 curved face and a Component:1 planar face using the second solution and a 5 mm offset"
)]
#[given(
    "the user creates an unsuppressed Tangent between the Component:2 curved face and a Component:1 planar face using the second solution and a 5 mm offset"
)]
#[given("its Tangent relationship has a 5 mm offset")]
fn given_create_tangent_5mm(world: &mut ApplicationWorld) {
    open_place_on(world, AssemblyConstraintTab::Assembly, 2, 1);
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(curved_face("Component:2", "Cylinder:1")),
    );
    dispatch(
        world,
        GuiAssemblyConstraintAction::PickReference(planar_face("Component:1", "Face:1", 0.0, 1.0)),
    );
    dispatch(
        world,
        GuiAssemblyConstraintAction::SetValueText("5 mm".into()),
    );
    dispatch(world, GuiAssemblyConstraintAction::Accept);
}
