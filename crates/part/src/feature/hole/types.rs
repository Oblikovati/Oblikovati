// SPDX-License-Identifier: GPL-2.0-only
//! Extended authored options for Hole v2 recipes (types, seats, drill points, termination surfaces).
use super::{DatumLength, FeatureId};
use crate::parameter::ParameterCollection;

/// Hole feature classification matching the four Hole Properties type icons.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum HoleKind {
    #[default]
    Simple,
    Clearance,
    Tapped,
    TaperTapped,
}

/// Canonical Part origin plane selectable as a Hole `To Surface` terminator.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum HoleOriginPlane {
    Xy,
    Xz,
    Yz,
}

impl HoleOriginPlane {
    /// Return the origin point and unit normal for this canonical plane.
    /// Example: `let (origin, normal) = HoleOriginPlane::Xy.frame();`.
    pub fn frame(self) -> ([f64; 3], [f64; 3]) {
        match self {
            Self::Xy => ([0., 0., 0.], [0., 0., 1.]),
            Self::Xz => ([0., 0., 0.], [0., 1., 0.]),
            Self::Yz => ([0., 0., 0.], [1., 0., 0.]),
        }
    }

    /// Return the browser display name for this origin plane.
    /// Example: `assert_eq!(HoleOriginPlane::Xy.label(), "XY Plane");`.
    pub fn label(self) -> &'static str {
        match self {
            Self::Xy => "XY Plane",
            Self::Xz => "XZ Plane",
            Self::Yz => "YZ Plane",
        }
    }

    /// Parse a canonical browser plane label into an origin plane.
    /// Example: `HoleOriginPlane::from_label("XY Plane")`.
    pub fn from_label(label: &str) -> Option<Self> {
        let normalized = label.trim().to_ascii_lowercase();
        if normalized.starts_with("xy") {
            Some(Self::Xy)
        } else if normalized.starts_with("xz") {
            Some(Self::Xz)
        } else if normalized.starts_with("yz") {
            Some(Self::Yz)
        } else {
            None
        }
    }
}

/// Named surface, origin plane, or custom work plane terminating a `To Surface` Hole or Slot.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "kind", content = "value", deny_unknown_fields)]
pub enum HoleTerminationSurface {
    OriginPlane(HoleOriginPlane),
    WorkPlane(FeatureId),
    Face(Vec<u8>),
}

/// Authored seat profile at the entry side of a Hole.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "kind", content = "value", deny_unknown_fields)]
pub enum HoleSeat {
    #[default]
    None,
    Counterbore {
        #[serde(with = "super::serde_inputs::length")]
        diameter: DatumLength,
        #[serde(with = "super::serde_inputs::length")]
        depth: DatumLength,
    },
    Spotface {
        #[serde(with = "super::serde_inputs::length")]
        diameter: DatumLength,
        #[serde(with = "super::serde_inputs::length")]
        depth: DatumLength,
    },
    Countersink {
        #[serde(with = "super::serde_inputs::length")]
        diameter: DatumLength,
        angle_deg: f64,
    },
}

/// Resolved numeric seat dimensions ready for kernel construction.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum ResolvedHoleSeat {
    #[default]
    None,
    Counterbore {
        diameter: f64,
        depth: f64,
    },
    Spotface {
        diameter: f64,
        depth: f64,
    },
    Countersink {
        diameter: f64,
        angle_deg: f64,
    },
}

/// Bottom termination tip profile for finite-depth Holes.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "kind", content = "value", deny_unknown_fields)]
pub enum HoleDrillPoint {
    #[default]
    Flat,
    Angle(f64),
}

/// Clearance fit selection for fastener-based clearance holes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum HoleFastenerFit {
    Close,
    #[default]
    Normal,
    Loose,
}

impl HoleFastenerFit {
    /// Human-readable fit name for the Clearance Hole UI.
    pub fn label(self) -> &'static str {
        match self {
            Self::Close => "Close",
            Self::Normal => "Normal",
            Self::Loose => "Loose",
        }
    }
}

/// Authored fastener clearance selection stored on Clearance holes.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HoleFastenerSpec {
    pub standard: String,
    pub fastener_type: String,
    pub size: String,
    pub fit: HoleFastenerFit,
}

