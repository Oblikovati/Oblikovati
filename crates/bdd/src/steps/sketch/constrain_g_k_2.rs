// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch step bindings (`constrain_g_k_2`, #4306).

use super::driver;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("Start Angle is unavailable for the selected line")]
#[when("the user focus the editor and enter a then b separately")]
#[then("purple glyphs appear below the selected line in RIGHT view")]
#[when("the user select the second Position option")]
#[then("the applied preview remains unchanged before Update")]
#[then("the glyphs move above the line")]
#[then("the editor content remains ab")]
#[then("the editor still contains ab")]
#[given(
    "the user starts Geometry Text on the horizontal line, enters ab, applies it with Update, selects the second Position and clicks Update"
)]
#[given("the line-aligned ab with second Position applied")]
#[when("the user select center alignment and click Update")]
#[then("the glyph pair moves near the line middle")]
#[when("the user select right alignment and click Update")]
#[then("the glyph pair moves toward the opposite endpoint")]
#[given(
    "the user starts Geometry Text on the horizontal line, enters ab, selects the second Position and clicks Update with offset 0 and stretch 100"
)]
#[given("line-aligned text at offset 0 and stretch 100")]
#[when("the user focus offset, select its value, enter 2, press Tab and click Update")]
#[then("the glyphs move farther above the line without a validation warning")]
#[when("the user select stretch and enter 5 then 0 separately")]
#[then("stretch displays 50 and the glyph pair narrows")]
#[given(
    "the user opens Geometry Text on the horizontal line, enters ab, sets offset to 2 mm and stretch to 50, and clicks Update"
)]
#[given("text with offset 2 and stretch 50")]
#[when("the user identify and select Fit Text")]
#[then("manual stretch and alignment become unavailable")]
#[then("manual stretch and alignment remain unavailable")]
#[then("the two glyphs spread across the selected line span")]
#[when("the user accept and double-click the accepted glyph")]
#[then("Geometry-Text reopens containing ab")]
#[then("offset is 2.000 mm with Fit Text selected")]
#[given(
    "the user creates ab followed by a degree symbol as Geometry Text on the horizontal line and leaves the editor open"
)]
#[given("the Geometry Text editor is open with ab-degree content")]
#[when("the user click the pencil beside Stretch")]
#[then("Format Text opens over Geometry Text with ab-degree content")]
#[when("the user click the nested Cancel")]
#[then("Geometry Text remains open with its content")]
#[then("the current font field displays Tahoma")]
#[given(
    "the user creates Geometry Text ab on the oblique line, clicks Update and leaves the editor open"
)]
#[given("the Geometry Text editor is open with applied text on an oblique line")]
#[when("the user replace Size with zero and press Tab")]
#[then("a modal message requests a size greater than .01 mm")]
fn constrain_g_k_step_9(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "constrain_g_k:9");
}

#[then("the zero remains selected for correction")]
#[when("the user type 6 and Cancel without Update")]
#[then("the previously applied text remains on the oblique line")]
#[given("Arial is available to the MCAD Software")]
#[given(
    "the user creates ab text on the horizontal line, sets offset to 2 mm, selects Fit Text and applies red 6.10 mm formatting to ab"
)]
#[given(
    "the user adds a degree symbol, replaces the path with the oblique line and applies the update"
)]
#[when("the user finishes the sketch and saves the disposable part as `Part6.opd`")]
#[when("the user closes and reopens `Part6.opd` and edits Sketch2")]
#[then("the text and replacement path are retained")]
#[when("the user reopen Geometry Text")]
#[then("its content and offset 2 mm and Fit Text state are visible")]
#[then("the Size field initially displays 6.10 mm")]
#[given(
    "the user finishes the sketch, saves a disposable `Part6.opd`, closes and reopens it, edits Sketch2 and reopens Geometry Text"
)]
#[when("the user focus the editor and select all content")]
#[then("the font field is blank and Size displays 3.05 mm")]
#[when("the user choose Arial")]
#[then("the selected editor glyphs change before the canvas")]
#[when("the user click Update and OK")]
#[then("the changed on-path glyphs remain and the dialog closes")]
#[given(
    "a copy of `fixtures/cad/horizontal/oblique-rectangle.opd` is open with Sketch1 being edited in RIGHT view"
)]
#[given("an oblique rectangle in the RIGHT view")]
#[when("the user invoke Horizontal and select an edge")]
#[then("the rectangle visibly reorients and a Horizontal relation glyph appears")]
#[given(
    "a writable copy of `fixtures/cad/horizontal/right-targets.opd` is open with Sketch1 being edited in RIGHT view"
)]
#[when("the user press minus")]
#[then("the horizontal cursor badge and selection prompt appear")]
#[when("the user press Escape without selecting geometry")]
#[then("Ready returns without applying a constraint")]
#[given(
    "a copy of `fixtures/cad/horizontal/two-rectangles.opd` is open with Sketch1 being edited in RIGHT view"
)]
#[given("the user invokes Horizontal from the ribbon")]
#[given("Horizontal has been invoked by the ribbon control")]
#[given("its prompt mentions holding Shift to switch modes")]
#[when("the user press and release Shift")]
#[then("the horizontal cursor badge is visible")]
#[then("Ready returns with the two rectangles retained")]
#[given(
    "a writable copy of `fixtures/cad/horizontal/front-lines.opd` is open with Sketch1 being edited in FRONT view"
)]
#[given("two isolated oblique lines in FRONT view")]
#[when("Horizontal selects each line separately")]
#[then("both lines become screen-horizontal in FRONT view")]
#[then("both lines remain screen-horizontal in the FRONT view")]
fn constrain_g_k_step_10(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "constrain_g_k:10");
}

