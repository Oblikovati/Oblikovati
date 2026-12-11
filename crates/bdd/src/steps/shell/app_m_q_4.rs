// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell step bindings (`app_m_q_4`, #4307).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user chooses Relationships from the YZ plane row context menu")]
#[then("the dialog identifies the YZ plane as the selected item")]
#[then("the YZ plane remains highlighted in the viewport")]
#[given("the model browser shows an expanded Representations branch")]
#[given("the Model State and View branches are collapsed")]
#[when("the user expands the Model State branch")]
#[then("a checked Primary entry appears beneath it")]
#[when("the user expands the View branch")]
#[then("Primary, Isometric, Front, Top and Right entries appear beneath it")]
#[when("the user right-clicks the Primary view entry")]
#[then("the entry is selected")]
#[then("its context menu offers Activate and Copy")]
#[then("Lock is unavailable")]
#[when("the user collapses the View branch")]
#[then("its entries are hidden")]
#[then("the checked Primary model-state entry remains visible")]
#[then("the part viewport remains empty")]
#[given(
    "an active part in the MCAD Software contains a visible solid and has a visible model browser"
)]
#[given(
    "an active part in the MCAD Software contains a visible block made by an extrusion with a nested sketch"
)]
#[given("an active part in the MCAD Software contains a single block created by an extrusion")]
#[given("an active part in the MCAD Software contains a block created by an extrusion")]
#[given("an active part is visible in the MCAD Software")]
#[given("a part with a visible block is open in the MCAD Software")]
#[given("a part with one extrusion and no fillet is open in the MCAD Software")]
#[given(
    "an active part in the MCAD Software contains a dimensioned rectangular sketch used by an extrusion"
)]
#[given("an active part in the MCAD Software has a visible model browser")]
#[given("an active part in the MCAD Software contains a visible block made by an extrusion")]
#[given("an active saved part in the MCAD Software contains one visible solid block")]
#[given("The MCAD Software shows a visible block made by an extrusion")]
#[given("an active part in the MCAD Software contains an extrusion with a nested sketch")]
#[given(
    "an active part in the MCAD Software has expanded representation, origin and extrusion branches"
)]
#[given("an active part in the MCAD Software contains a 20 mm new-solid extrusion")]
#[given("an active part is open in the MCAD Software")]
#[given("an active part with a visible block is open in the MCAD Software")]
#[given("a dimensioned sketch is nested under an extrusion in the MCAD Software")]
#[given(
    "an active part in the MCAD Software contains a single extrusion forming a rectangular block"
)]
#[given("an active part in the MCAD Software contains one visible solid block")]
#[given(
    "an active part in the MCAD Software has one solid body made by an extrusion from a sketch"
)]
#[given("the MCAD Software displays the single-block part fixture")]
#[given("a part is open in the MCAD Software with its model browser visible")]
fn app_m_q_step_25(world: &mut BddWorld) {
    driver::verify_shell_live(world, "app_m_q:25");
}

