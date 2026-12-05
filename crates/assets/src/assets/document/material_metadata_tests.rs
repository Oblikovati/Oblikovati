// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn material_type_labels_cover_all_fourteen_choices() {
    let labels: Vec<_> = MaterialType::ALL.iter().map(|t| t.label()).collect();
    assert_eq!(
        labels,
        [
            "Plastic",
            "Metal",
            "Wood",
            "Glass",
            "Ceramic",
            "Stone",
            "Liquid",
            "Gas",
            "Masonry",
            "Textile",
            "Paint/Coating",
            "Earth",
            "Generic",
            "Concrete",
        ]
    );
}

#[test]
fn material_metadata_rejects_nul_and_negative_physical_values() {
    let bad_text = MaterialMetadata {
        comments: "bad\0text".into(),
        ..Default::default()
    };
    assert!(bad_text.validate().is_err());

    let bad_num = MaterialMetadata {
        shear_modulus: -1.0,
        ..Default::default()
    };
    assert!(bad_num.validate().is_err());

    let ok = MaterialMetadata {
        comments: "Fixture comment".into(),
        material_type: MaterialType::Metal,
        shear_modulus: 79.3,
        ..Default::default()
    };
    assert!(ok.validate().is_ok());
}
