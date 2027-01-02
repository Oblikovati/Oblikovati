// SPDX-License-Identifier: GPL-2.0-only
use crate::locators::tests::{Model, flat_surface};
use oblikovati_api::wire::{
    METHOD_SURFACES_GET_PATCH_PRECISION as GET, METHOD_SURFACES_SET_PATCH_PRECISION as SET,
};
use serde_json::json;

fn surface() -> (Model, String) {
    let mut model = Model::with("networkSurface", &flat_surface());
    let key = model.body_key(0);
    (model, key)
}

#[test]
fn a_relative_number_adds_to_the_number_that_a_read_gives() {
    let (mut model, key) = surface();
    let first = model.ask(GET, &json!({})).unwrap();
    assert_eq!(
        first,
        json!({"surfaces": [{"bodyKey": key, "u": 1, "v": 1}]})
    );
    let set = json!({"bodyKeys": [key], "u": 3, "v": 4});
    model.ask(SET, &set).unwrap();
    let more = json!({"bodyKeys": [key.to_uppercase()], "u": 2, "v": -1, "mode": "relative"});
    let reply = model.ask(SET, &more).unwrap();
    assert_eq!(
        reply["surfaces"][0],
        json!({"bodyKey": key, "u": 5, "v": 3})
    );
    let read = model.ask(GET, &json!({"bodyKeys": [key]})).unwrap();
    assert_eq!(read, reply);
    assert_eq!(model.doc.locator_names().len(), 1);
}

#[test]
fn a_refusal_names_the_option_and_its_value() {
    let (mut model, key) = surface();
    let mut refused = |request| model.ask(SET, &request).unwrap_err();
    let mode = refused(json!({"bodyKeys": [key], "u": 1, "v": 1, "mode": "more"}));
    assert!(
        mode.contains("mode \"more\"") && mode.contains("relative"),
        "{mode}"
    );
    let zero = refused(json!({"bodyKeys": [key], "u": 0, "v": 1}));
    assert!(zero.contains("[0, 1]"), "{zero}");
    let unknown = refused(json!({"bodyKeys": ["0a"], "u": 1, "v": 1}));
    assert!(unknown.contains("bodyKeys \"0a\""), "{unknown}");
    assert!(refused(json!({"bodyKeys": [], "u": 1, "v": 1})).contains("bodyKeys []"));
}