#[when("Escape then Undo then Redo are used")]
#[then("only the lower line returns oblique and then becomes horizontal again")]
#[given(
    "a writable copy of `fixtures/cad/horizontal/front-lines-constrained.opd` is open with Sketch1 being edited in FRONT view"
)]
#[given("a saved document contains two lines with separate Horizontal constraints in FRONT view")]
#[when("Finish and Save are used")]
#[when("the document is closed and reopened")]
#[when("the sketch is edited")]
#[when("Horizontal selects the reopened upper line")]
#[when("Cancel and Escape are used")]
#[when("Cancel then Escape are used")]
#[then("both lines remain in place")]
#[given(
    "a copy of `fixtures/cad/horizontal/measured-points.opd` is open with Sketch1 being edited in RIGHT view"
)]
#[given("the user invokes Horizontal and selects point P")]
#[given("Horizontal is active and a first point has been selected")]
#[when("the user press Escape before selecting a second point")]
#[then("Ready returns without a visible new point-pair relation")]
#[given("the user applies Horizontal to P then Q in this session")]
#[given("the Horizontal constraint on P and Q is committed")]
#[when("the user undo and measure P and Q")]
#[then("their displayed distance is 12.366 millimeters")]
#[when("the user close Measure and redo the constraint and measure again")]
#[then("their displayed distance is 7.908 millimeters")]
#[then("the displayed distance is 7.908 millimeters")]
#[then("both displayed global Z coordinates are -48.052 millimeters")]
#[given("P and Q have their baseline global positions")]
#[given(
    "separate points P and Q at baseline global positions (0.000, -26.793, -38.544) and (0.000, -34.701, -48.052) mm"
)]
#[when("the user apply Horizontal to P followed by Q and leave the command")]
#[when("the user measure the pair")]
#[then("P is X 0.000, Y -26.793, Z -48.052 millimeters")]
#[then("Q is X 0.000, Y -34.701, Z -48.052 millimeters")]
#[when("the user invoke Horizontal and select only the first point")]
#[then("the command prompts for a second point")]
#[then("it requests a second point")]
#[then("no point-pair constraint is committed and neither point moves")]
#[when("the user invoke Horizontal and select the first and second points")]
#[then("P and Q appear in the same screen column in the RIGHT view")]
#[then("the command resets to first selection")]
#[when("the user exit Horizontal and measure the pair")]
#[then("P is (0.000, -26.793, -48.052) mm and Q is (0.000, -34.701, -48.052) mm")]
#[when("the user close Measure and press Ctrl+Z once")]
fn constrain_g_k_step_11(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "constrain_g_k:11");
}