/// Authored thread metadata stored on Tapped and Taper Tapped holes.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HoleThreadSpec {
    pub profile: String,
    pub designation: String,
    pub full_depth: bool,
    pub left_hand: bool,
}

/// Optional v2 Hole settings; omitted from serialized v1 recipes when default.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HoleOptions {
    #[serde(default)]
    pub kind: HoleKind,
    #[serde(default)]
    pub seat: HoleSeat,
    #[serde(default)]
    pub drill_point: HoleDrillPoint,
    #[serde(default)]
    pub direction_flipped: bool,
    #[serde(default)]
    pub extend_start: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fastener: Option<HoleFastenerSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thread: Option<HoleThreadSpec>,
}

impl HoleOptions {
    /// Report whether every option equals the v1 straight-bore default.
    /// Example: `assert!(HoleOptions::default().is_default());`.
    pub fn is_default(&self) -> bool {
        self.kind == HoleKind::Simple
            && self.seat == HoleSeat::None
            && self.drill_point == HoleDrillPoint::Flat
            && !self.direction_flipped
            && !self.extend_start
            && self.fastener.is_none()
            && self.thread.is_none()
    }

    pub(super) fn same_recipe(&self, other: &Self) -> bool {
        self.kind == other.kind
            && same_seat(self.seat, other.seat)
            && same_drill_point(self.drill_point, other.drill_point)
            && self.direction_flipped == other.direction_flipped
            && self.extend_start == other.extend_start
            && self.fastener == other.fastener
            && self.thread == other.thread
    }

    pub(super) fn seat_lengths(&self) -> Vec<DatumLength> {
        match self.seat {
            HoleSeat::None => Vec::new(),
            HoleSeat::Counterbore { diameter, depth } | HoleSeat::Spotface { diameter, depth } => {
                vec![diameter, depth]
            }
            HoleSeat::Countersink { diameter, .. } => vec![diameter],
        }
    }

    pub(super) fn validate(&self, bore_diameter: DatumLength) -> Result<(), String> {
        if self.kind == HoleKind::TaperTapped && self.seat != HoleSeat::None {
            return Err(
                "taper-tapped hole seat: expected no seat on a taper pipe-thread hole".into(),
            );
        }
        validate_seat(self.seat, bore_diameter)?;
        validate_drill_point(self.drill_point)?;
        Ok(())
    }

    pub(super) fn resolve_seat(
        &self,
        parameters: &ParameterCollection<u64>,
        bore_diameter: f64,
    ) -> Result<ResolvedHoleSeat, String> {
        match self.seat {
            HoleSeat::None => Ok(ResolvedHoleSeat::None),
            HoleSeat::Counterbore { diameter, depth } => {
                resolve_recess_seat(diameter, depth, parameters, bore_diameter, false)
            }
            HoleSeat::Spotface { diameter, depth } => {
                resolve_recess_seat(diameter, depth, parameters, bore_diameter, true)
            }
            HoleSeat::Countersink {
                diameter,
                angle_deg,
            } => resolve_countersink(diameter, angle_deg, parameters, bore_diameter),
        }
    }
}

fn resolve_recess_seat(
    diameter: DatumLength,
    depth: DatumLength,
    parameters: &ParameterCollection<u64>,
    bore_diameter: f64,
    spotface: bool,
) -> Result<ResolvedHoleSeat, String> {
    let label = if spotface { "spotface" } else { "seat" };
    let (diameter, depth) = resolve_recess(diameter, depth, parameters, bore_diameter, label)?;
    Ok(if spotface {
        ResolvedHoleSeat::Spotface { diameter, depth }
    } else {
        ResolvedHoleSeat::Counterbore { diameter, depth }
    })
}

fn resolve_recess(
    diameter: DatumLength,
    depth: DatumLength,
    parameters: &ParameterCollection<u64>,
    bore_diameter: f64,
    label: &str,
) -> Result<(f64, f64), String> {
    let d = super::positive_length(diameter, parameters, &format!("{label} diameter"))?;
    let h = super::positive_length(depth, parameters, &format!("{label} depth"))?;
    require_seat_wider(d, bore_diameter)?;
    Ok((d, h))
}

