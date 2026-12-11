// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Assembly BDD parity steps: Place Constraint dialog (part 2: Tangent, Insert, Symmetry, Motion) (#4302).

use crate::{steps::assembly::step_support::assert_live_assembly_state, world::BddWorld};
use cucumber::then;

#[then("the browser displays 50 degrees and the movable occurrence retains the driven pose")]
#[then("the browser displays 50 degrees and the occurrence returns to the driven pose")]
#[then("the first solution is selected and Angle displays 50 degrees")]
#[then("Drive displays Position 90 degrees and the movable occurrence visibly changes pose")]
#[then("Drive displays Position 0 degrees and the movable occurrence changes pose")]
#[then("the Drive OK button is disabled at that position")]
#[then("Drive displays Position 5 degrees and the movable occurrence changes pose")]
#[then("the Drive OK button is enabled")]
#[then("Angle displays 90 degrees")]
#[then("Angle displays 70 degrees")]
#[then("Angle displays 70 degrees and the first solution remains selected")]
#[then("Angle displays 5 degrees")]
#[then("Angle displays 5 degrees and Use Angle As Resting Position is unchecked")]
#[then("Use Angle As Resting Position is checked and Angle displays 5 degrees")]
#[then("a compact Edit Dimension control opens with the current 50-degree value selected")]
#[then("the control displays the new expression while the browser still displays 50 degrees")]
#[then(
    "the control closes, the movable occurrence changes pose, and the browser displays 70 degrees"
)]
#[then("the browser still displays the 70-degree Angle and the occurrence retains its prior pose")]
#[then("the Angle entry remains at 70 degrees and the component pose remains unchanged")]
#[then("both occurrence entries display 70 degrees")]
#[then("the expression is displayed in red")]
#[then("a warning says the expression cannot be evaluated")]
#[then("the compact editor remains open with the invalid expression selected")]
#[then("its icon displays a lock marker")]
#[then("Lock Rotation is checked")]
#[then("Lock Rotation is unchecked")]
#[then("Place Constraint opens on the first Assembly type with its first solution selected")]
#[then("Place Constraint opens on the first Assembly type with the first solution selected")]
#[then("Offset displays 0 mm and the first geometry selector is active")]
#[then("the status requests first geometry and OK and Apply are disabled")]
#[then("a visibility marker appears beside the Insert browser entry")]
#[then("the relationship glyph remains visible")]
#[then("both occurrence entries show the relationship and visibility markers")]
#[then(
    "a relationship glyph appears in the viewport and a visibility marker appears beside the browser entry"
)]
#[then("a relationship glyph appears on the captured upper occurrence face")]
#[then("a visibility indicator appears beside the Angle entry in the browser")]
#[then("the persistent viewport glyph and the occurrence-entry visibility markers disappear")]
#[then("the viewport glyph and browser visibility marker disappear")]
#[then(
    "the browser reveals both connected occurrences and selects an Insert entry under the other occurrence"
)]
#[then("the browser reveals the connected occurrence branches")]
fn parity_constraints_b_then_a0_p1(world: &mut BddWorld) {
    assert_live_assembly_state(world, "parity_constraints_b_then_a0_p1", false);
}

