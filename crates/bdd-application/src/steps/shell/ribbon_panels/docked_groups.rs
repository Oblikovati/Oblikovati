// SPDX-License-Identifier: GPL-2.0-only
//! The panels of a ribbon at a side or in its own window: one button for each, and its commands
//! beside it.

use super::{
    checks::check,
    claims::{Claim, Dock},
    docking::place_in,
    drive,
    setup::establish_claims,
    view::{Place, RibbonView},
};
use crate::{
    steps::{
        drawing::frame_probe::pictures_at,
        expect,
        shell::{
            live_controls::{await_absent, await_control, click, eventually},
            live_shell::active_document_type,
            shared as ops,
            tabs_docking_frame_group::assert_sketch_unchanged,
        },
    },
    wait::wait_until_or_last,
    world::BddWorld,
};
use cucumber::{gherkin::Step, given, then, when};

const START: &str = "Start 2D Sketch";
const MODEL: Claim = Claim::Tab("3D Model", true);
const WORK: [&str; 4] = ["Plane", "Axis", "Point", "UCS"];
const NOTES: [&str; 3] = ["Leader Text", "General Note", "General Profile Note"];
const DOCUMENTS: [&str; 3] = [
    "fixtures/cad/blank-metric-part.opd",
    "fixtures/cad/blank-metric-assembly.oad",
    "fixtures/cad/ribbon-docking/native-sheet-metal.opd",
];

fn view(world: &BddWorld) -> RibbonView {
    RibbonView::read(world).expect("accessible widgets")
}

fn ribbon_place(view: &RibbonView) -> Result<Place, String> {
    let ribbon = view.named("Ribbon").and_then(|it| it.bounds);
    ribbon.ok_or_else(|| "expected the ribbon in the window".into())
}

/// The title bar is the first line of the window of the ribbon.
#[when("the user right-clicks the floating ribbon title bar")]
#[when("the user right-clicks the floating ribbon title")]
#[when("the user opens the floating title menu again")]
fn open_window_menu(world: &mut BddWorld) {
    let [x, y, width, _] = ribbon_place(&view(world)).expect("floating ribbon");
    let title = [x + width / 2, y + 10];
    world.right_click_at(title).expect("open the title menu");
    await_control(world, "list item", "Dock to Top");
}

#[when("the user right-clicks the active 3D Model tab and chooses Undock Ribbon")]
fn undock_from_tab(world: &mut BddWorld) {
    drive::open_tab_menu(world, "3D Model");
    click(world, "list item", "Undock Ribbon");
}

#[when("the user selects Dock to Top")]
#[when("the user chooses Dock to Top")]
#[when("chooses Dock to Top")]
fn choose_top(world: &mut BddWorld) {
    click(world, "list item", "Dock to Top");
}

#[when("chooses Dock to Left from the floating title menu")]
#[when("chooses Dock to Right from the floating title menu")]
#[when("the user docks the floating ribbon at the top")]
fn dock_from_window(world: &mut BddWorld, step: &Step) {
    open_window_menu(world);
    let row = match place_in(&step.value) {
        Dock::Left => "Dock to Left",
        Dock::Right => "Dock to Right",
        _ => "Dock to Top",
    };
    click(world, "list item", row);
}

#[then("a menu offers \"Dock to Top\", \"Dock to Left\", and \"Dock to Right\"")]
#[then("the title menu offers Dock to Top, Dock to Left, and Dock to Right")]
#[then("the context menu offers Dock to Top, Dock to Left and docks to Right")]
#[then("the menu offers Dock to Top, Dock to Left and docks to Right")]
fn window_menu_has_places(world: &mut BddWorld) {
    expect::text_shown(world, &["Dock to Top", "Dock to Left", "Dock to Right"]);
}

#[then("it does not offer Undock Ribbon")]
fn window_menu_cannot_undock(world: &mut BddWorld) {
    expect::text_absent(world, &["Undock Ribbon"]);
}

#[then("the title menu closes")]
fn window_menu_closes(world: &mut BddWorld) {
    await_absent(world, "list item", "Dock to Top");
}

#[then("the ribbon floats over the workspace")]
#[then("the ribbon floats over the workspace in a vertical panel")]
#[then("the ribbon floats vertically over the workspace")]
#[then("the ribbon remains floating")]
fn ribbon_floats(world: &mut BddWorld) {
    check(world, &[Claim::Dock(Dock::Floating)]);
}

/// Each panel is a button in the window of the ribbon.
fn expect_groups(world: &BddWorld, names: &[&str]) {
    eventually("panels of the ribbon", || shows_groups(world, names));
}

