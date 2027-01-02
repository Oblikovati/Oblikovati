// SPDX-License-Identifier: GPL-2.0-only
use super::tests::{Model, line};
use oblikovati_command_core::PanelValue;

fn off(item: &str) -> (String, PanelValue) {
    (item.to_owned(), PanelValue::Toggle(false))
}

/// A distance, a hidden radius, and an annotation.
fn measured() -> Model {
    let mut model = Model::with("keypointCurve", &line([5.0, 0.0, 0.0]));
    model.measure("Inspect.MeasureDistance", &[[0.0, 0.0], [5.0, 0.0]], &[]);
    let radius = model.measure("Inspect.MeasureRadius", &[[2.0, 0.0]], &[]);
    model.doc.show_locator(radius, false).unwrap();
    model.measure("Inspect.Annotate", &[[0.0, 0.0]], &[]);
    model
}

fn names(model: &Model) -> Vec<String> {
    let names = model.doc.locator_names().into_iter();
    names.map(|(_, name)| name).collect()
}

#[test]
fn all_visible_locators_go_and_the_geometry_stays() {
    let mut model = measured();
    let features = model.doc.features().features().len();
    assert_eq!(model.doc.delete_locators(&[], &[]).unwrap(), 2);
    assert_eq!(names(&model), ["Radius1"]);
    assert_eq!(model.doc.features().features().len(), features);
    assert!(
        model.doc.delete_locators(&[], &[]).is_err(),
        "only a hidden one stays"
    );
    let all = [off("Exclude Invisible Locators")];
    assert_eq!(model.doc.delete_locators(&all, &[]).unwrap(), 1);
}

#[test]
fn a_type_that_is_off_stays() {
    let mut model = measured();
    model
        .doc
        .delete_locators(&[off("Annotation")], &[])
        .unwrap();
    assert_eq!(names(&model), ["Radius1", "Annotation1"]);
}

#[test]
fn reset_puts_each_type_on_again() {
    let mut model = measured();
    let reset = ("reset".to_owned(), PanelValue::Toggle(true));
    let deleted = model.doc.delete_locators(&[off("Annotation"), reset], &[]);
    assert_eq!(deleted.unwrap(), 2);
}

/// The scope comes first, then the type and the hidden ones.
#[test]
fn only_the_picked_locators_go_when_the_user_wants_it() {
    let mut model = measured();
    let ids: Vec<u64> = model.doc.locator_names().iter().map(|it| it.0).collect();
    let only = (
        "Delete Active Locators".to_owned(),
        PanelValue::Toggle(true),
    );
    let nothing = model.doc.delete_locators(std::slice::from_ref(&only), &[]);
    assert!(nothing.is_err(), "no locator is picked");
    let deleted = model.doc.delete_locators(&[only], &ids[1..]);
    assert_eq!(deleted.unwrap(), 1, "the picked radius is hidden");
    assert_eq!(names(&model), ["Distance1", "Radius1"]);
}

#[test]
fn a_type_that_is_off_cannot_be_picked() {
    let mut model = measured();
    model.measure("Inspect.ClosestPoint", &[[0.0, 0.0], [5.0, 0.0]], &[]);
    let ids: Vec<u64> = model.doc.locator_names().iter().map(|it| it.0).collect();
    assert_eq!(model.doc.pickable_locators(&[]), ids);
    let measurements = model
        .doc
        .pickable_locators(&[off("Others"), off("Deviation")]);
    assert_eq!(measurements, ids[..3]);
}
