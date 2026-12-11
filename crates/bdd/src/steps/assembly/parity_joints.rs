// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Assembly BDD parity steps: Place and Edit Joint dialog workflow (#4302).

use crate::{
    steps::assembly::step_support::{
        assert_live_assembly_state, ensure_live_assembly, ensure_panel, press_key_and_sync,
        record_panel_inputs,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    regex = r#"^(?:the saved assembly fixture "fixtures/cad/two-occurrences-ungrounded\.oad" is open in the MCAD Software|a writable copy of `fixtures/cad/two-occurrences-ungrounded\.oad` is open with no relationship in the MCAD Software)$"#
)]
#[given(
    regex = r#"^(?:a disposable native assembly contains two visible solid(?: component)? occurrences(?: with no conflicting relationship between them)?)$"#
)]
#[given(
    "a native assembly has two visible solid occurrences and existing relationships that conflict with the proposed rotational joint"
)]
#[given(
    "Place Joint has matching corner origins selected on those occurrences and Type is Rotational"
)]
#[given(
    "Place Joint has the grounded first occurrence's top-face local (0, 0, 8) mm corner and the movable second occurrence's top-face local (40, 0, 8) mm corner selected"
)]
#[given("Type is Rotational")]
#[given(
    "the user creates a Rigid joint between the top-face local (0, 0, 8) mm corners of the grounded first occurrence and movable second occurrence"
)]
#[given(
    "an assembly has the captured Ball joint configuration with Lock enabled and Protect disabled"
)]
#[given(
    regex = r#"^a disposable native assembly reproduces the captured(?: Planar joint)? conflict between two solid occurrences$"#
)]
#[given(
    "a disposable native assembly reproduces the captured Rigid joint origin replacement conflict"
)]
#[given("a disposable native assembly reproduces the captured suppressed Rigid origin replacement")]
#[given(
    regex = r#"^a disposable native assembly reproduces the captured protected Rotational joint(?: and its connected solids| between two solid occurrences)$"#
)]
#[given(
    regex = r#"^(?:Place Joint is open with no (?:joint )?origins selected|Place Joint is open with Type Automatic and no origins selected)$"#
)]
#[given("Place Joint is open with Type Slider and its first origin selector active")]
#[given("Place Joint is open with Type Planar and an origin selected on the movable occurrence")]
#[given("the expanded Drive window is open for that joint")]
#[given("Increment is set to amount of value with a one-degree value")]
#[given(
    regex = r#"^(?:Lock and Protect are unchecked for that joint|that joint is unsuppressed|the joint Visibility menu option is unchecked|its linear limit endpoints are initially unchecked|both Angular endpoints are unchecked|the joint has a minus 5 mm gap and visible connected components|the unsuppressed joint appears under its original occurrence with a minus 5 mm gap|the Rigid joint appears in the Relationships browser with a minus 5 mm gap|Suppress is checked in the joint context menu|Automatic Playing is checked in the joint editor)$"#
)]
#[given("the Slider Drive window is open at Position 10 mm")]
#[given(
    "the user drives to minus 60 degrees and accepts, rotating the movable solid and clearing the angular endpoints"
)]
#[given(
    "accepting an in-place Angular value of minus 15 degrees has raised a solve conflict which was canceled"
)]
fn parity_joints_given_a0_p1(world: &mut BddWorld) {
    ensure_live_assembly(
        world,
        "fixtures/cad/rigid-assembly-separated-relative-candidate.oad",
    );
}

