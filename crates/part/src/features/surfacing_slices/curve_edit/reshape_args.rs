// SPDX-License-Identifier: GPL-2.0-only
//! Read and show the operations of Edit Curve that change or copy one curve (#4405).
use super::{
    super::{
        panel_parts::number,
        source_args::{SourceArgs, selected_body},
    },
    ENDS,
    tangent_args::{shown_tangent, tangent_projection},
};
use crate::{
    feature::surfacing_feature::{CurveReshape, IsoLine, SurfacingCurveKind, SurfacingInputRefs},
    features::{
        panel_input::point_text, spec::prelude::*, wire_surfacing_refs::resolve_canonical_surface,
    },
    surfacing::{
        NurbsCurve3D,
        curve_tools::reshape::{ChainFit, RailTransform},
        iso_curve::IsoCurve,
    },
};
use serde::de::DeserializeOwned;
use serde_json::Value;

/// Panel text and API name of what the far end of a stretched curve does.
pub(super) const FIXED_ENDS: [(&str, &str); 2] = [("Locked", "locked"), ("Floating", "floating")];
/// Panel text and API name of a transform.
pub(super) const TRANSFORMS: [(&str, &str); 3] = [
    ("Translate", "translate"),
    ("Rotate", "rotate"),
    ("Rotate_Scale", "rotateScale"),
];
const RAIL_TRANSFORMS: [RailTransform; 3] = [
    RailTransform::Translate,
    RailTransform::Rotate,
    RailTransform::RotateScale,
];
const DEGREES: [usize; 2] = [1, 9];
const SPANS: [usize; 2] = [1, 64];

impl SourceArgs<'_> {
    /// True when `key` names the start of the curve. The usual end is the last one.
    pub(super) fn is_start(self, key: &str) -> Result<bool, DomainError> {
        Ok(self.choice_or_first(key, &ENDS)? == ENDS[1].1)
    }

    /// The value of a list or a position, which the request must have.
    pub(super) fn typed<T: DeserializeOwned>(
        self,
        key: &str,
        expected: &str,
    ) -> Result<T, DomainError> {
        let given = self.args.get(key).cloned().unwrap_or_default();
        let label = format!("{} {given}", self.label(key));
        serde_json::from_value(given)
            .map_err(|cause| wire_err(label, format!("{expected}: {cause}")))
    }

    /// A part of a range, from 0 to 1.
    pub(super) fn share_of_range(self, key: &str) -> Result<Option<f64>, DomainError> {
        if self.args.get(key).is_none_or(Value::is_null) {
            return Ok(None);
        }
        let share = self.number(key, 0.0)?;
        match (0.0..=1.0).contains(&share) {
            true => Ok(Some(share)),
            false => Err(wire_err(
                format!("{} {share}", self.label(key)),
                "a number from 0 to 1",
            )),
        }
    }

    fn size_in(self, key: &str, default: usize, limits: [usize; 2]) -> Result<usize, DomainError> {
        let size = self.count(key, default)?;
        let [least, most] = limits;
        match (least..=most).contains(&size) {
            true => Ok(size),
            false => Err(wire_err(
                format!("{} {size}", self.label(key)),
                format!("{least} to {most}"),
            )),
        }
    }
}

/// The kind and the edit of the operation `name`.
pub(super) fn reshape(
    doc: &PartDocument,
    source: SourceArgs<'_>,
    name: &str,
) -> Result<(SurfacingCurveKind, CurveReshape), DomainError> {
    use SurfacingCurveKind as Kind;
    Ok(match name {
        "addPoints" => (Kind::ExtendedCurve, added_points(source)?),
        "stretch" => (Kind::StretchedCurve, stretch(source)?),
        "duplicate" => (Kind::DuplicateCurve, duplicate(source)?),
        "fit" => (Kind::FittedCurve, fit(doc, source)?),
        "transformToRails" => (Kind::RailedCurve, to_rails(source)?),
        _ => (Kind::ProjectedTangent, tangent(doc, source)?),
    })
}

fn duplicate(source: SourceArgs<'_>) -> Result<CurveReshape, DomainError> {
    let iso = iso_source(source)?.map(|iso| line_of(&iso));
    Ok(CurveReshape::Duplicate { iso })
}

fn tangent(doc: &PartDocument, source: SourceArgs<'_>) -> Result<CurveReshape, DomainError> {
    let options = tangent_projection(doc, source)?;
    Ok(CurveReshape::ProjectTangent { options })
}

fn added_points(source: SourceArgs<'_>) -> Result<CurveReshape, DomainError> {
    let points: Vec<[f64; 3]> = source.typed("points", "a list of positions in cm")?;
    Ok(CurveReshape::AddPoints {
        points,
        at_start: source.is_start("end")?,
    })
}

