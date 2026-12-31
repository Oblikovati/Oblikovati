// SPDX-License-Identifier: GPL-2.0-only
use super::SketchDimensionNameReservations;
use crate::{
    DocumentSketchId, DocumentSketches, Sketch2D, SketchCodec, SketchEntityId, SketchPlane,
    identity::RecipeIdError,
    sketch::{DistanceMeasure, PlanarConstraint, SketchConstraintId},
};
use oblikovati_foundation::UnitsOfMeasure;
use oblikovati_parameters::{ParameterCodec, ParameterSheet};
use oblikovati_storage::RawDocumentPackage;
use std::collections::BTreeMap;

fn dimensioned_sketches(sketch_id: u64, param_id: u64) -> DocumentSketches {
    let mut geom = Sketch2D::default();
    let (p0, p1) = (SketchEntityId(10), SketchEntityId(11));
    geom.add_point(p0, [0.0, 0.0]).unwrap();
    geom.add_point(p1, [4.0, 0.0]).unwrap();
    geom.add_line(SketchEntityId(12), [p0, p1]).unwrap();
    geom.add_constraint(
        SketchConstraintId(1),
        PlanarConstraint::Distance {
            points: [p0, p1],
            measure: DistanceMeasure::Aligned,
            parameter: param_id,
        },
    )
    .unwrap();
    let mut sketches = DocumentSketches::default();
    sketches
        .add(
            DocumentSketchId(sketch_id),
            "Sketch1",
            SketchPlane::xy(),
            geom,
        )
        .unwrap();
    sketches
}

#[test]
fn schema_upgrade_save_then_parameter_ids_round_trips_dimension_ordinals() {
    let mut sheet = ParameterSheet::new(UnitsOfMeasure::default());
    sheet.insert_auto_model(10, "40 mm").unwrap();
    let sketches = dimensioned_sketches(4, 10);

    // Emulate saving a schema-2 package: parameters are written before parameterIds exist,
    // then planarSketches upgrades schemaVersion to 3, then parameterIds are captured.
    let mut schema2 = RawDocumentPackage::empty_container();
    schema2.manifest_mut().schema_version = 2;
    schema2
        .root_mut()
        .insert("schemaVersion".into(), 2u32.into());
    let pkg = ParameterCodec::with_parameters(&schema2, &sheet, UnitsOfMeasure::default()).unwrap();
    let pkg = SketchCodec::with_sketches(&pkg, &sketches, 4, 12).unwrap();
    let pkg = ParameterCodec::with_parameters(&pkg, &sheet, UnitsOfMeasure::default()).unwrap();

    let restored = SketchCodec::restore_sketches(&pkg).unwrap();
    assert_eq!(restored.dimension_names.marks().get(&4), Some(&1));
}

#[test]
fn explicit_stale_ordinal_still_fails_while_missing_sketch_entry_seeds() {
    let mut sheet = ParameterSheet::new(UnitsOfMeasure::default());
    sheet.insert_auto_model(10, "40 mm").unwrap();
    let sketches = dimensioned_sketches(4, 10);

    // Missing sketch 4 entry in an otherwise explicit map seeds from live d0.
    let other_only = BTreeMap::from([(1u64, 2u64)]);
    let seeded =
        SketchDimensionNameReservations::restore(&sketches, &sheet, 4, Some(&other_only)).unwrap();
    assert_eq!(seeded.marks().get(&4), Some(&1));

    // Explicit zero mark for sketch 4 with live d0 is rejected.
    let stale = BTreeMap::from([(4u64, 0u64)]);
    let err =
        SketchDimensionNameReservations::restore(&sketches, &sheet, 4, Some(&stale)).unwrap_err();
    assert!(matches!(
        err,
        RecipeIdError::DimensionNameMark {
            sketch: 4,
            mark: 0,
            minimum: 1
        }
    ));
}

#[test]
fn the_higher_mark_of_each_sketch_stays() {
    let marked = |marks: &[(u64, u64)]| {
        let saved = marks.iter().copied().collect();
        let (sketches, sheet) = (
            DocumentSketches::default(),
            ParameterSheet::new(UnitsOfMeasure::default()),
        );
        SketchDimensionNameReservations::restore(&sketches, &sheet, 9, Some(&saved)).unwrap()
    };
    let mut restored = marked(&[(1, 2), (2, 7)]);
    restored.keep_marks_of(&marked(&[(1, 5), (2, 3), (4, 1)]));
    assert_eq!(restored.marks(), BTreeMap::from([(1, 5), (2, 7), (4, 1)]));
}
