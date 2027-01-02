// SPDX-License-Identifier: GPL-2.0-only
//! The arguments of one side without a panel (#4405).
use super::{
    super::source_args::SourceArgs,
    roll_args::{SideArgs, SizeUnit, law_arg},
    side_names::{FILLET, PRIMARY, SideNames},
};
use crate::{
    document::PartDocument,
    features::test_args_fixture::fixture,
    surfacing::fillets_blends::{
        SurfaceFilletMode,
        edge_roll::{RollEnd, RollMeasure},
    },
};
use serde_json::{Value, json};

fn refusal<T: std::fmt::Debug>(made: Result<T, oblikovati_foundation::DomainError>, reason: &str) {
    let cause = made.unwrap_err().to_string();
    assert!(cause.contains(reason), "{reason}: {cause}");
}

fn side_args<'a>(
    doc: &'a PartDocument,
    args: &'a Value,
    names: &'static SideNames,
) -> SideArgs<'a> {
    let source = SourceArgs { args, kind: "test" };
    SideArgs { doc, source, names }
}

/// The contract gives 10 mm to a fillet, and a G1 section of 5 mm with the factor 0.5 to a gap.
#[test]
fn an_empty_side_has_the_values_of_the_contract() {
    let part = fixture();
    let args = Value::Null;
    let of = |names| side_args(&part.doc, &args, names);
    let fillet = of(&FILLET).section().unwrap();
    assert_eq!((fillet.size.value(), fillet.form_factor), (1.0, 1.0));
    let gap = of(&PRIMARY).section().unwrap();
    assert_eq!(gap.mode, SurfaceFilletMode::G1Tangent);
    assert_eq!(gap.measure, RollMeasure::CenterRadius);
    assert_eq!((gap.size.value(), gap.form_factor), (0.5, 0.5));
    let flange = of(&FILLET).flange(None).unwrap();
    assert_eq!((flange.create, flange.end), (true, RollEnd::Sweep));
    assert_eq!((flange.angle.value(), flange.length.value()), (90.0, 1.0));
}

#[test]
fn a_value_without_an_effect_is_refused() {
    let part = fixture();
    let section = |section: Value| {
        let args = json!({ "section": section });
        side_args(&part.doc, &args, &FILLET).section()
    };
    refusal(
        section(json!({ "formFactor": "2" })),
        "a circular section has none",
    );
    refusal(section(json!({ "centerRadius": "5 mm" })), "centerRadius");
    let free = json!({ "sectionMode": "g1Tangent", "specify": "centerRadius" });
    refusal(section(free), "centerRadius");
    let flange = |flange: Value| {
        let args = json!({ "flange": flange });
        side_args(&part.doc, &args, &FILLET).flange(None)
    };
    refusal(
        flange(json!({ "type": "tangent", "angle": "90 deg" })),
        "no angle",
    );
    refusal(flange(json!({ "type": "draftAngle" })), "pull direction");
}

#[test]
fn a_law_has_its_stations_in_order() {
    let part = fixture();
    let law = |rows: Value| {
        let args = json!({ "length": "1 cm", "lengthStations": rows });
        let source = SourceArgs {
            args: &args,
            kind: "tubeFlange.flange",
        };
        law_arg(&part.doc, source, ("length", None), SizeUnit::Cm)
    };
    let station = |at: f64, size: &str| json!({ "position": at, "value": size });
    let made = law(json!([station(0.0, "1 cm"), station(1.0, "30 mm")])).unwrap();
    assert!((made.eval(0.5) - 2.0).abs() < 1e-12);
    refusal(
        law(json!([station(1.0, "1 cm"), station(0.0, "1 cm")])),
        "lengthStations",
    );
    refusal(
        law(json!([{ "position": 0.5 }])),
        "a position from 0 to 1 and a size",
    );
}
