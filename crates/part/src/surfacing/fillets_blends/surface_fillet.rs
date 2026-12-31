// SPDX-License-Identifier: GPL-2.0-only
//! Class-A Surface Fillet builder supporting exact rational Circular arcs, G1 Tangent
//! cross-sections, constant-width Chordal fillets, degree-5 G2 Curvature cross-sections,
//! variable-radius laws, and support-surface trim modes (Milestone M49, #4252, #4261).

use super::super::{
    blend_curve::{BlendCurveSpec, BlendEndpointState, build_blend_curve},
    curves::NurbsCurve3D,
    fit_axis::{FitAxis, SURFACE_FIT_TOL_CM},
    primary_surfaces::NurbsSurfacePatch,
    surface_jet::{SurfaceJet, section_curvature, section_curvature_rate},
    tool_contract::ContinuityOrder,
};
use super::contact_build::build_contact_fillet;
use super::edge_eval::clamped_bezier_knots;
pub use super::fillet_contact::FilletContact;
use super::fillet_crown::FilletCrown;
pub use super::fillet_size::FilletSize;
use super::fillet_solver::FilletStation;
use super::fillet_spans::FilletSpans;
use super::fillet_spine::FilletSpine;
use super::fillet_trim::{SurfaceFilletResult, assemble_fillet_result};
pub use super::radius_law::FilletRadiusLaw;
use super::radius_law::check_positive_radius;
use crate::vec3;
use serde::{Deserialize, Serialize};

const GEOM_EPS: f64 = 1e-12;

/// Cross-section profile law for a Class-A surface fillet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SurfaceFilletMode {
    /// Linear ruled G0 chamfer cross-section between the two contact lines.
    G0Chamfer,
    /// Exact rational quadratic circular arc of rolling-ball radius (`G1`).
    Circular,
    /// Non-rational cubic Bézier G1 cross-section with tangent length controlled by `form_factor`.
    G1Tangent,
    /// Rational quadratic circular arc with radius adjusted per station to hold constant chordal width.
    Chordal,
    /// Non-rational degree-5 Bézier cross-section matching G2 curvature on both support surfaces.
    G2Curvature,
    /// Non-rational degree-7 Bézier cross-section matching G3 curvature rate on both supports.
    G3Curvature,
}

/// Support-surface trimming behavior for a Class-A surface fillet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FilletTrimType {
    /// Compute contact UV curves on both supports, trim away corner excess, and stitch into a shell.
    Automatic,
    /// Compute and return contact UV curves on both supports without trimming the support surfaces.
    Manual,
    /// Return only the untrimmed fillet strip without contact UV curves or support trimming.
    #[default]
    None,
}

/// The sides of a G2 or a G3 section that get the curvature of their surface. The other side is
/// tangent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FilletCurvatureSide {
    #[default]
    Both,
    First,
    Second,
}

impl FilletCurvatureSide {
    fn orders(self, order: ContinuityOrder) -> [ContinuityOrder; 2] {
        match self {
            Self::Both => [order; 2],
            Self::First => [order, ContinuityOrder::G1Tangent],
            Self::Second => [ContinuityOrder::G1Tangent, order],
        }
    }
}

/// Specification for a surface fillet strip between two intersecting or adjacent NURBS surfaces.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SurfaceFilletSpec {
    pub surface_a: NurbsSurfacePatch,
    pub surface_b: NurbsSurfacePatch,
    pub mode: SurfaceFilletMode,
    /// Rolling-ball radius in `cm` (or target chordal width in `cm` when `mode == Chordal`).
    pub radius: f64,
    /// Optional variable-radius law along spine parameter `v in [0, 1]` (overrides `radius` when `Some`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radius_law: Option<FilletRadiusLaw>,
    /// What `radius` measures.
    #[serde(default, skip_serializing_if = "is_default")]
    pub size: FilletSize,
    /// The sides that get the curvature of their surface, for the G2 and the G3 section.
    #[serde(default, skip_serializing_if = "is_default")]
    pub curvature_side: FilletCurvatureSide,
    /// How far the section of a chamfer bows out of its straight line.
    #[serde(default, skip_serializing_if = "is_default")]
    pub crown: FilletCrown,
    /// The number of spans along the fillet.
    #[serde(default, skip_serializing_if = "is_default")]
    pub spans: FilletSpans,
    /// Fullness / tangent-magnitude scale for `G1Tangent` and `G2Curvature` sections (default `1.0`, `> 0`).
    pub form_factor: f64,
    /// Target cross-boundary continuity (`G1Tangent` for circular/g1/chordal, `G2Curvature` for G2).
    pub continuity: ContinuityOrder,
    /// Support-surface trimming behavior (`Automatic`, `Manual`, or `None`).
    #[serde(default)]
    pub trim_type: FilletTrimType,
    /// Flip `surface_a` normal orientation when placing the rolling ball.
    #[serde(default)]
    pub flip_normal_a: bool,
    /// Flip `surface_b` normal orientation when placing the rolling ball.
    #[serde(default)]
    pub flip_normal_b: bool,
    /// The contact line on `surface_a`. It gives the size at each place, thus `radius`, `size`, and
    /// the two flip options then have no effect (#4405).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contact: Option<FilletContact>,
    /// Number of cross-section stations along the fillet spine (`>= 2`, default `9`).
    #[serde(default = "default_u_samples")]
    pub u_samples: usize,
}

