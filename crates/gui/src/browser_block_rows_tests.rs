// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_foundation::SketchLocalEntityId;

#[test]
fn an_instance_has_the_name_of_its_definition_and_its_number() {
    let mut block = GuiBrowserBlockInstance {
        sketch: DocumentSketchId(1),
        id: SketchLocalEntityId(9),
        definition: "Rib".into(),
        ordinal: 2,
        style: Default::default(),
    };
    assert_eq!(instance_label(&block), "Rib:2");
    block.definition.clear();
    assert_eq!(instance_label(&block), ":2");
}
