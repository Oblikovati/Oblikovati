// SPDX-License-Identifier: GPL-2.0-only
//! Edit the cells of a row, and read them.

use super::{choose, rows, write_focused};
use crate::steps::{expect, shell::live_controls};
use crate::world::BddWorld;
use cucumber::{then, when};

#[when(expr = "the user changes the {word} of the parameter {string} to {string}")]
fn change_cell(world: &mut BddWorld, column: String, parameter: String, text: String) {
    let cell = rows::await_cell(world, &parameter, &title(&column));
    live_controls::click_node(world, &cell);
    write_focused(world, &text);
    world.tap_key("Return").expect("complete the edit");
}

/// `equation` in a sentence is the column `Equation`.
fn title(column: &str) -> String {
    let (first, rest) = column.split_at(1);
    first.to_uppercase() + rest
}

#[when(expr = "the user clicks the {word} mark of the parameter {string}")]
fn click_mark(world: &mut BddWorld, column: String, parameter: String) {
    let cell = rows::await_cell(world, &parameter, &title(&column));
    live_controls::click_node(world, &cell);
}

#[when(expr = "the user selects {string} in the equation list of {string}")]
fn choose_value(world: &mut BddWorld, value: String, parameter: String) {
    let cell = rows::await_cell(world, &parameter, "Equation");
    assert_eq!(cell.role, "list item", "{parameter}: expected a list");
    live_controls::click_node(world, &cell);
    live_controls::click_menu_row(world, &value);
}

#[when(expr = "the user selects {string} in the menu of the parameter {string}")]
fn choose_in_menu(world: &mut BddWorld, row: String, parameter: String) {
    let cell = rows::await_cell(world, &parameter, "Name");
    let place = live_controls::center(&cell);
    world.right_click_at(place).expect("open the menu");
    live_controls::click_menu_row(world, &row);
}

#[when(expr = "the user converts the parameter {string} to the type {string}")]
fn change_type(world: &mut BddWorld, parameter: String, target: String) {
    let cell = rows::await_cell(world, &parameter, "Name");
    let place = live_controls::center(&cell);
    world.right_click_at(place).expect("open the menu");
    live_controls::click_menu_row(world, "Change Type");
    live_controls::click_menu_row(world, &target);
}

#[when(expr = "the user selects {string} in the parameter filter")]
fn filter(world: &mut BddWorld, class: String) {
    choose(world, "Filter", &class);
}

#[when(expr = "the user searches the parameters for {string}")]
fn search(world: &mut BddWorld, text: String) {
    super::write_field(world, "Keyword", &text);
}

#[then(expr = "the Parameters window shows only the parameters {string}")]
fn only_parameters(world: &mut BddWorld, wanted: String) {
    let wanted: Vec<_> = wanted.split(", ").filter(|name| !name.is_empty()).collect();
    live_controls::eventually("names in the Parameters window", || {
        let shown = rows::names(&live_controls::nodes(world));
        let message = || format!("expected {wanted:?}, got {shown:?}");
        (shown == wanted).then_some(()).ok_or_else(message)
    });
}

#[then(expr = "the Parameters window does not show the parameter {string}")]
fn no_parameter(world: &mut BddWorld, parameter: String) {
    live_controls::eventually("rows without the parameter", || {
        let shown = rows::names(&live_controls::nodes(world));
        let message = || format!("expected no {parameter:?} in {shown:?}");
        (!shown.contains(&parameter))
            .then_some(())
            .ok_or_else(message)
    });
}

#[then(expr = "the {word} of the parameter {string} is {string}")]
fn cell_text(world: &mut BddWorld, column: String, parameter: String, text: String) {
    live_controls::eventually("text of the cell", || {
        let nodes = live_controls::nodes(world);
        let cell = rows::cell(&nodes, &parameter, &title(&column))?;
        let message = || format!("{parameter}: expected {text:?}, got {cell:?}");
        (cell.value == text).then_some(()).ok_or_else(message)
    });
}

/// The nominal value and the model value are the labels at the right of the equation.
#[then(expr = "the parameter {string} has the nominal value {string} and the model value {string}")]
fn values(world: &mut BddWorld, parameter: String, nominal: String, model: String) {
    let wanted = [nominal, model];
    live_controls::eventually("values of the parameter", || {
        let nodes = live_controls::nodes(world);
        let labels = rows::labels(&nodes, &parameter)?;
        let is_shown = labels.windows(2).any(|pair| pair == wanted);
        let message = || format!("{parameter}: expected {wanted:?}, got {labels:?}");
        is_shown.then_some(()).ok_or_else(message)
    });
}

#[then(expr = "the row of the parameter {string} shows {string}")]
fn row_label(world: &mut BddWorld, parameter: String, text: String) {
    live_controls::eventually("label of the row", || {
        let labels = rows::labels(&live_controls::nodes(world), &parameter)?;
        let message = || format!("{parameter}: expected {text:?}, got {labels:?}");
        labels.contains(&text).then_some(()).ok_or_else(message)
    });
}

#[then(expr = "the parameter {string} has {word} {word} mark")]
fn mark(world: &mut BddWorld, parameter: String, article: String, column: String) {
    let is_on = match article.as_str() {
        "a" | "an" => true,
        "no" => false,
        other => panic!("{other:?}: expected a, an, or no"),
    };
    live_controls::eventually("mark of the row", || {
        let nodes = live_controls::nodes(world);
        let cell = rows::cell(&nodes, &parameter, &title(&column))?;
        let message = || format!("{parameter}: expected checked = {is_on}, got {cell:?}");
        (cell.checked == is_on).then_some(()).ok_or_else(message)
    });
}

#[then(expr = "the Parameters window refuses the edit with {string}")]
fn refusal(world: &mut BddWorld, text: String) {
    expect::text_shown(world, &[&text]);
}

#[test]
fn a_column_has_its_title_in_a_sentence() {
    assert_eq!(title("equation"), "Equation");
}