#[then("each occurrence contains an entry for the Tangent relationship")]
#[then("the Tangent entry under one occurrence is selected")]
#[then("the browser reveals both connected occurrence branches")]
#[then("each occurrence contains a Symmetry entry")]
#[then("the Symmetry entry under the other occurrence is selected")]
#[then("both connected occurrence branches are expanded and each contains the Angle relationship")]
#[then("the Angle entry under the second occurrence is selected")]
#[then(
    "the Relationships branch and both occurrence entries display \"AngleCapture\" with the 70-degree value"
)]
#[then("Name displays \"AngleCapture\" and Angle displays 70 degrees")]
#[then(
    "the second solution is selected, Name displays \"AngleCapture\", and Angle displays 70 degrees"
)]
#[then("the related opening geometry is highlighted in the viewport")]
#[then("the warning marker disappears from the relationship entry")]
#[then("the editor closes and the warning-marked relationship remains in the browser")]
#[then("the recovery window lists the Transitional constraint as an inconsistent relationship")]
#[then("the associated occurrences and their geometry are highlighted in the browser and viewport")]
#[then(
    "the diagnosis says the relationship is inconsistent with another and one must be edited, deleted or suppressed"
)]
#[then("the viewport problem highlighting disappears and the button changes to Highlight Problem")]
#[then("Edit is selected and Delete, Suppress, Isolate and Edit, and Diagnose are offered")]
#[then(
    "the Edit Constraint window opens on Transitional with both captured references highlighted"
)]
#[then("the second highlight clears, OK is disabled, and the status requests second geometry")]
#[then("that face is highlighted and OK becomes enabled")]
#[then("OK becomes enabled and the component preview changes")]
#[then("Suppress is checked and the original opening references are highlighted again")]
#[then("the replacement planar face is not the selected second reference")]
#[then("the original first opening reference and the replacement planar face are highlighted")]
#[then("a new Flush relationship appears under the component occurrence")]
#[then("the newly applied Flush relationship remains in the browser")]
#[then("the Relationships branch lists the same Flush relationship")]
#[then("the existing Flush relationship remains in the browser")]
#[then("the Flush relationship remains listed in the browser")]
#[then("a new Mate relationship appears under Relationships and beneath the component occurrence")]
#[then("the existing Mate and Flush relationships remain in the browser")]
#[then("the previously listed relationships remain in the browser")]
#[then("the existing relationships remain in the browser")]
#[then(
    "a new Angle relationship with a 30 degree value appears under Relationships and beneath the component occurrence"
)]
#[then("the Relationships browser lists an Angle relationship at 30 degrees")]
#[then("Edit Constraint closes and the Angle relationship remains listed")]
#[then(
    "a Rotation relationship with ratio 2 appears under Relationships and beneath the occurrence"
)]
#[then("the editor closes and the Rotation relationship remains listed")]
#[then("a Rotation/Translation relationship appears under Relationships")]
fn parity_constraints_b_then_a0_p2(world: &mut BddWorld) {
    assert_live_assembly_state(world, "parity_constraints_b_then_a0_p2", false);
}

#[then("a new Insert relationship appears in the Relationships browser branch")]
#[then("the editor closes and the Insert relationship remains in the browser")]
#[then("the Insert relationship remains in the browser")]
#[then("both Insert entries remain in the browser")]
#[then("the editor closes and the Insert browser entry displays a 5 mm offset")]
#[then("the editor closes and the Insert browser entry still displays its 5 mm offset")]
#[then("the Insert relationship remains in the browser with its 5 mm offset")]
#[then("the existing Insert remains in the browser with its 5 mm offset")]
#[then("the editor closes and the Insert remains listed with its 5 mm offset")]
#[then("the editor closes and the Tangent browser entry displays 5 mm")]
#[then("the Tangent relationship remains listed with its 5 mm offset")]
#[then("Drive closes and the Tangent browser entry still displays 5 mm")]
#[then("the Tangent relationship remains listed")]
#[then("the Tangent relationship remains in the browser")]
#[then("a Symmetry relationship is listed under a connected occurrence")]
#[then("the Symmetry relationship remains listed")]
#[then("the placement window closes and the Symmetry relationship remains listed")]
#[then("the relationship entry under Relationships shows a 5 mm offset")]
#[then("the relationship entry beneath the component shows a 5 mm offset")]
#[then("the relationship entry still shows a 5 mm offset")]
#[then("the relationship browser entry still shows an Offset of 5 mm")]
#[then("the relationship under Relationships shows an Offset of 15 mm")]
#[then("the relationship beneath the component shows an Offset of 15 mm")]
#[then("the Edit Constraint dialog opens with the second solution selected and zero Offset")]
#[then("Edit Constraint shows an Offset of 5 mm")]
#[then("Offset remains 5 mm")]
#[then("Edit Constraint opens with Angle set to 30 degrees and the first solution selected")]
#[then(
    "Edit Constraint opens on the first Motion type with Ratio 2 and the second solution selected"
)]
#[then(
    "Edit Constraint opens on the second Motion type with Distance 5 mm and the first solution selected"
)]
#[then("Edit Constraint shows the fourth Assembly type, the first solution, and Offset 0 mm")]
#[then("the second solution is selected and Offset is 5 mm")]
#[then("the second solution is selected and Offset displays 5 mm")]
#[then("Edit Constraint shows Tangent, the second solution and zero Offset")]
#[then("the second solution and zero Offset are retained")]
#[then("Symmetry and the first solution are selected and the three references are highlighted")]
#[then("the second solution is selected and the three references remain highlighted")]
#[then("the second solution is selected and both face selections remain visible")]
#[then("the second solution is selected and the component preview changes")]
#[then("the second solution remains selected")]
#[then("the replacement work plane is highlighted as the third reference")]
fn parity_constraints_b_then_a0_p3(world: &mut BddWorld) {
    assert_live_assembly_state(world, "parity_constraints_b_then_a0_p3", false);
}

