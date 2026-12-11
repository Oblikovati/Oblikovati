// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell step bindings (`ribbon_1`, #4307).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "`fixtures/cad/workspace-layout-native.opd` is open and active with the full 3D Model ribbon selected in the MCAD Software"
)]
#[then("its ribbon commands use the compact layout")]
#[then("the Tools ribbon commands still use the compact layout")]
#[when(
    "the user cycles the ribbon through panel buttons, panel titles, and tabs only back to the full ribbon"
)]
#[then("the Ribbon Appearance submenu marks \"Compact\" as selected")]
#[when("the user selects \"Text Off\" from Ribbon Appearance")]
#[then("the Modify additional command area remains open")]
#[then("its command icons remain visible without their text labels")]
#[then("the expanded area becomes narrower")]
#[then("the Modify panel title remains visible")]
#[when("the user selects \"Normal\" from Ribbon Appearance")]
#[then("its command labels are visible again")]
#[then("the expanded area returns to its wider layout")]
#[given("the ribbon appearance is Normal")]
#[when("the user right-clicks the Tools Options panel title")]
#[when("the user selects Text Off")]
#[then("the Tools command icons are visible without their command labels")]
#[then("the Tools panel titles remain visible")]
#[then("the 3D Model command icons are visible without their command labels")]
#[then("the 3D Model panel titles remain visible")]
#[then("Text Off is marked as selected")]
#[when("the user selects Normal")]
#[then("command labels are visible on the 3D Model ribbon")]
#[then("the full Tools ribbon and its command labels are visible")]
#[given("Ribbon Appearance is set to Normal")]
#[when("the user selects Small from the Ribbon Appearance submenu")]
#[when("the user selects Compact from the Ribbon Appearance submenu")]
#[when("the user selects Large from the Ribbon Appearance submenu")]
#[when("the user selects Normal from the Ribbon Appearance submenu")]
#[then("command icons become smaller and the command area becomes shorter")]
#[then("command icons form a dense horizontal layout within the panel groups")]
#[then("command icons become larger and occupy multiple rows")]
#[then("command labels are hidden while command icons and panel titles remain visible")]
#[then("command labels return to the ribbon")]
#[then("command labels are hidden")]
#[then("the normal mixed-size command layout is restored")]
#[when("the user right-clicks a ribbon panel title and opens \"Ribbon Appearance\"")]
#[then("the submenu offers \"Normal\", \"Text Off\", \"Small\", \"Compact\", and \"Large\"")]
#[then("\"Normal\" is marked as selected")]
#[then("Normal is checked")]
fn ribbon_step_1(world: &mut BddWorld) {
    driver::verify_shell_live(world, "ribbon:1");
}

#[then("the submenu offers \"Reset Ribbon\"")]
#[then("Text Off, Small, Compact, Large and Reset Ribbon are listed")]
#[given("the full 3D Model ribbon uses the Text Off appearance")]
#[given("the full 3D Model ribbon uses the Small appearance")]
#[given("the full 3D Model ribbon uses the Compact appearance")]
#[when("the user selects \"Text Off\" from the Ribbon Appearance submenu")]
#[when("the user selects \"Small\" from the Ribbon Appearance submenu")]
#[when("the user selects \"Compact\" from the Ribbon Appearance submenu")]
#[when("the user selects \"Large\" from the Ribbon Appearance submenu")]
#[then("command icons remain visible without command labels")]
#[then("panel titles remain visible")]
#[then("the panel titles remain visible")]
#[then("the ribbon panels reflow")]
#[when("the user reopens the Ribbon Appearance submenu")]
#[then("\"Text Off\" is marked as selected")]
#[then("\"Small\" is marked as selected")]
#[then("\"Compact\" is marked as selected")]
#[then("\"Large\" is marked as selected")]
#[then("the command icons are smaller and the command area is shorter")]
#[then("multiple command icons are arranged in a single horizontal row")]
#[then("at least one group is displayed as a compact panel button")]
#[then("larger command icons appear in two rows without visible command labels")]
#[then("the ribbon shows its mixed-size icons and command labels again")]
#[given("a part is active in the MCAD Software with the full Tools ribbon selected")]
#[given(
    "`fixtures/cad/workspace-layout-native.opd` is open and active with the full Tools ribbon visible in the MCAD Software"
)]
#[given(
    "`fixtures/cad/workspace-layout-native.opd` is open and active with the full Tools ribbon selected in the MCAD Software"
)]
#[when("the user right-clicks the Options panel title")]
#[when("the user opens Ribbon Appearance")]
#[when("the user opens the Ribbon Appearance submenu")]
#[when("the user opens Ribbon Appearance again")]
#[when("the user selects Reset Ribbon")]
#[then("a confirmation says ribbon customizations will be removed")]
#[when("the user selects No")]
#[when("the user selects Yes")]
#[then("the confirmation closes without resetting the ribbon")]
#[then("the full Tools ribbon and active part remain visible")]
#[then("the 3D Model tab becomes active with its full command groups")]
#[then(
    "the Tools ribbon displays its standard groups with Team Web visible and Tutorials and User Commands hidden"
)]
#[given("the full 3D Model ribbon uses the Normal appearance")]
#[given("the Sketch ribbon uses Normal appearance")]
fn ribbon_step_2(world: &mut BddWorld) {
    driver::verify_shell_live(world, "ribbon:2");
}

