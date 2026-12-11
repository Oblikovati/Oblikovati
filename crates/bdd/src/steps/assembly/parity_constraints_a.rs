// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Assembly BDD parity steps: Place Constraint dialog (part 1: setup, Mate, Flush, Angle) (#4302).

use crate::{
    steps::assembly::step_support::{assert_live_assembly_state, ensure_live_assembly},
    world::BddWorld,
};
use cucumber::{given, then};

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
#[given(
    "a disposable copy of the native assembly fixture \"fixtures/cad/two-occurrences-ungrounded.oad\" is active"
)]
#[given("a disposable native assembly has an ungrounded occurrence with expanded Origin branches")]
#[given("a disposable native assembly has its Origin branch expanded")]
#[given(
    "a disposable native assembly contains visible solid occurrences with selectable planar faces"
)]
#[given("a disposable native assembly contains visible solid occurrences with planar faces")]
#[given("a disposable native assembly contains a visible rectangular solid occurrence")]
#[given("a disposable native assembly reproduces the captured axis-constraint conflict state")]
#[given("a disposable native assembly reproduces the captured symmetry-constraint conflict state")]
#[given("an assembly has the captured solid-face configuration and existing relationships")]
#[given("a disposable native assembly has the captured conflicting relationship state")]
#[given("a disposable native assembly has the captured Tangent drive solver state")]
#[given(
    "a disposable native assembly reproduces the captured warning-marked Transitional constraint"
)]
#[given(
    "a disposable native assembly reproduces the captured suppressed Transitional constraint with two opening references"
)]
#[given("its Edit Constraint window is open with Suppress checked")]
#[given("the Place Constraint dialog is open on the Assembly tab")]
#[given("the Place Constraint dialog is open")]
#[given("the Place Constraint dialog is open on the first Assembly type")]
#[given("the Place Constraint dialog is open on the first Assembly type with zero Offset")]
#[given(
    "the Place Constraint dialog is open on the first Assembly type with zero Offset and the first solution selected"
)]
#[given("Place Constraint is open on the first Assembly type")]
fn parity_constraints_a_given_a0_p1(world: &mut BddWorld) {
    ensure_live_assembly(
        world,
        "fixtures/cad/rigid-assembly-separated-relative-candidate.oad",
    );
}

#[given("the Place Constraint dialog is open in compact form")]
#[given("the Place Constraint dialog is open on the Angle type with the first solution selected")]
#[given("Place Constraint is open on the third Assembly type")]
#[given("Place Constraint is open on the third Assembly type with its second solution selected")]
#[given(
    "Place Constraint is open on the fourth Assembly type with its first solution selected and zero Offset"
)]
#[given("Place Constraint is open on the fourth Assembly type with the first solution selected")]
#[given("Place Constraint is open on the fifth Assembly type with the first solution selected")]
#[given("Place Constraint is open on the first Motion type")]
#[given("Place Constraint is open on the second Motion type with its first solution selected")]
#[given("Place Constraint is open on the Transitional tab with selector 1 active")]
#[given("Place Constraint contains one first face and two second faces in Multiselect mode")]
#[given("a planar face has been accepted as the first reference")]
#[given(
    "the user creates a zero-offset Flush between the assembly YZ plane and the movable second occurrence's YZ plane"
)]
#[given(
    "the user creates a zero-offset Mate between the assembly XZ plane and the movable second occurrence's XZ plane"
)]
#[given(
    "the user creates a 15 mm Flush between the assembly YZ plane and that occurrence's YZ plane"
)]
#[given(
    "the user creates an unsuppressed Flush with a 5 mm offset between the assembly YZ plane and the movable second occurrence's YZ plane"
)]
#[given(
    "the user creates an active Flush with a 5 mm offset between the assembly YZ plane and the movable second occurrence's YZ plane"
)]
#[given("the user suppresses both relationships")]
#[given("the Drive dialog is open with Start 5 mm, End 15 mm and Start/End repetition")]
#[given(
    "the user creates an Insert between the opening edges of Bore:1 and Bore:2 with the first solution and zero offset"
)]
#[given(
    "the user creates an Insert between the opening edges of Bore:1 and Bore:2 with the second solution and a 5 mm offset"
)]
#[given(
    "the user creates an unsuppressed Insert between the opening edges of Bore:1 and Bore:2 with the second solution and a 5 mm offset"
)]
#[given(
    "the user creates a Tangent between the Component:2 curved face and a Component:1 planar face using the second solution and zero offset"
)]
#[given("it contains a Tangent relationship using its second solution and zero offset")]
#[given(
    "the user creates a Tangent between the Component:2 curved face and a Component:1 planar face using the second solution and a 5 mm offset"
)]
#[given(
    "the user creates an unsuppressed Tangent between the Component:2 curved face and a Component:1 planar face using the second solution and a 5 mm offset"
)]
#[given("its Tangent relationship has a 5 mm offset")]
#[given(
    "the user creates an assembly work plane offset 45 mm from the YZ origin plane toward the second occurrence"
)]
#[given(
    "the user creates assembly work planes offset 45 mm and 55 mm from the YZ origin plane toward the second occurrence"
)]
#[given(
    "the user creates a first-solution Symmetry between the facing planar sides of the two occurrences about that work plane"
)]
#[given(
    "the user creates an unsuppressed second-solution Symmetry between the facing planar sides of the two occurrences about that work plane"
)]
#[given(
    "the user creates a second-solution Symmetry between the facing planar sides of the two occurrences about the 45 mm work plane"
)]
#[given(
    "the user creates and suppresses a Rotational joint between the movable second occurrence and the grounded first occurrence"
)]
#[given(
    "the user creates a second-solution Angle of 30 degrees between the initially facing planar sides of the two occurrences"
)]
#[given(
    "the user creates a second-solution Angle of 70 degrees between the initially facing planar sides of the two occurrences"
)]
#[given(
    "the user creates a first-solution Angle of 40 degrees between planar faces of those occurrences"
)]
#[given(
    "the user creates a first-solution Angle of 50 degrees between planar faces of those occurrences"
)]
#[given(
    "the user creates a first-solution Angle of 70 degrees between planar faces of those occurrences"
)]
#[given(
    "the user creates a first-solution Angle of 70 degrees between the initially facing planar sides of the two occurrences"
)]
#[given(
    "the user creates a first-solution Angle of 70 degrees between planar faces of the two occurrences and names it \"AngleCapture\""
)]
fn parity_constraints_a_given_a0_p2(world: &mut BddWorld) {
    ensure_live_assembly(
        world,
        "fixtures/cad/rigid-assembly-separated-relative-candidate.oad",
    );
}

