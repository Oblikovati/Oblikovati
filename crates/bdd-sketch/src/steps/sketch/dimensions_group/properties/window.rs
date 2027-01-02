// SPDX-License-Identifier: GPL-2.0-only
//! Mouse and keyboard work in the Dimension Properties window.

use super::super::{annotation, ops, round_tool};
use crate::{
    a11y::A11yNode,
    steps::{
        drawing::panel_fields::{choose_option, enter_text},
        expect,
        sketch::pick,
    },
    wait::wait_for,
    world::BddWorld,
};
use std::time::Duration;

/// The view draws the texts some frames after the document opens.
const LABEL_TIME: Duration = Duration::from_secs(5);
const WINDOW: &str = "Dimension Properties";
pub(super) const FIELDS: &str = "Dimension Settings";
const DOCUMENT: &str = "Document Settings";
/// The place in the scenario state for the precision before a change.
const FIRST_PRECISION: &str = "properties_precision";
/// The place in the scenario state for the name of the dimension in work.
const NAME_IN_WORK: &str = "properties_name";
/// The value of a dimension text ends with one of these units.
const UNITS: [&str; 2] = ["mm", "\u{B0}"];

/// The texts of the dimensions in the view, with their places.
fn labels(world: &BddWorld) -> Vec<A11yNode> {
    let nodes = world.query_widgets().expect("query widgets").into_iter();
    let is_size = |node: &A11yNode| {
        let has_unit = UNITS.iter().any(|unit| node.value.ends_with(unit));
        node.role == "label" && has_unit && node.center().is_some()
    };
    nodes.filter(is_size).collect()
}

fn is_open(world: &BddWorld) -> bool {
    let nodes = world.query_widgets().expect("query widgets");
    nodes.iter().any(|node| node.name == FIELDS)
}

/// Open the window of the dimension `name` from the menu of its text. The menu does not tell the
/// name, thus the step looks at the texts one after the other.
///
/// # Example
/// `window::open(world, "d63")`
pub(super) fn open(world: &mut BddWorld, name: &str) {
    round_tool::leave(world);
    world.sketch.kv.insert(NAME_IN_WORK.into(), name.into());
    let mut seen = Vec::new();
    let shown = wait_for(LABEL_TIME, || {
        Some(labels(world)).filter(|all| !all.is_empty())
    });
    for label in shown.unwrap_or_default() {
        open_label(world, &label);
        let found = wait_for(LABEL_TIME, || shown_name(world)).unwrap_or_default();
        if found == name {
            return;
        }
        seen.push((label.name, found));
        cancel(world);
    }
    panic!("dimension {name:?}: expected its text in the view, found {seen:?}");
}

/// The window draws its fields one frame after its title.
fn shown_name(world: &BddWorld) -> Option<String> {
    let nodes = world.query_widgets().ok()?;
    let field = nodes.into_iter().find(|node| node.name == "Name")?;
    Some(field.value).filter(|name| !name.is_empty())
}

fn open_label(world: &mut BddWorld, label: &A11yNode) {
    let bounds = label.bounds.expect("the place of a dimension text");
    let at = pick::clear_place(world, bounds);
    world.right_click_at(at).expect("right-click the dimension");
    annotation::choose_row(world, WINDOW);
    expect::text_shown(world, &[FIELDS, DOCUMENT]);
}

/// The name of the dimension that the scenario works with; the first dimension without one.
fn name_in_work(world: &BddWorld) -> String {
    let name = world.sketch.kv.get(NAME_IN_WORK).cloned();
    name.unwrap_or_else(|| {
        let sizes = ops::fetch_active_dimensions(world);
        let first = sizes.iter().find(|size| !size.driven);
        first.expect("a driving dimension").name.clone()
    })
}

/// Name the dimension that the next steps work with.
///
/// # Example
/// `window::work_with(world, "a")`
pub(super) fn work_with(world: &mut BddWorld, name: &str) {
    world.sketch.kv.insert(NAME_IN_WORK.into(), name.into());
}

/// Open the window of the dimension in work, if it is not open.
///
/// # Example
/// `window::ready(world)`
pub(super) fn ready(world: &mut BddWorld) {
    if !is_open(world) {
        let name = name_in_work(world);
        open(world, &name);
    }
}

/// Close the window, and open it again for the same dimension.
///
/// # Example
/// `window::reopen(world)`
pub(super) fn reopen(world: &mut BddWorld) {
    if is_open(world) {
        cancel(world);
    }
    ready(world);
}

/// Show the page with the settings of the document.
///
/// # Example
/// `window::document(world)`
pub(super) fn document(world: &mut BddWorld) {
    ready(world);
    ops::click_ui(world, DOCUMENT);
    expect::text_shown(world, &["Modeling Dimension Display"]);
}

/// Close the window with Cancel.
///
/// # Example
/// `window::cancel(world)`
pub(super) fn cancel(world: &mut BddWorld) {
    close_with(world, "Cancel");
}

/// Close the window with OK.
///
/// # Example
/// `window::accept(world)`
pub(super) fn accept(world: &mut BddWorld) {
    close_with(world, "OK");
}

