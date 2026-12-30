// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{
    codec::PartCodec,
    eval::PartEvaluationService,
    features::{PartFeatureKind, PartFeatureSlice},
};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DocumentId;
use std::collections::BTreeMap;

type Values = BTreeMap<String, PanelValue>;

struct Bench {
    doc: PartDocument,
    eval: PartEvaluationService,
}

fn picked(field: &str, item: &str) -> (String, PanelValue) {
    (field.into(), PanelValue::Selection(vec![item.into()]))
}

fn length(field: &str, text: &str) -> (String, PanelValue) {
    (field.into(), PanelValue::Expression(text.into()))
}

impl Bench {
    /// A work point at 1, 2, 3 cm and a coordinate system on it.
    fn with_system() -> (Self, FeatureId, FeatureId) {
        let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
        let eval = PartEvaluationService::new();
        let mut bench = Self { doc, eval };
        let at = [("x", "1 cm"), ("y", "2 cm"), ("z", "3 cm")];
        let at = at.map(|(axis, text)| length(axis, text)).into();
        let point = bench.make(PartFeatureKind::WorkPointCoordinates, &at);
        let origin = [picked("origin", &format!("point/{}", point.0))].into();
        let ucs = bench.make(PartFeatureKind::Ucs, &origin);
        (bench, point, ucs)
    }

    fn make(&mut self, kind: PartFeatureKind, values: &Values) -> FeatureId {
        let slice = PartFeatureSlice::new(kind);
        let made = slice.create_from_panel(&mut self.doc, &mut self.eval, values);
        made.unwrap();
        self.doc.features().features().last().unwrap().id()
    }

    fn offset_from(&mut self, item: &str) -> FeatureId {
        let values = [picked("base_plane", item), length("distance", "2 cm")].into();
        self.make(PartFeatureKind::WorkPlaneOffset, &values)
    }

    fn origin_of(&mut self, plane: FeatureId) -> [f64; 3] {
        let part = self.eval.evaluate(&mut self.doc).unwrap();
        part.datum_plane(plane).unwrap().recipe().origin
    }
}

#[test]
fn each_item_becomes_one_hidden_work_feature_with_the_geometry_of_the_system() {
    let (mut bench, _, ucs) = Bench::with_system();
    for (_, name, label) in UcsMember::ALL {
        let item = format!("ucs/{}/{name}", ucs.0);
        let own = bench.doc.own_datum(&item).unwrap();
        assert_eq!(bench.doc.own_datum(&item).unwrap(), own, "one feature");
        let part = bench.eval.evaluate(&mut bench.doc).unwrap();
        let of_system = part.reference_shape(&item).unwrap();
        assert_eq!(part.reference_shape(&own).unwrap(), of_system, "{item}");
        let mut features = bench.doc.features().features().iter();
        let named = features.find(|it| it.name() == format!("UCS1: {label}"));
        let named = named.unwrap_or_else(|| panic!("{label}: expected a feature with its name"));
        assert!(!named.is_visible() && named.definition().is_ucs_item());
    }
    assert_eq!(
        bench.doc.features().features().len(),
        2 + UcsMember::ALL.len()
    );
}

#[test]
fn a_plane_on_a_system_follows_it_and_survives_save_and_open() {
    let (mut bench, point, ucs) = Bench::with_system();
    let offset = bench.offset_from(&format!("ucs/{}/plane/xy", ucs.0));
    assert_eq!(bench.origin_of(offset), [1.0, 2.0, 5.0]);
    let values = [length("z", "7 cm")].into();
    let (doc, eval) = (&mut bench.doc, &mut bench.eval);
    PartFeatureSlice::edit_from_panel(doc, eval, point, &values).unwrap();
    assert_eq!(bench.origin_of(offset), [1.0, 2.0, 9.0]);
    let bytes = PartCodec::save_opd(&bench.doc).unwrap();
    bench.doc = PartCodec::load_opd(&bytes).unwrap();
    assert_eq!(bench.origin_of(offset), [1.0, 2.0, 9.0]);
}

#[test]
fn an_edit_of_an_old_feature_can_use_an_item_of_a_system_before_it() {
    let (mut bench, _, ucs) = Bench::with_system();
    let offset = bench.offset_from("origin/plane/xy");
    let values = [picked("base_plane", &format!("ucs/{}/plane/xy", ucs.0))].into();
    let (doc, eval) = (&mut bench.doc, &mut bench.eval);
    assert!(PartFeatureSlice::edit_refusal(doc, eval, offset, &values).is_none());
    assert!(PartFeatureSlice::edit_from_panel(doc, eval, offset, &values).unwrap());
    assert_eq!(bench.origin_of(offset), [1.0, 2.0, 5.0]);
}

#[test]
fn a_system_can_go_when_nothing_uses_its_items() {
    let (mut bench, _, ucs) = Bench::with_system();
    let offset = bench.offset_from(&format!("ucs/{}/plane/xy", ucs.0));
    assert!(bench.doc.delete_feature(ucs).is_err(), "the offset uses it");
    bench.doc.delete_feature(offset).unwrap();
    bench.doc.delete_feature(ucs).unwrap();
    assert_eq!(bench.doc.features().features().len(), 1, "only the point");
}

#[test]
fn an_item_that_no_system_has_is_refused_by_name() {
    let (mut bench, point, ucs) = Bench::with_system();
    let wrong = [
        format!("ucs/{}/plane/no", ucs.0),
        format!("ucs/{}/plane/xy", point.0),
    ];
    for item in wrong {
        let refused = bench.doc.own_datum(&item).unwrap_err().to_string();
        assert!(refused.contains("expected"), "{refused}");
    }
    assert_eq!(bench.doc.features().features().len(), 2, "no new feature");
}

/// The text of a sick feature gave the old name of the system (#4432).
#[test]
fn an_item_takes_the_new_name_of_its_system_and_keeps_a_name_of_the_user() {
    let (mut bench, _, ucs) = Bench::with_system();
    for item in ["plane/xy", "axis/z"] {
        bench
            .doc
            .own_datum(&format!("ucs/{}/{item}", ucs.0))
            .unwrap();
    }
    let named = |bench: &Bench, name: &str| {
        let mut features = bench.doc.features().features().iter();
        features.find(|it| it.name() == name).map(|it| it.id())
    };
    let axis = named(&bench, "UCS1: Z Axis").unwrap();
    bench.doc.rename_feature(axis, "Spindle").unwrap();
    bench.doc.rename_feature(ucs, "Fixture").unwrap();
    assert!(named(&bench, "Fixture: XY Plane").is_some());
    assert!(named(&bench, "UCS1: XY Plane").is_none());
    assert_eq!(named(&bench, "Spindle"), Some(axis));
}
