// SPDX-License-Identifier: GPL-2.0-only
//! ADR-0044 `BsplineSurfaceModel` and `BrepBodyModel` conversions for `NurbsSurfacePatch`.

use super::{NurbsSurfacePatch, PrimarySurfaceError};
use crate::feature::non_parametric_base::{
    BrepBodyModel, BrepFaceModel, BrepLumpModel, BrepShellModel, BrepSurfaceModel, BsplinePoint3,
    BsplineSurfaceModel,
};

impl NurbsSurfacePatch {
    /// Convert to an ADR-0044 `BsplineSurfaceModel` (flat U-major poles and expanded knots).
    pub fn to_bspline_surface_model(&self) -> BsplineSurfaceModel {
        let poles = self.flat_bspline_poles();
        let weights = self
            .weights
            .as_ref()
            .map(|wg| wg.iter().flatten().copied().collect());
        BsplineSurfaceModel {
            degree_u: self.u_degree as i32,
            degree_v: self.v_degree as i32,
            poles_u: self.poles_u() as i32,
            poles_v: self.poles_v() as i32,
            poles,
            weights,
            knots_u: self.u_knots.clone(),
            knots_v: self.v_knots.clone(),
            periodic_u: false,
            periodic_v: false,
        }
    }

    fn flat_bspline_poles(&self) -> Vec<BsplinePoint3> {
        self.cv_grid
            .iter()
            .flatten()
            .map(|p| BsplinePoint3 {
                x: p[0],
                y: p[1],
                z: p[2],
            })
            .collect()
    }

    /// Convert this patch into an untrimmed ADR-0044 `BrepBodyModel` sheet body
    /// suitable for `TransientBrepRegistry::create_from_model_definition`.
    ///
    /// Example: `let body = patch.to_brep_body_model();`
    pub fn to_brep_body_model(&self) -> BrepBodyModel {
        let face = self.to_bspline_face();
        let shells = vec![BrepShellModel { faces: vec![0] }];
        let lump = BrepLumpModel {
            shells,
            wires: Vec::new(),
        };
        BrepBodyModel {
            solid: false,
            vertices: Vec::new(),
            edges: Vec::new(),
            faces: vec![face],
            lumps: vec![lump],
        }
    }

    fn to_bspline_face(&self) -> BrepFaceModel {
        BrepFaceModel {
            surface: BrepSurfaceModel {
                kind: "bspline".to_string(),
                bspline: Some(self.to_bspline_surface_model()),
                ..Default::default()
            },
            ..Default::default()
        }
    }

    /// Reconstruct a validated `NurbsSurfacePatch` from an ADR-0044 `BsplineSurfaceModel`
    /// (flat U-major poles and optional weights).
    ///
    /// Example: `let patch = NurbsSurfacePatch::from_bspline_surface_model(&bspline)?;`
    pub fn from_bspline_surface_model(
        model: &BsplineSurfaceModel,
    ) -> Result<Self, PrimarySurfaceError> {
        if model.periodic_u {
            return Self::from_bspline_surface_model(&model.opened_u()?);
        }
        let (u_deg, v_deg, pu, pv, expected) = parse_bspline_dims(model)?;
        let cv_grid = unpack_bspline_poles(&model.poles, pu, pv, expected)?;
        let weights = unpack_bspline_weights(model.weights.as_deref(), pu, pv, expected)?;
        Self::new(
            u_deg,
            v_deg,
            model.knots_u.clone(),
            model.knots_v.clone(),
            cv_grid,
            weights,
        )
    }

    /// Extract the first B-spline surface face from an ADR-0044 `BrepBodyModel` as a
    /// `NurbsSurfacePatch`, enabling round-trip surfacing tool chaining.
    ///
    /// Example: `let patch = NurbsSurfacePatch::from_brep_body_first_surface(&body)?;`
    pub fn from_brep_body_first_surface(body: &BrepBodyModel) -> Result<Self, PrimarySurfaceError> {
        let bs = body
            .faces
            .iter()
            .find_map(|face| face.surface.bspline.as_ref())
            .ok_or_else(|| {
                PrimarySurfaceError::InvalidInput(
                    "BrepBodyModel contains no B-spline surface face".into(),
                )
            })?;
        Self::from_bspline_surface_model(bs)
    }
}

fn non_neg_usize(val: i32, name: &str) -> Result<usize, PrimarySurfaceError> {
    usize::try_from(val).map_err(|_| {
        PrimarySurfaceError::InvalidInput(format!(
            "bspline surface {name} ({val}) must be non-negative"
        ))
    })
}

fn parse_bspline_dims(
    model: &BsplineSurfaceModel,
) -> Result<(usize, usize, usize, usize, usize), PrimarySurfaceError> {
    let u_deg = non_neg_usize(model.degree_u, "degree_u")?;
    let v_deg = non_neg_usize(model.degree_v, "degree_v")?;
    let pu = non_neg_usize(model.poles_u, "poles_u")?;
    let pv = non_neg_usize(model.poles_v, "poles_v")?;
    let expected = pu.checked_mul(pv).ok_or_else(|| {
        PrimarySurfaceError::InvalidInput("bspline surface pole count overflow".into())
    })?;
    Ok((u_deg, v_deg, pu, pv, expected))
}

fn unpack_bspline_poles(
    poles: &[BsplinePoint3],
    pu: usize,
    pv: usize,
    exp: usize,
) -> Result<Vec<Vec<[f64; 3]>>, PrimarySurfaceError> {
    if poles.len() != exp {
        let n = poles.len();
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "bspline surface poles length {n} does not match poles_u * poles_v ({pu} * {pv} = {exp})"
        )));
    }
    Ok(poles
        .chunks_exact(pv)
        .map(|r| r.iter().map(|p| [p.x, p.y, p.z]).collect())
        .collect())
}

fn unpack_bspline_weights(
    weights: Option<&[f64]>,
    _pu: usize,
    pv: usize,
    exp: usize,
) -> Result<Option<Vec<Vec<f64>>>, PrimarySurfaceError> {
    let Some(flat) = weights else {
        return Ok(None);
    };
    if flat.len() != exp {
        let n = flat.len();
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "bspline surface weights length {n} does not match poles_u * poles_v ({exp})"
        )));
    }
    Ok(Some(flat.chunks_exact(pv).map(<[f64]>::to_vec).collect()))
}
