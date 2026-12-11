// SPDX-License-Identifier: GPL-2.0-only
//! Fastener clearance and thread lookup tables plus client-side Hole validation.
use super::types::{GuiHoleSeatKind, GuiHoleTermination};
use crate::declarative::view_models::feature::{
    HoleFastenerFit, HoleFastenerSpec, HoleKind, HoleThreadSpec,
};
pub(super) use crate::feature_properties::fastener_common::{
    CLEARANCE_FASTENER_TYPES, CLEARANCE_STANDARDS, parse_angle_deg, parse_length_mm,
};
use crate::feature_properties::fastener_common::{
    common_clearance_dimensions, default_clearance_fallback,
};

pub(super) const TAPPED_THREAD_TYPES: &[&str] = &[
    "ISO Metric profile",
    "ANSI Unified Screw Threads",
    "ANSI Metric M Profile",
];

pub(super) const TAPPED_SIZES: &[(&str, &str, &str)] = &[
    ("M3", "M3x0.5", "2.5 mm"),
    ("M4", "M4x0.7", "3.3 mm"),
    ("M5", "M5x0.8", "4.2 mm"),
    ("M6", "M6x1", "5 mm"),
    ("M8", "M8x1.25", "6.8 mm"),
    ("M10", "M10x1.5", "8.5 mm"),
];

pub(super) const TAPER_THREAD_TYPES: &[&str] = &["NPT", "ANSI Metric Pipe Thread"];

pub(super) const TAPER_SIZES: &[(&str, &str, &str)] = &[
    ("1/16", "1/16\u{2013}27 NPT", "6.2 mm"),
    ("1/8", "1/8\u{2013}27 NPT", "8.5 mm"),
    ("1/4", "1/4\u{2013}18 NPT", "11.1 mm"),
    ("3/8", "3/8\u{2013}18 NPT", "14.5 mm"),
    ("1/2", "1/2\u{2013}14 NPT", "18 mm"),
];

pub(super) fn default_fastener() -> HoleFastenerSpec {
    HoleFastenerSpec {
        standard: CLEARANCE_STANDARDS[0].into(),
        fastener_type: CLEARANCE_FASTENER_TYPES[0].into(),
        size: "#6".into(),
        fit: HoleFastenerFit::Normal,
    }
}

pub(super) fn default_tapped_thread() -> HoleThreadSpec {
    HoleThreadSpec {
        profile: TAPPED_THREAD_TYPES[0].into(),
        designation: "M4x0.7".into(),
        full_depth: false,
        left_hand: false,
    }
}

pub(super) fn default_taper_thread() -> HoleThreadSpec {
    HoleThreadSpec {
        profile: TAPER_THREAD_TYPES[0].into(),
        designation: "1/16\u{2013}27 NPT".into(),
        full_depth: false,
        left_hand: false,
    }
}

/// Deterministic clearance bore and seat dimensions (mm strings) for fastener size + fit.
pub(super) fn clearance_dimensions(
    size: &str,
    fit: HoleFastenerFit,
) -> (&'static str, &'static str, &'static str) {
    let base = match size {
        "#0" => (1.70, 3.00, 1.60),
        "#2" => (2.40, 4.40, 2.20),
        "#4" => (3.26, 5.84, 2.85),
        "#6" => (3.80, 6.80, 3.50),
        "#8" => (4.50, 7.90, 4.20),
        "#10" => (5.10, 9.00, 4.80),
        "1/4" => (6.76, 11.10, 6.40),
        "5/16" => (8.33, 13.50, 7.90),
        "3/8" => (10.00, 15.90, 9.50),
        "1/2" => (13.50, 20.60, 12.70),
        _ => (4.00, 7.00, 3.50),
    };
    if let Some(dims) = common_clearance_dimensions(size, fit) {
        return dims;
    }
    match fit {
        HoleFastenerFit::Close if base.0 < 3.0 => ("2.20 mm", "4.40 mm", "2.20 mm"),
        HoleFastenerFit::Loose if base.0 < 3.0 => ("2.60 mm", "4.80 mm", "2.40 mm"),
        other => default_clearance_fallback(other),
    }
}

/// Return a validation message when current Hole dialog values violate CAD constraints.
pub(super) fn validate_fields(dialog: &super::HoleDialog) -> Option<&'static str> {
    let Some(bore_mm) = parse_length_mm(&dialog.diameter) else {
        return Some("Hole diameter must be a positive length");
    };
    if dialog.termination == GuiHoleTermination::Distance
        && parse_length_mm(&dialog.depth).is_none()
    {
        return Some("Hole depth must be a positive length");
    }
    if dialog.kind == HoleKind::TaperTapped && dialog.seat != GuiHoleSeatKind::None {
        return Some("Taper tapped holes do not support a seat");
    }
    match dialog.seat {
        GuiHoleSeatKind::None => {}
        GuiHoleSeatKind::Counterbore | GuiHoleSeatKind::Spotface => {
            let Some(sd) = parse_length_mm(&dialog.seat_diameter) else {
                return Some("Seat diameter must be a positive length");
            };
            if sd <= bore_mm {
                return Some("Seat diameter must be greater than hole diameter");
            }
            if parse_length_mm(&dialog.seat_depth).is_none() {
                return Some("Seat depth must be a positive length");
            }
        }
        GuiHoleSeatKind::Countersink => {
            let Some(sd) = parse_length_mm(&dialog.seat_diameter) else {
                return Some("Countersink diameter must be a positive length");
            };
            if sd <= bore_mm {
                return Some("Countersink diameter must be greater than hole diameter");
            }
            if parse_angle_deg(&dialog.seat_angle).is_none() {
                return Some("Countersink angle must be between 0° and 180°");
            }
        }
    }
    if dialog.termination == GuiHoleTermination::Distance
        && dialog.drill_point_angled
        && parse_angle_deg(&dialog.drill_point_angle).is_none()
    {
        return Some("Drill point angle must be between 0° and 180°");
    }
    None
}

#[cfg(test)]
mod tests {
    use crate::declarative::view_models::feature::{HoleOriginPlane, HoleTerminationSurface};
    use crate::feature_properties::fastener_common::{parse_browser_plane, surface_label};
    use oblikovati_foundation::DatumFeatureId as FeatureId;

    #[test]
    fn parse_browser_plane_accepts_origin_and_custom_work_planes() {
        assert_eq!(
            parse_browser_plane("origin/v1/xy"),
            Some(HoleTerminationSurface::OriginPlane(HoleOriginPlane::Xy))
        );
        assert_eq!(
            parse_browser_plane("datum/v1/7"),
            Some(HoleTerminationSurface::WorkPlane(FeatureId(7)))
        );
        assert_eq!(parse_browser_plane("datum/v1/0"), None);
        assert_eq!(
            surface_label(&HoleTerminationSurface::WorkPlane(FeatureId(7))),
            "1 Surface (Work Plane)"
        );
    }
}
