// SPDX-License-Identifier: GPL-2.0-only
//! Authored Part Modify Slot feature recipe, validation, and parameter resolution.
use super::{
    FeatureId, FeatureReadFootprint, FeatureReadKey,
    fillet::reference_identity,
    hole::{HoleExtent, HoleFastenerSpec, HoleKind, HolePosition, HoleTerminationSurface},
    work_geometry::DatumLength,
};
use crate::parameter::ParameterCollection;
use std::collections::BTreeSet;

/// End geometry of a machined slot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SlotShape {
    #[default]
    Rounded,
    Rectangular,
}

/// Optional recessed seat at the start of a slot.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum SlotSeat {
    #[default]
    None,
    Counterbore {
        width: DatumLength,
        depth: DatumLength,
    },
    Spotface {
        width: DatumLength,
        depth: DatumLength,
    },
    Countersink {
        width: DatumLength,
        angle_deg: f64,
    },
}

/// Resolved numeric slot seat geometry in working units (cm, degrees).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum ResolvedSlotSeat {
    #[default]
    None,
    Counterbore {
        width: f64,
        depth: f64,
    },
    Spotface {
        width: f64,
        depth: f64,
    },
    Countersink {
        width: f64,
        angle_deg: f64,
    },
}

/// Bottom end-mill tip geometry for blind slots.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum SlotEndMill {
    #[default]
    Flat,
    Point {
        angle_deg: f64,
    },
}

/// Center-mark display choice retained on a Slot feature.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SlotCenterMarks {
    #[default]
    None,
    Center,
    EndCenters,
    All,
}

/// Persisted Part Modify Slot recipe (Part program version 53).
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SlotRecipe {
    pub version: u32,
    pub body: Vec<u8>,
    pub face: Vec<u8>,
    pub position: HolePosition,
    pub shape: SlotShape,
    pub length: DatumLength,
    pub width: DatumLength,
    #[serde(default)]
    pub rotation_deg: f64,
    pub extent: HoleExtent,
    #[serde(default)]
    pub kind: HoleKind,
    #[serde(default)]
    pub seat: SlotSeat,
    #[serde(default)]
    pub end_mill: SlotEndMill,
    #[serde(default)]
    pub center_marks: SlotCenterMarks,
    #[serde(default)]
    pub direction_flipped: bool,
    #[serde(default)]
    pub extend_start: bool,
    #[serde(default)]
    pub imate: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fastener: Option<HoleFastenerSpec>,
}

/// Validated authored Slot definition.
#[derive(Clone, Debug, PartialEq)]
pub struct SlotDefinition {
    recipe: SlotRecipe,
    body_source: FeatureId,
    face_source: FeatureId,
}

/// Resolved numeric Slot inputs ready for Martensite evaluation.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedSlot {
    pub position: Option<[f64; 3]>,
    pub shape: SlotShape,
    pub length: f64,
    pub width: f64,
    pub rotation_deg: f64,
    pub depth: Option<f64>,
    pub termination_surface: Option<HoleTerminationSurface>,
    pub termination_work_plane: Option<([f64; 3], [f64; 3])>,
    pub seat: ResolvedSlotSeat,
    pub end_mill: SlotEndMill,
    pub direction_flipped: bool,
    pub extend_start: bool,
}

fn validate_slot_dimensions(recipe: &SlotRecipe) -> Result<(), String> {
    if !recipe.rotation_deg.is_finite() {
        return Err(format!(
            "slot rotation {}: expected finite degrees",
            recipe.rotation_deg
        ));
    }
    validate_length_source(recipe.length, "slot length")?;
    validate_length_source(recipe.width, "slot width")?;
    if let HoleExtent::Distance(depth) = recipe.extent {
        validate_length_source(depth, "slot depth")?;
    }
    if let HoleExtent::ToSurface(HoleTerminationSurface::WorkPlane(id)) = &recipe.extent
        && id.0 == 0
    {
        return Err("slot termination work plane: expected nonzero feature id".into());
    }
    Ok(())
}

fn validate_slot_seat_and_mill(seat: &SlotSeat, end_mill: SlotEndMill) -> Result<(), String> {
    match seat {
        SlotSeat::None => {}
        SlotSeat::Counterbore { width, depth } | SlotSeat::Spotface { width, depth } => {
            validate_length_source(*width, "slot seat width")?;
            validate_length_source(*depth, "slot seat depth")?;
        }
        SlotSeat::Countersink { width, angle_deg } => {
            validate_length_source(*width, "slot countersink width")?;
            validate_slot_angle(*angle_deg, "slot countersink angle")?;
        }
    }
    if let SlotEndMill::Point { angle_deg } = end_mill {
        validate_slot_angle(angle_deg, "slot end mill angle")?;
    }
    Ok(())
}

fn validate_slot_angle(angle_deg: f64, label: &str) -> Result<(), String> {
    if !angle_deg.is_finite() || angle_deg <= 0.0 || angle_deg >= 180.0 {
        return Err(format!("{label} {angle_deg}: expected angle in (0, 180)"));
    }
    Ok(())
}

