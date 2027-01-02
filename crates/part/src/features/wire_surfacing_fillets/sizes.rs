// SPDX-License-Identifier: GPL-2.0-only
//! The size arguments of `surfaceFillet`: the construction type selects the argument that gives the
//! size, and radius stations replace the radius (#4405).

use crate::{
    document::PartDocument,
    features::{
        wire_helpers::wire_err,
        wire_surfacing_refs::{eval_length_expr, eval_scalar_expr_or},
    },
    surfacing::{
        fillets_blends::{
            FilletCurvatureSide, FilletRadiusLaw, FilletSize, SurfaceFilletMode, SurfaceFilletSpec,
        },
        primary_surfaces::NurbsSurfacePatch,
    },
};
use oblikovati_api::wire::featureargs::{FilletRadiusStation, SurfaceFillet};
use oblikovati_foundation::DomainError;

/// What the fillet keeps along its length, and its value in cm. A radius law has its own values.
#[derive(Debug, PartialEq)]
pub(super) struct FilletSizes {
    pub(super) size: FilletSize,
    pub(super) value: f64,
    pub(super) law: Option<FilletRadiusLaw>,
}

impl FilletSizes {
    /// A fillet with these sizes, and with the defaults of the other options.
    pub(super) fn fillet_between(self, surfaces: [NurbsSurfacePatch; 2]) -> SurfaceFilletSpec {
        SurfaceFilletSpec {
            radius_law: self.law,
            size: self.size,
            ..SurfaceFilletSpec::between(surfaces, self.value)
        }
    }
}

pub(super) fn parse_fillet_sizes(
    doc: &PartDocument,
    args: &SurfaceFillet,
    mode: SurfaceFilletMode,
) -> Result<FilletSizes, DomainError> {
    let size = parse_construction(args, mode)?;
    refuse_unused(args, size, mode)?;
    let stations = args.radius_stations.as_deref().unwrap_or_default();
    let law = match stations.is_empty() {
        true => None,
        false => Some(parse_stations(doc, stations)?),
    };
    let value = match &law {
        Some(law) => law.eval(0.0),
        None => given_size(doc, args, size, mode)?,
    };
    Ok(FilletSizes { size, value, law })
}

fn parse_construction(
    args: &SurfaceFillet,
    mode: SurfaceFilletMode,
) -> Result<FilletSize, DomainError> {
    let size = match args.construction_type.trim() {
        "" | "radius" => FilletSize::Radius,
        "theoretical" => FilletSize::ContactWidth,
        "chord" => parse_chord_mode(&args.chord_mode)?,
        other => {
            let expected = format!("radius|chord|theoretical, got {other:?}");
            return Err(wire_err("surfaceFillet.constructionType", expected));
        }
    };
    let is_chordal = matches!(size, FilletSize::Radius | FilletSize::ChordalDistance);
    if mode == SurfaceFilletMode::Chordal && !is_chordal {
        let expected = "chord with chordalDistance for the section mode chordal";
        return Err(wire_err("surfaceFillet.constructionType", expected));
    }
    Ok(size)
}

fn parse_chord_mode(raw: &str) -> Result<FilletSize, DomainError> {
    match raw.trim() {
        "" | "chordalDistance" => Ok(FilletSize::ChordalDistance),
        "tangentLength" => Ok(FilletSize::TangentLength),
        other => {
            let expected = format!("chordalDistance|tangentLength, got {other:?}");
            Err(wire_err("surfaceFillet.chordMode", expected))
        }
    }
}

