// SPDX-License-Identifier: GPL-2.0-only
//! The primitives in the command catalog (#4432).

use crate::CommandCatalog;

#[test]
fn the_catalog_has_the_four_primitives_of_the_part_ribbon() {
    let catalog = CommandCatalog::with_canonical_defaults();
    for name in ["Box", "Cylinder", "Sphere", "Torus"] {
        let id = format!("Create.Primitive.{name}");
        let found = catalog.get(&id).unwrap_or_else(|| panic!("no {id}"));
        assert_eq!(
            (found.display_name.as_str(), found.category.as_str()),
            (name, "Primitives")
        );
    }
}