fn shows_groups(world: &BddWorld, names: &[&str]) -> Result<(), String> {
    let view = RibbonView::read(world)?;
    let [_, top, _, height] = ribbon_place(&view)?;
    let is_shown = |name: &&&str| {
        let place = view.strip_place(name);
        place.is_some_and(|it| it[1] + it[3] > top && it[1] < top + height)
    };
    let missing: Vec<_> = names.iter().filter(|it| !is_shown(it)).collect();
    let message = || format!("expected them in the ribbon: {missing:?}");
    missing.is_empty().then_some(()).ok_or_else(message)
}

#[then("its tabs and 3D Model group buttons remain visible")]
#[then("the 3D Model command groups are stacked beside the tabs")]
#[then("the floating ribbon displays its 3D Model groups again")]
#[then("the modeling groups return")]
#[then("the 3D Model tab and groups are active")]
fn model_groups_are_there(world: &mut BddWorld) {
    check(world, &[MODEL]);
    // A floating ribbon keeps its scroll position, thus the first groups can be above its edge.
    if view(world).dock() == Ok(Dock::Floating) {
        await_control(world, "button", START);
        return expect_groups(world, &["Modify"]);
    }
    expect_groups(world, &["Sketch", "Create", "Modify"]);
}

#[given("the 3D Model ribbon is docked on the left with Modify and Work Features buttons visible")]
fn left_groups(world: &mut BddWorld) {
    establish_claims(world, vec![Claim::Part, MODEL, Claim::Dock(Dock::Left)]);
    expect_groups(world, &["Modify", "Work Features"]);
}

#[given("Modify and Work Features are shown as compact group buttons")]
#[given("Modify and Work Features are displayed as compact group buttons")]
fn small_groups(world: &mut BddWorld) {
    expect_groups(world, &["Modify", "Work Features"]);
}

#[then("Modify is represented by a compact panel button")]
fn modify_is_small(world: &mut BddWorld) {
    expect_groups(world, &["Modify"]);
}

#[given("no adjacent group panel is open")]
#[then("the command list closes")]
#[then("the Modify panel closes")]
#[then("the Notes panel closes")]
#[then("the temporary command panel closes")]
fn no_group_is_open(world: &mut BddWorld) {
    check(world, &[Claim::Temporary(false)]);
}

#[when("the user selects the Work Features group button")]
#[when("the user selects Work Features")]
#[when("the user selects the Notes group")]
#[when("the user selects Notes")]
pub(super) fn open_group(world: &mut BddWorld, step: &Step) {
    let names = ["Work Features", "Modify", "Notes"];
    let name = names.into_iter().find(|it| step.value.contains(it));
    let name = name.expect("a panel in the step");
    click(world, "button", &format!("{name} panel"));
}

/// The button of the open panel has the color of a selected control.
pub(super) fn expect_blue(world: &mut BddWorld, panel: &str) {
    // The open window has a title with the same name.
    let place = view(world).strip_place(panel);
    let place = place.expect("a button on the screen");
    let picture = pictures_at(world, &[place], 12).remove(0);
    let is_blue = |it: &&[u8; 3]| it[2] > it[0].saturating_add(40);
    let count = picture.iter().filter(is_blue).count();
    let share = count as f64 / picture.len() as f64;
    assert!(
        share > 0.5,
        "{panel}: expected a blue button, got {share:.2}"
    );
}

#[then("the Modify button is highlighted blue")]
#[then("Modify is highlighted blue")]
#[then("Modify is highlighted")]
#[then("the Modify group button is highlighted")]
#[then("Work Features is highlighted blue")]
#[then("the Work Features group button is highlighted")]
fn group_is_blue(world: &mut BddWorld, step: &Step) {
    let is_work = step.value.contains("Work Features");
    check(world, &[Claim::Temporary(true)]);
    expect_blue(world, if is_work { "Work Features" } else { "Modify" });
}

fn expect_commands(world: &BddWorld, wanted: &[&str], there: bool) {
    eventually("commands beside the ribbon", || {
        let view = RibbonView::read(world)?;
        let commands = view.temporary_commands();
        let shown: Vec<_> = commands.iter().map(|it| &*it.name).collect();
        let is_right = wanted.iter().all(|it| shown.contains(it) == there);
        let message = || format!("expected {wanted:?} there = {there}, got {shown:?}");
        is_right.then_some(()).ok_or_else(message)
    });
}

