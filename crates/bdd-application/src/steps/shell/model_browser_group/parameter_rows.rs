// SPDX-License-Identifier: GPL-2.0-only
//! A row of the Parameters window (#4429).

use crate::a11y::A11yNode;
use crate::steps::shell::live_controls;
use crate::world::BddWorld;

const MM_PER_INCH: f64 = 25.4;
/// The window rounds a length to three decimals.
const SHOWN_MM: f64 = 0.001;

/// The row of d0 has this equation, and its nominal value and its model value are `millimeters`.
/// The unit of the values is the one of the document.
pub(super) fn expect_parameter_row(world: &BddWorld, equation: &str, millimeters: f64) {
    live_controls::eventually("row of d0 in Parameters", || {
        let nodes = live_controls::nodes(world);
        let shown = equation_of_d0(&nodes)?;
        if shown.value != equation {
            return Err(format!("d0: expected {equation:?}, got {:?}", shown.value));
        }
        let values = values_after(&nodes, shown);
        let is_right = |text: &&String| length(text).is_some_and(|it| is_near(it, millimeters));
        let right = values.iter().take(2).filter(is_right).count();
        let message = || format!("d0: expected two times {millimeters} mm, got {values:?}");
        (right == 2).then_some(()).ok_or_else(message)
    });
}

/// The field with the equation, on the same row as the name.
fn equation_of_d0(nodes: &[A11yNode]) -> Result<&A11yNode, String> {
    let is_name = |node: &&A11yNode| node.name == "Name" && node.value == "d0";
    let name = nodes.iter().find(is_name);
    let row = middle(name.ok_or("expected d0 in the names of the parameters")?);
    let mut equations = nodes.iter().filter(|node| node.name == "Equation");
    let own = equations.find(|node| (middle(node) - row).abs() < 8);
    own.ok_or_else(|| "expected an equation for d0".into())
}

fn is_near(shown: f64, wanted: f64) -> bool {
    (shown - wanted).abs() <= SHOWN_MM
}

fn middle(node: &A11yNode) -> i16 {
    live_controls::center(node)[1]
}

/// The texts at the right of the equation: the nominal value, then the model value.
fn values_after(nodes: &[A11yNode], equation: &A11yNode) -> Vec<String> {
    let [left, row] = live_controls::center(equation);
    let mut labels: Vec<_> = nodes.iter().filter(|node| node.role == "label").collect();
    labels.retain(|node| node.bounds.is_some());
    labels.retain(|node| (middle(node) - row).abs() < 8 && live_controls::center(node)[0] > left);
    labels.sort_by_key(|node| live_controls::center(node)[0]);
    labels.into_iter().map(|node| node.name.clone()).collect()
}

fn length(text: &str) -> Option<f64> {
    let (number, unit) = text.trim().split_once(' ')?;
    let number: f64 = number.parse().ok()?;
    match unit {
        "mm" => Some(number),
        "in" => Some(number * MM_PER_INCH),
        _ => None,
    }
}

#[test]
fn a_length_can_have_the_unit_of_the_document() {
    assert_eq!(length("38.1 mm"), Some(38.1));
    assert_eq!(length("2 in"), Some(50.8));
    assert_eq!(length("5 deg"), None);
}
