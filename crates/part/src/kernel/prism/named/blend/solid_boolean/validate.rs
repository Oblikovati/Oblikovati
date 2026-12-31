// SPDX-License-Identifier: GPL-2.0-only
//! Face, solid-count, and entity-containment validation for detached solid Booleans.
use super::entities;
use martensite_tkbrep::{topexp, topods::Shape, toptools::IndexedMapOfShape};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkgeombase::gprop::GProps;
use martensite_tktopalgo::brep_gprop::BRepGProp;

/// An error limit of 1 or more selects the integration of fixed order. Only the sign of the area is
/// necessary here, and the adaptive integration used 21% of a join of a face with 40 holes (#4430).
const FIXED_ORDER: f64 = 1.0;

pub(super) fn validate_result_faces(
    target: &Shape,
    result: &Shape,
    operation: &str,
) -> Result<(), String> {
    let faces = entities(result, ShapeEnum::Face)?;
    if faces.is_empty() {
        return Err(format!(
            "{operation} result faces []: expected nonempty solid boundaries"
        ));
    }
    let mut unchanged = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(target, ShapeEnum::Face, &mut unchanged)
        .map_err(|e| format!("map target faces: {e}"))?;
    for face in faces.into_iter().filter(|f| unchanged.find_index(f) == 0) {
        validate_single_result_face(&face, operation)?;
    }
    Ok(())
}

fn validate_single_result_face(face: &Shape, operation: &str) -> Result<(), String> {
    let mut properties = GProps::new();
    BRepGProp::surface_properties_eps(face, &mut properties, FIXED_ORDER, false)
        .map_err(|error| format!("{operation} result face: expected analytic area: {error}"))?;
    let area = properties.mass();
    let loops = entities(face, ShapeEnum::Wire)?.len();
    if !area.is_finite() || area <= 0. || loops == 0 {
        return Err(format!(
            "{operation} result face area {area}, loops {loops}: expected positive finite area and closed loops"
        ));
    }
    Ok(())
}

pub(super) fn extract_boolean_solid(
    target: &Shape,
    result: &Shape,
    allow_split: bool,
    operation: &str,
) -> Result<Shape, String> {
    let solids = entities(result, ShapeEnum::Solid)?;
    check_boolean_solid_count(target, solids.len(), allow_split, operation)?;
    verify_all_entities_in_solids(result, &solids, operation)?;
    if solids.len() > 1 {
        validate_split_lump_volumes(&solids, operation)?;
    }
    match <[Shape; 1]>::try_from(solids) {
        Ok([single]) => Ok(single),
        Err(_) => Ok(result.clone()),
    }
}

fn check_boolean_solid_count(
    target: &Shape,
    count: usize,
    allows_split: bool,
    operation: &str,
) -> Result<(), String> {
    if allows_split && count >= 1 {
        return Ok(());
    }
    let max_solids = entities(target, ShapeEnum::Solid)?.len().max(1);
    if !allows_split && count >= 1 && count <= max_solids {
        return Ok(());
    }
    let expected = expected_solid_count_msg(allows_split, max_solids);
    Err(format!("{operation} result has {count} solids: {expected}"))
}

fn expected_solid_count_msg(allows_split: bool, max_solids: usize) -> String {
    if allows_split {
        "expected at least one solid".to_owned()
    } else if max_solids == 1 {
        "expected exactly one".to_owned()
    } else {
        format!("expected 1..={max_solids}")
    }
}

fn validate_split_lump_volumes(solids: &[Shape], operation: &str) -> Result<(), String> {
    for (index, solid) in solids.iter().enumerate() {
        let label = format!("{operation} split solid {}", index + 1);
        let props = crate::kernel::checked_shape::analytic_properties(solid, &label)
            .map_err(|error| error.to_string())?;
        if !props.volume.is_finite() || props.volume <= 0.0 {
            return Err(format!(
                "{label} volume {}: expected positive finite volume",
                props.volume
            ));
        }
    }
    Ok(())
}

fn verify_all_entities_in_solids(
    result: &Shape,
    solids: &[Shape],
    operation: &str,
) -> Result<(), String> {
    for kind in [ShapeEnum::Face, ShapeEnum::Edge, ShapeEnum::Vertex] {
        verify_kind_in_solids(result, solids, kind, operation)?;
    }
    Ok(())
}

fn verify_kind_in_solids(
    result: &Shape,
    solids: &[Shape],
    kind: ShapeEnum,
    operation: &str,
) -> Result<(), String> {
    let mut all = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(result, kind, &mut all).map_err(|error| error.to_string())?;
    let mut retained = IndexedMapOfShape::default();
    for solid in solids {
        topexp::map_shapes_of_type(solid, kind, &mut retained).map_err(|e| e.to_string())?;
    }
    if !maps_match(&all, &retained) {
        return Err(format!(
            "{operation} result {kind:?}: expected all result entities in result solids"
        ));
    }
    Ok(())
}

fn maps_match(all: &IndexedMapOfShape, retained: &IndexedMapOfShape) -> bool {
    all.extent() == retained.extent()
        && (1..=all.extent()).all(|index| {
            all.find_key(index)
                .map(|item| retained.find_index(item) > 0)
                .unwrap_or(false)
        })
}