#[given("ribbon appearance is set to Normal")]
#[then("the Ribbon Appearance submenu remains open")]
#[when("the user clicks in the viewport outside the menu")]
#[then("the ribbon remains in Normal appearance")]
#[when("the user opens Ribbon Appearance from the Create panel title context menu")]
#[when("the user clicks the Tools tab while the submenu is open")]
#[when("the user selects the Sketch tab")]
#[then("the Sketch ribbon is displayed")]
#[given("the Ribbon Appearance submenu is open from a panel context menu")]
#[given("the Modify panel context menu is open with Ribbon Appearance expanded")]
#[then("the appearance submenu and panel context menu close")]
#[then("the Ribbon Appearance submenu and panel context menu close")]
#[given("Normal is the checked ribbon appearance")]
#[then("the full ribbon remains displayed in Normal appearance")]
#[then("the Tools ribbon is displayed")]
#[given("the full 3D Model ribbon shows panel titles")]
#[given("panel titles are visible")]
#[when("the user opens the inactive Sketch tab context menu")]
#[then("3D Model remains selected and Show Panel Titles is checked")]
#[then("the menu closes and the 3D Model panel titles are hidden")]
#[then("3D Model remains selected")]
#[when("the user opens the 3D Model tab context menu")]
#[when("the user clears Show Panel Titles")]
#[when("the user selects Show Panel Titles")]
#[then("the ribbon panel titles are hidden")]
#[then("the main panel commands remain visible")]
#[then("the Modify panel expansion arrow remains visible")]
#[when("the user clicks the Modify panel expansion arrow")]
#[then("the panel titles return")]
#[when("the user clears Show Panel Titles from the 3D Model tab context menu")]
#[when("the user selects the Tools tab")]
#[when("the user selects Tools")]
#[then("the Tools panel titles are hidden")]
#[then("the Tools panel titles are also hidden")]
#[when("the user opens the Tools tab context menu")]
#[then("Show Panel Titles is unchecked")]
#[then("Show Panel Titles is unchecked and Tools remains selected")]
#[then("the menu closes and the Tools panel titles are visible")]
#[then("Tools remains selected")]
#[when("the user selects Show Panel Titles from that menu")]
fn ribbon_step_3(world: &mut BddWorld) {
    driver::verify_shell_live(world, "ribbon:3");
}

