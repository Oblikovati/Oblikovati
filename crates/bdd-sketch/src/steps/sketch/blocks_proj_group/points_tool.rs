// SPDX-License-Identifier: GPL-2.0-only
//! The command Points in the live window (#4430): the file window, File Open Options, and what comes
//! into the sketch.

use super::{format_tool, ops, placed_block};
use crate::{
    steps::{
        drawing::panel_fields,
        expect,
        shell::live_controls::{click, click_node, nodes},
        sketch::{
            pick,
            shared_asserts::distance,
            trace::{self, Shape},
            view_colors,
        },
    },
    world::BddWorld,
};
use std::path::PathBuf;

pub(super) const CHOOSER: &str = "Open Points";
pub(super) const OPTIONS: &str = "File Open Options";
pub(super) const WORKBOOK: &str = "fixtures/cad/points-import/three-points.xlsx";
const FILE_NAME: &str = "File name";
pub(super) const POINTS: &str = "Create points";
pub(super) const LINES: &str = "Create lines";
pub(super) const SPLINE: &str = "Create spline";
const FORMS: [&str; 3] = [POINTS, LINES, SPLINE];
/// The rows of the workbook in centimeters: (0, 0), (10, 0), and (10, 5) millimeters.
pub(super) const PLACES: [[f64; 2]; 3] = [[0.0, 0.0], [1.0, 0.0], [1.0, 0.5]];
/// The view is this wide around the lines, in centimeters.
const L_VIEW: f64 = 3.0;
const SAME_CM: f64 = 1.0e-6; // tol:test

/// Press Points in the ribbon and wait for the file window.
///
/// # Example
/// `points_tool::open_chooser(world)`
pub(super) fn open_chooser(world: &mut BddWorld) {
    ops::open_folded_tool(world, "Insert", "Points");
    expect::panel_open(world, &[CHOOSER], true);
}

/// The path of the workbook that the scenario uses.
///
/// # Example
/// `points_tool::workbook(world)`
pub(super) fn workbook(world: &mut BddWorld) -> PathBuf {
    let copied = world.copy_pinned_fixture(WORKBOOK);
    copied.unwrap_or_else(|cause| panic!("copy {WORKBOOK:?}: {cause}"))
}

/// The workbook is a package with one sheet. Its rows come from the import: `came_in` compares each
/// new place with `PLACES`.
///
/// # Example
/// `points_tool::workbook_is_ready(world)`
pub(super) fn workbook_is_ready(world: &mut BddWorld) {
    let path = workbook(world);
    let bytes = std::fs::read(&path).unwrap_or_else(|cause| panic!("{path:?}: {cause}"));
    assert!(bytes.starts_with(b"PK"), "{path:?}: expected a workbook");
}

/// Type the path of the workbook into the file window.
///
/// # Example
/// `points_tool::choose_workbook(world)`
pub(super) fn choose_workbook(world: &mut BddWorld) {
    let path = workbook(world);
    panel_fields::enter_text(world, FILE_NAME, &path.to_string_lossy());
}

/// The file window has a path with a forward slash.
///
/// # Example
/// `points_tool::name_has_slash(world)`
pub(super) fn name_has_slash(world: &BddWorld) {
    let name = file_name(world);
    assert!(
        name.contains('/') && name.ends_with(".xlsx"),
        "{FILE_NAME}: {name:?}"
    );
}

/// The file window has the path of the workbook.
///
/// # Example
/// `points_tool::has_workbook(world)`
pub(super) fn has_workbook(world: &BddWorld) {
    let name = file_name(world);
    assert!(name.ends_with("three-points.xlsx"), "{FILE_NAME}: {name:?}");
}

/// The view shows the two lines of the L, each at its middle.
///
/// # Example
/// `points_tool::lines_are_drawn(world)`
pub(super) fn lines_are_drawn(world: &mut BddWorld) {
    let [first, corner, last] = PLACES;
    let middle = |from: [f64; 2], to: [f64; 2]| [0, 1].map(|axis| (from[axis] + to[axis]) / 2.0);
    pick::look_at_area(world, middle(first, last), 4.0);
    placed_block::are_drawn(world, &[middle(first, corner), middle(corner, last)]);
}

/// Make the imported geometry large in the view, thus its points and its curves are apart.
///
/// # Example
/// `points_tool::look_at_import(world)`
pub(super) fn look_at_import(world: &BddWorld) {
    let [first, _, last] = PLACES;
    let middle = [0, 1].map(|axis| (first[axis] + last[axis]) / 2.0);
    pick::look_at_area(world, middle, L_VIEW);
}

/// The two lines of the L have the blue, broken look of the current format, or the default look.
///
/// # Example
/// `points_tool::lines_have_format(world, false)`
pub(super) fn lines_have_format(world: &mut BddWorld, assigned: bool) {
    let [first, corner, last] = PLACES;
    look_at_import(world);
    pick::click(world, pick::Target::Empty);
    let assigned = assigned.then_some(view_colors::BLUE);
    // The red axis of the view goes through the gaps of the first line.
    format_tool::line_has_color(world, [first, corner], assigned);
    format_tool::line_shows(world, [corner, last], assigned);
}

/// The sketch has an entity of `kind` at each place of the workbook.
///
/// # Example
/// `points_tool::places_have(world, "point")`
pub(super) fn places_have(world: &BddWorld, kind: &str) {
    let shapes = trace::shapes(world)
        .into_iter()
        .filter(|it| it.kind == kind);
    let found: Vec<[f64; 2]> = shapes.flat_map(|it| it.points).collect();
    let missing = PLACES
        .iter()
        .find(|at| !found.iter().any(|it| distance(*it, **at) < SAME_CM));
    assert_eq!(missing, None, "{kind} at each place of the workbook");
}