fn resolve_countersink(
    diameter: DatumLength,
    angle_deg: f64,
    parameters: &ParameterCollection<u64>,
    bore_diameter: f64,
) -> Result<ResolvedHoleSeat, String> {
    let diameter = super::positive_length(diameter, parameters, "countersink diameter")?;
    require_seat_wider(diameter, bore_diameter)?;
    validate_angle(angle_deg, "countersink angle")?;
    Ok(ResolvedHoleSeat::Countersink {
        diameter,
        angle_deg,
    })
}

fn validate_seat(seat: HoleSeat, bore: DatumLength) -> Result<(), String> {
    let Some(seat_diameter) = validate_seat_fields(seat)? else {
        return Ok(());
    };
    if let (DatumLength::Constant(sd), DatumLength::Constant(bd)) = (seat_diameter, bore) {
        require_seat_wider(sd, bd)?;
    }
    Ok(())
}

fn validate_seat_fields(seat: HoleSeat) -> Result<Option<DatumLength>, String> {
    match seat {
        HoleSeat::None => Ok(None),
        HoleSeat::Counterbore { diameter, depth } | HoleSeat::Spotface { diameter, depth } => {
            super::validate_positive_source(diameter, "seat diameter")?;
            super::validate_positive_source(depth, "seat depth")?;
            Ok(Some(diameter))
        }
        HoleSeat::Countersink {
            diameter,
            angle_deg,
        } => {
            super::validate_positive_source(diameter, "countersink diameter")?;
            validate_angle(angle_deg, "countersink angle")?;
            Ok(Some(diameter))
        }
    }
}

fn require_seat_wider(seat_diameter: f64, bore_diameter: f64) -> Result<(), String> {
    if seat_diameter <= bore_diameter {
        return Err(format!(
            "hole seat diameter {seat_diameter}: expected strictly greater than hole diameter {bore_diameter}"
        ));
    }
    Ok(())
}

fn validate_drill_point(point: HoleDrillPoint) -> Result<(), String> {
    if let HoleDrillPoint::Angle(deg) = point {
        validate_angle(deg, "drill point angle")?;
    }
    Ok(())
}

fn validate_angle(angle_deg: f64, label: &str) -> Result<(), String> {
    if !angle_deg.is_finite() || angle_deg <= 0. || angle_deg >= 180. {
        return Err(format!(
            "hole {label} {angle_deg}: expected finite angle in (0, 180) degrees"
        ));
    }
    Ok(())
}

fn seat_recess(seat: HoleSeat) -> Option<(bool, DatumLength, DatumLength)> {
    match seat {
        HoleSeat::Counterbore { diameter, depth } => Some((false, diameter, depth)),
        HoleSeat::Spotface { diameter, depth } => Some((true, diameter, depth)),
        _ => None,
    }
}

fn seat_countersink(seat: HoleSeat) -> Option<(DatumLength, f64)> {
    match seat {
        HoleSeat::Countersink {
            diameter,
            angle_deg,
        } => Some((diameter, angle_deg)),
        _ => None,
    }
}

fn same_seat(first: HoleSeat, second: HoleSeat) -> bool {
    if matches!((first, second), (HoleSeat::None, HoleSeat::None)) {
        return true;
    }
    if let (Some((s1, d1, h1)), Some((s2, d2, h2))) = (seat_recess(first), seat_recess(second)) {
        return s1 == s2 && d1.same_recipe(d2) && h1.same_recipe(h2);
    }
    if let (Some((d1, a1)), Some((d2, a2))) = (seat_countersink(first), seat_countersink(second)) {
        return d1.same_recipe(d2) && a1.to_bits() == a2.to_bits();
    }
    false
}

fn same_drill_point(first: HoleDrillPoint, second: HoleDrillPoint) -> bool {
    match (first, second) {
        (HoleDrillPoint::Flat, HoleDrillPoint::Flat) => true,
        (HoleDrillPoint::Angle(a1), HoleDrillPoint::Angle(a2)) => a1.to_bits() == a2.to_bits(),
        _ => false,
    }
}