fn is_default<T: Default + PartialEq>(value: &T) -> bool {
    *value == T::default()
}

fn default_u_samples() -> usize {
    9
}

impl SurfaceFilletSpec {
    /// A circular fillet with one radius in cm, and with the defaults of the other options.
    ///
    /// Example: `let spec = SurfaceFilletSpec::between([floor, wall], 0.8);`
    pub fn between([surface_a, surface_b]: [NurbsSurfacePatch; 2], radius: f64) -> Self {
        Self {
            surface_a,
            surface_b,
            mode: SurfaceFilletMode::Circular,
            radius,
            radius_law: None,
            size: FilletSize::Radius,
            curvature_side: FilletCurvatureSide::Both,
            crown: FilletCrown::default(),
            spans: FilletSpans::Automatic,
            form_factor: 1.0,
            continuity: ContinuityOrder::G1Tangent,
            trim_type: FilletTrimType::None,
            flip_normal_a: false,
            flip_normal_b: false,
            contact: None,
            u_samples: default_u_samples(),
        }
    }

    /// A circular fillet that starts at `contact`, a line on the first surface.
    ///
    /// Example: `let spec = SurfaceFilletSpec::from_contact([floor, wall], contact);`
    pub fn from_contact(surfaces: [NurbsSurfacePatch; 2], contact: FilletContact) -> Self {
        Self {
            contact: Some(contact),
            ..Self::between(surfaces, 1.0)
        }
    }

    /// Evaluate the effective radius (or chordal width) at normalized spine parameter `v in [0, 1]`.
    pub fn effective_radius_at(&self, v: f64) -> f64 {
        match &self.radius_law {
            Some(law) => law.eval(v),
            None => self.radius,
        }
    }

    /// Build the NURBS surface fillet strip for this specification.
    ///
    /// Example: `let fillet = spec.build()?;`
    pub fn build(&self) -> Result<NurbsSurfacePatch, String> {
        build_surface_fillet(self)
    }

    /// Build the fillet strip along with contact UV curves, trimmed support surfaces, and stitched
    /// shell according to `self.trim_type`.
    ///
    /// Example: `let result = spec.build_with_trim()?;`
    pub fn build_with_trim(&self) -> Result<SurfaceFilletResult, String> {
        build_surface_fillet_with_trim(self)
    }
}

/// Build a clean NURBS fillet strip between `spec.surface_a` and `spec.surface_b`.
///
/// The resulting patch has `v = 0` on `surface_a`, `v = 1` on `surface_b`, and `u` running
/// along the fillet spine.
///
/// Example: `let fillet = build_surface_fillet(&spec)?;`
pub fn build_surface_fillet(spec: &SurfaceFilletSpec) -> Result<NurbsSurfacePatch, String> {
    let (patch, _) = build_fillet_patch_and_path(spec)?;
    Ok(patch)
}

/// Build the fillet strip together with contact UV curves, trimmed support surfaces, and stitched
/// shell according to `spec.trim_type`.
///
/// Example: `let result = build_surface_fillet_with_trim(&spec)?;`
pub fn build_surface_fillet_with_trim(
    spec: &SurfaceFilletSpec,
) -> Result<SurfaceFilletResult, String> {
    let (patch, path) = build_fillet_patch_and_path(spec)?;
    assemble_fillet_result(spec, patch, &path)
}