#[given("an active part in the MCAD Software contains one extrusion forming a block")]
#[given("a part with one unsuppressed extrusion and no fillet is open in the MCAD Software")]
#[given("a nested sketch in the MCAD Software has Default line color")]
#[given("a nested sketch in the MCAD Software has Default line weight")]
#[given("a nested sketch in the MCAD Software has Default line type")]
#[given(
    "a part in the MCAD Software contains a rectangular sketch on the XY plane used by one extrusion"
)]
#[given(
    "a part in the MCAD Software contains a sketch on the XY plane and an extrusion using that sketch"
)]
#[given("a part in the MCAD Software contains a sketch on the XY plane and an extrusion using it")]
#[given("a part is open in the MCAD Software with the model browser visible")]
#[given("a part in the MCAD Software contains a sketch on the XY plane used by an extrusion")]
#[given("a rectangular block in the MCAD Software is made by an extrusion of a dimensioned sketch")]
#[given("the Origin branch is expanded")]
#[given("the Origin folder is expanded with its planes, axes and center point visible as rows")]
#[then("the branch shows three origin planes, three origin axes and a center point")]
#[then("the origin planes, axes and center point are visible again")]
#[then("the reference rows are visible again")]
#[then("the Origin folder remains expanded with its direct reference rows visible")]
#[given("its browser has expanded representation, origin and extrusion branches")]
#[when("I click the Origin branch expansion control")]
#[when("the user clicks the Origin branch expansion control")]
#[when("I click the Origin branch expansion control again")]
#[when("the user clicks the Origin branch expansion control again")]
#[when("I click the Origin expansion control")]
#[when("the user clicks the Origin expansion control")]
#[when("I click the Origin expansion control again")]
#[when("the user clicks the Origin expansion control again")]
#[then("the origin children are hidden")]
#[then("the Origin branch remains visible")]
#[then("the reference rows are hidden and the Origin folder remains visible")]
#[then("the solid remains in the same apparent view")]
#[then("the block remains visible in the same apparent view")]
#[then("the solid remains visible in the same apparent view")]
#[then("the block remains visible in the same view")]
#[then("the part remains visible in the same apparent view")]
#[then("the shaded block returns in the same apparent view")]
#[given("an active part in the MCAD Software has an extrusion named Extrusion1")]
#[given(
    "an active part in the MCAD Software contains a visible block made by an extrusion named Extrusion1"
)]
#[given("the model browser shows its normal hierarchy")]
#[then("the normal model hierarchy returns")]
#[then("the normal hierarchy remains visible")]
fn app_m_q_step_26(world: &mut BddWorld) {
    driver::verify_shell_live(world, "app_m_q:26");
}

#[when("I open browser search and enter \"Extrusion\"")]
#[when("the user opens browser search and enters \"Extrusion\"")]
#[then("the browser shows matching extrusion rows and their ancestor hierarchy")]
#[then("unrelated origin rows are absent from the filtered tree")]
#[when("the user clears the search text")]
#[when("I clear the search text")]
#[when("I clear the search query")]
#[when("I close browser search")]
#[when("the user closes browser search")]
#[then("the search field disappears")]
#[given("Show Extended Names is disabled in the model browser display preferences")]
#[when("I enable Show Extended Names from the browser display preferences")]
#[when("the user enables Show Extended Names from the browser display preferences")]
#[when("I reopen the browser display preferences")]
#[when("the user reopens the browser display preferences")]
#[when("I choose Show Extended Names again")]
#[when("the user chooses Show Extended Names again")]
#[then("the extrusion row includes its new-solid operation and 20 mm extent after its name")]
#[then("the extrusion row returns to its shorter name")]
#[when("I open the model browser menu and choose Collapse All")]
#[when("the user opens the model browser menu and chooses Collapse All")]
#[when("I open the model browser menu and choose Expand All")]
#[when("the user opens the model browser menu and chooses Expand All")]
#[then("the top-level branches remain visible with their children hidden")]
#[then("the origin planes and the nested extrusion sketch are visible")]
#[given("the Hide Work Features display preference is disabled")]
#[when("the user enables Hide Work Features in the browser display preferences")]
#[when("the user disables Hide Work Features")]
#[then("the Origin branch is absent from the model browser")]
#[then("the solid body and extrusion entries remain visible")]
#[when("the user opens the browser display preferences")]
#[then("the Origin branch returns to the model browser collapsed")]
#[given("Design View Expansion is unchecked in the browser Display Preferences menu")]
#[when("I choose Design View Expansion")]
#[when("the user chooses Design View Expansion")]
#[when("I choose Design View Expansion again")]
#[when("the user chooses Design View Expansion again")]
#[when("I reopen the Display Preferences menu")]
#[when("the user reopens the Display Preferences menu")]
#[then("Design View Expansion is checked")]
fn app_m_q_step_27(world: &mut BddWorld) {
    driver::verify_shell_live(world, "app_m_q:27");
}

