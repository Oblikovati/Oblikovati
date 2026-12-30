// SPDX-License-Identifier: GPL-2.0-only
//! The property panel of a part feature, used as a user does it: with the mouse and the keyboard
//! (#4432).

pub(super) use super::panel_scroll::reveal;
use super::{
    patterns_work_group::ops::{
        PlanarFace, assert_body_valid, body_count, body_volume_cm3, dot, model_tree, planar_faces,
    },
    shared::{
        execute_part_command, replace_part_field_text, select_all_text, tap_part_key,
        type_part_text,
    },
    solid_pick,
};
use crate::{
    a11y::{A11yNode, collect_accessible_text},
    steps::expect,
    wait::wait_for,
    world::BddWorld,
};
use oblikovati_api::wire::{FeatureDetail, FeatureRefArgs};
use std::time::Duration;

/// The time for a slow feature, on a computer that has other work.
const FEATURE_TIME: Duration = Duration::from_secs(15);

/// The calculation of a preview can delay a frame of the window.
const CONTROL_TIME: Duration = Duration::from_secs(10);
/// The cosine of the angle between two directions that agree.
const PARALLEL: f64 = 1.0 - 1.0e-9; // tol:unit_normal
/// The share of a volume that a calculated value can differ.
const VOLUME_SHARE: f64 = 1.0e-6; // tol:volume

/// Start a feature command and wait for its panel.
///
/// # Example
/// `panel::open(world, "Modify.Shell", "Shell")`
pub(super) fn open(world: &mut BddWorld, command: &str, title: &str) {
    execute_part_command(world, command);
    move_aside(world, title);
}

/// Double-click the row of a feature in the browser and wait for its panel.
///
/// # Example
/// `panel::reopen(world, "Shell1", "Shell")`
pub(super) fn reopen(world: &mut BddWorld, feature: &str, title: &str) {
    let row = feature_row(world, feature);
    world.double_click_at(row).expect("double-click the row");
    move_aside(world, title);
}

/// Drag the panel by its title to the free side of the view, because it opens above the model.
fn move_aside(world: &mut BddWorld, title: &str) {
    let window = world.shell.os_window.as_ref().expect("a live window");
    let [left, top, width, height] = window.bounds;
    let goal = [left + width - 410, top + height - 560];
    let is_there = |[now, ..]: &[i16; 4]| (now - (goal[0] - 80)).abs() < 40;
    // The window can still arrange a new panel, and then it does not take the first drag.
    let moved = (0..3).any(|_| {
        let [x, y, ..] = wait_for_panel(world, title);
        let grip = [x + 80, y + 11];
        world.drag_between(grip, goal, 8).expect("drag the panel");
        let place = || panel_bounds(world, title).filter(is_there);
        wait_for(Duration::from_secs(1), place).is_some()
    });
    assert!(moved, "panel {title:?}: expected it near {goal:?}");
}

fn wait_for_panel(world: &BddWorld, title: &str) -> [i16; 4] {
    // A drag that starts before the panel has its place goes to the view and selects an edge there.
    let mut last = None;
    let bounds = wait_for(FEATURE_TIME, || {
        let now = panel_bounds(world, title);
        (std::mem::replace(&mut last, now) == now).then_some(now)?
    });
    bounds.unwrap_or_else(|| {
        let nodes = world.query_widgets().expect("query AccessKit widgets");
        let text = collect_accessible_text(&nodes);
        panic!("panel {title:?}: expected it to open, got {text:?}")
    })
}

/// The place of the open panel. The panel of a feature that exists has "Edit" before its name.
fn panel_bounds(world: &BddWorld, title: &str) -> Option<[i16; 4]> {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let edit = format!("Edit {title}");
    let is_panel = |n: &&A11yNode| n.role == "dialog" && (n.name == title || n.name == edit);
    nodes.iter().find(is_panel).and_then(|node| node.bounds)
}