/// The sections of a fillet, and the parameter along the fillet of each one.
#[derive(Debug)]
pub(crate) struct FilletPath {
    pub(super) places: Vec<f64>,
    pub(super) stations: Vec<FilletStation>,
}

pub(crate) fn build_fillet_patch_and_path(
    spec: &SurfaceFilletSpec,
) -> Result<(NurbsSurfacePatch, FilletPath), String> {
    validate_fillet_spec(spec)?;
    if let Some(contact) = &spec.contact {
        return build_contact_fillet(spec, contact);
    }
    let (sa, sb) = (sign_for(spec.flip_normal_a), sign_for(spec.flip_normal_b));
    let count = spec.u_samples.max(2);
    let spine = trace_with_flip_hint(spec, (sa, sb), spec.initial_radius(), count)?;
    let section_of = |station: &FilletStation| build_fillet_section(spec, station);
    let first = section_of(&spine.stations()[0])?;
    let section = FitAxis::new(first.degree, &first.knots);
    let rail = FitAxis::through(spine.parameters());
    let section_at = |t: f64| Ok(section_of(&spine.station_at(t)?)?.to_homogeneous());
    let fillet = (spec.spans).surface(rail, &section, SURFACE_FIT_TOL_CM, &section_at)?;
    Ok((fillet.patch, spine.into_path()))
}

fn sign_for(flip: bool) -> f64 {
    if flip { -1.0 } else { 1.0 }
}

fn validate_fillet_spec(spec: &SurfaceFilletSpec) -> Result<(), String> {
    if let Some(law) = &spec.radius_law {
        law.validate()?;
    } else {
        check_positive_radius(spec.radius, "radius")?;
    }
    if !spec.form_factor.is_finite() || spec.form_factor <= GEOM_EPS {
        return Err(format!(
            "surface fillet form_factor ({}) must be finite and > 0",
            spec.form_factor
        ));
    }
    Ok(())
}

fn trace_with_flip_hint(
    spec: &SurfaceFilletSpec,
    (sa, sb): (f64, f64),
    init_r: f64,
    n: usize,
) -> Result<FilletSpine, String> {
    let err = match FilletSpine::trace(spec, (sa, sb), init_r, n) {
        Ok(spine) => return Ok(spine),
        Err(err) => err,
    };
    if err.contains("No fillet: sets do not meet within radius") {
        let tried = [(spec.flip_normal_a, spec.flip_normal_b)];
        if let Some((fa, fb)) = spec.probe_working_flip_combination(&tried, init_r, n) {
            return Err(format!(
                "No fillet: sets do not meet within radius (flipNormalA={fa}, flipNormalB={fb} succeeds)"
            ));
        }
    }
    Err(err)
}

pub(super) fn build_fillet_section(
    spec: &SurfaceFilletSpec,
    st: &FilletStation,
) -> Result<NurbsCurve3D, String> {
    let (q1, cos_half, tan_a, tan_b) = station_section_frame(st)?;
    if spec.mode == SurfaceFilletMode::G0Chamfer {
        return spec.crown.section([st.pa, st.pb], q1);
    }
    let Some(order) = high_order_continuity(spec) else {
        return build_low_order_section(spec, st, (q1, cos_half), (tan_a, tan_b));
    };
    let first = support_bend(&spec.surface_a, [st.ua, st.va], tan_a)?;
    let second = support_bend(&spec.surface_b, [st.ub, st.vb], tan_b)?;
    let (tangents, orders) = ((tan_a, tan_b), spec.curvature_side.orders(order));
    build_blend_section(st, tangents, (first, second), orders, spec.form_factor)
}

/// The curvature vector (1/cm) of a surface at the end of a section, and its change (1/cm²) in the
/// direction of the section.
type SupportBend = [[f64; 3]; 2];

fn support_bend(
    surface: &NurbsSurfacePatch,
    uv: [f64; 2],
    tangent: [f64; 3],
) -> Result<SupportBend, String> {
    let jet = SurfaceJet::of_patch(surface, uv);
    let bend = jet.normal().and_then(|normal| {
        let curvature = section_curvature(&jet, normal, tangent)?;
        let rate = section_curvature_rate(&jet, normal, tangent)?;
        Some([curvature, rate].map(|value| vec3::scale(normal, value)))
    });
    bend.ok_or_else(|| {
        format!("surface at the contact line, uv {uv:?}: expected a tangent plane, it has none")
    })
}

