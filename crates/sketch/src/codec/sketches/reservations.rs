// SPDX-License-Identifier: GPL-2.0-only
use super::*;
/// Capture explicit permanent marks, including retired local constraint namespaces (#3776).
pub(super) fn with_sketch_reservations(
    package: &RawDocumentPackage,
    sketches: &DocumentSketches,
    marks: SketchReservationMarks,
) -> Result<RawDocumentPackage, PackageCodecError> {
    let previous = restore_sketches(package)?;
    require_capture_marks(&previous, &marks)?;
    let restored = restore_collection(
        package,
        sketches.clone(),
        marks.sketch,
        marks.entity,
        Some(&marks.constraints),
        Some(&marks.dimension_names),
    )?;
    if is_empty_unmarked(&restored, &previous, &marks) {
        return Ok(package.clone());
    }
    capture_sketches(package, stored_reservations(restored, marks))
}

fn is_empty_unmarked(
    restored: &RestoredDocumentSketches,
    previous: &RestoredDocumentSketches,
    marks: &SketchReservationMarks,
) -> bool {
    restored.sketches.sketches().is_empty()
        && restored.sketches.block_definitions().is_empty()
        && previous.sketches.block_definitions().is_empty()
        && *marks == SketchReservationMarks::default()
}

pub(super) fn initial_sketch_marks(
    package: &RawDocumentPackage,
    sketches: &DocumentSketches,
    sketch: u64,
    entity: u64,
) -> Result<SketchReservationMarks, PackageCodecError> {
    let previous = restore_sketches(package)?;
    let mut constraints = previous.constraint_ids.marks();
    let mut dimension_names = previous.dimension_names.marks();
    let live = restore_constraint_marks(sketches, sketch, None)?;
    merge_local_marks(&mut constraints, live.marks());
    let live_names = restore_dimension_names(package, sketches, sketch, None)?;
    merge_local_marks(&mut dimension_names, live_names.marks());
    Ok(SketchReservationMarks {
        sketch,
        entity,
        constraints,
        dimension_names,
    })
}
/// Merge `names` into the saved names; a package without sketches has no names to keep.
pub(super) fn with_dimension_names(
    package: &RawDocumentPackage,
    names: &SketchDimensionNameReservations,
) -> Result<RawDocumentPackage, PackageCodecError> {
    let mut restored = restore_sketches(package)?;
    let sketch = restored.sketch_ids.high_water();
    let marks = merged_dimension_marks(&restored, names, sketch);
    if marks == restored.dimension_names.marks() {
        return Ok(package.clone());
    }
    let marks = SketchReservationMarks {
        sketch,
        entity: restored.entity_ids.high_water(),
        constraints: restored.constraint_ids.marks(),
        dimension_names: marks,
    };
    let sketches = std::mem::take(&mut restored.sketches);
    with_sketch_reservations(package, &sketches, marks)
}

fn merged_dimension_marks(
    restored: &RestoredDocumentSketches,
    names: &SketchDimensionNameReservations,
    sketch: u64,
) -> BTreeMap<u64, u64> {
    let mut wanted = names.marks();
    wanted.retain(|&owner, _| owner <= sketch);
    let mut marks = restored.dimension_names.marks();
    merge_local_marks(&mut marks, wanted);
    marks
}
fn require_local_monotonicity(
    kind: &str,
    retained: &BTreeMap<u64, u64>,
    supplied: &BTreeMap<u64, u64>,
) -> Result<(), PackageCodecError> {
    for (&sketch, &mark) in retained {
        require_monotonic_mark(
            &format!("sketch {sketch} {kind}"),
            supplied.get(&sketch).copied().unwrap_or(0),
            mark,
        )?;
    }
    Ok(())
}

fn stored_reservations(
    restored: RestoredDocumentSketches,
    marks: SketchReservationMarks,
) -> StoredSketchCollection {
    let dimension_name_ordinals = restored.dimension_names.marks();
    StoredSketchCollection {
        recipe: restored.sketches.recipe(),
        sketch_high_water: marks.sketch,
        entity_high_water: marks.entity,
        constraint_high_water: Some(restored.constraint_ids.marks()),
        dimension_name_ordinals: (!dimension_name_ordinals.is_empty())
            .then_some(dimension_name_ordinals),
    }
}

fn require_capture_marks(
    previous: &RestoredDocumentSketches,
    marks: &SketchReservationMarks,
) -> Result<(), PackageCodecError> {
    require_monotonic_mark("sketch", marks.sketch, previous.sketch_ids.high_water())?;
    require_monotonic_mark("entity", marks.entity, previous.entity_ids.high_water())?;
    require_local_monotonicity(
        "constraint",
        &previous.constraint_ids.marks(),
        &marks.constraints,
    )?;
    require_local_monotonicity(
        "dimension name",
        &previous.dimension_names.marks(),
        &marks.dimension_names,
    )?;
    Ok(())
}

fn merge_local_marks(retained: &mut BTreeMap<u64, u64>, live: BTreeMap<u64, u64>) {
    for (owner, mark) in live {
        let prior = retained.entry(owner).or_default();
        *prior = (*prior).max(mark);
    }
}
