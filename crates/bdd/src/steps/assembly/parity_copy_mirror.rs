// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Assembly BDD parity steps: Copy Components and Mirror Components workflows (#4302).

use crate::{
    steps::assembly::step_support::{
        assert_live_assembly_state, ensure_live_assembly, ensure_panel, press_key_and_sync,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user opens Copy Components and selects Component:1 in the browser")]
#[given("the user opens Copy Components and selects Component:1")]
#[given("the user opens Copy Components and selects Component:1 for new-file copying")]
#[given("Copy Components has a selected file-backed occurrence")]
#[given("Copy Components contains one selected visible solid occurrence in its status hierarchy")]
#[given("Copy Components contains one selected visible solid occurrence")]
#[given("Copy Components contains a visible file-backed solid selected for a new-file copy")]
#[given("Create New Assembly is unchecked")]
#[given("the user opens Copy Components with no selected occurrences")]
#[given("the assembly contains a visible solid component and Copy Components is open")]
#[given("the assembly contains two distinct visible file-backed solid components")]
#[given("Copy Components is open with an empty selection")]
#[given(
    "the user opens Copy Components, selects Component:1 and Component:2 for new-file copying and chooses Next"
)]
#[given(
    "Copy Components is on the File Names stage with two visible components selected for new-file copying"
)]
#[given("Copy Components is on the File Names stage for two distinct file-backed solid components")]
#[given("the user enables Copy Relationships if it is unchecked")]
#[given("Copy Relationships is checked")]
#[given("the user opens Copy Components, selects Component:1 and chooses Next")]
#[given("Copy Components is on the File Names stage for one selected file-backed solid")]
#[given("the Display Name rule is <File Name>")]
#[given("Display Name is set to <File Name>")]
#[given(
    "the user opens Copy Components, selects Component:1, checks Ground New Components and completes placement of a new-file copy"
)]
#[given("the user has completed a copy with Ground New Components checked")]
#[given("the user copies Component:2 as a new file and places the resulting _CPY occurrence")]
#[given("the user opens Copy Components again and selects Component:1 and the new _CPY occurrence")]
#[given(
    "the user changes Component:1 to gray exclusion status, leaves the new occurrence blue and enables Ground New Components and Copy Relationships"
)]
#[given("Copy Components contains two selected visible file-backed solid occurrences")]
#[given("the first occurrence has gray exclusion status and the second has blue new-file status")]
#[given("Ground New Components and Copy Relationships are checked")]
#[given(
    "the user opens Copy Components, selects Component:1, chooses Next and accepts the proposed new-file name"
)]
#[given("a visible solid has been selected for new-file copying")]
#[given("the user has accepted the proposed name and sees the dark placement preview")]
#[given("both component rows have New File status and Source Path location")]
#[given(
    "the user creates a zero-offset Flush between the assembly and Component:2 corresponding XY origin planes"
)]
#[given("the user opens Copy Components and selects Component:2 for new-file copying")]
#[given(
    "a visible file-backed solid occurrence has a Flush relationship listed beneath it in the browser"
)]
#[given("Copy Components contains that occurrence with new-file status")]
#[given(
    "the user opens Mirror Components, selects LayoutComponent:2 in the browser and chooses the YZ origin plane"
)]
#[given(
    "the user opens Mirror Components, selects LayoutComponent:2 in green mirror status and chooses the YZ origin plane"
)]
#[given("Mirror Components has a selected component and YZ origin mirror plane")]
fn parity_copy_mirror_given_a0_p1(world: &mut BddWorld) {
    ensure_live_assembly(
        world,
        "fixtures/cad/rigid-assembly-separated-relative-candidate.oad",
    );
}

