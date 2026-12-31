// SPDX-License-Identifier: GPL-2.0-only
//! The rows of the browser that a 3D sketch panel takes.

use oblikovati_gui::Sketch3DPanelKind;

const fn takes_work_plane(kind: Sketch3DPanelKind) -> bool {
    use Sketch3DPanelKind as K;
    matches!(
        kind,
        K::IntersectionCurve
            | K::SilhouetteCurve
            | K::ProjectToSurface
            | K::ProjectTo3DSketch
            | K::IncludeGeometry
            | K::Transform
            | K::Mirror
    )
}

/// The start of the item text of a work feature row, or none when the panel does not take it.
pub(super) fn datum_prefix_for_panel(
    kind: Sketch3DPanelKind,
    row_kind: &str,
) -> Option<&'static str> {
    use Sketch3DPanelKind as K;
    match (kind, row_kind) {
        (_, "Work Plane") if takes_work_plane(kind) => Some("plane"),
        (
            K::SilhouetteCurve | K::ProjectToSurface | K::IncludeGeometry | K::Transform,
            "Work Axis",
        ) => Some("axis"),
        (K::IncludeGeometry, "Work Point") => Some("point"),
        _ => None,
    }
}

#[cfg(test)]
#[path = "tests/sketch3d_datum_rows_tests.rs"]
mod tests;