fn validate_slot_refs(body: &[u8], face: &[u8]) -> Result<(FeatureId, FeatureId), String> {
    let (doc, body_source) = reference_identity(body, 4, "slot body")?;
    let (face_doc, face_source) = reference_identity(face, 1, "slot face")?;
    if doc != face_doc {
        return Err(format!(
            "slot face document {face_doc:?}: expected body document {doc:?}"
        ));
    }
    Ok((body_source, face_source))
}

impl SlotDefinition {
    /// Validate and construct a Slot definition from its serialized recipe.
    pub fn from_recipe(recipe: SlotRecipe) -> Result<Self, String> {
        if recipe.version != 1 {
            return Err(format!(
                "slot recipe version {}: expected 1",
                recipe.version
            ));
        }
        let (body_source, face_source) = validate_slot_refs(&recipe.body, &recipe.face)?;
        validate_slot_dimensions(&recipe)?;
        validate_slot_seat_and_mill(&recipe.seat, recipe.end_mill)?;
        Ok(Self {
            body_source,
            face_source,
            recipe,
        })
    }

    /// Return a clone of the underlying slot recipe.
    pub fn recipe(&self) -> SlotRecipe {
        self.recipe.clone()
    }

    /// Return the encoded target body reference.
    pub fn body(&self) -> &[u8] {
        &self.recipe.body
    }

    /// Return the encoded placement face reference.
    pub fn face(&self) -> &[u8] {
        &self.recipe.face
    }

    /// Return the producing feature identifier of the target body.
    pub fn body_source(&self) -> FeatureId {
        self.body_source
    }

    /// Return the feature and parameter read footprint for this slot definition.
    pub fn reads(&self) -> FeatureReadFootprint {
        let mut keys = BTreeSet::from([
            FeatureReadKey::Feature(self.body_source),
            FeatureReadKey::Feature(self.face_source),
        ]);
        push_length_param(&mut keys, self.recipe.length);
        push_length_param(&mut keys, self.recipe.width);
        collect_extent_reads(&mut keys, &self.recipe.extent);
        collect_position_reads(&mut keys, self.recipe.position);
        collect_seat_reads(&mut keys, &self.recipe.seat);
        FeatureReadFootprint::new(keys, false)
    }

    /// Resolve all slot dimensions, placement, extent, and seat options against `parameters`.
    pub fn resolve(&self, parameters: &ParameterCollection<u64>) -> Result<ResolvedSlot, String> {
        let (length, width) = resolve_slot_dimensions(&self.recipe, parameters)?;
        let position = resolve_slot_position(self.recipe.position, parameters)?;
        let (depth, termination_surface) = resolve_slot_extent(&self.recipe.extent, parameters)?;
        let seat = resolve_slot_seat(&self.recipe.seat, width, parameters)?;
        Ok(ResolvedSlot {
            position,
            shape: self.recipe.shape,
            length,
            width,
            rotation_deg: self.recipe.rotation_deg,
            depth,
            termination_surface,
            termination_work_plane: None,
            seat,
            end_mill: self.recipe.end_mill,
            direction_flipped: self.recipe.direction_flipped,
            extend_start: self.recipe.extend_start,
        })
    }
}

fn push_length_param(keys: &mut BTreeSet<FeatureReadKey>, len: DatumLength) {
    if let DatumLength::Parameter(id) = len {
        keys.insert(FeatureReadKey::Parameter(id));
    }
}

fn collect_extent_reads(keys: &mut BTreeSet<FeatureReadKey>, extent: &HoleExtent) {
    match extent {
        HoleExtent::Distance(len) => push_length_param(keys, *len),
        HoleExtent::ToSurface(HoleTerminationSurface::WorkPlane(id)) => {
            keys.insert(FeatureReadKey::Feature(*id));
        }
        _ => {}
    }
}

fn collect_position_reads(keys: &mut BTreeSet<FeatureReadKey>, position: HolePosition) {
    if let HolePosition::ModelPoint(coords) = position {
        coords.into_iter().for_each(|c| push_length_param(keys, c));
    }
}

fn collect_seat_reads(keys: &mut BTreeSet<FeatureReadKey>, seat: &SlotSeat) {
    match seat {
        SlotSeat::None => {}
        SlotSeat::Counterbore { width, depth } | SlotSeat::Spotface { width, depth } => {
            push_length_param(keys, *width);
            push_length_param(keys, *depth);
        }
        SlotSeat::Countersink { width, .. } => push_length_param(keys, *width),
    }
}

fn resolve_slot_dimensions(
    recipe: &SlotRecipe,
    parameters: &ParameterCollection<u64>,
) -> Result<(f64, f64), String> {
    let length = positive(recipe.length, parameters, "length")?;
    let width = positive(recipe.width, parameters, "width")?;
    if length + crate::tolerances::DIRECTION_TOL < width {
        return Err(format!(
            "slot length {length} must be greater than or equal to width {width}"
        ));
    }
    Ok((length, width))
}