/// A size that the construction type does not use would have no effect. The contract always has the
/// radius, thus the radius is not in this list.
fn refuse_unused(
    args: &SurfaceFillet,
    size: FilletSize,
    mode: SurfaceFilletMode,
) -> Result<(), DomainError> {
    let is_chord = [FilletSize::ChordalDistance, FilletSize::TangentLength].contains(&size);
    let has_chord = is_chord || mode == SurfaceFilletMode::Chordal;
    let is_wide = size == FilletSize::ContactWidth;
    let has_stations = !is_wide && !has_chord;
    let stations = args.radius_stations.as_deref().unwrap_or_default();
    if !has_stations && !stations.is_empty() {
        let expected = "no stations, because only the construction type radius has them";
        return Err(wire_err("surfaceFillet.radiusStations", expected));
    }
    refuse_text("chordalWidth", &args.chordal_width, has_chord, "chord")?;
    refuse_text("chordMode", &args.chord_mode, is_chord, "chord")?;
    refuse_text("contactWidth", &args.contact_width, is_wide, "theoretical")
}

fn refuse_text(name: &str, text: &str, is_used: bool, needed: &str) -> Result<(), DomainError> {
    if is_used || text.trim().is_empty() {
        return Ok(());
    }
    let expected = format!("the construction type {needed} for the value {text:?}");
    Err(wire_err(format!("surfaceFillet.{name}"), expected))
}

/// The value of the argument that the construction type selects.
fn given_size(
    doc: &PartDocument,
    args: &SurfaceFillet,
    size: FilletSize,
    mode: SurfaceFilletMode,
) -> Result<f64, DomainError> {
    let is_section_chord = mode == SurfaceFilletMode::Chordal && !args.chordal_width.is_empty();
    let (name, text) = match size {
        FilletSize::ContactWidth => ("contactWidth", &args.contact_width),
        FilletSize::ChordalDistance | FilletSize::TangentLength => {
            ("chordalWidth", &args.chordal_width)
        }
        FilletSize::Radius if is_section_chord => ("chordalWidth", &args.chordal_width),
        FilletSize::Radius => ("radius", &args.radius),
    };
    positive_length(doc, text, &format!("surfaceFillet.{name}"))
}

fn positive_length(doc: &PartDocument, text: &str, label: &str) -> Result<f64, DomainError> {
    let length = eval_length_expr(doc, text, label)?;
    if !length.is_finite() || length <= 0.0 {
        return Err(wire_err(
            label,
            format!("a length more than 0, got {length} cm"),
        ));
    }
    Ok(length)
}

fn parse_stations(
    doc: &PartDocument,
    stations: &[FilletRadiusStation],
) -> Result<FilletRadiusLaw, DomainError> {
    let station = |(index, station): (usize, &FilletRadiusStation)| {
        let label = format!("surfaceFillet.radiusStations[{index}].radius");
        Ok((
            station.position,
            positive_length(doc, &station.radius, &label)?,
        ))
    };
    let found: Result<Vec<_>, DomainError> = stations.iter().enumerate().map(station).collect();
    let law = FilletRadiusLaw::MultiStation(found?);
    law.validate()
        .map_err(|cause| wire_err("surfaceFillet.radiusStations", cause))?;
    Ok(law)
}

/// Only a section with curvature can have it on one side.
pub(in crate::features) fn parse_curvature_side(
    (kind, raw): (&str, &str),
    has_curvature: bool,
) -> Result<FilletCurvatureSide, DomainError> {
    let side = match raw.trim() {
        "" | "both" => return Ok(FilletCurvatureSide::Both),
        "side1" => FilletCurvatureSide::First,
        "side2" => FilletCurvatureSide::Second,
        other => {
            let expected = format!("both|side1|side2, got {other:?}");
            return Err(wire_err(format!("{kind}.curvatureSide"), expected));
        }
    };
    if !has_curvature {
        let expected = format!("the section mode g2Curvature or g3 for the value {raw:?}");
        return Err(wire_err(format!("{kind}.curvatureSide"), expected));
    }
    Ok(side)
}

/// The form factor, 1 when the request has none.
pub(super) fn parse_form_factor(
    doc: &PartDocument,
    args: &SurfaceFillet,
) -> Result<f64, DomainError> {
    eval_scalar_expr_or(doc, &args.form_factor, 1.0, "surfaceFillet.formFactor")
}