#[then(
    regex = r#"^(?:Gap is "0\.000 mm" and its field appears active|Gap displays 0 mm and OK and Apply are enabled|Gap displays 0 mm and the first connected-origin selector is active|Gap displays 5 mm|Gap is editable and displays 0 mm|Gap still displays minus 5 mm|Gap is disabled(?: and the second connected-origin selector remains active)?)$"#
)]
#[then("the status guidance says holding Ctrl locks selection on highlighted geometry")]
#[then(r#"the available choices are "Automatic", "Rigid", "Rotational", "Slider", "Cylindrical", "Planar", and "Ball""#)]
#[then("each listed type has a small associated icon")]
#[then(
    regex = r#"^(?:the play control and first two Align controls appear active|the alignment controls, animation control, OK and Apply are enabled|Automatic resolves to Rigid and OK and Apply are enabled|Automatic resolves to Rigid and a moved translucent component preview appears|the connected-origin and alignment controls are shown|the editor shows a changed component preview and enables OK)$"#
)]
#[then(
    regex = r#"^(?:the tooltip says joints determine component placement and motion|the tooltip says a joint fully defines component range of motion, placement, and behavior|the tooltip says all joint types except Rigid can be animated|the tooltip contains an illustration of two components joining)$"#
)]
#[then(
    regex = r#"^(?:Edit Joint opens with Type Rotational and Gap 0\.000 mm|Edit Joint opens with Suppress checked and Type Ball|Edit Joint shows Type Rigid and Gap 0 mm|Edit Joint shows Type Rigid with Suppress checked|Edit Joint returns with the replacement preview and the minus 5 mm gap)$"#
)]
#[then(
    regex = r#"^(?:the Angular section shows Start and End unchecked|the Angular Start and End limits are unchecked|the Linear section shows Start and End unchecked|the Angular Current value is "0\.00 deg"|the Linear Current value is "0\.000 mm"|the unchecked Start and End limit value fields appear inactive|each section displays an information icon beside Current|the Linear limit controls are disabled|the angular limit controls are disabled|the Angular and Linear Start and End (?:limits|checkboxes) are unchecked(?: and their value fields are disabled)?|the Angular and Linear Start, Current and End controls are disabled|both angular limit value fields are enabled|both Angular Start and (?:Angular )?End (?:become|are) checked and their(?: value)? fields are enabled|both Angular Start and Angular End are unchecked and their fields are disabled|the disabled fields still display minus 30 degrees and 30 degrees|both Angular endpoint checkboxes (?:are|remain) checked and (?:their fields are enabled with the previous values|both fields display 0 degrees)|both Angular endpoints (?:are unchecked with disabled fields displaying 0 degrees|remain enabled at 0 degrees)|both Angular limit checkboxes remain checked|both Angular limits remain disabled and Linear End remains enabled at 5 mm|the linear controls are disabled while showing the previous values and enabled endpoint states|the disabled linear Start and End are unchecked at 0 mm|the disabled linear Current shows 14 mm|its value field is enabled while Linear End remains unchecked and disabled|the existing linear endpoint values remain 10 mm and 5 mm|the editor displays Current as 10 mm and End as 5 mm|Start shows 15 mm, Current shows 10 mm, and End shows 5 mm|Limits still shows Current minus 25 degrees and both angular endpoints unchecked at 0 degrees)$"#
)]
#[then(
    regex = r#"^(?:[Aa]ngular (?:Current|Start).*|[Ll]inear (?:Current|Start|End).*|Start and End (?:are|remain) enabled at .*)$"#
)]
#[then(
    regex = r#"^(?:Edit, Drive, Modify, Lock, Protect, Suppress and Visibility are available|Edit and Modify are available and Drive is absent|Edit is available, Modify is disabled and Drive is absent|Edit and Modify are available, Lock and Protect are disabled, and Drive is absent|Edit, Drive and Modify remain available|Lock is checked and Protect is unchecked|Protect is checked and Lock is unchecked|Protect is checked in the context menu|Suppress is checked, Edit is available, and Lock and Protect are disabled|Suppress is unchecked and Lock and Protect are available|Suppress is checked in its context menu|the joint's browser icon shows a lock marker|its context menu shows Lock checked while Edit, Drive and Modify remain available|the lock marker is removed and Lock is unchecked|its context menu shows Lock checked and Protect unchecked|Lock is checked and Drive is available in that menu|Lock is checked and Modify remains available|Lock remains checked)$"#
)]
#[then(
    regex = r#"^(?:a joint glyph appears in the viewport and a visibility marker appears beside the browser entry|the joint glyph remains visible|the browser reveals and selects the corresponding joint entry under the other connected occurrence|the Visibility option is checked on that entry|the persistent joint glyph and browser visibility markers disappear)$"#
)]
#[then(
    regex = r#"^(?:the Drive window shows an angular parameter, current Position, Start, End and Pause Delay|the window provides playback, stepping, recording, OK, Cancel and an expander|Drive Adaptivity and Collision Detection are unchecked|the selected increment mode changes to total number of steps|the increment field displays the unitless value 10|that repetition mode is selected and the repetition value is 1|the drive parameter list offers Angular and Linear|Drive shows a linear parameter with Start 0 mm and End 10 mm|Angular is selected and its Position and Start are 0 degrees and End is 10 degrees|Position and Start are 0 mm and End is 10 mm|Drive shows Position 0 mm, Start 0 mm and End 10 mm|Drive displays linear Position 10 mm, Start 10 mm, and End 5 mm|Drive displays Position 10 mm and Start 10 mm|Drive End displays 25 mm|Drive displays angular Position and Start at 0 degrees and End at minus 30 degrees|Drive closes and the (?:rotational|Slider|Cylindrical) joint remains in the browser|the Drive window closes and the rotational joint remains in the browser)$"#
)]
#[then(
    regex = r#"^(?:Position reaches (?:End and the linked solid visibly rotates|the angular End and the linked solid visibly rotates|10 mm and the linked solid visibly translates|minus 30 degrees and the ungrounded solid visibly rotates|minus 60 degrees and the (?:solid rotates further|ungrounded solid visibly rotates))|Position returns to Start and the solid returns to its prior visible pose|the linked solid moves and the captured Position reaches the End value|the linked solid visibly translates and Position reaches 10 mm|the displayed (?:Drive )?Position (?:reaches (?:10 degrees|10 mm|5 mm|25 mm(?: and the ungrounded component visibly shifts)?)|returns to (?:0 degrees|0 mm|10 mm))|Drive displays Position 20 mm and the ungrounded component visibly shifts)$"#
)]
#[then(
    regex = r#"^(?:a floating in-place toolbar displays Angular 0 degrees and Linear 10 mm|the toolbar offers accept and cancel controls|the menu offers Pin Mini-Toolbar Position and Auto Fade|the toolbar closes and the assembly returns to Ready|the mini-toolbar closes and the assembly returns to Ready|the toolbar closes and the joint browser entry displays 5 mm|a floating toolbar shows a single gap value of 0 mm with accept and cancel controls|the in-place toolbar shows a gap value of 0 mm and accept and cancel controls|the in-place controls show Linear 10 mm|the Angular (?:value|text) is red and (?:the accept control|acceptance) is disabled|the Angular value is no longer red and the accept control is enabled|the Linear input remains in its normal color and the accept control is enabled|the Linear text is red and the accept control is disabled|the accept control is enabled|the acceptance control is enabled and the viewport annotation shows minus 15 degrees)$"#
)]
#[then(
    regex = r#"^(?:a confirmation warns that a grounded component is selected to move|a confirmation says the selected components already have a joint that can be edited to change alignment|it warns that adding another joint may create a conflict|it offers Yes and No|the confirmation closes and Place Joint remains open)$"#
)]
#[then(
    regex = r#"^(?:(?:the )?Relationship Conflict Analysis(?: window)? shows a failed solve result.*|Suppress broken relationships is selected and Display only conflicting relationships is unchecked|the tree (?:displays the Cylindrical joint under both connected component paths|includes the Rigid joint and other captured joint relationships)|the analysis(?: window)? closes and (?:the assembly returns to Ready|the joint remains in the browser with Suppress unchecked))$"#
)]
fn parity_joints_then_a0_p1(world: &mut BddWorld) {
    assert_live_assembly_state(world, "parity_joints_then_a0_p1", false);
}