#[then(
    "an adjacent command list opens with Hole, Slot, Fillet, Chamfer, Shell, and other Modify commands"
)]
#[then(
    "an adjacent panel lists Hole, Slot, Fillet, Chamfer, Shell, Draft, and other Modify commands"
)]
fn modify_has_commands(world: &mut BddWorld, step: &Step) {
    let named = ["Hole", "Slot", "Fillet", "Chamfer", "Shell", "Draft"];
    let wanted: Vec<_> = named
        .into_iter()
        .filter(|it| step.value.contains(it))
        .collect();
    expect_commands(world, &wanted, true);
}

#[then("an adjacent panel lists Plane, Axis, Point, and UCS")]
#[then("lists Plane, Axis, Point and UCS")]
#[then("the panel displays Plane, Axis, Point and UCS")]
fn work_has_commands(world: &mut BddWorld) {
    expect_commands(world, &WORK, true);
}

#[then("the Work Features panel closes")]
fn work_is_gone(world: &mut BddWorld) {
    expect_commands(world, &["UCS"], false);
}

#[then("its command panel replaces the Modify panel")]
fn work_replaces_modify(world: &mut BddWorld) {
    expect_commands(world, &["Fillet"], false);
    expect_commands(world, &WORK, true);
}

#[then("an adjacent panel displays Leader Text, General Note, and General Profile Note commands")]
#[then("the adjacent panel lists Leader Text, General Note and General Profile Note")]
fn notes_have_commands(world: &mut BddWorld) {
    expect::text_shown(world, &NOTES);
}

#[then("its command panel opens to the left of the ribbon")]
#[then("a temporary Modify panel opens to the left of the ribbon")]
fn commands_are_left(world: &mut BddWorld) {
    eventually("place of the commands", || {
        let view = RibbonView::read(world)?;
        let window = view
            .named("Temporary ribbon panel")
            .and_then(|it| it.bounds);
        let [x, _, width, _] = window.ok_or("expected the commands of the panel")?;
        let ribbon = ribbon_place(&view)?[0];
        let is_left = x + width <= ribbon + 4;
        let message = || format!("expected {x} + {width} left of {ribbon}");
        is_left.then_some(()).ok_or_else(message)
    });
}

#[when("the user selects a face in the viewport outside the command list")]
fn choose_face(world: &mut BddWorld) {
    let face = drive::face_of_block(world);
    world.click_at(face).expect("click a face");
}

#[then("the face is highlighted with a one-face selection indicator")]
fn face_is_chosen(world: &mut BddWorld) {
    expect::text_shown(world, &["1 Face"]);
}

#[then("the face selection clears")]
fn face_is_free(world: &mut BddWorld) {
    expect::text_absent(world, &["1 Face"]);
}

#[when("the user clicks empty workspace outside the part")]
fn click_beside_part(world: &mut BddWorld) {
    drive::click_free_space(world);
}

#[given("the floating 3D Model ribbon shows Start 2D Sketch above the lower groups")]
fn start_is_first(world: &mut BddWorld) {
    let claims = vec![Claim::Part, MODEL, Claim::Dock(Dock::Floating)];
    establish_claims(world, claims);
    await_control(world, "button", START);
}

#[when("the user scrolls down in the floating ribbon group list")]
fn scroll_groups(world: &mut BddWorld) {
    let [x, y, width, height] = ribbon_place(&view(world)).expect("floating ribbon");
    let [x, y] = [x + width * 3 / 4, y + height / 2];
    // The user stops when the lower groups are in the list.
    eventually("start command above the list", || {
        world.scroll_at(x, y, -1)?;
        let time = std::time::Duration::from_millis(200);
        let shown = || start_is_out(world).and_then(|()| shows_groups(world, &LOWER_GROUPS));
        wait_until_or_last(time, shown, Result::is_ok)
    });
}

fn start_is_out(world: &BddWorld) -> Result<(), String> {
    let view = RibbonView::read(world)?;
    let top = ribbon_place(&view)?[1];
    let place = view.named(START).and_then(|it| it.bounds);
    let is_out = place.is_none_or(|it| it[1] + it[3] / 2 < top + 20);
    let message = || format!("expected it above {top}, got {place:?}");
    is_out.then_some(()).ok_or_else(message)
}

#[then("Start 2D Sketch scrolls out of view")]
fn start_is_hidden(world: &mut BddWorld) {
    start_is_out(world).expect("start command above the list");
}

#[then("Shape Generator, Work Features, Pattern, and Create Freeform are visible")]
fn last_groups_are_there(world: &mut BddWorld) {
    expect_groups(world, &LOWER_GROUPS);
}