#[then("Design View Expansion is unchecked")]
#[given("the user opens a Part, an Assembly, and a Drawing document in the MCAD Software")]
#[then(
    "every browser tree renders rows at a consistent 24px scan height with 16px nesting indentation and subtle 1px vertical guide lines"
)]
#[then(
    "Assembly Representations and Relationships branches display matching disclosure chevrons and entity icons"
)]
#[then(
    "Drawing Resources, Sheet, Border, Title Block, and Field Text rows display crisp 16px entity icons matching the Part Model Browser grammar"
)]
#[given("the user copies the Primary view representation as BrowserView and activates BrowserView")]
#[given("the user copies Primary as BrowserView and activates the copied view")]
#[given("the user copies the Primary view representation as BrowserView and leaves Primary active")]
#[given("the user copies Primary as Capture View and activates the copied view")]
#[given("the user copies Primary as BrowserView, activates it and enables its Lock option")]
#[given("an unlocked copied view representation exists in the expanded View branch")]
#[when("the user opens the copied view representation's context menu")]
#[when("the user reopens the copied view representation's context menu")]
#[when("the user reopens its context menu")]
#[then("Lock is unchecked")]
#[then("Lock is checked")]
#[then("Publish is checked")]
#[then("activates and Copy are available")]
#[then("Edit View is unavailable")]
#[when("the user chooses Lock")]
#[when("the user chooses Lock again")]
#[then("a lock symbol appears beside the copied view representation")]
#[then("the lock symbol disappears from the copied view representation")]
#[given("The MCAD Software has an empty part with an unlocked copied view active")]
#[given("The MCAD Software has an empty part with a locked copied view active")]
#[given("the Primary view is locked")]
#[given("the YZ origin plane is hidden")]
#[when("the user chooses Lock from the active view context menu")]
#[when("the user chooses Lock from the active view context menu again")]
#[then("the active view displays a lock indicator")]
#[then("the active view still displays a lock indicator")]
#[then("the active view no longer displays a lock indicator")]
#[when("the user chooses Visibility from the YZ origin plane context menu")]
#[when("the user chooses Visibility from the YZ origin plane context menu again")]
#[then("the YZ origin plane is visible")]
#[then("the YZ origin plane remains visible")]
#[then("the YZ origin plane is hidden")]
#[then("the YZ origin plane remains hidden")]
#[then("Visibility is checked in the plane context menu")]
#[given("an active copied view is named \"Capture View\"")]
fn app_m_q_step_28(world: &mut BddWorld) {
    driver::verify_shell_live(world, "app_m_q:28");
}

#[given("a sibling view is named \"Front\"")]
#[when("the user selects the copied view and presses F2")]
#[when("the user replaces its name with \"Temporary View\"")]
#[when("the user clears its selected name and presses Enter")]
#[then("a message says the new name is already used")]
#[then("the message offers Edit and cancels")]
#[when("the user chooses Edit on the duplicate-name message")]
#[then("the inline name field contains \"Front\"")]
#[then("the active view is named \"Capture View\"")]
#[then("the active view remains named \"Capture View\"")]
#[then("the copied view is named \"Review View\"")]
#[then("the View branch identifies \"Capture View\" as active")]
#[then("the View branch identifies \"Review View\" as active")]
#[then("the View branch identifies \"front\" as active")]
#[then("inline editing closes")]
#[then("no message is displayed")]
#[then("both \"Front\" and \"front\" appear as sibling views")]
#[then("the \"front\" view is checked")]
#[given("The MCAD Software has a part containing one visible solid body")]
#[given("The MCAD Software has a part containing one solid body")]
#[given("an unlocked copied view is active")]
#[given("a copied view is active")]
#[given("the solid body is visible in the Primary view")]
#[when("the user chooses Lock from the copied view context menu")]
#[when("the user chooses All Hidden from the copied view context menu")]
#[when("the user chooses All Hidden from the active view context menu")]
#[then("the solid body is hidden in the viewport")]
#[then("the solid body is not displayed in the viewport")]
#[then("the copied view displays a lock indicator")]
#[when("the user activates the Primary view")]
#[when("the user activates the locked copied view")]
#[when("the user activates the copied view again")]
#[then("the copied view displays its active and locked indicators")]
#[then("the copied view is active")]
#[then("the solid body is visible")]
#[given("the solid body is visible")]
#[when("the user chooses All Visible from the active view context menu")]
#[then("the solid body is displayed in the viewport")]
#[then("the solid body and its extrusion remain in the model browser")]
#[given("the wizard fixture has no entries in either library list")]
fn app_m_q_step_29(world: &mut BddWorld) {
    driver::verify_shell_live(world, "app_m_q:29");
}