#[then("the Tools panel titles appear")]
#[when("the user returns to 3D Model")]
#[then("the 3D Model panel titles are visible")]
#[given("the full Tools ribbon uses the Normal appearance")]
#[when("the user right-clicks the Options panel title and opens \"Ribbon Appearance\"")]
#[then("the appearance submenu closes and the panel context menu remains open")]
#[then("the panel context menu closes")]
#[then("the Tools ribbon remains in the Normal appearance")]
#[given("Team Web, Tutorials, and User Commands are enabled in Show Panels")]
#[given("Team Web is disabled while Tutorials and User Commands are enabled in Show Panels")]
#[then("Team Web, Tutorials, and User Commands are checked in the captured panel state")]
#[then("Normal is marked as selected")]
#[then("Normal is still marked as selected")]
#[when("the user opens Show Panels from the same context menu")]
#[then("the appearance submenu closes")]
#[then(
    "the Show Panels submenu lists Measure, Material and Appearance, Options, Clipboard, Find, Team Web, Tutorials, and User Commands with visibility checks"
)]
#[then("the panel context menu remains open")]
#[then("the Tools ribbon remains visible")]
#[given("`fixtures/cad/revolve/revolve-profile.opd` is open and active in the MCAD Software")]
#[given("`fixtures/cad/blank-drawing.odd` is open and active in the MCAD Software")]
#[then("the assembly document remains active")]
#[then("no assembly command has been started")]
#[when("the user selects the Place Views ribbon tab")]
#[when("the user selects the Annotate ribbon tab")]
#[then("the Place Views ribbon displays Create, Modify, Sketch and Sheets groups")]
#[then("the Annotate ribbon displays Dimension, Text and Symbols commands")]
#[given("sketch edit is inactive")]
#[when("the user selects the Sketch ribbon tab")]
#[when("the user selects the Sketch ribbon tab again")]
#[given("the Sketch ribbon tab is selected")]
#[then("Line, Circle, Arc, Rectangle, Fillet, Text and Point are enabled in Create")]
#[then("Line, Circle, Arc, Rectangle, Fillet, Text and Point remain enabled in Create")]
#[then("Project Geometry is disabled")]
#[then("Project Geometry remains disabled")]
#[then("the commands in Modify, Pattern, Constrain, Insert and Format are disabled")]
#[then("the commands in Modify, Pattern, Constrain, Insert and Format remain disabled")]
#[then("the active part and model browser remain visible")]
#[when("the user opens the existing sketch from the model browser")]
#[when("the user opens Sketch1 from the model browser")]
#[then("the Sketch ribbon tab is selected")]
fn ribbon_step_4(world: &mut BddWorld) {
    driver::verify_shell_live(world, "ribbon:4");
}

#[then("the 2D sketch workspace shows the existing profile")]
#[then("Create, Modify, Pattern, Constrain, Insert and Format groups are displayed")]
#[then("Finish is available to exit sketch editing")]
#[when("the user selects Line")]
#[then("the Line command prompt requests a start point")]
#[then("the Line tooltip indicates line and arc creation")]
#[when("the user exits sketch editing with Finish")]
#[then("the previous part workspace and ribbon context return")]
#[then("the existing sketch remains in the model browser")]
#[then("Sketch1 remains in the model browser")]
#[given("unbolded c text and Ready sketch state")]
#[given("the user created and accepted unbolded lowercase c text and exited Text to Ready")]
#[when("the user chooses Edit text, focus the editor, and press Ctrl+A")]
#[when("the user clicks the Bold control")]
#[then("Bold is highlighted and c thickens in the editor and live preview")]
#[then("the character content remains c")]
#[then("the original thinner c returns and the sketch is Ready")]
#[then("the baseline solver count is retained")]
#[when("the user enables strike-through")]
#[then("a line crosses the selected uppercase characters")]
#[given("the identified Text Box control")]
#[given("the Text Box control is available")]
#[when("the user clicks it and open its newly enabled selector")]
#[then("four orientation glyph choices appear")]
#[when("the user chooses the second option and center the preview")]
#[then("the RIGHT-view text becomes horizontally readable")]
#[when("the user opens Background Fill")]
#[then("Fill Color has Sheet Color checked and color controls unavailable")]
#[when("the user cancels Fill Color")]
#[then("Format Text returns without a fill-color edit")]
#[given("the centered uppercase and strike-through preview")]
#[given(
    "the user enables Text Box, selects the second orientation option and chooses center alignment"
)]
#[when("the user positions the caret at the end and use the remembered diameter button")]
#[when("the user positions the caret at the end and uses the remembered diameter button")]
#[then("horizontal blue AB with diameter remains at Ready with 35 dimensions needed")]
#[then("linked Text still displays 10.000")]
#[then("the prior lowercase vertical baseline returns with 38 dimensions needed")]
#[then("the combined uppercase symbol result returns with 35 dimensions needed")]
#[given("the earlier new text containing a was canceled")]
#[given("the user started Text, entered lowercase a, and canceled it")]
fn ribbon_step_5(world: &mut BddWorld) {
    driver::verify_shell_live(world, "ribbon:5");
}

