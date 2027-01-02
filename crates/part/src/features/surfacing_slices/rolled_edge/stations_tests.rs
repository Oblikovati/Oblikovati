// SPDX-License-Identifier: GPL-2.0-only
use super::{super::tube_flange::TUBE_FLANGE_SPEC, *};
use crate::features::test_args_fixture::{chosen, fixture};

fn args(rows: &str) -> Result<Value, String> {
    let mut part = fixture();
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let values = InitialPanelValues::from([(
        "lengthStations".to_owned(),
        PanelValue::Text(rows.to_owned()),
    )]);
    let mut input = PanelInput::new(&part.doc, &evaluated, &TUBE_FLANGE_SPEC, &values);
    let made = TABLES[1].args(&mut input, &json!("8 mm"));
    made.map_err(|cause| cause.to_string())
}

/// One station in the middle changes only the middle of the flange.
#[test]
fn a_missing_end_has_the_constant_size() {
    let station = |at: f64, size: &str| json!({ "position": at, "value": size });
    let made = args(r#"[["0.5","12"]]"#).unwrap();
    let wanted = [
        station(0.0, "8 mm"),
        station(0.5, "12 mm"),
        station(1.0, "8 mm"),
    ];
    assert_eq!(made, json!(wanted));
    let made = args(r#"[["1","2 cm"],["0","1 cm"]]"#).unwrap();
    assert_eq!(made, json!([station(0.0, "1 cm"), station(1.0, "2 cm")]));
    assert_eq!(args("[]"), Ok(Value::Null));
    assert!(args(r#"[["0.5"]]"#).unwrap_err().contains("each row"));
}

#[test]
fn the_panel_shows_the_table_of_the_chosen_size() {
    let values = |choice| InitialPanelValues::from([(VARIABLE.to_owned(), chosen(choice))]);
    let of = |choice| {
        TABLES
            .each_ref()
            .map(|it| is_shown(it.field, &values(choice)))
    };
    assert_eq!(
        of("Radius"),
        [Some(true), Some(false), Some(false), Some(false)]
    );
    assert_eq!(
        of("Wall Angle"),
        [Some(false), Some(false), Some(false), Some(true)]
    );
    assert_eq!(is_shown("length", &values("Length")), None);
}
