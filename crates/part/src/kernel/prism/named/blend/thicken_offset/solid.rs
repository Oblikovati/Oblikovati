// SPDX-License-Identifier: GPL-2.0-only
//! Single-face thick solid, planar prism, and solid fusion helpers for Thicken/Offset (#3918).
use super::super::thicken_offset_chain::{
    ensure_positive_solid, planar_outward_normal, translate_shape,
};
use crate::feature::thicken_offset::ThickenDirection;
use martensite_tkbo::{bop_algo::Operation, brep_algo_api::BRepAlgoAPIBooleanOperation};
use martensite_tkbrep::topods::{Builder, Shape, Shell};
use martensite_tkernel::ncollection::List;
use martensite_tkmath::gp::Vector3;
use martensite_tkoffset::brep_offset::BRepOffsetMakeSimpleOffset;
use martensite_tkprim::brep_prim_api::BRepPrimAPIMakePrism;
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeShape;

pub(super) fn build_thickened_solids(
    faces: &[Shape],
    (distance, direction, embed_for_join, approx_tol): (f64, ThickenDirection, bool, Option<f64>),
) -> Result<Vec<Shape>, String> {
    faces
        .iter()
        .map(|f| build_single_face_thick_solid(f, distance, direction, embed_for_join, approx_tol))
        .collect()
}

pub(super) fn simple_offset_shape(
    shape: &Shape,
    offset: f64,
    approx_tol: Option<f64>,
    build_solid: bool,
    label: &str,
) -> Result<Shape, String> {
    let mut maker = BRepOffsetMakeSimpleOffset::with_shape(shape, offset);
    maker.set_build_solid_flag(build_solid);
    if let Some(tol) = approx_tol {
        maker.set_tolerance(tol);
    }
    maker.perform().map_err(|c| format!("{label}: {c}"))?;
    if !maker.is_done() {
        return Err(format!("{label}: simple offset did not complete"));
    }
    Ok(maker.result_shape().clone())
}

pub(super) fn merge_tool_solids(solids: &[Shape]) -> Result<Shape, String> {
    let Some((first, rest)) = solids.split_first() else {
        return Err("thicken: expected at least one solid tool".into());
    };
    let mut current = first.clone();
    for next in rest {
        current = fuse_two_solids(
            current,
            next.clone(),
            "thicken merge",
            "thicken multi-face merge failed",
        )?;
    }
    Ok(current)
}

pub(super) fn fuse_two_solids(
    base: Shape,
    tool: Shape,
    label: &str,
    err_msg: &str,
) -> Result<Shape, String> {
    let mut boolean = BRepAlgoAPIBooleanOperation::new();
    let (mut args, mut tools) = (List::default(), List::default());
    args.append(base);
    tools.append(tool);
    boolean.set_arguments(&args);
    boolean.set_tools(&tools);
    boolean.set_operation(Operation::Fuse);
    boolean.build().map_err(|c| c.to_string())?;
    if !boolean.is_done() || boolean.has_errors() {
        return Err(err_msg.into());
    }
    ensure_positive_solid(boolean.shape().clone(), label)
}

fn build_single_face_thick_solid(
    face: &Shape,
    distance: f64,
    direction: ThickenDirection,
    embed_for_join: bool,
    approx_tol: Option<f64>,
) -> Result<Shape, String> {
    if let Some(normal) = planar_outward_normal(face)? {
        return build_planar_prism_solid(face, normal, distance, direction);
    }
    let shell_shape = single_face_shell(face)?;
    let (base_shell, signed_offset) =
        prepare_thick_base(shell_shape, distance, direction, embed_for_join, approx_tol)?;
    run_simple_thick_solid(&base_shell, signed_offset, approx_tol)
}

fn single_face_shell(face: &Shape) -> Result<Shape, String> {
    let mut shell = Shell::default();
    Builder.make_shell(&mut shell);
    let mut shell_shape = shell.into_shape();
    Builder
        .add(&mut shell_shape, face)
        .map_err(|c| c.to_string())?;
    Ok(shell_shape)
}

fn prepare_thick_base(
    shell_shape: Shape,
    distance: f64,
    direction: ThickenDirection,
    embed_for_join: bool,
    approx_tol: Option<f64>,
) -> Result<(Shape, f64), String> {
    match direction {
        ThickenDirection::Positive if embed_for_join => {
            embed_join_shell(shell_shape, distance, approx_tol)
        }
        ThickenDirection::Positive => Ok((shell_shape, distance)),
        ThickenDirection::Negative => Ok((shell_shape, -distance)),
        ThickenDirection::Symmetric => symmetric_thick_base(&shell_shape, distance, approx_tol),
    }
}

fn symmetric_thick_base(
    shell_shape: &Shape,
    distance: f64,
    approx_tol: Option<f64>,
) -> Result<(Shape, f64), String> {
    let shifted = simple_offset_shape(
        shell_shape,
        -0.5 * distance,
        approx_tol,
        false,
        "thicken symmetric shift",
    )?;
    Ok((shifted, distance))
}

fn embed_join_shell(
    shell_shape: Shape,
    distance: f64,
    approx_tol: Option<f64>,
) -> Result<(Shape, f64), String> {
    let embed = (distance * 0.2).min(0.02);
    let mut shift = BRepOffsetMakeSimpleOffset::with_shape(&shell_shape, -embed);
    if let Some(tol) = approx_tol {
        shift.set_tolerance(tol);
    }
    shift
        .perform()
        .map_err(|c| format!("thicken join embed shift: {c}"))?;
    if shift.is_done() {
        Ok((shift.result_shape().clone(), distance + embed))
    } else {
        Ok((shell_shape, distance))
    }
}

fn run_simple_thick_solid(
    base_shell: &Shape,
    signed_offset: f64,
    approx_tol: Option<f64>,
) -> Result<Shape, String> {
    let label = format!("thicken solid {signed_offset}");
    let result = simple_offset_shape(base_shell, signed_offset, approx_tol, true, &label)?;
    ensure_positive_solid(result, "thicken solid")
}

fn build_planar_prism_solid(
    face: &Shape,
    normal: [f64; 3],
    distance: f64,
    direction: ThickenDirection,
) -> Result<Shape, String> {
    let (start_face, vec) = planar_prism_start_and_vec(face, normal, distance, direction)?;
    let mut prism = BRepPrimAPIMakePrism::new(&start_face, vec, true, true)
        .map_err(|cause| cause.to_string())?;
    let shape = prism.shape().map_err(|cause| cause.to_string())?.clone();
    ensure_positive_solid(shape, "thicken planar prism")
}

fn planar_prism_start_and_vec(
    face: &Shape,
    n: [f64; 3],
    d: f64,
    direction: ThickenDirection,
) -> Result<(Shape, Vector3), String> {
    let pos = Vector3::new(n[0] * d, n[1] * d, n[2] * d);
    match direction {
        ThickenDirection::Positive => Ok((face.clone(), pos)),
        ThickenDirection::Negative => {
            Ok((face.clone(), Vector3::new(-n[0] * d, -n[1] * d, -n[2] * d)))
        }
        ThickenDirection::Symmetric => {
            let shift = [-0.5 * d * n[0], -0.5 * d * n[1], -0.5 * d * n[2]];
            Ok((translate_shape(face, shift)?, pos))
        }
    }
}