#[when("the user open Measure and select P and Q")]
#[when("the user open Measure and select P and Q again")]
#[then("their displayed global positions match the baseline and their distance is 12.366 mm")]
#[when("the user close Measure and press Ctrl+Y once")]
#[then("their displayed global positions match the committed state and their distance is 7.908 mm")]
#[given(
    "a writable copy of `fixtures/cad/horizontal/fixed-oblique-line.opd` is open with Sketch1 being edited in RIGHT view"
)]
#[given("the independent oblique line has both endpoints fixed")]
#[when("the user invoke Horizontal and select the line interior away from its midpoint")]
#[then(
    "the constraint dialog reports that reference or fixed geometry cannot be constrained or dimensioned"
)]
#[then(
    "the settled Create Constraint dialog reports Cannot constrain or dimension reference or fixed geometry"
)]
#[when("Horizontal selects near its midpoint")]
#[when("Escape cancels and Horizontal selects its interior away from midpoint")]
#[then("the first-selection prompt returns with the line visibly unchanged")]
#[given("a rotated ellipse has an oblique major axis in the RIGHT view")]
#[when("Horizontal hovers its upper extremity")]
#[then("the ellipse highlights green with a dashed major-axis preview")]
#[when("the ellipse is selected and Escape exits")]
#[then("its major axis appears screen-vertical with an orientation glyph")]
#[when("Undo then Redo are used")]
#[then("its oblique form returns followed by its aligned form and glyph")]
#[given("an oblique segment in the RIGHT view")]
#[when("Horizontal selects its interior")]
#[then("it reorients screen-vertical with a Horizontal glyph and resets the selection prompt")]
#[then("Ready returns and the before and after forms are restored")]
#[when("Horizontal selects that aligned line")]
#[then("Sketch constraint already exists is displayed")]
#[when("Prompts is expanded")]
#[then("four warning-frequency choices are visible with Always show this message selected")]
#[then(
    "the other choices offer once per operation, suppress for this session and suppress permanently"
)]
#[then("the existing glyph and aligned line remain without changing a preference")]
#[given("the user applies Horizontal to the independent line in this session")]
#[given("the independent line retains its Horizontal glyph")]
#[when("the glyph is right-clicked")]
#[then("the related line highlights blue and glyph red")]
#[when("Delete is selected")]
#[then("the glyph disappears while the line remains visibly in place")]
#[then("the glyph returns and then disappears")]
#[given("the user activates an oblique endpoint handle of the interpolation spline")]
#[given("no sketch command is active and the handle is the only selected object")]
#[when("the user invokes Horizontal")]
fn constrain_g_k_step_12(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "constrain_g_k:12");
}

#[then("the handle becomes horizontal and the spline visibly changes shape")]
#[then("a Horizontal constraint glyph appears at the handle")]
#[when("the user exits the command and shows geometric constraints")]
#[when("the user selects the new glyph")]
#[then("the Horizontal constraint is the only selected object")]
#[given(
    "writable copies of `fixtures/cad/sketch-image/i.bmp`, `fixtures/cad/sketch-image/i-updated.bmp` and `fixtures/cad/sketch-image/p.png` are staged in a temporary directory"
)]
#[given(
    "the user inserts a writable copy of i.bmp with Link checked as Image1; a writable copy of i-updated.bmp is available for replacement"
)]
#[given("Image1 was inserted with Link checked from the generated i.bmp")]
#[when("the controlled source fixture replaces the working i.bmp bytes with i-updated.bmp")]
#[then("the next reference already shows cyan before explicit Update")]
#[when("the user invoke Image1 Update")]
#[then("the menu closes with the cyan image still visible")]
#[given(
    "the user inserts a writable copy of i.bmp with Link checked as Image1, replaces its bytes with i-updated.bmp, updates the image, saves the working native document, closes it, and temporarily renames only that working i.bmp"
)]
#[given("the working native document is saved and closed with linked i.bmp")]
#[given("only that generated source is temporarily renamed")]
#[when("the user reopens the working native document")]
#[then("Resolve Link identifies i.bmp and its containing saved native document")]
#[when("the user click Skip")]
#[then("the native document opens and the saved cyan image remains visible")]
#[given(
    "the user inserts a writable copy of i.bmp with Link checked as Image1 and a writable copy of p.png with Link unchecked as Image2, saves and closes the working native document, and temporarily renames only the working p.png"
)]
#[given("the saved native document contains linked Image1 and Link-unchecked PNG Image2")]
#[given("the linked BMP source is available and only the PNG source is withheld")]
#[then("it opens directly with both image renderings")]
#[then("no Resolve Link prompt for p.png appears")]
#[when("the user edit Sketch2")]
#[then("Image1 and Image2 remain")]
#[when("the user toggle Image2 Visibility off")]
#[when("the user toggle Visibility on")]
#[then("its bitmap is hidden and its browser node remains")]
#[when("the user reopen the menu")]
#[then("its bitmap returns")]
#[given("a copy of `fixtures/cad/sketch-image/sketch2-52.opd` is open with Sketch2 being edited")]
#[given(
    "a writable copy of `fixtures/cad/sketch-image/sketch2-52.opd` is open with Sketch2 being edited"
)]
#[given(
    "a writable copy of `fixtures/cad/sketch-image/sketch-259.opd` is open with Sketch1 being edited"
)]
#[given(
    "a writable copy of `fixtures/cad/sketch-image/sketch-255.opd` is open with Sketch1 being edited"
)]
#[given("an editable planar sketch and a local reference image file")]
#[given(
    "the user opens Image and selects `fixtures/cad/sketch-image/checkerboard.bmp` in the file chooser without enabling Link"
)]
#[given("a checkerboard bitmap is selected in the Image file chooser")]
#[given("Link is unchecked")]
#[when("the user click Open and then a canvas placement point")]
fn constrain_g_k_step_13(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "constrain_g_k:13");
}

