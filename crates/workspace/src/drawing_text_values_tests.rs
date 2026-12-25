// SPDX-License-Identifier: GPL-2.0-only
//! The values of the text editor have the units and the decimal places of the list (#4434).

use super::*;
use oblikovati_api::types::MODEL_PARAM;
use oblikovati_foundation::{Quantity, UnitsOfMeasure};

fn values(
    sheet: &ParameterSheet,
    wants_user: bool,
    digits: u8,
) -> Result<Vec<TextValue>, WorkspaceError> {
    let text = None;
    let list = ParameterList {
        sheet,
        digits,
        text,
    };
    list.values(wants_user)
}

#[test]
fn a_parameter_shows_its_unit_and_gives_only_its_number_to_the_text() {
    let units = UnitsOfMeasure::default();
    let [size, gap] = [150.0, 2.0].map(|mm| units.from_preferred(mm, Dimension::Length));
    let mut sheet = ParameterSheet::new(units);
    sheet.insert_value(1, "d0", MODEL_PARAM, size).unwrap();
    sheet.insert_value(2, "Gap", USER_PARAM, gap).unwrap();
    let count = Quantity::new(4.0, Dimension::Unitless);
    sheet.insert_value(3, "Count", USER_PARAM, count).unwrap();
    let own = |values: [&str; 3]| values.map(str::to_owned);
    let model = values(&sheet, false, 2).unwrap();
    assert_eq!(model, [own(["d0", "150.00 mm", "150.00"])]);
    let user = values(&sheet, true, 0).unwrap();
    assert_eq!(user, [own(["Gap", "2 mm", "2"]), own(["Count", "4", "4"])]);
}
