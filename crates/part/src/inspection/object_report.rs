// SPDX-License-Identifier: GPL-2.0-only
//! Query Edit: what the exact geometry of a picked surface, curve, or mesh tells (#4405).

use crate::{
    eval::EvaluatedPart,
    feature::non_parametric_base::BsplinePoint2,
    kernel::{
        body_queries::{
            collect_unique_shapes,
            locator_geometry::surface_and_range,
            mesh_deviation::mesh_vertices::{is_mesh, mesh_vertices},
            nurbs_extract::{edge_to_bspline_model, extract_edge_pcurve, face_to_bspline_model},
        },
        prism::named::analytic_edge_length,
    },
    locators::LocatorAnchor,
    tolerances::CONFUSION_TOL,
};
use martensite_tkbrep::{
    brep::BRepTool,
    brep_adaptor::BRepAdaptorCurve,
    topods::{self, Shape},
};
use martensite_tkg3d::{
    adaptor3d::{Adaptor3dCurve, Adaptor3dSurface},
    top_abs::ShapeEnum,
};
use martensite_tkgeombase::gprop::GProps;
use martensite_tktopalgo::brep_gprop::BRepGProp;

/// A plane has the limits plus and minus 2e100 (`Precision::infinite`).
const UNBOUNDED: f64 = 1e50;

/// The names and the values of a report, in the order of its rows.
type ReportRows = Vec<(String, String)>;

fn text(cause: impl std::fmt::Display) -> String {
    cause.to_string()
}

fn rows<const COUNT: usize>(found: [(&str, String); COUNT]) -> ReportRows {
    found.map(|(name, value)| (name.to_owned(), value)).into()
}

fn yes_or_no(holds: bool) -> String {
    if holds { "Yes" } else { "No" }.into()
}

/// The number of polynomial pieces between the ends of the curve.
fn spans(knots: &[f64], degree: i32) -> usize {
    let degree = degree.max(0) as usize;
    let inner = knots.get(degree..knots.len().saturating_sub(degree));
    let pairs = inner.unwrap_or_default().windows(2);
    pairs.filter(|pair| pair[1] > pair[0]).count()
}

fn form(is_periodic: bool, is_closed: bool) -> String {
    match (is_periodic, is_closed) {
        (true, _) => "Periodic",
        (_, true) => "Closed",
        _ => "Open",
    }
    .into()
}

fn is_rational(weights: Option<&Vec<f64>>) -> bool {
    weights.is_some_and(|all| all.windows(2).any(|pair| pair[0] != pair[1]))
}

/// Whether the borders of the face are not the borders of its surface. A surface without an end,
/// such as a plane, has the range of the face.
fn is_trimmed(face: &Shape, shown: [f64; 4]) -> Result<bool, String> {
    let face = topods::face(face).map_err(text)?;
    let whole = BRepTool::surface(&face).map_err(text)?;
    let (u0, u1, v0, v1) = whole.bounds();
    let natural = [u0, u1, v0, v1];
    let limits: [f64; 4] = std::array::from_fn(|at| match natural[at].abs() < UNBOUNDED {
        true => natural[at],
        false => shown[at],
    });
    let edges = collect_unique_shapes(&face, ShapeEnum::Edge, ShapeEnum::Shape)?;
    for edge in &edges {
        let edge = topods::edge(edge).map_err(text)?;
        let trace = extract_edge_pcurve(&edge, &face);
        if trace.is_some_and(|trace| !follows_a_limit(&trace.poles, limits)) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether all poles of the trace are on the same limit.
fn follows_a_limit(poles: &[BsplinePoint2], limits: [f64; 4]) -> bool {
    let near = |a: f64, b: f64| (a - b).abs() <= CONFUSION_TOL * b.abs().max(1.0);
    let on_u = |limit: f64| poles.iter().all(|pole| near(pole.x, limit));
    let on_v = |limit: f64| poles.iter().all(|pole| near(pole.y, limit));
    let [u0, u1, v0, v1] = limits;
    on_u(u0) || on_u(u1) || on_v(v0) || on_v(v1)
}

fn surface_report(face: &Shape) -> Result<ReportRows, String> {
    let typed = topods::face(face).map_err(text)?;
    let (adaptor, range) = surface_and_range(face)?;
    let model = face_to_bspline_model(&typed, &adaptor)?;
    let mut area = GProps::new();
    BRepGProp::surface_properties(face, &mut area, false, false).map_err(text)?;
    let closed = [adaptor.is_u_closed(), adaptor.is_v_closed()];
    let [closed_u, closed_v] = closed.map(|it| it.map_err(text));
    Ok(rows([
        ("Object", "Surface".into()),
        ("Degree U", model.degree_u.to_string()),
        ("Degree V", model.degree_v.to_string()),
        ("Spans U", spans(&model.knots_u, model.degree_u).to_string()),
        ("Spans V", spans(&model.knots_v, model.degree_v).to_string()),
        ("Form U", form(model.periodic_u, closed_u?)),
        ("Form V", form(model.periodic_v, closed_v?)),
        ("Area", format!("{:.4} mm²", area.mass().abs() * 100.0)),
        ("Trimmed", yes_or_no(is_trimmed(face, range)?)),
    ]))
}

fn curve_report(edge: &Shape) -> Result<ReportRows, String> {
    let typed = topods::edge(edge).map_err(text)?;
    let adaptor = BRepAdaptorCurve::with_edge(&typed).map_err(text)?;
    let ends = [adaptor.first_parameter(), adaptor.last_parameter()];
    let [first, last] = ends.map(|it| it.map_err(text));
    let model = edge_to_bspline_model(&typed, &adaptor, first?, last?)?;
    let length = analytic_edge_length(edge)? * 10.0;
    let is_closed = adaptor.is_closed().map_err(text)?;
    Ok(rows([
        ("Object", "Curve".into()),
        ("Degree", model.degree.to_string()),
        ("Spans", spans(&model.knots, model.degree).to_string()),
        ("CV Count", model.poles.len().to_string()),
        ("Form", form(model.periodic, is_closed)),
        ("Length", format!("{length:.4} mm")),
        ("Rational", yes_or_no(is_rational(model.weights.as_ref()))),
    ]))
}

fn mesh_report(body: &Shape) -> Result<ReportRows, String> {
    let faces = collect_unique_shapes(body, ShapeEnum::Face, ShapeEnum::Shape)?;
    Ok(rows([
        ("Object", "Mesh".into()),
        ("Vertices", mesh_vertices(body)?.len().to_string()),
        ("Faces", faces.len().to_string()),
    ]))
}

impl EvaluatedPart {
    /// The names and the values of the geometry of `item`, which is `face:<key>` or `edge:<key>`:
    /// degrees, spans, form, and size. A face of a mesh gives the report of the full mesh.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// assert!(evaluated.object_report("edge:00").is_err(), "the part has no curve");
    /// ```
    pub fn object_report(&self, item: &str) -> Result<Vec<(String, String)>, String> {
        match item.parse().map_err(text)? {
            LocatorAnchor::Edge(key) => curve_report(&self.locator_edge(&key)?),
            LocatorAnchor::Face(key) => {
                let body = self.body_of_face(&key)?;
                let body = body.native_shape(self.scope(), self.document_guid())?;
                match is_mesh(body)? {
                    true => mesh_report(body),
                    false => surface_report(&self.locator_face(&key)?),
                }
            }
            _ => Err(format!("{item:?}: expected face:<key> or edge:<key>")),
        }
    }
}
