// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn precision(source: &ValueSource) -> GuiTextChoice {
    let mut lists = source.lists(None, &[]).into_iter();
    lists.find(|list| list.id == "precision").unwrap()
}

#[test]
fn a_parameter_has_zero_to_eight_decimal_places_and_a_property_has_none() {
    let mut source = ValueSource::default();
    assert_eq!(precision(&source).options.len(), 9);
    assert_eq!(source.choose("precision", "8.12345678"), Ok(true));
    assert_eq!(source.digits, 8);
    assert!(source.choose("precision", "9").is_err());
    assert_eq!(source.choose("kind", "Standard Properties"), Ok(true));
    assert!(precision(&source).options.is_empty());
    assert_eq!(source.choose("font", "Arial"), Ok(false));
}

#[test]
fn a_new_type_forgets_the_name() {
    let values = [["d0", "10 mm", "10.000"].map(str::to_owned)];
    let mut source = ValueSource::default();
    source.choose("name", "d0 = 10 mm").unwrap();
    assert_eq!(source.inserted(&values), "10.000");
    source.choose("kind", "Parameters - User").unwrap();
    assert_eq!(source.inserted(&values), "");
    assert!(source.choose("kind", "Colors").is_err());
}