fn stretch(source: SourceArgs<'_>) -> Result<CurveReshape, DomainError> {
    Ok(CurveReshape::Stretch {
        moves_start: source.is_start("movedEnd")?,
        position: source.typed("position", "a position in cm")?,
        is_floating: source.choice_or_first("fixedEnd", &FIXED_ENDS)? == FIXED_ENDS[1].1,
    })
}

fn fit(doc: &PartDocument, source: SourceArgs<'_>) -> Result<CurveReshape, DomainError> {
    let tolerance = source.text("tolerance");
    let tolerance = tolerance.map(|_| source.length(doc, "tolerance"));
    let fit = ChainFit {
        degree: source.size_in("degree", 3, DEGREES)?,
        spans: source.size_in("spans", 1, SPANS)?,
        tolerance: tolerance.transpose()?,
    };
    Ok(CurveReshape::Fit { fit })
}

fn to_rails(source: SourceArgs<'_>) -> Result<CurveReshape, DomainError> {
    let name = source.choice_or_first("transform", &TRANSFORMS)?;
    let place = TRANSFORMS.iter().position(|(_, it)| *it == name);
    Ok(CurveReshape::ToRails {
        transform: RAIL_TRANSFORMS[place.unwrap_or_default()],
        params: [
            source.share_of_range("param1")?,
            source.share_of_range("param2")?,
        ],
    })
}

/// The isoparametric curve that the source of a copy names, if it is one.
fn iso_source(source: SourceArgs<'_>) -> Result<Option<IsoCurve>, DomainError> {
    let key = source.args["curve"]["referenceKey"].as_str();
    let found = key.and_then(IsoCurve::parse).transpose();
    found.map_err(|cause| wire_err(source.label("curve"), cause))
}

fn line_of(iso: &IsoCurve) -> IsoLine {
    IsoLine {
        constant_v: iso.constant_v,
        at: iso.at,
    }
}

/// The curve inside a surface that the request copies, and the reference to that surface.
pub(super) fn resolve_iso_curve(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    source: SourceArgs<'_>,
) -> Result<Option<(NurbsCurve3D, SurfacingInputRefs)>, DomainError> {
    let Some(iso) = iso_source(source)? else {
        return Ok(None);
    };
    let label = source.label("curve");
    let face = selected_body(&iso.face);
    let surface =
        resolve_canonical_surface(doc, eval, face.feature_id, &face.reference_key, "", &label)?;
    let refs = SurfacingInputRefs {
        body_refs: surface.geom_ref.into_iter().collect(),
        ..Default::default()
    };
    let curve = line_of(&iso).on(&surface.patch);
    let curve = curve.map_err(|cause| wire_err(label, cause))?;
    Ok(Some((curve, refs)))
}

/// The values of the edit in the panel.
pub(super) fn shown_reshape(reshape: &CurveReshape) -> InitialPanelValues {
    match reshape {
        CurveReshape::Stretch {
            moves_start,
            position,
            is_floating,
        } => shown_stretch(*moves_start, *position, *is_floating),
        CurveReshape::ToRails { transform, params } => shown_rails(*transform, *params),
        CurveReshape::ProjectTangent { options } => shown_tangent(options),
        CurveReshape::Fit { fit } => shown_fit(fit),
        CurveReshape::AddPoints { points, at_start } => panel_map([
            (
                "points",
                sel_val(points.iter().map(|at| point_text(*at)).collect()),
            ),
            ("extendedEnd", choice_value(ENDS[usize::from(*at_start)].0)),
        ]),
        CurveReshape::Duplicate { .. } => InitialPanelValues::new(),
    }
}

fn shown_fit(fit: &ChainFit) -> InitialPanelValues {
    let mut shown = panel_map([
        ("degree", number(fit.degree as f64)),
        ("spans", number(fit.spans as f64)),
    ]);
    let tolerance = fit.tolerance.map(|limit| format!("{limit} cm"));
    shown.extend(tolerance.map(|text| ("tolerance".into(), PanelValue::Text(text))));
    shown
}

fn shown_stretch(moves_start: bool, position: [f64; 3], is_floating: bool) -> InitialPanelValues {
    let far_end = FIXED_ENDS[usize::from(is_floating)].0;
    panel_map([
        ("movedEnd", choice_value(ENDS[usize::from(moves_start)].0)),
        ("fixedEnd", choice_value(far_end)),
        ("position", sel_val(vec![point_text(position)])),
    ])
}

fn shown_rails(transform: RailTransform, params: [Option<f64>; 2]) -> InitialPanelValues {
    let place = RAIL_TRANSFORMS.iter().position(|it| *it == transform);
    let label = TRANSFORMS[place.unwrap_or_default()].0;
    let mut shown = panel_map([("transform", choice_value(label))]);
    for (field, param) in ["param1", "param2"].into_iter().zip(params) {
        let text = param.map(|at| PanelValue::Text(at.to_string()));
        shown.extend(text.map(|text| (field.to_owned(), text)));
    }
    shown
}

#[cfg(test)]
#[path = "reshape_args_tests.rs"]
mod tests;
