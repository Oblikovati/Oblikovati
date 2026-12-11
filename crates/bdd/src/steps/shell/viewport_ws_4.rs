// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell step bindings (`viewport_ws_4`, #4307).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("a panel-add control remains at the upper left of the workspace")]
#[when("I open the plus control")]
#[when("the user opens the plus control")]
#[when("I open the panel-add control")]
#[when("the user opens the panel-add control")]
#[then("the panel list offers Model Browser")]
#[when("I select Model Browser")]
#[when("the user selects Model Browser")]
#[then("the browser returns to the left")]
#[then("the model browser returns to the left")]
#[then("it displays the drawing resources and sheet tree")]
#[then("the drawing resources and sheet tree are displayed")]
#[given("an additional log panel is available in the browser's plus menu")]
#[when("I add the log panel from the plus menu")]
#[when("the user adds the log panel from the plus menu")]
#[then("the log panel becomes active in the same dock")]
#[then("the log area is displayed in the dock")]
#[then("the Model browser remains available as a tab")]
#[when("I select the Model browser tab")]
#[when("the user selects the Model browser tab")]
#[when("I select the log panel tab")]
#[when("the user selects the log panel tab")]
#[when("I close the log panel tab")]
#[when("the user closes the log panel tab")]
#[then("the Model browser is displayed")]
#[given("the View ribbon tab is active")]
#[when("the user opens the User Interface menu")]
#[then(
    "the menu lists the viewport orientation control, navigation bar, contextual command toolbar, status bar, document tabs, marking menu, model browser, rule log, rule automation and favorites"
)]
#[then(
    "the menu lists ViewCube, Navigation Bar, Mini-Toolbar, Status Bar, Document Tabs, Marking Menu, Model Browser, iLogic Log, iLogic and Favorites"
)]
#[then(
    "the viewport orientation control, navigation bar, status bar, document tabs, marking menu and model browser are checked"
)]
#[then(
    "ViewCube, Navigation Bar, Status Bar, Document Tabs, Marking Menu and Model Browser are checked"
)]
#[then("the contextual command toolbar, rule log, rule automation and favorites are unchecked")]
#[then("Mini-Toolbar, iLogic Log, iLogic and Favorites are unchecked")]
#[then("the part remains visible in the viewport")]
#[given("`fixtures/cad/workspace-layout-native.opd` is open in the MCAD Software")]
#[given("`fixtures/cad/workspace-layout-native.opd` is active in the MCAD Software")]
#[given(
    "`fixtures/cad/workspace-layout-native.opd` is open in the MCAD Software with nested model browser branches"
)]
#[given(
    "`fixtures/cad/workspace-layout-native.opd` is active in the MCAD Software with a 20 mm new-solid extrusion"
)]
#[given(
    "`fixtures/cad/workspace-layout-native.opd` is active in the MCAD Software with an extrusion and its underlying dimensioned sketch"
)]
#[given("`fixtures/cad/workspace-layout-points.opd` is open in the MCAD Software")]
fn viewport_ws_step_25(world: &mut BddWorld) {
    driver::verify_shell_live(world, "viewport_ws:25");
}

#[given(
    "`fixtures/cad/workspace-layout-points.opd` is open in the MCAD Software with multiple work points and other features"
)]
#[given("Sketch1 is being edited")]
#[then("InspectionPointA, InspectionPointB and InspectionPointC are shown in the browser")]
#[then("the axis row retains a focus outline")]
#[then("the Center Point row retains a focus outline")]
#[given("a part document is open in the MCAD Software")]
#[given("the 3D Model ribbon is active")]
#[given("the 3D Model ribbon tab is active")]
#[when("I select the View ribbon tab")]
#[then("the ribbon displays view, appearance, window and navigation controls")]
#[then("the ribbon displays Visibility, Appearance and Windows panels")]
#[then("the viewport navigation controls remain at the right edge")]
#[then("the active document remains displayed")]
#[given("the model browser is visible at the left of the workspace")]
#[given("the model browser is docked to the left edge of the workspace")]
#[when("I open the User Interface menu from the View ribbon tab")]
#[when("the user opens the User Interface menu from the View ribbon tab")]
#[when("I reopen the User Interface menu")]
#[when("the user reopens the User Interface menu")]
#[when("I clear the Model Browser option")]
#[when("the user clears the Model Browser option")]
#[when("I select the Model Browser option again")]
#[when("the user selects the Model Browser option again")]
#[then("the model browser is hidden")]
#[then("the viewport extends into the space it occupied")]
#[then("the drawing area extends into the space it occupied")]
#[then("the viewport occupies the space previously used by the docked browser")]
#[then("the sketch viewport extends into the freed space")]
#[then("the Model Browser option is unchecked")]
#[then("the Model Browser option is checked")]
#[then("the model browser returns to the left of the workspace")]
#[then("the model browser docks at the left edge")]
#[when("the user drags the model browser by its header into the viewport")]
#[when("I drag the model browser by its header into the viewport")]
#[then("the model browser becomes a floating panel over the viewport")]
#[when("the user drags the floating browser by its header to the left edge of the workspace")]
#[when("the user drags its header to the left edge of the workspace")]
#[when("I drag the floating browser by its header to the left edge of the workspace")]
#[when("I drag its header to the left edge of the workspace")]
#[when("I drag the floating browser header to the left edge of the workspace")]
fn viewport_ws_step_26(world: &mut BddWorld) {
    driver::verify_shell_live(world, "viewport_ws:26");
}