/// Click the title of the open panel: an open menu closes.
pub(super) fn click_title(world: &mut BddWorld) {
    let title = open_title(world);
    let [x, y, ..] = wait_for_panel(world, &title);
    world.click_at([x + 80, y + 11]).expect("click the title");
}

/// The middle of the browser row of a feature, scrolling the model browser when needed.
pub(super) fn feature_row(world: &mut BddWorld, feature: &str) -> [i16; 2] {
    super::panel_scroll::feature_row(world, feature, FEATURE_TIME)
}

/// Make the selection field `field` active, then click each face of the first body.
///
/// # Example
/// `panel::pick_faces(world, "Remove Faces", &[top.key])`
pub(super) fn pick_faces(world: &mut BddWorld, field: &str, keys: &[String]) {
    press(world, field, "button");
    for (index, key) in keys.iter().enumerate() {
        solid_pick::click_face(world, 0, key);
        expect::status(world, &[&format!("{field}: face selected, {}", index + 1)]);
    }
}

/// Make the selection field `field` active, then click each edge of the first body.
///
/// # Example
/// `panel::pick_edges(world, "Edges", &[key])`
pub(super) fn pick_edges(world: &mut BddWorld, field: &str, keys: &[String]) {
    press(world, field, "button");
    for (index, key) in keys.iter().enumerate() {
        solid_pick::click_edge(world, 0, key);
        expect::status(world, &[&format!("{field}: edge selected, {}", index + 1)]);
    }
}

/// Click one edge of the first body. The edges that continue it smoothly come with it, for example
/// the other half of a side that has a point in its middle.
///
/// # Example
/// `panel::pick_edge_chain(world, "Edges", &key)`
pub(super) fn pick_edge_chain(world: &mut BddWorld, field: &str, key: &str) {
    press(world, field, "button");
    solid_pick::click_edge(world, 0, key);
    expect::status(world, &[&format!("{field}: edge selected, ")]);
}

/// Make the selection field `field` active, then click each of the bodies.
///
/// # Example
/// `panel::pick_bodies(world, "Toolbody", &[1, 2])`
pub(super) fn pick_bodies(world: &mut BddWorld, field: &str, bodies: &[usize]) {
    press(world, field, "button");
    for (index, body) in bodies.iter().enumerate() {
        solid_pick::click_body(world, *body);
        expect::status(world, &[&format!("{field}: body selected, {}", index + 1)]);
    }
}

/// Make the selection field `field` active, then click a row of the browser.
///
/// # Example
/// `panel::pick_row(world, "Cutting Plane / Sketch Curve", "XY Plane")`
pub(super) fn pick_row(world: &mut BddWorld, field: &str, row: &str) {
    press(world, field, "button");
    let pos = feature_row(world, row);
    world.click_at(pos).expect("click the browser row");
}

/// Click the button that removes all items of a selection field.
///
/// # Example
/// `panel::clear(world, "Faces")`
pub(super) fn clear(world: &mut BddWorld, field: &str) {
    press(world, &format!("Clear {field}"), "button");
}

/// Remove all items of a selection field. A panel can take the only solid of the part when it
/// opens, and it has the button only when it did.
///
/// # Example
/// `panel::make_empty(world, "Features / Solid")`
pub(super) fn make_empty(world: &mut BddWorld, field: &str) {
    let button = format!("Clear {field}");
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    if nodes.iter().any(|node| node.name == button) {
        press(world, &button, "button");
    }
}

/// Type a value into a field, and wait until the field shows it.
///
/// # Example
/// `panel::enter(world, "Thickness", "1 mm")`
pub(super) fn enter(world: &mut BddWorld, field: &str, value: &str) {
    reveal(world, field);
    replace_part_field_text(world, field, value);
    field_holds(world, field, value);
}

