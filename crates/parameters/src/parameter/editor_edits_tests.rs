// SPDX-License-Identifier: GPL-2.0-only
use super::*;

const WIDTH: u64 = 1;
const DEPTH: u64 = 2;

fn sheet() -> ParameterCollection<u64> {
    let mut sheet = ParameterCollection::new(UnitsOfMeasure::default());
    sheet
        .insert_expression(WIDTH, "width", USER_PARAM, "20 mm")
        .unwrap();
    sheet
        .insert_expression(DEPTH, "depth", USER_PARAM, "width / 2 + 1 mm")
        .unwrap();
    sheet
}

fn refusal(id: u64, source: &str) -> String {
    sheet().edit_source(id, source).unwrap_err()
}

#[test]
fn an_unknown_name_a_cycle_and_wrong_units_are_refused_with_the_parameter() {
    let unknown = refusal(WIDTH, "missing + 1 mm");
    assert!(unknown.starts_with("width = missing + 1 mm"), "{unknown}");
    let cycle = refusal(WIDTH, "depth * 2");
    let expected = "width = depth * 2: depth already uses width, thus width cannot use depth";
    assert_eq!(cycle, expected);
    let units = refusal(WIDTH, "20 deg");
    assert!(units.starts_with("depth = width / 2 + 1 mm"), "{units}");
}

#[test]
fn an_earlier_failure_does_not_stop_a_different_edit() {
    let mut sheet = sheet();
    sheet.set_expression(DEPTH, "missing").unwrap();
    sheet.edit_source(WIDTH, "30 mm").unwrap();
}

#[test]
fn a_new_quantity_has_the_unit_type_that_the_user_selected() {
    let mut sheet = sheet();
    sheet
        .insert_quantity(3, "height", "7", Dimension::Length)
        .unwrap();
    assert_eq!(sheet.get(3).unwrap().source, "7 mm");
    let refusal = sheet
        .insert_quantity(4, "tilt", "7 mm", Dimension::Angle)
        .unwrap_err();
    assert_eq!(
        refusal,
        "tilt: the value \"7 mm\" has the unit type length; expected angle"
    );
}

#[test]
fn a_used_parameter_is_not_deleted_and_the_refusal_names_its_reader() {
    let mut sheet = sheet();
    let refusal = sheet.delete_unused(WIDTH).unwrap_err();
    assert_eq!(refusal, "width is not deleted: it is used by depth");
    sheet.delete_unused(DEPTH).unwrap();
    sheet.delete_unused(WIDTH).unwrap();
}

#[test]
fn a_property_format_and_a_file_change_the_collection() {
    let mut sheet = sheet();
    let detail = sheet.detail(WIDTH).unwrap();
    let mut format = *detail.custom_property_format.unwrap();
    format.units = "in".into();
    sheet.edit_property_format(WIDTH, format).unwrap();
    assert_eq!(sheet.get(WIDTH).unwrap().custom_property.units, "in");
    let (xml, mut last) = (sheet.to_xml(false).unwrap(), 10);
    let mut copy = ParameterCollection::new(UnitsOfMeasure::default());
    assert_eq!(copy.read_xml(&mut last, xml).unwrap().added, 2);
    assert_eq!((last, copy.ids()), (12, [11, 12].as_slice()));
}