/// Type the same path with a backslash in place of each forward slash.
///
/// # Example
/// `points_tool::replace_slashes(world)`
pub(super) fn replace_slashes(world: &mut BddWorld) {
    let name = file_name(world).replace('/', "\\");
    panel_fields::enter_text(world, FILE_NAME, &name);
}

fn file_name(world: &BddWorld) -> String {
    let nodes = world.query_widgets().expect("query widgets");
    // The label beside the field has the same name.
    let fields = nodes.into_iter().filter(|node| node.name == FILE_NAME);
    let mut values = fields
        .map(|node| node.value)
        .filter(|value| !value.is_empty());
    values.next().unwrap_or_default()
}

/// Press Options in the file window.
///
/// # Example
/// `points_tool::open_options(world)`
pub(super) fn open_options(world: &mut BddWorld) {
    click(world, "button", "Options...");
    expect::panel_open(world, &[OPTIONS], true);
}

/// The options show `form`, and no other form.
///
/// # Example
/// `points_tool::form_is(world, points_tool::LINES)`
pub(super) fn form_is(world: &BddWorld, form: &str) {
    expect::radio_chosen(world, form);
    let others: Vec<&str> = FORMS.into_iter().filter(|other| *other != form).collect();
    expect::widget_checked(world, &others, false);
}

/// Choose `form` in the open options.
///
/// # Example
/// `points_tool::choose_form(world, points_tool::SPLINE)`
pub(super) fn choose_form(world: &mut BddWorld, form: &str) {
    ops::click_ui(world, form);
    form_is(world, form);
}

/// Leave the options with `button`. The file window stays.
///
/// # Example
/// `points_tool::leave_options(world, "OK")`
pub(super) fn leave_options(world: &mut BddWorld, button: &str) {
    press_in_options(world, button);
    expect::panel_open(world, &[OPTIONS], false);
    expect::panel_open(world, &[CHOOSER], true);
}

/// Both windows have the button Cancel. The options are a part of the file window, thus their own
/// button comes first.
fn press_in_options(world: &mut BddWorld, button: &str) {
    let mut nodes = nodes(world).into_iter();
    let first = nodes.find(|node| node.role.contains("button") && node.name == button);
    let first = first.unwrap_or_else(|| panic!("{OPTIONS}: expected the button {button:?}"));
    click_node(world, &first);
}

/// Press Open; the file window closes, no message opens, and the sketch is ready.
///
/// # Example
/// `points_tool::accept_file(world)`
pub(super) fn accept_file(world: &mut BddWorld) {
    click(world, "button", "Open");
    closed_without_message(world);
}

/// No window of the command is open, and the sketch is ready.
///
/// # Example
/// `points_tool::closed_without_message(world)`
pub(super) fn closed_without_message(world: &BddWorld) {
    expect::panel_open(world, &[CHOOSER], false);
    expect::dialog_open(world, false);
    expect::status(world, &["Ready"]);
}

/// Press Cancel in the file window; the sketch is ready.
///
/// # Example
/// `points_tool::cancel_file(world)`
pub(super) fn cancel_file(world: &mut BddWorld) {
    click(world, "button", "Cancel");
    closed_without_message(world);
}

/// Import the workbook as `form`, from the ribbon to the closed windows.
///
/// # Example
/// `points_tool::import(world, points_tool::LINES)`
pub(super) fn import(world: &mut BddWorld, form: &str) {
    open_chooser(world);
    choose_workbook(world);
    open_options(world);
    choose_form(world, form);
    leave_options(world, "OK");
    accept_file(world);
    came_in(world, form);
}

/// The last import added its result for the three rows, and it kept all other geometry.
///
/// # Example
/// `points_tool::came_in(world, points_tool::POINTS)`
pub(super) fn came_in(world: &BddWorld, form: &str) {
    match form {
        POINTS => {
            trace::has_new(world, "point", 3);
            assert!(in_places(&new_places(world, "point")), "three new points");
        }
        LINES => {
            trace::has_new(world, "line", 2);
            assert!(in_places(&new_places(world, "line")), "two lines on the L");
        }
        SPLINE => {
            trace::has_new(world, "spline", 1);
            assert!(
                in_places(&new_places(world, "spline")),
                "a spline through the L"
            );
        }
        other => panic!("{other:?}: expected one of {FORMS:?}"),
    }
}

/// The places of the entities of `kind` that the last command added.
fn new_places(world: &BddWorld, kind: &str) -> Vec<[f64; 2]> {
    let mut old: Vec<Shape> = trace::start(world);
    let mut places = Vec::new();
    for shape in trace::shapes(world)
        .into_iter()
        .filter(|it| it.kind == kind)
    {
        let same = old.iter().position(|other| other.is_same(&shape));
        match same {
            Some(index) => drop(old.swap_remove(index)),
            None => places.extend(shape.points),
        }
    }
    places
}

/// Each place of the workbook has an entity, and no entity is at a different place.
fn in_places(found: &[[f64; 2]]) -> bool {
    let is_at = |a: &[f64; 2], b: &[f64; 2]| distance(*a, *b) < SAME_CM;
    let all_found = PLACES.iter().all(|at| found.iter().any(|it| is_at(it, at)));
    all_found && found.iter().all(|it| PLACES.iter().any(|at| is_at(it, at)))
}
