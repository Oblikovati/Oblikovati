// SPDX-License-Identifier: GPL-2.0-only
//! Certified Part Freeform Cylinder B-rep solid (capped) and surface shell (open) evaluation (#3918).
use crate::feature::freeform::{FreeformCylinderDirection, ResolvedFreeformCylinder};
use martensite_tkbrep::{
    brep::BRepBuilder,
    brep_adaptor::{BRepAdaptorCurve, BRepAdaptorSurface},
    topexp::Explorer,
    topods::{self, Shape, Shell},
};
use martensite_tkernel::message::ProgressRange;
use martensite_tkfillet::{brep_fillet_api::BRepFilletAPIMakeFillet, chfi3d::FilletShape};
use martensite_tkg3d::{
    adaptor3d::{Adaptor3dCurve, Adaptor3dSurface},
    top_abs::ShapeEnum,
};
use martensite_tkgeombase::gprop::GProps;
use martensite_tkmath::{
    geom_abs::{CurveType, SurfaceType},
    gp::{Axis2, Direction3, Point3},
};
use martensite_tkprim::brep_prim_api::BRepPrimAPIMakeCylinder;
use martensite_tktopalgo::{
    brep_builder_api::BRepBuilderAPIMakeShape, brep_check::BRepCheckAnalyzer, brep_gprop::BRepGProp,
};

/// Build a certified Freeform Cylinder as a rounded solid (when capped) or open shell (when uncapped).
pub(super) fn build_freeform_cylinder(spec: &ResolvedFreeformCylinder) -> Result<Shape, String> {
    let raw_cyl = make_raw_cylinder(spec)?;
    if !spec.capped {
        let open_shell = extract_lateral_cylinder_shell(&raw_cyl)?;
        let oriented = super::orient_to_plane(&open_shell, &spec.plane, spec.center_cm)?;
        let shell = ensure_shell_shape(oriented)?;
        validate_freeform_surface(&shell)?;
        return Ok(shell);
    }
    let min_dim = (spec.radius_cm * 2.0).min(spec.height_cm).max(1.0e-4);
    let rounded =
        round_cylinder_cap_edges(&raw_cyl, (min_dim * 0.14).clamp(1.0e-4, min_dim * 0.25))?;
    let oriented = super::orient_to_plane(&rounded, &spec.plane, spec.center_cm)?;
    super::validate_freeform_solid(&oriented, "freeform cylinder")?;
    Ok(oriented)
}

fn make_raw_cylinder(spec: &ResolvedFreeformCylinder) -> Result<Shape, String> {
    let z0 = match spec.direction {
        FreeformCylinderDirection::OneSide => 0.0,
        FreeformCylinderDirection::Symmetric => -spec.height_cm * 0.5,
    };
    let dir = Direction3::new(0.0, 0.0, 1.0).map_err(|c| format!("cylinder z dir: {c}"))?;
    let axis =
        Axis2::new(Point3::new(0.0, 0.0, z0), dir).map_err(|c| format!("cylinder axis: {c}"))?;
    let mut cyl_maker = BRepPrimAPIMakeCylinder::with_axes(axis, spec.radius_cm, spec.height_cm);
    cyl_maker
        .shape()
        .cloned()
        .map_err(|c| format!("freeform cylinder shape: {c}"))
}

fn extract_lateral_cylinder_shell(raw_cyl: &Shape) -> Result<Shape, String> {
    let lateral_face = find_cylindrical_face(raw_cyl)?
        .ok_or_else(|| "freeform cylinder: expected a cylindrical lateral face".to_string())?;
    let builder = BRepBuilder::default();
    let mut shell = Shell::default();
    builder.make_shell(&mut shell);
    let mut shell_shape = shell.to_shape().clone();
    builder
        .add(&mut shell_shape, &lateral_face)
        .map_err(|c| format!("freeform cylinder shell add: {c}"))?;
    Ok(shell_shape)
}

fn find_cylindrical_face(raw_cyl: &Shape) -> Result<Option<Shape>, String> {
    let mut exp = Explorer::new(raw_cyl, ShapeEnum::Face, ShapeEnum::Shape)
        .map_err(|c| format!("freeform cylinder face explorer: {c}"))?;
    while exp.more() {
        let face_shape = exp.current();
        let native =
            topods::face(face_shape).map_err(|c| format!("freeform cylinder face cast: {c}"))?;
        let adaptor = BRepAdaptorSurface::with_face(&native, false)
            .map_err(|c| format!("freeform cylinder face adaptor: {c}"))?;
        if matches!(adaptor.get_type(), Ok(SurfaceType::Cylinder)) {
            return Ok(Some(face_shape.clone()));
        }
        exp.next()
            .map_err(|c| format!("freeform cylinder face next: {c}"))?;
    }
    Ok(None)
}