#[then("the checkerboard appears and the command remains ready for another placement")]
#[then("the image remains and the sketch returns Ready")]
#[then("the already placed image remains and the sketch returns Ready")]
#[when("the user open Image and cancel its file chooser")]
#[then("the chooser closes without a visible new image")]
#[given(
    "the user inserts `fixtures/cad/sketch-image/checkerboard.bmp` with Link unchecked and places one image without exiting the placement command"
)]
#[given("the user have placed one image and Select Sketch Point remains active")]
#[given(
    "the user inserts `fixtures/cad/sketch-image/checkerboard.bmp` with Link unchecked, places it, and exits the placement command in this session"
)]
#[given("the initial checkerboard insertion has ended at Ready")]
#[then("the image disappears")]
#[then("the checkerboard is restored")]
#[given("Sketch2 is Ready with 52 dimensions needed")]
#[when("the user open Image and select `fixtures/cad/sketch-image/i.bmp`")]
#[when("the user check Link and click Open")]
#[when("the user click the clear lower-right canvas point and press Escape")]
#[then("Image1 is retained and 56 dimensions needed is displayed")]
#[then("the colored corners distinguish its orientation from the symmetric earlier fixture")]
#[when("the user open Image and enable Link without selecting a file")]
#[then("Link is checked in the file dialog")]
#[then("Open closes and the sketch returns Ready without a new image or placement outline")]
#[when("the user reopen Image")]
#[then("Link is unchecked and the filename is blank")]
#[given("the Image Open dialog shows All Image Files")]
#[when("the user expand the file type list")]
#[when("expand its file-type list")]
#[then("the list includes bitmap, GIF, JPEG, PNG, workbook, document and all-files filters")]
#[then("image, document and All Files filters are visible")]
#[then("the list closes while Open remains active with All Image Files selected")]
#[then("only the filter list closes")]
#[given("the sketch is Ready with count 259")]
#[when("the user open Image and check Link")]
#[then("the sketch returns Ready without a new visible image or browser node")]
#[then("Link is unchecked and All Image Files remains selected")]
#[given(
    "the user inserts `fixtures/cad/sketch-image/i.bmp` as Image1, exits placement, then opens Image and navigates to `fixtures/cad/sketch-image`"
)]
#[given(
    "the user inserts `fixtures/cad/sketch-image/i.bmp` with Link checked as Image1, exits placement, then opens Image and navigates to `fixtures/cad/sketch-image`"
)]
#[given("a reference bitmap is available in the file picker")]
#[when("the user select its row, check Link and click Open separately")]
#[then("Select Sketch Point and a placement outline appear")]
#[then("the placement prompt and outline appear")]
#[when("the user click a clear canvas point and press Escape")]
fn constrain_g_k_step_14(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "constrain_g_k:14");
}

