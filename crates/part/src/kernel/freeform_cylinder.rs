// SPDX-License-Identifier: GPL-2.0-only
//! Certified Part Freeform Cylinder B-rep solid (capped) and surface shell (open) evaluation (#3918).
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
use crate::feature::freeform::{FreeformCylinderDirection, ResolvedFreeformCylinder};

/// Build a certified Freeform Cylinder as a rounded solid (when capped) or open shell (when uncapped).
pub(super) fn build_freeform_cylinder(spec: &ResolvedFreeformCylinder) -> Result<Shape, String> {
    let z0 = match spec.direction {
        FreeformCylinderDirection::OneSide => 0.0,
        FreeformCylinderDirection::Symmetric => -spec.height_cm * 0.5,
    };
    let axis = Axis2::new(
        Point3::new(0.0, 0.0, z0),
        Direction3::new(0.0, 0.0, 1.0).map_err(|cause| format!("cylinder z dir: {cause}"))?,
    )
    .map_err(|cause| format!("cylinder axis: {cause}"))?;
    let mut cyl_maker = BRepPrimAPIMakeCylinder::with_axes(axis, spec.radius_cm, spec.height_cm);
    let raw_cyl = cyl_maker
        .shape()
        .map_err(|cause| format!("freeform cylinder shape: {cause}"))?
        .clone();

    if !spec.capped {
        let open_shell = extract_lateral_cylinder_shell(&raw_cyl)?;
        let oriented = super::orient_to_plane(&open_shell, &spec.plane, spec.center_cm)?;
        let shell = ensure_shell_shape(oriented)?;
        validate_freeform_surface(&shell)?;
        return Ok(shell);
    }

    let min_dim = (spec.radius_cm * 2.0).min(spec.height_cm).max(1.0e-4);
    let fillet_radius = (min_dim * 0.14).clamp(1.0e-4, min_dim * 0.25);
    let rounded = round_cylinder_cap_edges(&raw_cyl, fillet_radius)?;
    let oriented = super::orient_to_plane(&rounded, &spec.plane, spec.center_cm)?;
    super::validate_freeform_solid(&oriented, "freeform cylinder")?;
    Ok(oriented)
}

fn extract_lateral_cylinder_shell(raw_cyl: &Shape) -> Result<Shape, String> {
    let mut explorer = Explorer::new(raw_cyl, ShapeEnum::Face, ShapeEnum::Shape)
        .map_err(|cause| format!("freeform cylinder face explorer: {cause}"))?;
    let mut lateral = None;
    while explorer.more() {
        let face_shape = explorer.current();
        let native = topods::face(face_shape)
            .map_err(|cause| format!("freeform cylinder face cast: {cause}"))?;
        let adaptor = BRepAdaptorSurface::with_face(&native, false)
            .map_err(|cause| format!("freeform cylinder face adaptor: {cause}"))?;
        if matches!(adaptor.get_type(), Ok(SurfaceType::Cylinder)) {
            lateral = Some(face_shape.clone());
            break;
        }
        explorer
            .next()
            .map_err(|cause| format!("freeform cylinder face next: {cause}"))?;
    }
    let Some(lateral_face) = lateral else {
        return Err("freeform cylinder: expected a cylindrical lateral face".into());
    };
    let builder = BRepBuilder::default();
    let mut shell = Shell::default();
    builder.make_shell(&mut shell);
    let mut shell_shape = shell.to_shape().clone();
    builder
        .add(&mut shell_shape, &lateral_face)
        .map_err(|cause| format!("freeform cylinder shell add: {cause}"))?;
    Ok(shell_shape)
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
        .map_err(|cause| format!("freeform cylinder fillet init: {cause}"))?;
    let mut explorer = Explorer::new(raw_cyl, ShapeEnum::Edge, ShapeEnum::Shape)
        .map_err(|cause| format!("freeform cylinder edge explorer: {cause}"))?;
    let mut added = 0usize;
    while explorer.more() {
        let edge_shape = explorer.current();
        let edge = topods::edge(edge_shape)
            .map_err(|cause| format!("freeform cylinder edge cast: {cause}"))?;
        if let Ok(curve) = BRepAdaptorCurve::with_edge(&edge)
            && matches!(curve.get_type(), Ok(CurveType::Circle))
        {
            fillet
                .add_with_radius(radius, &edge)
                .map_err(|cause| format!("freeform cylinder fillet edge: {cause}"))?;
            added += 1;
        }
        explorer
            .next()
            .map_err(|cause| format!("freeform cylinder edge next: {cause}"))?;
    }
    if added == 0 {
        return Ok(raw_cyl.clone());
    }
    fillet
        .build(&ProgressRange::default())
        .map_err(|cause| format!("freeform cylinder fillet build: {cause}"))?;
    if !fillet.is_done() {
        return Err("freeform cylinder fillet: expected completed rounded solid".into());
    }
    Ok(fillet
        .shape()
        .map_err(|cause| format!("freeform cylinder fillet shape: {cause}"))?
        .clone())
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