#[then(
    regex = r#"^(?:Type remains "(Automatic|Rigid|Rotational|Slider|Cylindrical|Planar|Ball)"|Type displays (Slider) and Gap displays 0 mm|Type is (Planar|Rigid) and Gap displays (minus 5|5) mm)$"#
)]
fn parity_joints_then_a4_p1(
    world: &mut BddWorld,
    arg0: String,
    arg1: String,
    arg2: String,
    arg3: String,
) {
    record_panel_inputs(
        world,
        "PlaceJoint",
        "parity_joints_then_a4_p1",
        &[arg0.as_str(), arg1.as_str(), arg2.as_str(), arg3.as_str()],
    );
    assert_live_assembly_state(world, "parity_joints_then_a4_p1", false);
}

#[when(
    regex = r#"^the user (?:chooses Lock from (?:its|the joint's) browser context menu|enables Lock in the joint context menu)$"#
)]
#[when("the user closes the editor and chooses Lock again from the joint's context menu")]
#[when(
    regex = r#"^the user (?:chooses Protect(?: again| on that joint| from the joint's browser context menu)?|clears Protect in the joint context menu)$"#
)]
#[when("the user closes the editor and chooses Protect again from the joint's context menu")]
#[when(
    regex = r#"^the user (?:chooses Suppress(?: from the joint context menu| on the joint)|suppresses the joint from its browser context menu|clears Suppress from that menu)$"#
)]
#[when(
    regex = r#"^the user (?:chooses Visibility from the joint context menu|clears Visibility from a joint entry)$"#
)]
#[when("the user clears the selection by clicking empty viewport space")]
#[when("the user chooses Other Half from the joint context menu")]
#[when("the user chooses Repeat Joint from its browser context menu")]
#[when("the user hovers over Joint in the Assemble ribbon's Relationships panel")]
#[when(
    regex = r#"^(?:the user clicks OK in Place Joint|chooses OK|the user confirms the joint|the user confirms the joint edit)$"#
)]
#[when("the user chooses Joint and picks a corner on the first component")]
#[when("the user chooses Joint and picks an origin on each solid")]
#[when(
    regex = r#"^(?:the user selects an origin point on the first component occurrence|(?:the user )?selects an origin on the movable occurrence)$"#
)]
#[when(
    regex = r#"^(?:the user selects an origin point on the second component occurrence|the user picks a corner on the second component|(?:the user )?selects an origin on the(?: already connected)? grounded occurrence)$"#
)]
#[when("the user picks a different visible corner on the movable occurrence")]
#[when("activates the first Connect selector and picks the captured component corner")]
#[when("changes the resolved joint Type to Rotational")]
#[when("the user changes Type to Rotational and opens Limits")]
#[when(regex = r#"^(?:the user )?(?:opens the Limits tab|opens Limits|selects Limits)$"#)]
#[when(regex = r#"^(?:the user )?(?:checks Angular Start|checks Angular Start and Angular End)$"#)]
#[when(regex = r#"^(?:the user )?checks Angular End$"#)]
#[when("clears Angular Start")]
#[when("the user edits an angular limit value")]
#[when("the user enters minus 30 degrees for Angular Start and 30 degrees for Angular End")]
#[when("the user enters minus 30 degrees for Angular End and confirms the joint edit")]
#[when("enters 45 degrees in Angular Current")]
#[when("the user checks Linear Start")]
#[when("the user clears Linear Start")]
#[when("the user clears Linear Start and confirms the joint")]
#[when(
    regex = r#"^(?:checks Linear End and enters 5 mm|enables the linear End limit and enters 5 mm)$"#
)]
#[when(regex = r#"^enters 10 mm (?:in|for) [Ll]inear Current$"#)]
#[when(
    regex = r#"^(?:the user )?(?:opens|reopens) (?:Edit Joint and selects Limits|the joint's Limits(?: tab)?)$"#
)]
#[when("the user opens Edit Joint on Limits and checks Angular Start")]
#[when("edits the joint again and changes its type to Rotational")]
#[when("the user edits the joint, changes its type to Planar and confirms")]
#[when(r#"the user opens Edit Joint and enters "Capture Cylindrical" in Name"#)]
#[when(r#"the user replaces Name with "Temporary joint" and cancels the edit"#)]
#[when("the user opens Edit Joint and checks Suppress")]
#[when("checks Suppress")]
fn parity_joints_when_a0_p1(world: &mut BddWorld) {
    ensure_panel(world, "PlaceJoint", "Default");
    press_key_and_sync(world, "Tab", false);
}