/// The continuity that the section must have at each side.
pub(super) fn requested_orders(spec: &SurfaceFilletSpec) -> [ContinuityOrder; 2] {
    if spec.mode == SurfaceFilletMode::G0Chamfer {
        return [ContinuityOrder::G0Position; 2];
    }
    match high_order_continuity(spec) {
        Some(order) => spec.curvature_side.orders(order),
        None => [ContinuityOrder::G1Tangent; 2],
    }
}

fn high_order_continuity(spec: &SurfaceFilletSpec) -> Option<ContinuityOrder> {
    if spec.mode == SurfaceFilletMode::G3Curvature
        || spec.continuity == ContinuityOrder::G3CurvatureRate
    {
        Some(ContinuityOrder::G3CurvatureRate)
    } else if spec.mode == SurfaceFilletMode::G2Curvature
        || spec.continuity == ContinuityOrder::G2Curvature
    {
        Some(ContinuityOrder::G2Curvature)
    } else {
        None
    }
}

fn build_low_order_section(
    spec: &SurfaceFilletSpec,
    st: &FilletStation,
    (q1, cos_half): ([f64; 3], f64),
    tans: ([f64; 3], [f64; 3]),
) -> Result<NurbsCurve3D, String> {
    if spec.mode == SurfaceFilletMode::G1Tangent {
        return build_blend_section(
            st,
            tans,
            ([[0.0; 3]; 2], [[0.0; 3]; 2]),
            [ContinuityOrder::G1Tangent; 2],
            spec.form_factor,
        );
    }
    let w = Some(vec![1.0, cos_half, 1.0]);
    NurbsCurve3D::from_explicit(2, vec![st.pa, q1, st.pb], w, clamped_bezier_knots(2))
}

type StationSectionFrame = ([f64; 3], f64, [f64; 3], [f64; 3]);

fn station_section_frame(st: &FilletStation) -> Result<StationSectionFrame, String> {
    let ra = vec3::normalize(vec3::sub(st.pa, st.center), GEOM_EPS).ok_or("degenerate radius A")?;
    let rb = vec3::normalize(vec3::sub(st.pb, st.center), GEOM_EPS).ok_or("degenerate radius B")?;
    let cos_half = (0.5 * vec3::dot(ra, rb).clamp(-1.0, 1.0).acos()).cos();
    if cos_half.abs() < crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
        return Err(
            "fillet arc angle approaches 180 degrees; cannot form single quadratic arc".into(),
        );
    }
    let bis = vec3::normalize(vec3::add(ra, rb), GEOM_EPS).ok_or("degenerate fillet bisector")?;
    let q1 = vec3::add(st.center, vec3::scale(bis, st.radius / cos_half));
    let tan_a = vec3::normalize(vec3::sub(q1, st.pa), GEOM_EPS).ok_or("degenerate fillet tan_a")?;
    let tan_b = vec3::normalize(vec3::sub(st.pb, q1), GEOM_EPS).ok_or("degenerate fillet tan_b")?;
    Ok((q1, cos_half, tan_a, tan_b))
}

fn blend_endpoint(
    point: [f64; 3],
    tangent: [f64; 3],
    curvature: [f64; 3],
    d3: Option<[f64; 3]>,
) -> BlendEndpointState {
    BlendEndpointState {
        point,
        tangent,
        curvature,
        d3,
    }
}

fn build_blend_section(
    st: &FilletStation,
    (ta, tb): ([f64; 3], [f64; 3]),
    ([ka, rate_a], [kb, rate_b]): (SupportBend, SupportBend),
    [order_a, order_b]: [ContinuityOrder; 2],
    scale: f64,
) -> Result<NurbsCurve3D, String> {
    let d3 = |order, rate| (order == ContinuityOrder::G3CurvatureRate).then_some(rate);
    let spec = BlendCurveSpec {
        start: blend_endpoint(st.pa, ta, ka, d3(order_a, rate_a)),
        end: blend_endpoint(st.pb, tb, kb, d3(order_b, rate_b)),
        continuity_a: order_a,
        continuity_b: order_b,
        scale_a: scale,
        scale_b: scale,
    };
    build_blend_curve(&spec)
}
