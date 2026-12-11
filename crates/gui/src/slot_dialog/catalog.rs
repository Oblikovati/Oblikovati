// SPDX-License-Identifier: GPL-2.0-only
//! Fastener clearance lookup and live validation for the Part Modify Slot Properties panel.
use crate::declarative::view_models::feature::{HoleFastenerFit, HoleFastenerSpec};
pub(super) use crate::feature_properties::fastener_common::{
    CLEARANCE_FASTENER_TYPES, CLEARANCE_STANDARDS, parse_angle_deg, parse_length_mm,
    parse_rotation_deg,
};
use crate::feature_properties::fastener_common::{
    common_clearance_dimensions, default_clearance_fallback,
};
use crate::{GuiHoleSeatKind, GuiHoleTermination};

pub(super) fn default_fastener() -> HoleFastenerSpec {
    HoleFastenerSpec {
        standard: CLEARANCE_STANDARDS[0].into(),
        fastener_type: CLEARANCE_FASTENER_TYPES[0].into(),
        size: "#4".into(),
        fit: HoleFastenerFit::Normal,
    }
}

/// Deterministic clearance slot width and seat dimensions (mm strings) for fastener size + fit.
pub(super) fn clearance_dimensions(
    size: &str,
    fit: HoleFastenerFit,
) -> (&'static str, &'static str, &'static str) {
    if let Some(dims) = common_clearance_dimensions(size, fit) {
        return dims;
    }
    match (size, fit) {
        ("#0", HoleFastenerFit::Close) => ("1.60 mm", "3.00 mm", "1.60 mm"),
        ("#0", HoleFastenerFit::Normal) => ("1.70 mm", "3.00 mm", "1.60 mm"),
        ("#0", HoleFastenerFit::Loose) => ("1.85 mm", "3.20 mm", "1.75 mm"),
        ("#2", HoleFastenerFit::Close) => ("2.26 mm", "4.40 mm", "2.20 mm"),
        ("#2", HoleFastenerFit::Normal) => ("2.40 mm", "4.40 mm", "2.20 mm"),
        ("#2", HoleFastenerFit::Loose) => ("2.56 mm", "4.60 mm", "2.35 mm"),
        _ => default_clearance_fallback(fit),
    }
}

/// Return a validation message when current Slot dialog values violate CAD constraints.
pub(super) fn validate_fields(dialog: &super::SlotDialog) -> Option<&'static str> {
    let Some(length_mm) = parse_length_mm(&dialog.length) else {
        return Some("Slot length must be a positive length");
    };
    let Some(width_mm) = parse_length_mm(&dialog.width) else {
        return Some("Slot width must be a positive length");
    };
    if length_mm + 1e-6 < width_mm {
        return Some("Slot length must be greater than or equal to width");
    }
    if parse_rotation_deg(&dialog.rotation).is_none() {
        return Some("Slot rotation must be a finite angle");
    }
    if dialog.termination == GuiHoleTermination::Distance
        && parse_length_mm(&dialog.depth).is_none()
    {
        return Some("Slot depth must be a positive length");
    }
    match dialog.seat {
        GuiHoleSeatKind::None => {}
        GuiHoleSeatKind::Counterbore | GuiHoleSeatKind::Spotface => {
            let Some(sw) = parse_length_mm(&dialog.seat_width) else {
                return Some("Seat width must be a positive length");
            };
            if sw <= width_mm {
                return Some("Seat width must be greater than slot width");
            }
            if parse_length_mm(&dialog.seat_depth).is_none() {
                return Some("Seat depth must be a positive length");
            }
        }
        GuiHoleSeatKind::Countersink => {
            let Some(sw) = parse_length_mm(&dialog.seat_width) else {
                return Some("Countersink width must be a positive length");
            };
            if sw <= width_mm {
                return Some("Countersink width must be greater than slot width");
            }
            if parse_angle_deg(&dialog.seat_angle).is_none() {
                return Some("Countersink angle must be between 0° and 180°");
            }
        }
    }
    if dialog.end_mill_pointed && parse_angle_deg(&dialog.end_mill_angle).is_none() {
        return Some("Point angle must be between 0° and 180°");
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
            parse_browser_plane("origin/v1/xz"),
            Some(HoleTerminationSurface::OriginPlane(HoleOriginPlane::Xz))
        );
        assert_eq!(
            parse_browser_plane("datum/v1/12"),
            Some(HoleTerminationSurface::WorkPlane(FeatureId(12)))
        );
        assert_eq!(parse_browser_plane("datum/v1/0"), None);
        assert_eq!(
            surface_label(&HoleTerminationSurface::WorkPlane(FeatureId(12))),
            "1 Surface (Work Plane)"
        );
    }
}
