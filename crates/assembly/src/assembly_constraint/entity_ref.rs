// SPDX-License-Identifier: GPL-2.0-only
//! Resolution of a picked wire entity name to a typed [`AssemblyConstraintRef`].

use super::AssemblyConstraintRef;

impl AssemblyConstraintRef {
    /// Resolve the `entity` picked on `occurrence`, or on the assembly itself when `None`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_assembly::legacy::assembly_constraint::AssemblyConstraintRef;
    /// let picked = AssemblyConstraintRef::from_entity(Some("Bolt:1"), "z axis");
    /// assert!(matches!(picked, AssemblyConstraintRef::OccurrenceOriginAxis { .. }));
    /// ```
    pub fn from_entity(occurrence: Option<&str>, entity: &str) -> Self {
        match occurrence {
            Some(name) => map_occurrence_entity(name.to_owned(), entity),
            None => map_assembly_entity(entity),
        }
    }
}

pub(crate) fn resolve_plane_label(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "xz" | "xz plane" => "XZ Plane".into(),
        "yz" | "yz plane" => "YZ Plane".into(),
        "xy" | "xy plane" | "" => "XY Plane".into(),
        _ => raw.trim().to_owned(),
    }
}

fn map_assembly_entity(raw: &str) -> AssemblyConstraintRef {
    let lower = raw.trim().to_ascii_lowercase();
    if let Some(axis) = origin_axis_label(&lower) {
        return AssemblyConstraintRef::AssemblyOriginAxis(axis);
    }
    match lower.as_str() {
        "center point" | "origin" => AssemblyConstraintRef::AssemblyOriginCenterPoint,
        _ => AssemblyConstraintRef::AssemblyOriginPlane(resolve_plane_label(raw)),
    }
}

fn map_occurrence_entity(occurrence: String, raw: &str) -> AssemblyConstraintRef {
    let trimmed = raw.trim();
    let lower = trimmed.to_ascii_lowercase();
    if let Some(axis) = origin_axis_label(&lower) {
        return AssemblyConstraintRef::OccurrenceOriginAxis { occurrence, axis };
    }
    if matches!(lower.as_str(), "center point" | "origin") {
        return AssemblyConstraintRef::OccurrenceOriginCenterPoint { occurrence };
    }
    if lower.starts_with("face") {
        return map_occurrence_face(occurrence, trimmed, &lower);
    }
    AssemblyConstraintRef::OccurrenceOriginPlane {
        occurrence,
        plane: resolve_plane_label(trimmed),
    }
}

/// Origin axis label (`"X Axis"`) for a lower-case axis entity name, if it is one.
fn origin_axis_label(lower: &str) -> Option<String> {
    match lower {
        "x" | "x axis" => Some("X Axis".into()),
        "y" | "y axis" => Some("Y Axis".into()),
        "z" | "z axis" => Some("Z Axis".into()),
        _ => None,
    }
}

fn map_occurrence_face(occurrence: String, face_id: &str, lower: &str) -> AssemblyConstraintRef {
    let normal = if lower.contains("-x") {
        [-1.0, 0.0, 0.0]
    } else if lower.contains("+x") {
        [1.0, 0.0, 0.0]
    } else if lower.contains("-y") {
        [0.0, -1.0, 0.0]
    } else if lower.contains("+y") {
        [0.0, 1.0, 0.0]
    } else if lower.contains("-z") {
        [0.0, 0.0, -1.0]
    } else {
        [0.0, 0.0, 1.0]
    };
    AssemblyConstraintRef::OccurrencePlanarFace {
        occurrence,
        face_id: face_id.to_owned(),
        normal,
        origin: [0.0, 0.0, 0.0],
    }
}

#[cfg(test)]
#[path = "entity_ref_tests.rs"]
mod tests;