#[when("the user drags the floating browser header to the left edge of the workspace")]
#[when("the user drags its header to the right edge of the workspace")]
#[when("I drag its header to the right edge of the workspace")]
#[then("the viewport occupies the remaining workspace")]
#[then("the model browser docks at the right edge")]
#[then("the viewport occupies the workspace to its left")]
#[given("the model browser is docked to the left of the viewport")]
#[when("I drag the boundary between the model browser and viewport to the right")]
#[when("the user drags the boundary between the model browser and viewport to the right")]
#[then("the model browser becomes wider")]
#[then("the viewport becomes narrower")]
#[then("the document and model tree remain displayed")]
#[when("I drag the boundary back to its original position")]
#[when("the user drags the boundary back to its original position")]
#[then("the model browser and viewport return to their previous widths")]
#[then("the application controls occupy the top row")]
#[then("the ribbon tabs appear below the application controls")]
#[then("the active ribbon tab displays grouped commands below the tab row")]
#[given("the quick access toolbar is configured to appear above the ribbon")]
#[given("the ribbon is docked at the top in its expanded Normal appearance")]
#[then("quick access remains in the top application bar alongside document context")]
#[then("File appears at the leading edge of the ribbon tab row beneath that bar")]
#[then("the ribbon tabs share that row with File")]
#[then("the selected View tab is visually distinct from the other tabs")]
#[then("the View command panels occupy a separate row beneath the tabs")]
#[then("each visible panel title sits below its commands")]
#[when("the user inspects the ribbon navigation row")]
#[then("File and the command tabs share one row beneath the application bar")]
#[then("the Tools ribbon tab appears once in that row")]
#[then("no separate Tools menu appears before the ribbon tabs")]
#[then("the active part remains displayed")]
#[given("the ribbon, model browser, viewport, document tabs and status area are visible")]
#[when("the user inspects the spacing between workspace regions and their controls")]
#[then("adjacent workspace regions share their intended borders without stray gutters")]
#[then("controls within each region use a consistent inset from that region's border")]
#[then("the ribbon command groups use even spacing between neighboring groups")]
#[then("the browser, viewport, document tabs and status area align to their shared edges")]
#[then("no region has an unexplained extra margin or padding")]
#[given("the ribbon and model browser are visible")]
#[when("the user inspects the workspace layout")]
fn viewport_ws_step_27(world: &mut BddWorld) {
    driver::verify_shell_live(world, "viewport_ws:27");
}

#[then("the document tab strip appears below the model browser and viewport")]
#[then("the status area appears below the document tab strip")]
#[then("no document tab strip separates the ribbon from the viewport")]
#[then("the active document remains visible in the viewport")]
#[given("the model browser is docked at the left")]
#[given("the 3D Model ribbon is expanded at the top")]
#[then("the ribbon shows tabs and grouped commands above the workspace")]
#[then("the model browser and viewport occupy the workspace below the ribbon")]
#[then("the model browser shows the part hierarchy at the left")]
#[then("the viewport displays the part to the right of the browser")]
#[then("the document tab strip shows Home and the active part below the workspace")]
#[then("the status area is visible along the bottom")]
#[given("the model browser is docked at the left with its default width")]
#[when("the user inspects the workspace proportions")]
#[when("the user inspects the workspace boundaries")]
#[when("the user inspects the bottom workspace rows")]
#[then("the model browser occupies about one quarter of the available workspace width")]
#[then("the viewport occupies the remaining width beside the browser")]
#[then("the viewport begins at the browser's shared divider without an empty gutter")]
#[then("the model browser begins at the left content edge directly below the ribbon")]
#[then("the viewport fills the remaining content width")]
#[then("the ribbon, browser, viewport and status area use aligned outer edges")]
#[then("the browser extends to the status area above the bottom row")]
#[then("the document tab strip begins at the viewport's left edge")]
#[then("no document tabs appear below the model browser")]
#[then("the document tab strip ends at the viewport's right edge")]
#[then("the status area spans the full application width")]
fn viewport_ws_step_28(world: &mut BddWorld) {
    driver::verify_shell_live(world, "viewport_ws:28");
}

#[when(expr = "I click direction button {int} once")]
#[when(expr = "the user clicks direction button {int} once")]
#[when(regex = r#"^the user opens browser search and enters "(axis|AXIS|origin)"$"#)]
#[when(regex = r#"^the user selects all search text and replaces it with "([^"]*)"$"#)]
#[when(expr = "I enter {string}")]
#[when(expr = "the user types {string} without clicking another control")]
#[then(expr = "Model becomes active with {string} still in the focused search field")]
fn viewport_ws_step_29(world: &mut BddWorld, _a0: String) {
    driver::verify_shell_live(world, "viewport_ws:29");
}