fn resolve_slot_position(
    position: HolePosition,
    parameters: &ParameterCollection<u64>,
) -> Result<Option<[f64; 3]>, String> {
    match position {
        HolePosition::FaceCentroid => Ok(None),
        HolePosition::ModelPoint(coords) => Ok(Some([
            resolve_coord(coords[0], parameters)?,
            resolve_coord(coords[1], parameters)?,
            resolve_coord(coords[2], parameters)?,
        ])),
    }
}

fn resolve_slot_extent(
    extent: &HoleExtent,
    parameters: &ParameterCollection<u64>,
) -> Result<(Option<f64>, Option<HoleTerminationSurface>), String> {
    match extent {
        HoleExtent::ThroughAll => Ok((None, None)),
        HoleExtent::Distance(d) => Ok((Some(positive(*d, parameters, "depth")?), None)),
        HoleExtent::ToSurface(surface) => Ok((None, Some(surface.clone()))),
    }
}

fn resolve_wider_seat(
    sw: DatumLength,
    slot_width: f64,
    parameters: &ParameterCollection<u64>,
    label: &str,
) -> Result<f64, String> {
    let resolved = positive(sw, parameters, &format!("{label} width"))?;
    if resolved <= slot_width {
        return Err(format!(
            "slot {label} width {resolved} must exceed slot width {slot_width}"
        ));
    }
    Ok(resolved)
}

fn resolve_cylindrical_seat(
    sw: DatumLength,
    sd: DatumLength,
    width: f64,
    params: &ParameterCollection<u64>,
    label: &str,
) -> Result<(f64, f64), String> {
    let w = resolve_wider_seat(sw, width, params, label)?;
    let d = positive(sd, params, &format!("{label} depth"))?;
    Ok((w, d))
}

fn resolve_slot_seat(
    seat: &SlotSeat,
    width: f64,
    params: &ParameterCollection<u64>,
) -> Result<ResolvedSlotSeat, String> {
    match *seat {
        SlotSeat::None => Ok(ResolvedSlotSeat::None),
        SlotSeat::Counterbore { width: w, depth: d } => {
            resolve_slot_recess(w, d, width, params, false)
        }
        SlotSeat::Spotface { width: w, depth: d } => resolve_slot_recess(w, d, width, params, true),
        SlotSeat::Countersink {
            width: w,
            angle_deg,
        } => {
            let width = resolve_wider_seat(w, width, params, "countersink")?;
            Ok(ResolvedSlotSeat::Countersink { width, angle_deg })
        }
    }
}

fn resolve_slot_recess(
    sw: DatumLength,
    sd: DatumLength,
    width: f64,
    params: &ParameterCollection<u64>,
    spotface: bool,
) -> Result<ResolvedSlotSeat, String> {
    let label = if spotface { "spotface" } else { "counterbore" };
    let (width, depth) = resolve_cylindrical_seat(sw, sd, width, params, label)?;
    Ok(if spotface {
        ResolvedSlotSeat::Spotface { width, depth }
    } else {
        ResolvedSlotSeat::Counterbore { width, depth }
    })
}

pub(crate) fn validate_length_source_with_zero(
    length: DatumLength,
    label: &str,
    allow_zero: bool,
) -> Result<(), String> {
    length
        .validate_source()
        .map_err(|c| format!("{label} {length:?}: expected finite length source: {c}"))?;
    if length.parameter() == Some(0) {
        return Err(format!("{label}: expected nonzero parameter id"));
    }
    validate_constant_length(length, label, allow_zero)
}

fn validate_constant_length(
    length: DatumLength,
    label: &str,
    allow_zero: bool,
) -> Result<(), String> {
    let DatumLength::Constant(v) = length else {
        return Ok(());
    };
    let invalid = !v.is_finite() || if allow_zero { v < 0.0 } else { v <= 0.0 };
    if invalid {
        let kind = if allow_zero {
            "nonnegative"
        } else {
            "positive"
        };
        return Err(format!("{label} {v}: expected finite {kind} length"));
    }
    Ok(())
}

fn validate_length_source(length: DatumLength, label: &str) -> Result<(), String> {
    validate_length_source_with_zero(length, label, false)
}

fn positive(
    length: DatumLength,
    parameters: &ParameterCollection<u64>,
    label: &str,
) -> Result<f64, String> {
    let value = length
        .resolve(parameters)
        .map_err(|cause| format!("slot {label} {length:?}: {cause}"))?;
    if !value.is_finite() || value <= 0.0 {
        return Err(format!(
            "slot {label} {value}: expected finite positive length"
        ));
    }
    Ok(value)
}

fn resolve_coord(
    length: DatumLength,
    parameters: &ParameterCollection<u64>,
) -> Result<f64, String> {
    length
        .resolve(parameters)
        .map_err(|cause| format!("slot coordinate {length:?}: {cause}"))
}