/// The cells of a table column, the top row first. The title of the column is their name.
///
/// # Example
/// `panel::cells(world, "Position")[0].value`
pub(super) fn cells(world: &BddWorld, title: &str) -> Vec<A11yNode> {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let is_cell = |node: &A11yNode| node.role == "text" && node.name == title;
    let mut cells: Vec<_> = nodes.into_iter().filter(is_cell).collect();
    cells.sort_by_key(|node| node.bounds.map(|[_, top, ..]| top));
    cells
}

/// Wait until the rows of a table have these cells in two columns.
///
/// # Example
/// `panel::rows_shown(world, ["Position", "Radius"], &[["0", "2 mm"], ["1", "2 mm"]])`
pub(super) fn rows_shown(world: &BddWorld, titles: [&str; 2], rows: &[[&str; 2]]) {
    let mut shown = Vec::new();
    let found = wait_for(CONTROL_TIME, || {
        let [first, second] = titles.map(|title| cells(world, title));
        let pairs = first.into_iter().zip(second);
        shown = pairs.map(|(a, b)| [a.value, b.value]).collect();
        let has = |row: &[&str; 2]| shown.iter().any(|cells| cells == row);
        rows.iter().all(has).then_some(())
    });
    assert!(
        found.is_some(),
        "table: expected the rows {rows:?}, got {shown:?}"
    );
}

/// Type a value into the cell of a table row, and wait until the cell shows it.
///
/// # Example
/// `panel::enter_cell(world, "Radius", 2, "1 mm")`
pub(super) fn enter_cell(world: &mut BddWorld, title: &str, row: usize, value: &str) {
    let found = wait_for(CONTROL_TIME, || cells(world, title).get(row)?.center());
    let at = found.unwrap_or_else(|| panic!("column {title:?}: expected a cell in row {row}"));
    world.click_at(at).expect("click the cell");
    select_all_text(world);
    tap_part_key(world, "BackSpace");
    type_part_text(world, value);
    let shown = wait_for(CONTROL_TIME, || {
        (cells(world, title).get(row)?.value == value).then_some(())
    });
    assert!(
        shown.is_some(),
        "{title:?} in row {row}: expected {value:?}"
    );
}

/// Click a control of the open panel. The ribbon can have a button with the same name.
///
/// # Example
/// `panel::press(world, "Both", "radio button")`
pub(super) fn press(world: &mut BddWorld, name: &str, role: &str) {
    reveal(world, name);
    let at = settled_place(world, name, role);
    world.click_at(at).expect("click the control");
}

/// The field `name` of the open panel shows `value`; the panel scrolls to it when necessary.
///
/// # Example
/// `panel::field_holds(world, "Boundary", "1/1")`
pub(super) fn field_holds(world: &mut BddWorld, name: &str, value: &str) {
    reveal(world, name);
    expect::field_value(world, name, value);
}

/// The middle of a control that does not move: a list that opens can change its place.
fn settled_place(world: &BddWorld, name: &str, role: &str) -> [i16; 2] {
    let mut last = None;
    let place = wait_for(CONTROL_TIME, || {
        let nodes = world.query_widgets().expect("query AccessKit widgets");
        let found = nodes.iter().rfind(|n| n.role == role && n.name == name);
        let now = found.and_then(A11yNode::center);
        (std::mem::replace(&mut last, now) == now).then_some(now)?
    });
    place.unwrap_or_else(|| panic!("press {name:?}: expected a {role} on the screen"))
}

/// Click an item inside an already-open dropdown popup without scrolling the panel behind it.
pub(super) fn pick_option(world: &mut BddWorld, option: &str) {
    let at = settled_place(world, option, "list item");
    world.click_at(at).expect("click the option");
}