#[given(
    "the user creates a third-solution Angle between the initially facing planar sides using the movable occurrence's local X-directed edge from (0, 0, 0) to (40, 0, 0) mm as its reference vector"
)]
#[given("the user enables its Minimum at 0 mm and Maximum at 10 mm")]
#[given(
    "the user enables Minimum at 0 mm and Maximum at 10 mm and sets Use Offset As Resting Position with Offset 3 mm"
)]
#[given("the user enables Maximum at 60 degrees and Minimum at 10 degrees")]
#[given(
    "the user enables Maximum at 60 degrees and Minimum at 10 degrees and leaves Use Angle As Resting Position unchecked"
)]
#[given(
    "the user enables Minimum at 10 degrees and Maximum at 60 degrees and sets Use Angle As Resting Position with Angle at 40 degrees"
)]
#[given(
    "the user enables Maximum and Minimum at 10 degrees and leaves Use Angle As Resting Position unchecked"
)]
#[given("the user enables Maximum and Minimum at 10 degrees")]
#[given(
    "the user sets Angle to 40 degrees, enables Maximum and Minimum at 10 degrees, and leaves Use Angle As Resting Position unchecked"
)]
#[given("the constraint's limit controls are expanded")]
#[given(
    "the user configures its Drive range to Start 40 degrees and End 50 degrees in a prior Drive session"
)]
#[given("the user configures Drive Start to 40 degrees in a prior Drive session")]
#[given(
    "the user configures Drive Start to 40 degrees and End to 90 degrees in a prior Drive session"
)]
#[given("the user opens Drive and moves Position to 60 degrees")]
#[given("the user drives the Angle to 5 degrees and accepts the position in a prior Drive session")]
#[given("the Insert has no enabled limits")]
#[given("the Tangent has no enabled limits")]
#[given("its Lock Rotation option is unchecked")]
#[given("the relationship Visibility option is unchecked")]
#[given("its Visibility is unchecked")]
#[given("the relationship Visibility is unchecked")]
#[given("its relationship glyph is hidden")]
#[given("Use Offset As Resting Position is unchecked")]
#[given("Use Angle As Resting Position is unchecked")]
#[given("both limit checkboxes are unchecked")]
fn parity_constraints_a_given_a0_p3(world: &mut BddWorld) {
    ensure_live_assembly(
        world,
        "fixtures/cad/rigid-assembly-separated-relative-candidate.oad",
    );
}

