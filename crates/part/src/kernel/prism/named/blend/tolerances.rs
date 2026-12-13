// SPDX-License-Identifier: GPL-2.0-only
//! Reject a Boolean or shell result whose entity tolerances exceed the source and configured cap.
use super::{
    PrismAchievedTolerance, PrismResolution, Shape, incremental_check::TargetTopologySnapshot,
    solid_boolean::entities,
};
use martensite_tkbrep::{brep::BRepTool, topods};
use martensite_tkg3d::top_abs::ShapeEnum;

pub(super) fn check(
    source: &Shape,
    result: &Shape,
    resolution: Option<PrismResolution>,
    operation: &str,
) -> Result<PrismAchievedTolerance, String> {
    let cap = certified_resolution_cap(resolution, operation)?;
    let before = measure(source, operation)?;
    let after = measure(result, operation)?;
    require_within_source_and_cap(before, after, cap, operation)?;
    Ok(after)
}

fn certified_resolution_cap(
    resolution: Option<PrismResolution>,
    operation: &str,
) -> Result<f64, String> {
    Ok(resolution
        .ok_or_else(|| format!("{operation} input: expected a certified source resolution"))?
        .validate()?
        .maximum_tolerance)
}

fn require_within_source_and_cap(
    before: PrismAchievedTolerance,
    after: PrismAchievedTolerance,
    cap: f64,
    operation: &str,
) -> Result<(), String> {
    for (kind, value, src) in [
        ("vertex", after.vertex, before.vertex),
        ("edge", after.edge, before.edge),
        ("face", after.face, before.face),
    ] {
        let limit = src.min(cap);
        if !value.is_finite() || value < 0. || value > limit {
            return Err(format!(
                "{operation} {kind} tolerance {value}: expected finite nonnegative tolerance at most {limit}"
            ));
        }
    }
    Ok(())
}

pub(super) fn check_budget(
    source: &Shape,
    result: &Shape,
    resolution: Option<PrismResolution>,
    operation: &str,
) -> Result<PrismAchievedTolerance, String> {
    let cap = certified_resolution_cap(resolution, operation)?;
    require_budget(measure(source, operation)?, cap, operation)?;
    let achieved = measure(result, operation)?;
    require_budget(achieved, cap, operation)?;
    Ok(achieved)
}
pub(super) fn check_boolean<'a>(
    target: &Shape,
    target_snapshot: &TargetTopologySnapshot,
    tools: impl Iterator<Item = (&'a Shape, PrismResolution)>,
    result: &Shape,
    target_resolution: Option<PrismResolution>,
    operation: &str,
) -> Result<PrismAchievedTolerance, String> {
    let caps = boolean_tolerance_caps(target, tools, target_resolution, operation)?;
    // Untouched target entities keep their certified target cap; newly created or widened
    // entities must satisfy the tighter modified cap derived from the participating tools (#4234).
    scoped_achieved_tolerance(result, target_snapshot, caps, operation)
}

fn boolean_tolerance_caps<'a>(
    target: &Shape,
    tools: impl Iterator<Item = (&'a Shape, PrismResolution)>,
    target_resolution: Option<PrismResolution>,
    operation: &str,
) -> Result<(f64, f64), String> {
    let target_cap = target_resolution
        .ok_or_else(|| format!("{operation}: expected a certified target resolution"))?
        .validate()?
        .maximum_tolerance;
    require_budget(measure(target, operation)?, target_cap, operation)?;
    let mut modified_cap = target_cap;
    for (tool, resolution) in tools {
        let maximum = resolution.validate()?.maximum_tolerance;
        require_budget(measure(tool, operation)?, maximum, operation)?;
        modified_cap = modified_cap.min(maximum);
    }
    Ok((target_cap, modified_cap))
}

fn scoped_achieved_tolerance(
    result: &Shape,
    target_snapshot: &TargetTopologySnapshot,
    caps: (f64, f64),
    operation: &str,
) -> Result<PrismAchievedTolerance, String> {
    Ok(PrismAchievedTolerance {
        vertex: check_scoped(result, target_snapshot, ShapeEnum::Vertex, caps, operation)?,
        edge: check_scoped(result, target_snapshot, ShapeEnum::Edge, caps, operation)?,
        face: check_scoped(result, target_snapshot, ShapeEnum::Face, caps, operation)?,
    })
}