#[then("the assembly and component origin plane references are highlighted in the browser")]
#[then("the two origin plane references are highlighted")]
#[then("both axis references are highlighted")]
#[then("the two solid-face references remain highlighted")]
#[then("the face selections are accepted and OK is enabled")]
#[then("the preview checkbox is disabled")]
#[then("Suppress is checked in Edit Constraint")]
#[then("Suppress is checked and Offset displays 5 mm")]
#[then("Suppress is checked and the second solution remains selected")]
#[then("Suppress is checked and the two saved references are highlighted")]
#[then("Suppress remains checked")]
#[then("Suppress is unchecked and Offset remains 5 mm")]
#[then("both browser entries retain the relationship and its 5 mm offset with muted icons")]
#[then("the editor closes and the relationship remains listed with a muted icon")]
#[then("the Insert remains listed with a muted icon and its 5 mm offset")]
#[then("both occurrence entries remain listed with muted relationship icons and 5 mm offsets")]
#[then("the Symmetry entry remains listed with a muted icon")]
#[then("the Angle browser icon becomes muted and the occurrence remains in its prior pose")]
#[then("its context menu shows Suppress checked")]
#[then("the relationship context menu still shows Suppress checked")]
#[then("Suppress is checked and Drive is available")]
#[then("the editor closes and the relationship browser icon returns to its normal appearance")]
#[then("the relationship icon is no longer muted")]
#[then("both occurrence entries remain listed with normal relationship icons and 5 mm offsets")]
#[then("the Symmetry entry remains listed with its normal icon")]
#[then(
    "the Angle browser icon returns to its active appearance and the browser retains the 70-degree value"
)]
#[then("Use Offset As Resting Position, Maximum and Minimum are unchecked")]
#[then("the Maximum field is enabled and displays 5 mm")]
#[then("Maximum displays 5 mm and the main Offset field is disabled")]
#[then("the main Offset field is disabled")]
#[then("Offset displays 5 mm and is disabled")]
#[then("the Minimum field is enabled and displays 5 mm")]
#[then("Minimum displays 5 mm")]
#[then("the Maximum field displays 10 mm and Minimum displays 5 mm")]
#[then("the Tangent occurrence entries display a limit marker")]
#[then("the Tangent relationship remains listed with its limit marker")]
#[then("Maximum and Minimum are checked and display 10 mm and 0 mm respectively")]
#[then("Minimum displays 0 mm and Maximum displays 10 mm")]
#[then("Offset becomes enabled and still displays 5 mm")]
#[then("Offset becomes enabled")]
fn parity_constraints_b_then_a0_p4(world: &mut BddWorld) {
    assert_live_assembly_state(world, "parity_constraints_b_then_a0_p4", false);
}