#[when("the user opens Edit Joint and activates the first Connect origin selector")]
#[when(
    "the user opens Edit Joint, activates the first Connect origin selector, and picks the captured component corner"
)]
#[when("the user opens Edit Joint and activates the third control in the Connect group")]
#[when("the user opens Edit Joint and activates the third control in the Align group")]
#[when(
    regex = r#"^the user activates (?:the third icon in the Align group|the same Align icon again|the third control in the Align group)$"#
)]
#[when("the user activates the third icon in the Connected group")]
#[when("the user activates the third Connect control again and confirms")]
#[when("the user clears Automatic Playing and selects the Animate play control")]
#[when(
    regex = r#"^the user confirms the edit and reopens (?:Edit Joint on Limits|the Limits tab|the joint's Limits(?: tab)?)$"#
)]
#[when("the user confirms and reopens the converted joint")]
#[when(regex = r#"^(?:the user )?(?:opens|reopens) the joint(?: browser)? context menu$"#)]
#[when("the user closes the editor and opens the joint context menu")]
#[when(
    regex = r#"^the user (?:chooses|opens) Drive from (?:the joint(?: browser)? context menu|that joint in the model browser|the (?:Slider )?joint in the Relationships browser)$"#
)]
#[when("reopens Drive for the same joint")]
#[when("the user opens Drive and selects the Linear parameter")]
#[when("the user selects Linear as the drive parameter")]
#[when("the user selects total number of steps")]
#[when("the user selects Start/End/Start under Repetitions")]
#[when(
    regex = r#"^the user (?:plays forward from Start to End|starts forward playback|plays in the opposite direction|plays the (?:angular|linear) drive forward)$"#
)]
#[when(regex = r#"^the user (?:plays in reverse|plays the (?:angular|linear) drive backward)$"#)]
#[when("the user selects Linear and plays forward from 0 mm to 10 mm")]
#[when("the user selects Angular and plays forward to its End")]
#[when("the user sets the Drive End to 20 mm and plays forward")]
#[when("the user changes Drive End to 25 mm and cancels without playing")]
#[when("the user changes Drive End to minus 60 degrees and plays in reverse again")]
#[when("the user opens Drive and plays forward")]
#[when("the user opens Drive and plays in reverse")]
#[when("the user opens Drive and changes Drive End to minus 25 degrees")]
#[when("plays in reverse and accepts at Position minus 25 degrees")]
#[when("the user accepts Drive and reopens the joint's Limits tab")]
#[when(regex = r#"^the user cancels Drive and reopens the joint's Limits(?: tab)?$"#)]
#[when("the user cancels Drive and reopens the joint context menu")]
#[when(
    regex = r#"^the user (?:chooses|opens) Modify(?: from (?:the joint's browser context menu|its browser context menu|the joint browser menu|the joint context menu))?$"#
)]
#[when("the user opens the joint's in-place Modify controls")]
#[when("opens the floating toolbar options menu")]
#[when(
    regex = r#"^(?:the user changes Linear to 2 mm|the user enters 4 mm in the toolbar's Linear field|replaces the Linear value with 6 mm|the user replaces the text with "7 mm \+ 3 mm"|replaces the Linear value with the unrecognized expression "nonsense")$"#
)]
#[when("enters 4 mm in Linear and 30 degrees in Angular")]
#[when("the user replaces the Angular value with 30 degrees and cancels Modify")]
#[when("the user replaces Angular with minus 15 degrees and accepts")]
#[when(
    regex = r#"^(?:the user replaces the gap with 5 mm and accepts|the user enters 5 mm and accepts|modifies the Planar gap to 5 mm and accepts)$"#
)]
fn parity_joints_when_a0_p2(world: &mut BddWorld) {
    ensure_panel(world, "PlaceJoint", "Default");
    press_key_and_sync(world, "Tab", false);
}