fn ensure_shell_shape(shape: Shape) -> Result<Shape, String> {
    if matches!(shape.shape_type(), Ok(ShapeEnum::Shell)) {
        return Ok(shape);
    }
    let builder = BRepBuilder::default();
    let mut shell = Shell::default();
    builder.make_shell(&mut shell);
    let mut shell_shape = shell.to_shape().clone();
    let mut explorer = Explorer::new(&shape, ShapeEnum::Face, ShapeEnum::Shape)
        .map_err(|cause| format!("freeform cylinder shell explorer: {cause}"))?;
    while explorer.more() {
        builder
            .add(&mut shell_shape, explorer.current())
            .map_err(|cause| format!("freeform cylinder shell rebuild: {cause}"))?;
        explorer
            .next()
            .map_err(|cause| format!("freeform cylinder shell next: {cause}"))?;
    }
    Ok(shell_shape)
}

fn round_cylinder_cap_edges(raw_cyl: &Shape, radius: f64) -> Result<Shape, String> {
    let mut fillet = BRepFilletAPIMakeFillet::new(raw_cyl, FilletShape::Rational)
        .map_err(|c| format!("freeform cylinder fillet init: {c}"))?;
    if add_circle_cap_edges(&mut fillet, raw_cyl, radius)? == 0 {
        return Ok(raw_cyl.clone());
    }
    fillet
        .build(&ProgressRange::default())
        .map_err(|c| format!("freeform cylinder fillet build: {c}"))?;
    if !fillet.is_done() {
        return Err("freeform cylinder fillet: expected completed rounded solid".into());
    }
    fillet
        .shape()
        .cloned()
        .map_err(|c| format!("freeform cylinder fillet shape: {c}"))
}

fn add_circle_cap_edges(
    fillet: &mut BRepFilletAPIMakeFillet,
    raw_cyl: &Shape,
    radius: f64,
) -> Result<usize, String> {
    let mut exp = Explorer::new(raw_cyl, ShapeEnum::Edge, ShapeEnum::Shape)
        .map_err(|c| format!("freeform cylinder edge explorer: {c}"))?;
    let mut added = 0;
    while exp.more() {
        let edge =
            topods::edge(exp.current()).map_err(|c| format!("freeform cylinder edge cast: {c}"))?;
        added += usize::from(try_add_circle_edge(fillet, &edge, radius)?);
        exp.next()
            .map_err(|c| format!("freeform cylinder edge next: {c}"))?;
    }
    Ok(added)
}

fn try_add_circle_edge(
    fillet: &mut BRepFilletAPIMakeFillet,
    edge: &martensite_tkbrep::topods::Edge,
    radius: f64,
) -> Result<bool, String> {
    if !is_circle_edge(edge) {
        return Ok(false);
    }
    fillet
        .add_with_radius(radius, edge)
        .map_err(|c| format!("freeform cylinder fillet edge: {c}"))?;
    Ok(true)
}

fn is_circle_edge(edge: &martensite_tkbrep::topods::Edge) -> bool {
    BRepAdaptorCurve::with_edge(edge)
        .ok()
        .is_some_and(|curve| matches!(curve.get_type(), Ok(CurveType::Circle)))
}

fn validate_freeform_surface(shape: &Shape) -> Result<(), String> {
    let valid = BRepCheckAnalyzer::new(shape, true, false, false)
        .and_then(|analyzer| analyzer.is_valid())
        .map_err(|cause| format!("freeform cylinder surface check: {cause}"))?;
    if !valid {
        return Err(
            "freeform cylinder surface: BRepCheckAnalyzer reported invalid topology".into(),
        );
    }
    let mut props = GProps::default();
    BRepGProp::surface_properties(shape, &mut props, false, false)
        .map_err(|cause| format!("freeform cylinder surface area: {cause}"))?;
    let area = props.mass();
    if !area.is_finite() || area <= crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
        return Err(format!(
            "freeform cylinder surface area {area}: expected positive finite area"
        ));
    }
    Ok(())
}
