// SPDX-License-Identifier: GPL-2.0-only
use super::{BillChange, BillTable, BillView, BillViewSettings};

fn customized() -> BillTable {
    let mut table = BillTable {
        hidden: vec!["REV".into()],
        custom: vec![("Coat & \"finish\"".into(), "Text".into())],
        ..BillTable::default()
    };
    table.settings[1] = BillViewSettings {
        enabled: true,
        all_levels: true,
        delimiter: "-".into(),
        min_digits: 3,
        sort: vec![("Part Number".into(), true), ("QTY".into(), false)],
        ..BillViewSettings::default()
    };
    table
}

#[test]
fn a_customization_file_gives_back_the_settings_and_the_columns() {
    let table = customized();
    let text = table.customization().unwrap();
    let mut expected: Vec<_> = BillView::ALL
        .into_iter()
        .map(|view| BillChange::Settings(view, Box::new(table.settings_of(view).clone())))
        .collect();
    expected.push(BillChange::Columns {
        custom: table.custom.clone(),
        hidden: table.hidden.clone(),
    });
    assert_eq!(BillChange::from_customization(&text).unwrap(), expected);
}

#[test]
fn a_file_of_another_kind_is_refused_with_its_element() {
    let refusal = |text: &str| BillChange::from_customization(text).unwrap_err();
    assert!(refusal("<Theme/>").contains("<Theme>: expected <BomCustomization>"));
    let root = |inner: &str| format!("<BomCustomization>{inner}</BomCustomization>");
    assert!(refusal(&root("<Row/>")).contains("<Row>"));
    assert!(refusal(&root("<Hidden/>")).contains("\"name\""));
    let sort = r#"<Sort column="QTY" descending="true"/>"#;
    assert!(refusal(&root(sort)).contains("inside a <View>"));
    let text = customized().customization().unwrap();
    let refused = refusal(&text.replace("minDigits=\"3\"", "minDigits=\"many\""));
    assert!(refused.contains("\"many\""), "{refused}");
    assert!(refusal(&text.replace("Structured", "Tree")).contains("\"Tree\""));
    assert!(refusal("not XML").starts_with("BOM customization"));
}