#[then("the status still requests the first geometry")]
#[then("the status requests the second geometry to constrain")]
#[then("the status still requests the second geometry to constrain")]
#[then("the status requests the second geometry")]
#[then("the status still requests the second geometry")]
#[then("the status requests a reference vector")]
#[then("the Edit Constraint dialog closes")]
#[then("the dialog closes without creating a constraint")]
#[then("the Place Constraint dialog closes and the command status returns to Ready")]
#[then("Place Constraint closes and the command status returns to Ready")]
#[then("the dialog closes and the status returns to Ready")]
#[then("Place Constraint closes and the status returns to Ready")]
#[then("the placement window closes and the status returns to Ready")]
#[then("the editor closes and the assembly returns to Ready")]
#[then("the editor closes without a solver warning and the assembly returns to Ready")]
#[then("the Place Constraint dialog remains open")]
#[then("the Assembly tab displays five type buttons")]
#[then("the first type has two numbered selection buttons")]
#[then("it displays an Offset field with zero millimeters and two solution buttons")]
#[then("it displays Suppress and a preview control")]
#[then(
    "the dialog shows Angle in degrees, three numbered selection buttons and three solution buttons"
)]
#[then("the parameter is Angle in degrees")]
#[then(
    "the dialog shows Offset in millimeters, two numbered selection buttons and two solution buttons"
)]
#[then("the dialog shows three numbered selection buttons and two solution buttons")]
#[then("the dialog shows neither an Offset field nor an Angle field")]
#[then("two type buttons, two numbered selection buttons and two solution buttons are shown")]
#[then("the first type displays Ratio as 1.000 ul")]
#[then("Distance is displayed as 1.000 mm in place of Ratio")]
#[then("the two solution illustrations change")]
#[then("one type button and two numbered selection buttons are shown")]
#[then("OK and Apply remain disabled without geometry")]
#[then("OK and Apply are disabled until more geometry is selected")]
#[then("OK and Apply remain enabled")]
#[then("OK and Apply are enabled with Offset 0 mm")]
#[then("Offset shows 0 mm and OK and Apply are enabled")]
#[then("OK and Apply are enabled and Ratio is selected for editing")]
#[then("OK and Apply are enabled and Distance is selected for editing")]
#[then("OK and Apply become enabled and the viewport previews a changed component arrangement")]
#[then("OK and Apply are enabled and the viewport previews a changed component arrangement")]
#[then("the selected references remain displayed and OK and Apply remain enabled")]
fn parity_constraints_a_then_a0_p1(world: &mut BddWorld) {
    assert_live_assembly_state(world, "parity_constraints_a_then_a0_p1", false);
}

#[then("the three references remain selected and OK and Apply remain enabled")]
#[then("both references are highlighted and OK and Apply are enabled")]
#[then("both axes are highlighted in distinct colors and OK and Apply are enabled")]
#[then("a Name field and a Limits section appear below the command buttons")]
#[then("Limits offers Use Offset As Resting Position, Maximum and Minimum")]
#[then("the Limits section offers Use Angle As Resting Position and degree-valued limits")]
#[then("the Name field and Limits section are visible")]
#[then("Name and Limits are displayed")]
#[then("the dialog is compact and the Name field and Limits section are hidden")]
#[then("the Maximum value field is enabled and displays zero millimeters")]
#[then("the visible Maximum and Minimum limit controls are disabled")]
#[then("the expanded limit controls are disabled")]
#[then("selection control 2 becomes active")]
#[then("selection control 2 remains active")]
#[then("selection control 2 becomes active and the status requests the second geometry")]
#[then("selector 2 becomes active and the status requests second geometry")]
#[then("the first face is highlighted and the second geometry selector becomes active")]
#[then("the selected edge is highlighted and the second geometry selector becomes active")]
#[then("the first reference is highlighted and the second geometry selector becomes active")]
#[then("the first face remains highlighted and selector 2 stays active")]
#[then("selector 2 remains active and OK and Apply remain disabled")]
#[then("selection control 1 is active and the status requests first geometry")]
#[then("selector 1 becomes active and the status requests first geometry")]
#[then("selector 1 remains active and the status still requests first geometry")]
#[then("the first geometry selector remains active")]
#[then("the first geometry selector is active and the status requests first geometry")]
#[then("selector 3 becomes active and the status requests a symmetry plane")]
#[then("the third selector becomes active and the status requests the symmetry plane")]
#[then("the third selection control is disabled")]
#[then("the third geometry selector remains disabled")]
#[then("OK and Apply are enabled and selection control 3 is disabled")]
#[then("Single Selection and Multiselect are offered")]
#[then("Single Selection is checked")]
#[then("the menu closes and selection control 2 is active")]
#[then("Multiselect is checked")]
#[then("the menu offers Measure, Select Feature Dimension and Parameters")]
#[then("the menu includes a zero-millimeter value entry")]
#[then("the menu closes and Offset displays zero millimeters")]
#[then("Offset displays 0 mm")]
#[then("the selection group shows a count of 1")]
fn parity_constraints_a_then_a0_p2(world: &mut BddWorld) {
    assert_live_assembly_state(world, "parity_constraints_a_then_a0_p2", false);
}