/// Choose an option of a choice field: a list that opens, or a row of icons or radio buttons.
///
/// # Example
/// `panel::choose(world, "Shell Type", "Rounded")`
pub(super) fn choose(world: &mut BddWorld, field: &str, option: &str) {
    reveal(world, field);
    if is_list(world, field) {
        press(world, field, "list item");
        pick_option(world, option);
        if option != field {
            let _ = wait_for(CONTROL_TIME, || (!is_list(world, option)).then_some(()));
        }
        field_holds(world, field, option);
    } else {
        press(world, option, "radio button");
        expect::radio_chosen(world, option);
    }
}

/// Assert that choice field `field` currently selects `option`, whether rendered as a dropdown
/// list or as radio buttons.
pub(super) fn choice_is(world: &mut BddWorld, field: &str, option: &str) {
    reveal(world, field);
    if is_list(world, field) {
        field_holds(world, field, option);
    } else {
        reveal(world, option);
        expect::radio_chosen(world, option);
    }
}

/// Wait until a choice field is a list ("Dropdown") or a row of icons ("Icons").
///
/// # Example
/// `panel::has_style(world, "Direction", "Icons")`
pub(super) fn has_style(world: &BddWorld, field: &str, style: &str) {
    let wants_list = style == "Dropdown";
    let changed = || (is_list(world, field) == wants_list).then_some(());
    assert!(
        wait_for(CONTROL_TIME, changed).is_some(),
        "{field:?}: expected the style {style}"
    );
}

/// A choice field is a list now, and not a row of icons or radio buttons.
fn is_list(world: &BddWorld, field: &str) -> bool {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let is_it = |node: &A11yNode| node.role == "list item" && node.name == field;
    nodes.iter().any(is_it)
}

/// Click OK, and wait until the panel closes. A refused feature fails here with its reason.
///
/// # Example
/// `panel::accept(world, "Shell")`
pub(super) fn accept(world: &mut BddWorld, title: &str) {
    close_with(world, "OK", title);
}

/// Click Cancel, and wait until the panel closes.
///
/// # Example
/// `panel::cancel(world, "Shell")`
pub(super) fn cancel(world: &mut BddWorld, title: &str) {
    close_with(world, "Cancel", title);
}

/// Click Cancel in the panel that is open now. A refused feature keeps its panel, thus this also
/// cancels the error.
///
/// # Example
/// `panel::cancel_open(world)`
pub(super) fn cancel_open(world: &mut BddWorld) {
    let title = open_title(world);
    cancel(world, &title);
}

/// Click OK in the panel that is open now, for a step that does not name the feature.
///
/// # Example
/// `panel::accept_open(world)`
pub(super) fn accept_open(world: &mut BddWorld) {
    let title = open_title(world);
    accept(world, &title);
}

/// The title of the open panel, without the word that a reopened feature adds.
fn open_title(world: &BddWorld) -> String {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let dialog = nodes.iter().find(|node| node.role == "dialog");
    let name = &dialog.expect("an open panel").name;
    name.strip_prefix("Edit ").unwrap_or(name).to_owned()
}

/// The panel stays open after OK and shows the reason, and the status bar has the same reason.
///
/// # Example
/// `panel::refused(world, "Combine")`
pub(super) fn refused(world: &BddWorld, title: &str) {
    let mut shown = String::new();
    let reason = wait_for(FEATURE_TIME, || {
        let [left, top, width, height] = panel_bounds(world, title)?;
        let nodes = world.query_widgets().expect("query AccessKit widgets");
        let status = &nodes.iter().find(|node| node.role == "status bar")?.name;
        shown = format!("status bar {status:?}, {}", collect_accessible_text(&nodes));
        let inside = |[x, y]: [i16; 2]| {
            (left..left + width).contains(&x) && (top..top + height).contains(&y)
        };
        let mut labels = nodes.iter().filter(|node| node.role == "label");
        labels.find(|node| node.name == *status && node.center().is_some_and(inside))?;
        Some(())
    });
    assert!(
        reason.is_some(),
        "{title:?}: expected a refusal, got {shown:?}"
    );
}