const LOWER_GROUPS: [&str; 4] = [
    "Shape Generator",
    "Work Features",
    "Pattern",
    "Create Freeform",
];

#[when("the user selects the Annotate tab on the floating ribbon")]
#[when("the user selects Annotate")]
#[when("the user selects 3D Model")]
fn choose_tab(world: &mut BddWorld, step: &Step) {
    let is_model = step.value.contains("3D Model");
    drive::show_tab(world, if is_model { "3D Model" } else { "Annotate" });
}

#[then(
    "the ribbon displays Geometric Annotation, General Annotation, Notes, Manage, and Tolerance Analysis groups"
)]
#[then("the ribbon displays its annotation groups")]
fn annotation_groups(world: &mut BddWorld) {
    check(world, &[Claim::Tab("Annotate", true)]);
    let first = ["Geometric Annotation", "General Annotation", "Notes"];
    expect_groups(world, &first);
    expect_groups(world, &["Manage", "Tolerance Analysis"]);
}

#[then("the sketch tools appear in a vertical group column")]
fn sketch_groups(world: &mut BddWorld) {
    check(
        world,
        &[Claim::Dock(Dock::Left), Claim::Tab("Sketch", true)],
    );
    expect_groups(world, &["Create", "Constrain"]);
}

#[then("Finish remains visible in the Exit group at the bottom")]
fn finish_is_last(world: &mut BddWorld) {
    let finish = await_control(world, "button", "Finish Sketch").bounds;
    let group = await_control(world, "button", "Constrain panel").bounds;
    assert!(
        finish.unwrap()[1] > group.unwrap()[1],
        "{finish:?} {group:?}"
    );
}

#[then("sketch editing ends and the part model view returns")]
fn sketch_ends(world: &mut BddWorld) {
    check(world, &[Claim::Sketch(false), Claim::Part]);
}

#[then("no sketch geometry has changed")]
fn sketch_is_empty(world: &mut BddWorld) {
    assert_sketch_unchanged(world);
    expect::browser_rows(world, &["Sketch1"], true);
}

#[given(
    "`fixtures/cad/blank-metric-part.opd`, `fixtures/cad/blank-metric-assembly.oad` and `fixtures/cad/ribbon-docking/native-sheet-metal.opd` are open in the MCAD Software"
)]
fn three_documents(world: &mut BddWorld) {
    for file in DOCUMENTS {
        // A live open starts the application again, thus it closes the document before it.
        ops::open_fixture_doc(world, file);
    }
}

#[given("`blank-metric-part.opd` is active with the ribbon docked on the left")]
fn part_with_left_ribbon(world: &mut BddWorld) {
    choose_file(world, 0);
    establish_claims(world, vec![Claim::Part, Claim::Dock(Dock::Left)]);
}

fn choose_file(world: &mut BddWorld, index: usize) {
    // The documents have titles that are not the names of their files.
    let open = world.shell.open_documents.len();
    assert_eq!(open, DOCUMENTS.len(), "open documents: {DOCUMENTS:?}");
    super::specials::choose_document(world, index);
}

#[when("the user activates `blank-metric-assembly.oad`")]
fn choose_assembly(world: &mut BddWorld) {
    choose_file(world, 1);
}

#[when("the user activates `native-sheet-metal.opd`")]
fn choose_sheet_metal(world: &mut BddWorld) {
    choose_file(world, 2);
}

#[then("assembly tabs and commands are displayed")]
fn assembly_tabs(world: &mut BddWorld) {
    await_control(world, "tab", "Assemble");
    expect_groups(world, &["Component"]);
}

#[then("the browser and viewport show the assembly")]
fn assembly_is_active(world: &mut BddWorld) {
    assert_eq!(active_document_type(world).as_deref(), Some("assembly"));
    expect::browser_rows(world, &["Origin"], true);
}

#[then("the Sheet Metal tab and its commands are displayed")]
fn sheet_metal_tab(world: &mut BddWorld) {
    let tab = await_control(world, "tab", "Sheet Metal");
    assert!(tab.checked, "Sheet Metal: expected it in front");
    expect_groups(world, &["Sketch", "Sheet Metal"]);
}

#[then("the browser and viewport show the sheet-metal part")]
#[then("the sheet-metal part is active")]
fn sheet_metal_is_active(world: &mut BddWorld) {
    check(world, &[Claim::Part]);
    await_control(world, "tab", "Sheet Metal");
    expect::browser_rows(world, &["Origin"], true);
}