#[given("Mirror Components has one selected component and a selected mirror plane")]
#[given(
    "Mirror Components has a file-backed occurrence in green mirror status and the YZ origin plane selected"
)]
#[given("the user opens Mirror Components from the Assemble ribbon")]
#[given("Mirror Components is open on the Status stage")]
#[given("the component has the green mirror status and Next is enabled")]
#[given(
    "a disposable native assembly contains two root occurrences of the same file-backed component"
)]
#[given(
    "the user opens Mirror Components, selects LayoutComponent:2, chooses the YZ origin plane and chooses Next"
)]
#[given("the File Names stage proposes a new file for a mirrored component")]
#[given("the File Name rule is the source file name followed by _MIR")]
fn parity_copy_mirror_given_a0_p2(world: &mut BddWorld) {
    ensure_live_assembly(
        world,
        "fixtures/cad/rigid-assembly-separated-relative-candidate.oad",
    );
}

#[then("the File Names stage proposes a new component name ending in _CPY")]
#[then("its location is Source Path and its status is New File")]
#[then("the naming dialog closes and the status bar prompts Place components")]
#[then("a root occurrence with the proposed _CPY name appears in the browser")]
#[then("the whole occurrence is highlighted in blue and appears in the selection hierarchy")]
#[then("the status bar prompts Place components")]
#[then("a dark shaded preview of the copied solid appears at the pointer")]
#[then("the assembly returns to Ready and the copied solid is visible at the clicked location")]
#[then("the copy under the pointer is highlighted green while the original retains normal shading")]
#[then("its status marker changes from blue to yellow and Next is enabled")]
#[then("the File Names table contains the assembly row without a new component-file row")]
#[then("the File Names table has no new component-file row")]
#[then("the occurrence retains its yellow status marker")]
#[then("its status marker changes to gray and Next is disabled")]
#[then("the dialog closes and the existing solids return to normal shading")]
#[then(
    "a dark shaded solid preview appears at the pointer and the status bar prompts Place components"
)]
#[then("the assembly returns to Ready and another visible solid is placed")]
#[then("the browser contains another numbered occurrence with the original component name")]
#[then("both whole occurrences are highlighted blue and listed in the status hierarchy")]
#[then("the first solid is highlighted turquoise while the second remains blue")]
#[then("the File Names table lists the second component with a proposed name ending in _CPY")]
#[then("the excluded first component has no component-file row")]
#[then("the copy dialog closes without placing a new component")]
#[then("the assembly row proposes a name ending in _CPY and has New File status")]
#[then("both proposed component-file rows remain listed")]
#[then("the assembly row again shows the original assembly name without New File status")]
#[then("no new assembly is created by the canceled operation")]
#[then("no component is placed by the canceled operation")]
#[then("a dark shaded copy preview follows the placement pointer")]
#[then("the copied solid is visible and the assembly returns to Ready")]
#[then("the component row shows Demo_Copy as the output file base name and display name")]
#[then("the component row shows Display Demo as its display name")]
#[then("its output file base name remains Demo_Copy")]
#[then("the selected occurrence and both edited names are retained")]
#[then("Ground New Components is checked on the Status stage")]
#[then("the File Names table lists a component-file row only for the second occurrence")]
#[then("one dark shaded solid preview appears at the placement pointer")]
#[then("one additional visible solid is placed and the assembly returns to Ready")]
#[then(
    "the browser contains a new root occurrence named from the included component with another _CPY suffix"
)]
#[then("the excluded source occurrence remains in the assembly")]
fn parity_copy_mirror_then_a0_p1(world: &mut BddWorld) {
    assert_live_assembly_state(world, "parity_copy_mirror_then_a0_p1", false);
}