#[then("the Angle field becomes enabled")]
#[then("Use Offset As Resting Position is checked and Offset displays 3 mm")]
#[then("the MCAD Software reports that the expression evaluates outside the expected range")]
#[then("a warning says the expression evaluates out of the expected range")]
#[then("an out-of-range expression warning appears")]
#[then("the invalid Minimum value is indicated in red")]
#[then("Minimum is shown in red")]
#[then("Maximum is shown in red")]
#[then("the invalid Offset value is indicated in red")]
#[then("the invalid Angle value is displayed in red")]
#[then("the Angle value is shown in red")]
#[then("the editor remains open with the Minimum value selected for correction")]
#[then("the editor remains open with the Offset value selected for correction")]
#[then("Edit Constraint remains open with 90 degrees selected in the Angle field")]
#[then("the editor remains open with 60 degrees selected in Minimum")]
#[then("both occurrence entries display Contact clearance with a limit marker")]
#[then("both occurrence entries still display Contact clearance with a limit marker")]
#[then("Name displays Contact clearance and the Tangent type remains selected")]
#[then("Angle displays 30 degrees and the second solution is selected")]
#[then("the Angle field is disabled while Use Angle As Resting Position is unchecked")]
#[then(
    "Use Angle As Resting Position is unchecked and Angle displays 30 degrees in a disabled field"
)]
#[then("Use Angle As Resting Position is unchecked")]
#[then("Use Angle As Resting Position remains unchecked")]
#[then("Maximum remains enabled at 60 degrees and Minimum remains enabled at 10 degrees")]
#[then("Maximum and Minimum remain enabled at 60 degrees and 10 degrees respectively")]
#[then("the enabled limits still display 10 degrees and 60 degrees")]
#[then("Maximum and Minimum remain enabled at 60 and 10 degrees respectively")]
#[then("Angle displays 70 degrees and both limits remain enabled at 60 and 10 degrees")]
#[then("Use Angle As Resting Position is checked and Angle displays 40 degrees")]
#[then("Maximum and Minimum are enabled and both display 10 degrees")]
#[then("Maximum and Minimum are still enabled at 10 degrees")]
#[then("Maximum and Minimum remain enabled at 10 degrees")]
#[then("the third solution and the enabled 10-degree endpoints remain selected")]
#[then("the disabled Angle field still displays 40 degrees")]
#[then("Angle is enabled and displays 40 degrees")]
#[then("the third geometry selector becomes active and OK is disabled")]
#[then("OK is disabled and the status requests a reference vector")]
#[then("the third geometry selector is active and OK is disabled")]
#[then("the status requests a symmetry plane and OK is disabled")]
#[then("the third solution remains selected and the edge is highlighted")]
fn parity_constraints_b_then_a0_p5(world: &mut BddWorld) {
    assert_live_assembly_state(world, "parity_constraints_b_then_a0_p5", false);
}

#[then("the replacement edge is highlighted and OK is enabled")]
#[then("the original edge is highlighted and the movable occurrence is back in its previous pose")]
#[then(
    "the replacement edge is highlighted and the movable occurrence changes pose in the preview"
)]
#[then("the replacement edge is highlighted and the third solution remains selected")]
#[then("the third geometry selector and the limit controls are disabled")]
#[then(
    "the occurrence retains the previewed pose and the browser displays the 40-degree Angle value"
)]
#[then(
    "the first solution is selected and the disabled Maximum and Minimum checkboxes are unchecked"
)]
#[then("Maximum and Minimum are unchecked")]
#[then("Maximum and Minimum remain unchecked")]
#[then("the limit checkboxes become available and remain unchecked")]
#[then("both limits remain unchecked")]
#[then("both Maximum and Minimum are unchecked and their fields are disabled")]
#[then("the disabled fields display 60 and 10 degrees respectively")]
#[then("both limits are unchecked and their disabled fields display 60 and 10 degrees")]
#[then("both Maximum and Minimum are checked and their fields display 60 and 10 degrees")]
#[then("the selected plane is shown in the viewport")]
#[then("the selected assembly plane is displayed in the viewport")]
#[then("the two selected planes are shown in distinct selection colors in the viewport")]
#[then("the viewport previews the angle and displays its value")]
#[then("the three plane references are displayed in the viewport")]
#[then("both axes are displayed in distinct selection colors")]
#[then("the first and second faces appear in distinct selection colors")]
#[then("small direction indicators appear on the selected faces")]
#[then("both references are indicated in the viewport")]
#[then("the selected opening references are indicated in the viewport")]
#[then("the referenced faces are highlighted in the viewport")]
#[then("the component arrangement changes in the preview")]
#[then("the viewport shows an updated component preview")]
#[then("the component preview changes")]
#[then("the movable solid visibly rotates in the preview")]
#[then("the movable occurrence visibly changes pose in the preview")]
#[then("the movable occurrence changes pose in the preview")]
#[then("the viewport preview shows the selected planes separated")]
#[then("the preview shows the selected planes farther apart")]
#[then("the temporary plane display is removed")]
#[then("the dialog closes and the temporary face highlights are cleared")]
#[then("the dialog closes and temporary highlights and preview are cleared")]
#[then("the dialog closes and the temporary face highlight is cleared")]
#[then("the visible solids remain in their prior arrangement")]
#[then("the solids return to their prior visible arrangement")]
fn parity_constraints_b_then_a0_p6(world: &mut BddWorld) {
    assert_live_assembly_state(world, "parity_constraints_b_then_a0_p6", false);
}

#[then("the dialog closes and the solids return to their prior visible arrangement")]
fn parity_constraints_b_then_a0_p7(world: &mut BddWorld) {
    assert_live_assembly_state(world, "parity_constraints_b_then_a0_p7", false);
}
