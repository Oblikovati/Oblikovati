// SPDX-License-Identifier: GPL-2.0-only
//! Placements that the assembly refuses (#4308).

use crate::{AssemblyDocument, identity_transform};
use oblikovati_foundation::DocumentId;

#[test]
fn a_placement_without_volume_is_refused_by_each_edit() {
    let mut doc = AssemblyDocument::new(DocumentId::new(66).unwrap(), "Flat");
    let mut flat = identity_transform();
    flat[10] = 0.0;
    let refused = doc.place_occurrence("F:1", "f.opd", flat.clone());
    assert!(refused.unwrap_err().to_string().contains("F:1"));
    assert!(doc.occurrences().is_empty());
    let id = doc
        .place_occurrence("F:1", "f.opd", identity_transform())
        .unwrap();
    assert!(doc.set_occurrence_transform(id, flat).is_err());
    assert_eq!(doc.occurrences()[0].transform, identity_transform());
    let mut mirror = identity_transform();
    mirror[0] = -1.0;
    doc.set_occurrence_transform(id, mirror).unwrap();
}