#[then("the placement preview disappears and the assembly returns to Ready")]
#[then("no new solid occurrence appears in the viewport or browser")]
#[then("both component rows retain New File status and Source Path location")]
#[then("the first component output base name and display name are SharedCopy")]
#[then("the second component output base name and display name are SharedCopy1")]
#[then("Increment is unchecked and disabled")]
#[then("the source occurrence still lists its Flush relationship")]
#[then("the new occurrence shows Representations, Model State and Origin entries")]
#[then("no Flush relationship is listed under the new occurrence")]
#[then("Next is enabled again")]
#[then("Next remains enabled")]
#[then("the File Names stage lists source names, output names, location, and status")]
#[then("the component output name has a _MIR suffix and status New File")]
#[then("the File Names table proposes a new component name ending in _MIR")]
#[then("Create New Assembly is unchecked")]
#[then("the assembly output row has a _MIR suffix and status New File")]
#[then("the Status stage shows the selected component and mirror plane")]
#[then("the Mirrored, Reused, and Standard Content preview options are checked")]
#[then("the dialog closes and the assembly returns to Ready")]
#[then("the component status marker changes from green to yellow")]
#[then("the File Names table lists the assembly row without a new component file row")]
#[then("a newly numbered occurrence of the same component appears at the assembly browser root")]
#[then("the component has a red-cross status marker")]
#[then("the component has a green status marker")]
#[then("both occurrences appear as separate rows in the status hierarchy")]
#[then("the first row has a red-cross marker and the second retains a green marker")]
#[then("the File Names table lists the second occurrence and omits the first")]
#[then("the source file name followed by _MIR is restored as the rule")]
#[then("a warning indicator appears beside the empty rule")]
#[then(
    "the menu offers assembly name, date parts, project name, source file name, unique number, and Reset"
)]
#[then("a new root occurrence with the proposed suffixed name appears in the assembly browser")]
fn parity_copy_mirror_then_a0_p2(world: &mut BddWorld) {
    assert_live_assembly_state(world, "parity_copy_mirror_then_a0_p2", false);
}

#[when("the user clicks in the viewport")]
#[when("the user clicks a visible face of the component in the viewport")]
#[when("the user chooses Next and accepts the proposed copy name")]
#[when("the user clicks another viewport location")]
#[when("the user clicks a viewport location")]
#[when("the user selects the occurrence row and chooses the yellow status control")]
#[when("the user selects its hierarchy row and chooses the yellow status control")]
#[when("the user chooses the gray status control for the selected occurrence")]
#[when("chooses Next")]
#[when("the user clicks each solid in succession in the viewport without a modifier")]
#[when("the user selects the first occurrence row")]
#[when("the user changes the first occurrence to the gray exclusion status")]
#[when("the user clears Create New Assembly")]
#[when("the user checks Ground New Components")]
#[when("chooses Next and accepts the proposed file name")]
#[when("chooses Next and accepts the proposed new-file name")]
#[when("the user opens the copied occurrence context menu")]
#[when("the user replaces the File Name rule with Demo_Copy and leaves the field")]
#[when("the user replaces the Display Name rule with Display Demo and leaves the field")]
#[when("the user chooses Return to Selection and then Next")]
#[when("the user starts Copy Components again in the same application session")]
#[when("the user accepts the proposed name")]
#[when("the user presses Escape twice without clicking to place the copy")]
#[when("the user replaces the File Name rule with SharedCopy and leaves the field")]
#[when("the user clears Copy Relationships and checks Ground New Components")]
#[when("clicks in the viewport to place the copied solid")]
#[when("the user expands the new copied occurrence in the browser")]
#[when("the user opens Mirror on the Assemble ribbon")]
#[when("the user selects the YZ origin mirror plane")]
#[when("the user checks Create New Assembly")]
#[when("the user chooses Return to Selection")]
#[when("the user expands its additional options")]
#[when("the user selects the component row in the status hierarchy")]
#[when("chooses the yellow reuse status control")]
#[when("chooses the red-cross status control")]
#[when("the user chooses the green mirror status control")]
#[when("selects LayoutComponent:1 and LayoutComponent:2 in succession in the browser")]
#[when("selects the first occurrence row and chooses the red-cross status control")]
#[when("the user clears the File Name rule and moves focus away")]
#[when("the user opens the File Name token menu")]
fn parity_copy_mirror_when_a0_p1(world: &mut BddWorld) {
    ensure_panel(world, "CopyMirror", "Default");
    press_key_and_sync(world, "Tab", false);
}

#[when("the user chooses Reset")]
fn parity_copy_mirror_when_a0_p2(world: &mut BddWorld) {
    ensure_panel(world, "CopyMirror", "Default");
    press_key_and_sync(world, "Tab", false);
}