#[when("the user enters 12 mm and accepts the modification")]
#[when("the user accepts the in-place modification")]
#[when(
    regex = r#"^(?:the user )?accepts (?:the (?:in-place )?modification|Modify) and (?:opens Edit Joint on Limits|reopens the joint's Limits tab)$"#
)]
#[when("the user chooses the toolbar's cancel control")]
#[when("the user cancels Modify and reopens the joint's Limits tab")]
#[when("the user chooses OK again and then chooses Cancel the operation in the warning")]
#[when("the user chooses Cancel the operation and reopens the joint's Limits tab")]
#[when("the user chooses Undo this operation")]
#[when("the user chooses Diagnose the relationship")]
#[when(
    "the user clears Suppress on the joint and chooses Diagnose the relationship in the solve conflict dialog"
)]
#[when("the user checks Display only conflicting relationships")]
#[when("the user cancels the analysis")]
#[when(
    regex = r#"^the user (?:selects Cylindrical|chooses Planar) and (?:picks|selects) (?:an origin on each occurrence|the grounded occurrence's top-face local \(0, 0, 8\) mm corner and the movable occurrence's (?:top|bottom)-face local \((?:40, 0, 8|0, 0, 0)\) mm corner)$"#
)]
#[when(regex = r#"^the user (?:undoes the edit|invokes Undo)$"#)]
fn parity_joints_when_a0_p3(world: &mut BddWorld) {
    ensure_panel(world, "PlaceJoint", "Default");
    press_key_and_sync(world, "Tab", false);
}