#[when("the user starts Text and choose another insertion point")]
#[then("the font is Tahoma, height is 3.05 mm and width is 100")]
#[given("an editable sketch with 210 dimensions needed")]
#[when("the user starts Text and select insertion location (450,650)")]
#[when("the user starts Text and selects a visible empty insertion location")]
#[then("Format Text opens with an empty editor and Tahoma, 3.05 mm and width 100")]
#[when("the user focuses the editor and press lowercase a")]
#[then("a appears in the editor and the live canvas preview")]
#[then("Format Text closes and the pending text preview disappears")]
#[then("Text remains available for placement")]
#[then("the creation command exits without retained text or solver-count change")]
#[given("existing lowercase ab is unselected")]
#[given(
    "the user has created and accepted lowercase ab text and reopened its editor with the content unselected"
)]
#[when("the user chooses UPPERCASE")]
#[then("the lowercase content remains")]
#[when("the user focuses and select the content and choose UPPERCASE")]
#[then("AB appears in the editor and preview")]
#[given("the new Text editor is empty with Tahoma and 3.05 mm")]
#[when("the user presses a then b separately")]
#[when("the user selects both characters and click Bold")]
#[then("the editor and live preview thicken without changing the entered characters")]
#[when("the user clicks OK then press Escape")]
#[then("the bold text remains at Ready with 33 dimensions needed")]
#[when("the user undoes creation")]
#[then("the text disappears and 28 dimensions needed returns")]
#[when("the user redoes creation")]
#[then("the bold result returns with 33 dimensions needed")]
#[given("an empty text editor is open in an editable sketch")]
#[given("Text has opened an empty Format Text editor in the 28-dimension fixture")]
#[given("Text has opened an empty text editor")]
#[given("Text has opened an empty Format Text editor")]
#[when("the user clicks OK without entering content")]
#[then("the editor closes without validation or visible text")]
#[then("the editor closes without a validation dialog or visible text")]
#[then("the placement prompt remains with 28 dimensions needed")]
#[when("the user chooses the same insertion location")]
#[then("the new editor is empty")]
#[given("the user has committed one valid change through this feature")]
#[given("the user has placed and accepted a text object containing lowercase b")]
#[given("an editable sketch and Text is active")]
fn ribbon_step_6(world: &mut BddWorld) {
    driver::verify_shell_live(world, "ribbon:6");
}

#[given("Text is active")]
#[when("the user selects insertion location (450,650)")]
#[when("the user selects a visible insertion location")]
#[when("the user focuses the empty Format Text editor and press lowercase b")]
#[then("b appears in the editor and live canvas preview")]
#[when("the user clicks OK and press Escape")]
#[then("b remains visible and the sketch returns Ready")]
#[when("the user presses Ctrl+Z once")]
#[when("the user presses Ctrl+Y once")]
#[then("the new b text disappears and the baseline state returns")]
#[then("b returns with its original visible appearance and position")]
#[then("the visible text and solver count return to their pre-undo state")]
#[given("the bold text creation was restored by Redo")]
#[given(
    "the user created and accepted bold lowercase ab text, exited Text, then undid and redid its creation"
)]
#[when("the user double-clicks the text in one supported gesture")]
#[then("Format Text shows Bold highlighted, Tahoma, 3.05 mm and both entered characters")]
#[when("the user cancels the unchanged editor")]
#[then("the accepted text remains")]
#[given("committed b text and Ready sketch state")]
#[given("the user has created and accepted lowercase b text, then exited Text to Ready")]
#[given("the b text remains after a canceled c replacement")]
#[given(
    "the user created and accepted lowercase b text, then opened its editor, previewed c and canceled the replacement"
)]
#[when("the user right-clicks the glyph and choose Edit text")]
#[when("the user chooses Edit text again")]
#[then("Format Text opens containing b and its current formatting")]
#[then("Format Text contains b")]
#[when("the user focuses the editor, press Ctrl+A, and type c")]
#[then("c replaces b in the editor and live canvas preview")]
#[when("the user focuses the editor, press Ctrl+A, type c, and click OK")]
#[then("the original b returns on the canvas")]
#[then("b returns without removing the text object")]
#[then("the sketch returns directly to Ready with its baseline solver count")]
#[then("the solver count remains at its pre-edit value")]
#[then("no new text object is created")]
#[then("c replaces b and the sketch returns directly to Ready")]
#[then("c returns at the same visible location")]
#[when("the user presses Ctrl+Z")]
#[when("the user presses Ctrl+Y")]
#[when("the user presses Redo")]
#[given(
    "Sketch2 contains both stacked fractions, numbered paragraphs, and mixed property/model Text"
)]
fn ribbon_step_7(world: &mut BddWorld) {
    driver::verify_shell_live(world, "ribbon:7");
}