#[when("the user place it and press Escape")]
#[then("Image2 remains in the browser and checkerboard is visible with count 263")]
#[then("no image property operations have been performed since insertion")]
#[when("the user undo insertion")]
#[then("Image2 and its browser node disappear and count is 259")]
#[then("Image2 and its browser node disappear and count returns to 259")]
#[when("the user redo insertion")]
#[then("the unmasked original-orientation checkerboard returns with count 263")]
#[then("the prior sketch is restored with count 259")]
#[given("the user opens the Image file chooser and navigates to `fixtures/cad/sketch-image`")]
#[given("the Image file picker is open and `fixtures/cad/sketch-image/z.bmp` is available")]
#[when("the user select and Open the 50-byte malformed z.bmp")]
#[then("a modal says that z.bmp is too large to insert")]
#[when("the user acknowledge it")]
#[then("the sketch returns without another image node")]
#[given("the Image file picker is open and the PNG fixture is available")]
#[when("the user select p.png with Link unchecked and click Open")]
#[then("Image2 remains and 60 dimensions needed is displayed")]
#[given(
    "the user inserts `fixtures/cad/sketch-image/i.bmp` as Image1, then inserts `fixtures/cad/sketch-image/checkerboard.bmp` with Link checked as Image2 and exits placement"
)]
#[given(
    "the user inserts `fixtures/cad/sketch-image/i.bmp` as Image1, then inserts `fixtures/cad/sketch-image/checkerboard.bmp` with Link checked as Image2 and exits placement in this session"
)]
#[given("a newly inserted linked Image2")]
#[when("the user open its Properties from the browser context menu")]
#[when("the user reopen Image Properties")]
#[then("Not transparent is selected and four Orientation icons are visible")]
#[when("the user click the lower-right Orientation icon")]
#[when("the user click lower-right Orientation")]
#[when("the user click upper-left Orientation")]
#[when("the user click upper-right Orientation")]
#[when("the user click lower-left Orientation")]
#[then("the checker pattern phase changes within the same apparent bounds")]
#[when("the user select Use Mask")]
#[then("yellow checker squares become background-colored")]
#[then("the mask effect remains after both dialogs close")]
#[then("the mask effect returns")]
#[when("the user open Set Chroma Key and expand Define Custom Colors")]
#[then("RGB 240/180/40 and Hue/Sat/Lum 28/209/132 are displayed")]
#[when("the user cancel Color and press Escape in Image Properties")]
#[then("Use Mask remains selected")]
#[when("the user close unchanged Properties with OK and undo")]
#[then("yellow checker squares return while Image2 remains")]
fn constrain_g_k_step_15(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "constrain_g_k:15");
}

#[when("the user undo mask and then the preceding orientation operation separately")]
#[then("the original checker phase returns")]
#[given(
    "the user inserts `fixtures/cad/sketch-image/i.bmp`, opens its Properties, and chooses the orientation showing green and white above red and blue"
)]
#[given("Image Properties is open for an image with screen corners green white over red blue")]
#[then("its corners become white blue over green red and the bar is vertical")]
#[then("the baseline corners and horizontal bar return")]
#[then("corners become red blue over green white")]
#[then("corners become blue red over white green")]
#[given(
    "the user inserts a writable copy of i.bmp, opens Image Properties and selects the reflected orientation with Not transparent"
)]
#[given("the reflected asymmetric image has Not transparent selected")]
#[then("its white corner becomes background-colored")]
#[when("the user open Set Chroma Key and select basic red and accept Color")]
#[then("the white corner returns and the fixture red remains visible")]
#[when("the user close Properties and save and reopen the document")]
#[when("the user inspect Properties and Set Chroma Key")]
#[then("Use Mask and the red selection are retained")]
#[given("the restored linked Image2 at its original bounds and count 263")]
#[when("the user perform interior and corner drags separately")]
#[then("its visible bounds remain unchanged in those trials")]
#[when("the user select Image2 in the browser and invoke Move")]
#[when("select its right boundary and activate Base Point")]
#[then("Select base point appears")]
#[when("the user click its lower-left corner and an endpoint 100 pixels above it")]
#[then("the whole checkerboard moves upward and Select geometry to move appears")]
#[when("the user press Escape and then click Done separately")]
#[then("Move closes and the relocated image remains with count 263")]
#[then("the original image location returns")]
#[then("the original location is restored")]
#[then("the relocated image returns")]
#[given(
    "the user measures Image2 boundaries and confirms the original lengths are 22.575 mm and 16.931 mm before closing Measure"
)]
#[given("Image2 restored to its original location and size")]
#[when("the user invoke Scale and select its right boundary")]
#[when("activate Base Point and select its lower-left corner")]
#[then("factor 0,000 is selected and Apply is disabled")]
#[then("an enlarged boundary previews and Apply becomes enabled")]
#[when("the user click Apply and then Done separately")]
#[then("the enlarged bitmap remains with count 263")]
#[when("the user measure its right and lower boundaries separately")]
#[then("lengths are 45,150 mm and 33,862 mm respectively")]
#[then("the original image size returns")]
fn constrain_g_k_step_16(world: &mut BddWorld) {
    driver::verify_sketch_live(world, "constrain_g_k:16");
}
