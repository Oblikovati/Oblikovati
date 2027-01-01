// SPDX-License-Identifier: GPL-2.0-only
//! The state in which each scenario of the integration feature starts (#4304).

use crate::{steps::advanced_surfacing::shared::ensure_part_doc, world::BddWorld};
use cucumber::given;
use oblikovati_api::wire::UnitsTypeArgs;

#[given("the document unit is millimetres")]
fn given_document_unit_mm(world: &mut BddWorld) {
    ensure_part_doc(world);
    let length = UnitsTypeArgs {
        units_type: "length".into(),
    };
    let client = world.client().expect("wire client");
    let unit = client.units().get_string_from_type(&length);
    let unit = unit.expect("units.getStringFromType(length)");
    assert_eq!(unit.value, "mm", "the length unit of the document");
}
