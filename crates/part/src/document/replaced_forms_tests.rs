// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_foundation::DocumentId;

fn part(name: &str) -> PartDocument {
    PartDocument::new(DocumentId::new(1).unwrap(), name)
}

#[test]
fn a_derived_part_names_the_file_of_a_replaced_form_one_time() {
    let mut base = part("Base");
    base.extras.replaced_forms = vec![ReplacedForm::new("Form1".into())];
    let mut derived = part("Derived");
    derived.register_derived_source("base.opd", &base);
    derived.register_derived_source("base.opd", &base);
    let forms = derived.replaced_forms();
    assert_eq!(forms.len(), 1);
    let message = forms[0].message();
    assert!(message.contains("Form1 of base.opd"), "{message}");
    derived.register_derived_source("base.opd", &part("Base"));
    assert!(derived.replaced_forms().is_empty());
}

#[test]
fn a_message_tells_the_form_the_change_and_the_risk() {
    let message = ReplacedForm::new("Form1".into()).message();
    for expected in [
        "shape Form1 is",
        "shape is different",
        "lose their references",
    ] {
        assert!(message.contains(expected), "{message}");
    }
}