fn close_with(world: &mut BddWorld, button: &str, title: &str) {
    press(world, button, "button");
    let mut shown = String::new();
    let closed = wait_for(FEATURE_TIME, || {
        let nodes = world.query_widgets().expect("query AccessKit widgets");
        shown = collect_accessible_text(&nodes);
        panel_bounds(world, title).is_none().then_some(())
    });
    assert!(
        closed.is_some(),
        "{button} of {title:?}: expected the panel to close, got {shown:?}"
    );
}

/// What the API tells about the feature with this name.
///
/// # Example
/// `panel::feature(world, "Shell1").feature_info.health`
pub(super) fn feature(world: &BddWorld, name: &str) -> FeatureDetail {
    let rows = model_tree(world).features.unwrap_or_default();
    let found = rows.iter().find(|row| row.name == name);
    let row = found.unwrap_or_else(|| {
        let names: Vec<_> = rows.iter().map(|row| &row.name).collect();
        panic!("feature {name:?}: expected in the part, got {names:?}")
    });
    let client = world.client().expect("wire client");
    let detail = client.features().get(&FeatureRefArgs { id: row.id });
    detail
        .unwrap_or_else(|cause| panic!("features.get({name:?}): {cause}"))
        .feature
}

/// The solid body that has the most planar faces, and then each body with two flat ends.
///
/// # Example
/// `let (block, cylinders) = panel::block_and_cylinders(world);`
pub(super) fn block_and_cylinders(world: &BddWorld) -> (usize, Vec<usize>) {
    let flat = |body: usize| planar_faces(world, body).len();
    let bodies = 0..body_count(world);
    let block = bodies.clone().find(|body| flat(*body) >= 6);
    let cylinders = bodies.filter(|body| flat(*body) == 2).collect();
    (block.expect("a block with six planar faces"), cylinders)
}

/// The planar face of the first body that is highest in the view: the view has Y at the top.
///
/// # Example
/// `panel::pick_faces(world, "Remove Faces", &[panel::top_face(world)])`
pub(super) fn top_face(world: &BddWorld) -> String {
    face_toward(world, [0.0, 1.0, 0.0])
}

/// The planar face of the first body that is the farthest in the direction of an axis.
///
/// # Example
/// `panel::face_toward(world, [1.0, 0.0, 0.0])`
pub(super) fn face_toward(world: &BddWorld, axis: [f64; 3]) -> String {
    let place = |face: &PlanarFace| face.offset * dot(face.normal, axis);
    let faces = planar_faces(world, 0).into_iter();
    let level = faces.filter(|face| dot(face.normal, axis).abs() > PARALLEL);
    let far = level.max_by(|a, b| place(a).total_cmp(&place(b)));
    far.unwrap_or_else(|| panic!("first body: expected a planar face that is normal to {axis:?}"))
        .key
}

/// The feature is in the part and has no fault, and the bodies are valid.
///
/// # Example
/// `panel::healthy(world, "Shell1")`
pub(super) fn healthy(world: &BddWorld, name: &str) {
    let health = feature(world, name).feature_info.health;
    assert!(
        matches!(health.as_str(), "" | "ok"),
        "feature {name:?}: expected no fault, got {health:?}"
    );
    assert_body_valid(world, 0);
}

/// The volume of the first body agrees with a calculated value.
///
/// # Example
/// `panel::volume_near(world, 0.848)`
pub(super) fn volume_near(world: &BddWorld, expected_cm3: f64) {
    same_volume(body_volume_cm3(world, 0), expected_cm3);
}

/// Two volumes agree.
///
/// # Example
/// `panel::same_volume(actual_cm3, 20.0)`
pub(super) fn same_volume(actual: f64, expected_cm3: f64) {
    assert!(
        (actual - expected_cm3).abs() < VOLUME_SHARE * expected_cm3,
        "volume: expected {expected_cm3} cm3, got {actual} cm3"
    );
}
