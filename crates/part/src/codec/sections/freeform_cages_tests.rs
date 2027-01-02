// SPDX-License-Identifier: GPL-2.0-only
use crate::{
    codec::PartCodec,
    document::{FreeformCageEdits, PartDocument},
};
use oblikovati_foundation::DocumentId;
use std::collections::BTreeMap;

#[test]
fn freeform_cage_edits_round_trip_through_opd_codec() {
    let mut doc = PartDocument::new(DocumentId::new(1).expect("id"), "SubdivRoundTrip");
    doc.mutate_freeform_cage(42, |edits| {
        edits.level = 2;
        edits.vertex_offsets.insert(0, [1.5, -2.25, 3.0]);
        edits.vertex_offsets.insert(5, [0.0, 0.5, -0.25]);
        edits.edge_creases.insert([0, 1], 1.0);
        edits.edge_creases.insert([2, 3], 0.5);
    });

    let encoded = PartCodec::save_opd(&doc).expect("save_opd");
    let restored = PartCodec::load_opd(&encoded).expect("load_opd");

    let expected = FreeformCageEdits {
        level: 2,
        vertex_offsets: BTreeMap::from([(0, [1.5, -2.25, 3.0]), (5, [0.0, 0.5, -0.25])]),
        edge_creases: BTreeMap::from([([0, 1], 1.0), ([2, 3], 0.5)]),
    };
    assert_eq!(restored.freeform_cage(42), Some(&expected));
}

#[test]
fn empty_freeform_cage_edits_omit_section_and_clear_on_reset() {
    let mut doc = PartDocument::new(DocumentId::new(1).expect("id"), "SubdivEmpty");
    let baseline = PartCodec::save_opd(&doc).expect("save baseline");
    assert!(
        !String::from_utf8_lossy(&baseline).contains("freeformCages"),
        "clean part should not emit freeformCages section"
    );

    doc.mutate_freeform_cage(7, |edits| {
        edits.edge_creases.insert([1, 2], 0.75);
    });
    let with_crease = PartCodec::save_opd(&doc).expect("save with crease");
    assert!(String::from_utf8_lossy(&with_crease).contains("freeformCages"));

    let mut reopened = PartCodec::load_opd(&with_crease).expect("reopen");
    reopened.mutate_freeform_cage(7, |edits| {
        edits.edge_creases.clear();
    });
    let cleared = PartCodec::save_opd(&reopened).expect("save cleared");
    assert!(
        !String::from_utf8_lossy(&cleared).contains("freeformCages"),
        "clearing all cage edits should remove freeformCages section"
    );
    let final_doc = PartCodec::load_opd(&cleared).expect("reload cleared");
    assert!(final_doc.freeform_cage(7).is_none());
}