#[then("both library lists are empty")]
#[then("a provisional project entry is visible in the project list behind the wizard")]
#[then("the chooser still displays the original active project")]
#[given(
    "`fixtures/cad/workspace-layout-native.opd` is open with `Sketch1` visible and the new-document template chooser open in the MCAD Software"
)]
#[given(
    "the MCAD Software starts with `fixtures/cad/project-dialog-native/ActiveProject.opj` as its first project and `fixtures/cad/workspace-layout-native.opd` as its part"
)]
#[given("`Sketch1` is visible and the new-document template chooser is open")]
#[given(
    "the MCAD Software starts with `fixtures/cad/project-dialog-native/ActiveProject.opj` as its first project"
)]
#[given(
    "the MCAD Software starts with `fixtures/cad/project-dialog-native/ActiveProject.opj` first and `fixtures/cad/project-dialog-native/AlternateProject.opj` second"
)]
#[given(
    "the MCAD Software starts with `fixtures/cad/project-dialog-native/WizardProject.opj` as its first project"
)]
#[given("`ActiveProject` is the active project")]
#[given("the Projects dialog is open with `ActiveProject` and `AlternateProject` listed")]
#[given("`ActiveProject` and `AlternateProject` are listed")]
#[given("`ActiveProject` is marked active and `AlternateProject` remains unselected")]
#[given("the Projects dialog is open with `ActiveProject` active")]
#[given("the Projects dialog is open with `ActiveProject` selected")]
#[given("the Projects dialog is open with `WizardProject` active")]
#[given("the user opens the Projects dialog from the template chooser")]
#[given("the user opens the Projects dialog from the template chooser with `ActiveProject` active")]
#[given("the user opens the Projects dialog from the template chooser and selects `ActiveProject`")]
#[given("the user opens the Projects dialog from the template chooser with `WizardProject` active")]
#[given(
    "`WizardProject` is active and the new single-user project wizard is on its project-type page in the MCAD Software"
)]
#[given("the user opens Projects from the template chooser and chooses New")]
#[given("the new single-user project wizard is on its project-type page")]
#[given(
    "the user opens Projects from the template chooser, chooses New and advances to the project-file page"
)]
#[given(
    "`WizardProject` is active and the new single-user project wizard is on its project-file page in the MCAD Software"
)]
#[given("an active project with Folder Options and Options groups is displayed")]
#[given("`ActiveProject` displays collapsed Folder Options and Options groups")]
#[when("I select the collapsed Folder Options group")]
#[when("the user selects the collapsed Folder Options group")]
#[when("I press the Right Arrow key")]
#[when("I press the Left Arrow key")]
#[then("the group expands to show folder entries including Templates, Design Data and Presets")]
#[then("the Folder Options children are hidden")]
#[when("I select the collapsed Options group")]
#[when("the user selects the collapsed Options group")]
#[then(
    "the group expands to show project options including old versions to keep and unique file names"
)]
#[given(
    "the selected project has collapsed Appearance Libraries and Material Libraries groups with entries"
)]
#[given(
    "`ActiveProject` has collapsed Appearance Libraries and Material Libraries groups with entries"
)]
#[when("I select Appearance Libraries and press the Right Arrow key")]
#[when("the user selects Appearance Libraries and presses the Right Arrow key")]
fn app_m_q_step_30(world: &mut BddWorld) {
    driver::verify_shell_live(world, "app_m_q:30");
}