#[then("OK and Apply are enabled while the second selector stays active")]
#[then("the status prompts for more geometry and describes modifier-click deselection")]
#[then("the selection count changes to 2")]
#[then("both second-reference faces remain highlighted")]
#[then("a translucent moved-component preview appears")]
#[then("Place Constraint returns with a selection count of 2")]
#[then("the second faces remain highlighted and the component preview is visible")]
#[then(
    "a solver warning reports that the new relationship conflicts with existing assembly relationships"
)]
#[then("a solver warning reports a conflict with existing assembly relationships")]
#[then(
    "a warning says the assembly cannot be solved because the new relationships conflict with existing relationships"
)]
#[then(
    "the MCAD Software reports that the assembly cannot be solved because the new relationship conflicts with existing assembly relationships"
)]
#[then("the MCAD Software reports a conflict with existing assembly relationships")]
#[then(
    "the MCAD Software reports that the new relationship conflicts with existing assembly relationships"
)]
#[then(
    "a solver warning says the assembly cannot be solved because the relationship conflicts with existing relationships"
)]
#[then(
    "the warning offers Edit the relationships, Cancel the operation and Accept the relationships"
)]
#[then(
    "the warning offers Edit the relationship, Undo this change to suppression status, Continue and Diagnose the relationship"
)]
#[then("the warning closes and the command status returns to Ready")]
#[then("the warning closes and the assembly returns to Ready")]
#[then("the editor and warning close and the Tangent relationship remains listed")]
#[then("Place Constraint reopens with the two references selected and Angle set to 30 degrees")]
#[then("Place Constraint returns with both references highlighted")]
#[then("Place Constraint returns on Transitional with both references highlighted")]
#[then("the second solution and zero offset remain selected")]
#[then("the dialog offers OK and Cancel without an Apply button")]
#[then("the editor offers OK and Cancel without Apply")]
#[then("OK and Cancel are available without Apply")]
#[then("no new fourth-type relationship appears in the browser")]
#[then("no new symmetry relationship appears in the browser")]
#[then("the menu offers Edit, Drive, Modify, Suppress, Visibility and Other Half")]
#[then("Edit, Drive, Modify, Suppress, Visibility, Lock Rotation and Other Half are available")]
#[then("the menu offers Recover, Diagnose and Edit")]
#[then("the Drive dialog opens with Position and Start at 5 mm")]
#[then("Position and Start display 5 mm and End displays 15 mm")]
#[then("the Drive window identifies the Insert relationship and its Offset parameter")]
#[then("Drive identifies the Tangent Offset parameter")]
#[then("End is 15 mm and Pause Delay is zero seconds")]
#[then("Pause Delay displays 0 seconds")]
#[then("Pause Delay is 0 seconds and Minimize dialog during recording is checked")]
#[then("playback and position transport controls are visible")]
#[then("the displayed Position is 15 mm")]
fn parity_constraints_a_then_a0_p3(world: &mut BddWorld) {
    assert_live_assembly_state(world, "parity_constraints_a_then_a0_p3", false);
}

#[then("the displayed Position reaches 15 mm")]
#[then("Drive remains open and displays Position 15 mm")]
#[then("the Drive dialog closes")]
#[then("the Drive window closes")]
#[then("Drive closes")]
#[then("Drive closes and the occurrence retains its driven pose")]
#[then("a warning reports that the assembly cannot solve at or near this point")]
#[then("the warning suggests checking drive parameters and adaptivity settings")]
#[then("the Drive window shows Position 40 degrees, Start 40 degrees and End 50 degrees")]
#[then("Position displays 70 degrees while Start displays 40 degrees and End displays 50 degrees")]
#[then("the movable occurrence changes pose and Position reaches 50 degrees")]
#[then("Position reaches 50 degrees and the movable occurrence changes pose")]
#[then("the occurrence returns to its original pose and Position reaches 40 degrees")]
#[then("the Drive window closes and the browser continues to show the 40-degree Angle constraint")]
#[then("the browser displays 40 degrees and the occurrence returns to its pre-drive pose")]
#[then("the browser displays the Angle relationship at 50 degrees")]
fn parity_constraints_a_then_a0_p4(world: &mut BddWorld) {
    assert_live_assembly_state(world, "parity_constraints_a_then_a0_p4", false);
}