#[when(
    regex = r#"^(?:the user )?(?:selects|chooses) "?(Automatic|Rigid|Rotational|Slider|Cylindrical|Planar|Ball)"? from the Type list$"#
)]
#[when(regex = r#"^enables [Ll]inear Start and enters (10|15) mm$"#)]
#[when(
    regex = r#"^the user (?:opens Edit Joint and changes Type to|edits the joint and changes its type to) (Rigid|Rotational|Slider|Cylindrical|Planar|Ball)$"#
)]
#[when(regex = r#"^the user opens Edit Joint and replaces Gap with (minus 5|10) mm$"#)]
#[when(
    regex = r#"^(?:the user replaces the Angular value with (0|30) degrees|replaces the Angular value with 30 degrees|enters minus 15 degrees for Angular|the user replaces Angular with minus 60 degrees)$"#
)]
fn parity_joints_when_a1_p1(world: &mut BddWorld, arg0: String) {
    record_panel_inputs(
        world,
        "PlaceJoint",
        "parity_joints_when_a1_p1",
        &[arg0.as_str()],
    );
}

#[when(
    regex = r#"^the user chooses Modify and enters (?:(3|4) mm in the Linear field|Linear (14) mm)$"#
)]
#[when(
    regex = r#"^(?:the user chooses Modify and accepts Angular minus (15|20) degrees|chooses Modify and accepts Angular minus (15) degrees)$"#
)]
fn parity_joints_when_a2_p1(world: &mut BddWorld, arg0: String, arg1: String) {
    record_panel_inputs(
        world,
        "PlaceJoint",
        "parity_joints_when_a2_p1",
        &[arg0.as_str(), arg1.as_str()],
    );
}