fn close_with(world: &mut BddWorld, button: &str) {
    ops::click_ui(world, button);
    is_closed(world);
}

/// The window is not there. The ribbon and the title of a document can have the names of its pages.
///
/// # Example
/// `window::is_closed(world)`
pub(super) fn is_closed(world: &BddWorld) {
    let closed = wait_for(LABEL_TIME, || (!is_open(world)).then_some(()));
    assert!(closed.is_some(), "window {WINDOW:?}: expected closed");
}

/// Click Apply and see that the document took the values.
///
/// # Example
/// `window::apply(world)`
pub(super) fn apply(world: &mut BddWorld) {
    ops::click_ui(world, "Apply");
    applied(world);
}

/// The window stays open, and Apply waits for the next change.
///
/// # Example
/// `window::applied(world)`
pub(super) fn applied(world: &BddWorld) {
    expect::widget_enabled(world, &["Apply"], false);
    expect::text_shown(world, &[FIELDS]);
}

/// Choose the tolerance type.
///
/// # Example
/// `window::kind(world, "Deviation")`
pub(super) fn kind(world: &mut BddWorld, kind: &str) {
    ready(world);
    choose_option(world, "Type", kind);
}

/// Choose the tolerance type and apply it.
///
/// # Example
/// `window::apply_kind(world, "MAX")`
pub(super) fn apply_kind(world: &mut BddWorld, name: &str) {
    kind(world, name);
    apply(world);
}

/// Write `text` in the field `field`.
///
/// # Example
/// `window::put(world, "Upper", "0.1")`
pub(super) fn put(world: &mut BddWorld, field: &str, text: &str) {
    enter_text(world, field, text);
}

/// The fields have these texts.
///
/// # Example
/// `window::shows(world, &[("Upper", "0.100 mm")])`
pub(super) fn shows(world: &BddWorld, fields: &[(&str, &str)]) {
    for (field, text) in fields {
        expect::field_value(world, field, text);
    }
}

/// The fields have exactly these texts. [`shows`] accepts a point for a comma, and this does not.
///
/// # Example
/// `window::reads(world, &[("Value", "12,000 mm")])`
pub(super) fn reads(world: &BddWorld, fields: &[(&str, &str)]) {
    for (field, text) in fields {
        expect::field_value(world, field, text);
        let node = world.find_widget(field).expect("a field of the window");
        assert_eq!(node.value, *text, "field {field:?}");
    }
}

/// Both limits have the same text, and the user cannot change them.
///
/// # Example
/// `window::fixed_limits(world, "0.000 mm")`
pub(super) fn fixed_limits(world: &BddWorld, text: &str) {
    shows(world, &[("Upper", text), ("Lower", text)]);
    limits_enabled(world, [false, false]);
}

/// Upper and Lower with their sign and their exact text.
///
/// # Example
/// `window::deviations(world, ["+", "1,000 mm"], ["-", "2,000 mm"])`
pub(super) fn deviations(world: &BddWorld, upper: [&str; 2], lower: [&str; 2]) {
    for (field, [sign, size]) in [("Upper", upper), ("Lower", lower)] {
        expect::text_shown(world, &[&format!("{field} Sign {sign}")]);
        reads(world, &[(field, size)]);
    }
}

/// Choose the evaluated size, for example the largest one.
///
/// # Example
/// `window::choose_size(world, "Upper")`
pub(super) fn choose_size(world: &mut BddWorld, size: &str) {
    let name = format!("{size} Size");
    ops::click_ui(world, &name);
    expect::radio_chosen(world, &name);
}

/// Only this window is open, thus no message tells about a problem.
///
/// # Example
/// `window::no_diagnostic(world)`
pub(super) fn no_diagnostic(world: &BddWorld) {
    expect::no_dialog_except(world, &[WINDOW]);
}

/// Keep the decimals of the dimension for [`has_noted_precision`].
///
/// # Example
/// `window::note_precision(world)`
pub(super) fn note_precision(world: &mut BddWorld) {
    let precision = world.find_widget("Precision").expect("the list Precision");
    let shown = precision.value;
    world.sketch.kv.insert(FIRST_PRECISION.into(), shown);
}

/// The list Precision shows the decimals of [`note_precision`].
///
/// # Example
/// `window::has_noted_precision(world)`
pub(super) fn has_noted_precision(world: &BddWorld) {
    let first = world.sketch.kv.get(FIRST_PRECISION);
    let first = first.expect("the first precision: expected a step that keeps it");
    reads(world, &[("Precision", first)]);
}

/// The user can change Upper and Lower, or not.
///
/// # Example
/// `window::limits_enabled(world, [true, false])`
pub(super) fn limits_enabled(world: &BddWorld, [upper, lower]: [bool; 2]) {
    expect::field_enabled(world, "Upper", upper);
    expect::field_enabled(world, "Lower", lower);
}

/// Set both absolute limits as Limits-Linear, and apply them.
///
/// # Example
/// `window::apply_limits(world, "28", "27")`
pub(super) fn apply_limits(world: &mut BddWorld, upper: &str, lower: &str) {
    kind(world, "Limits-Linear");
    put(world, "Upper", upper);
    put(world, "Lower", lower);
    apply(world);
}
