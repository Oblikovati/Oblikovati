// SPDX-License-Identifier: GPL-2.0-only
//! Martensite certified B-rep surface shell builder for Part Freeform Plane (#3918).
use crate::feature::freeform::ResolvedFreeformPlane;
use martensite_tkbrep::{
    brep::BRepBuilder,
    topods::{Shape, Shell},
};
use martensite_tkmath::gp::Point3;
use martensite_tktopalgo::{
    brep_builder_api::{BRepBuilderAPIMakeFace, BRepBuilderAPIMakePolygon},
    brep_check::BRepCheckAnalyzer,
};

pub(super) fn build_freeform_plane_face(
    spec: &ResolvedFreeformPlane,
    label: &str,
) -> Result<martensite_tkbrep::topods::Face, String> {
    let wire = build_plane_wire(plane_corners(spec), label)?;
    BRepBuilderAPIMakeFace::from_wire(&wire, true)
        .map_err(|cause| format!("{label} face: {cause}"))?
        .face()
        .map_err(|cause| format!("{label} face extract: {cause}"))
}

fn plane_corners(spec: &ResolvedFreeformPlane) -> [Point3; 4] {
    let (hx, hy) = (spec.length_cm * 0.5, spec.width_cm * 0.5);
    let recipe = spec.plane.recipe();
    let (o, x, y) = (recipe.origin, recipe.x_axis, recipe.y_axis);
    let corner = |lx: f64, ly: f64| {
        let (u, v) = (lx + spec.center_cm[0], ly + spec.center_cm[1]);
        Point3::new(
            o[0] + x[0] * u + y[0] * v,
            o[1] + x[1] * u + y[1] * v,
            o[2] + x[2] * u + y[2] * v,
        )
    };
    [
        corner(-hx, -hy),
        corner(hx, -hy),
        corner(hx, hy),
        corner(-hx, hy),
    ]
}

fn build_plane_wire(
    corners: [Point3; 4],
    label: &str,
) -> Result<martensite_tkbrep::topods::Wire, String> {
    let mut poly = BRepBuilderAPIMakePolygon::new();
    for pt in corners {
        poly.add_point(pt)
            .map_err(|cause| format!("{label} corner: {cause}"))?;
    }
    poly.close()
        .map_err(|cause| format!("{label} wire close: {cause}"))?;
    poly.wire()
        .map_err(|cause| format!("{label} wire: {cause}"))
}

pub(super) fn build_freeform_plane_shell(spec: &ResolvedFreeformPlane) -> Result<Shape, String> {
    let face = build_freeform_plane_face(spec, "freeform plane")?;
    let (builder, mut shell) = (BRepBuilder::default(), Shell::default());
    builder.make_shell(&mut shell);
    let mut shape = shell.into_shape();
    builder
        .add(&mut shape, &face.into_shape())
        .map_err(|c| format!("freeform plane shell add: {c}"))?;
    verify_freeform_plane_shell(&shape)?;
    Ok(shape)
}

fn verify_freeform_plane_shell(shape: &Shape) -> Result<(), String> {
    let valid = BRepCheckAnalyzer::new(shape, true, false, false)
        .and_then(|a| a.is_valid())
        .map_err(|c| format!("freeform plane check: {c}"))?;
    if !valid {
        return Err("freeform plane surface: BRepCheckAnalyzer reported invalid topology".into());
    }
    let area = crate::kernel::analytic_body::surface_integral(shape)?;
    if !area.is_finite() || area <= crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
        return Err(format!(
            "freeform plane area {area}: expected positive finite surface area"
        ));
    }
    Ok(())
}