#[then("the appearance library entries are visible beneath their group")]
#[then("the appearance library entries remain visible")]
#[when("I select Material Libraries and press the Right Arrow key")]
#[when("the user selects Material Libraries and presses the Right Arrow key")]
#[then("the material library entries are visible beneath their group")]
#[then("the material library entries are hidden")]
#[given("a project is active")]
#[when("I choose Projects in the chooser")]
#[when("the user chooses Projects in the chooser")]
#[then("a Projects dialog opens above the chooser")]
#[then("it lists project names and locations")]
#[then("the dialog lists project names and locations")]
#[then("the active project is marked")]
#[then("the dialog displays a project settings tree")]
#[when("I choose Done without changing the project")]
#[when("the user chooses Done without changing the project")]
#[then("the Projects dialog closes")]
#[then("the template chooser is displayed again")]
#[then("New, Browse, Save, Apply and Done controls are displayed")]
#[given("the Projects dialog lists an active project and another project")]
#[given("the active project is marked in the list")]
#[when("I select the other project with a single click")]
#[when("the user selects the other project with a single click")]
#[then("the other project row is highlighted")]
#[then("the settings tree displays information for the selected project")]
#[then("the active-project mark remains beside the original project")]
#[then("the active project remains marked in the project list")]
#[then("the original project remains marked active")]
#[when("I choose Done")]
#[when("the user chooses Done")]
#[given("the Projects dialog is open in the MCAD Software")]
#[given("an existing project is active")]
#[then("the new-project wizard opens on a project-type page")]
#[then("the project-type page is displayed")]
#[then("New Single User Project is selected")]
#[then("New Single User Project remains selected")]
#[then("the Next and Cancel controls are available")]
#[then("the Next and cancels controls are available")]
#[when("I choose Next")]
#[when("the user chooses Next")]
fn app_m_q_step_31(world: &mut BddWorld) {
    driver::verify_shell_live(world, "app_m_q:31");
}

#[then("the wizard displays a project name, workspace folder and project file to be created")]
#[then("the project-file page displays the project name and workspace folder")]
#[then("the project-file page is displayed")]
#[then("its project name and workspace folder remain displayed")]
#[then("it provides a folder browsing control")]
#[then("the wizard displays a Select Libraries page")]
#[then("the Select Libraries page is displayed")]
#[then("the page has All Projects and New Project lists with transfer controls")]
#[then("the wizard closes and the Projects dialog is displayed")]
#[then("the provisional project entry is no longer listed")]
#[given("the new single-user project wizard is on its project-type page in the MCAD Software")]
#[then("Back and Finish are unavailable")]
#[given("the new single-user project wizard is on its project-file page in the MCAD Software")]
#[given("a workspace folder and project file location are displayed")]
#[given("the project has a displayed name")]
#[when("I choose the workspace folder browse control")]
#[when("the user chooses the workspace folder browse control")]
#[then("a folder browser opens with a folder tree and a Folder field")]
#[then("it offers Make New Folder, OK and Cancel")]
#[then("it offers Make New Folder, OK and cancels")]
#[when("I select Documents in the folder tree")]
#[when("the user selects Documents in the folder tree")]
#[when("I select the Documents folder")]
#[when("the user selects the Documents folder")]
#[then("Documents is selected and its child folders are displayed")]
#[then("the Folder field displays Documents")]
#[when("I choose Cancel in the folder browser")]
#[when("the user chooses Cancel in the folder browser")]
#[then("the folder browser closes")]
#[then("the wizard still displays the previous workspace folder and project file location")]
#[when("I cancel the project wizard")]
#[when("the user cancels the project wizard")]
#[then("the Projects dialog is displayed")]
#[when("I choose OK in the folder browser")]
#[when("the user chooses OK in the folder browser")]
#[then("the wizard displays Documents as the workspace folder")]
#[then(
    "the displayed project file location is inside Documents and uses the displayed project name"
)]
#[given("the Tools ribbon is selected")]
#[given("the full Tools ribbon is selected")]
#[given("the Material Browser quick access command is visible")]
fn app_m_q_step_32(world: &mut BddWorld) {
    driver::verify_shell_live(world, "app_m_q:32");
}