fn check_scoped(
    result: &Shape,
    target_snapshot: &TargetTopologySnapshot,
    kind: ShapeEnum,
    caps: (f64, f64),
    operation: &str,
) -> Result<f64, String> {
    let mut max_tol: f64 = 0.;
    for entity in entities(result, kind)? {
        let tol = check_scoped_entity(&entity, target_snapshot, kind, caps, operation)?;
        max_tol = max_tol.max(tol);
    }
    Ok(max_tol)
}

fn check_scoped_entity(
    entity: &Shape,
    target_snapshot: &TargetTopologySnapshot,
    kind: ShapeEnum,
    (target_cap, modified_cap): (f64, f64),
    operation: &str,
) -> Result<f64, String> {
    let tol = entity_tolerance(entity, kind, operation)?;
    let unchanged = target_snapshot.is_unchanged_entity(kind, entity, tol);
    let cap = if unchanged { target_cap } else { modified_cap };
    if tol > cap {
        let label = kind_label(kind);
        return Err(format!(
            "{operation} {label} tolerance {tol}: expected at most {cap}"
        ));
    }
    Ok(tol)
}

fn kind_label(kind: ShapeEnum) -> &'static str {
    match kind {
        ShapeEnum::Vertex => "vertex",
        ShapeEnum::Edge => "edge",
        ShapeEnum::Face => "face",
        _ => "entity",
    }
}

fn entity_tolerance(entity: &Shape, kind: ShapeEnum, operation: &str) -> Result<f64, String> {
    let tolerance = read_raw_entity_tolerance(entity, kind, operation)?;
    if !tolerance.is_finite() || tolerance < 0. {
        return Err(format!(
            "{operation} {kind:?} tolerance {tolerance}: expected finite nonnegative value"
        ));
    }
    Ok(tolerance)
}

fn read_raw_entity_tolerance(
    entity: &Shape,
    kind: ShapeEnum,
    operation: &str,
) -> Result<f64, String> {
    let raw = match kind {
        ShapeEnum::Vertex => topods::vertex(entity).and_then(|v| BRepTool::vertex_tolerance(&v)),
        ShapeEnum::Edge => topods::edge(entity).and_then(|e| BRepTool::edge_tolerance(&e)),
        ShapeEnum::Face => topods::face(entity).and_then(|f| BRepTool::face_tolerance(&f)),
        _ => {
            return Err(format!(
                "{operation} tolerance kind {kind:?}: expected vertex, edge or face"
            ));
        }
    };
    raw.map_err(|error| error.to_string())
}

fn require_budget(
    measured: PrismAchievedTolerance,
    cap: f64,
    operation: &str,
) -> Result<(), String> {
    for (kind, value) in [
        ("vertex", measured.vertex),
        ("edge", measured.edge),
        ("face", measured.face),
    ] {
        if value > cap {
            return Err(format!(
                "{operation} {kind} tolerance {value}: expected at most {cap}"
            ));
        }
    }
    Ok(())
}
pub(super) fn measure(shape: &Shape, operation: &str) -> Result<PrismAchievedTolerance, String> {
    Ok(PrismAchievedTolerance {
        vertex: maximum(shape, ShapeEnum::Vertex, operation)?,
        edge: maximum(shape, ShapeEnum::Edge, operation)?,
        face: maximum(shape, ShapeEnum::Face, operation)?,
    })
}
fn maximum(shape: &Shape, kind: ShapeEnum, operation: &str) -> Result<f64, String> {
    let mut maximum: f64 = 0.;
    for entity in entities(shape, kind)? {
        let tolerance = entity_tolerance(&entity, kind, operation)?;
        maximum = maximum.max(tolerance);
    }
    Ok(maximum)
}

#[cfg(test)]
#[path = "tolerances_tests.rs"]
mod tests;