#[given(
    "the user edits the paragraph Text, replaces its content with a and b on separate lines, applies numeric numbering to both paragraphs and accepts the edit"
)]
#[when("the user finishes the sketch and save Part6")]
#[when("the user finishes the sketch and saves the disposable document")]
#[when("the user closes and reopen the saved document in the same application session")]
#[when("the user closes and reopens that document in the same application session")]
#[when("the user chooses Edit Sketch for Sketch2")]
#[then("both stacked fractions remain")]
#[then("the two numbered paragraphs retain a and b with prefixes 1. and 2.")]
#[then("the mixed field resolves to the current document filename and 10.00")]
#[then("the earlier linked field remains 10.000")]
#[given("the MCAD Software is started in a fresh isolated session")]
#[given(
    "a fresh isolated MCAD Software session has No Preset as the new Text default and no preset named f"
)]
#[given(
    "the MCAD Software is started in a fresh isolated session with Tahoma available and set as the initial Text font"
)]
#[given(
    "the MCAD Software is started in a fresh isolated session with No Preset as the new Text default"
)]
#[given(
    "the user creates and accepts blue underlined lowercase ab Text and separate Text linked to the 10 mm d0 model parameter"
)]
#[given("Arial and Tahoma fonts are available")]
#[given(
    "the user creates and accepts bold italic lowercase ab Text and separate Text linked to the 10 mm d0 model parameter"
)]
#[given(
    "the user reopens the ab Text, selects its content, chooses Arial and 6.10 mm, enables underline, selects a blue swatch and sets width to 50"
)]
#[given(
    "the user creates and accepts bold italic underlined blue lowercase ab Text and separate Text linked to the 10 mm d0 model parameter"
)]
#[given(
    "the user reopens the ab Text, selects its content and previews centered horizontal and middle vertical alignment, double spacing, numeric numbering and a diameter symbol"
)]
#[given(
    "the user creates and accepts lowercase ab Text near the sketch origin, then reopens its Format Text editor"
)]
#[given(
    "the user reopens the lowercase Text, chooses the diameter symbol from the symbol palette and cancels that edit"
)]
#[given(
    "the user reopens the lowercase Text, selects its content and previews uppercase and strike-through"
)]
#[given("the user creates separate Text linked to the 10 mm d0 model parameter")]
#[given("the user creates blue uppercase AB Text with a diameter symbol and accepts it")]
#[given("the user creates and accepts blue uppercase AB Text with a diameter symbol")]
#[given(
    "the user creates and accepts blue stacked 1/2 Text with Arial, height 6.10 mm and width 50"
)]
#[given("the user creates preset f from lowercase ab in Format Text and uses it to create Text")]
#[given(
    "the user edits the accepted preset-derived Text content to c, accepts it, and reopens its editor"
)]
#[given("the user creates preset g from a blue stacked fraction with width 100")]
#[given("the user creates preset-derived Text, edits its width to 50 and accepts the edit")]
#[given(
    "Sketch2 contains Text linked to the 10 mm d0 model parameter and has 45 dimensions needed"
)]
#[given("the user opens the blue stacked fraction in Format Text")]
#[given(
    "Sketch2 contains two stacked fractions, a and b paragraphs with literal numeric prefixes, Text linked to d0, and Text with filename and two-decimal d0 fields"
)]
#[given("existing bold italic characters are selected in Format Text")]
#[given("the user created bold italic lowercase ab text and selected it in Format Text")]
#[when("the user opens the font list and choose Arial")]
#[then("the font field shows Arial and the preview changes")]
#[when("the user opens the height list and choose 6.10 mm")]
#[then("the preview enlarges and the height field shows 6.10 mm")]
fn ribbon_step_8(world: &mut BddWorld) {
    driver::verify_shell_live(world, "ribbon:8");
}
