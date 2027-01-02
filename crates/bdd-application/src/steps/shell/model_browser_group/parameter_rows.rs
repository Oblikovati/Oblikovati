// SPDX-License-Identifier: GPL-2.0-only
//! A row of the Parameters window (#4429).

use crate::steps::shell::{live_controls, parameters_window::rows};
use crate::world::BddWorld;

const MM_PER_INCH: f64 = 25.4;
/// The window rounds a length to three decimals.
const SHOWN_MM: f64 = 0.001;

/// The row of d0 has this equation, and its nominal value and its model value are `millimeters`.
/// The unit of the values is the one of the document.
pub(super) fn expect_parameter_row(world: &BddWorld, equation: &str, millimeters: f64) {
    live_controls::eventually("row of d0 in Parameters", || {
        let nodes = live_controls::nodes(world);
        let shown = rows::cell(&nodes, "d0", "Equation")?;
        if shown.value != equation {
            return Err(format!("d0: expected {equation:?}, got {:?}", shown.value));
        }
        let values = rows::labels(&nodes, "d0")?;
        // The nominal value, then the model value.
        let lengths = values.iter().filter_map(|text| length(text)).take(2);
        let right = lengths.filter(|it| is_near(*it, millimeters)).count();
        let message = || format!("d0: expected two times {millimeters} mm, got {values:?}");
        (right == 2).then_some(()).ok_or_else(message)
    });
}

fn is_near(shown: f64, wanted: f64) -> bool {
    (shown - wanted).abs() <= SHOWN_MM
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
