// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of Surface Primitive.
use super::{
    super::source_args::SourceArgs, HISTORY, KIND_PRIMITIVE, NO_POLES, PrimitiveShape, SHAPES,
    SPHERE_TYPES,
};
use crate::{
    feature::{
        non_parametric_base::{NonParametricBaseDefinition, NonParametricBaseOutputType},
        surfacing_feature::{SurfacingInputRefs, SurfacingOperation as Op},
    },
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, NO_ARGS},
        feature_args::flag_arg,
        spec::prelude::*,
        wire_surfacing_refs::finalize_with_refs,
    },
    tolerances::DIRECTION_TOL,
    vec3,
};
use serde_json::Value;

pub(crate) const PRIMITIVE_ARGS: ArgTable = ArgTable {
    text: &[
        "radius",
        "secondRadius",
        "majorRadius",
        "minorRadius",
        "width",
        "depth",
        "height",
        "sweep",
    ],
    boolean: &["capped", HISTORY],
    list: &["position", "axis"],
    choice: &[
        (
            "shape",
            &[
                SHAPES[0].name,
                SHAPES[1].name,
                SHAPES[2].name,
                SHAPES[3].name,
                SHAPES[4].name,
                SHAPES[5].name,
            ],
        ),
        ("sphereType", &[SPHERE_TYPES[0].1, SPHERE_TYPES[1].1]),
    ],
    ..NO_ARGS
};

/// The surfaces of a new plane and of a new cube are bicubic with one span, thus their control
/// points can change the shape (#4405). A file from before has no degree, and stays bilinear.
const FLAT_DEGREE: Option<usize> = Some(3);
const ONE_SPAN: Option<usize> = Some(1);

fn named_shape(source: SourceArgs<'_>) -> Result<&'static PrimitiveShape, DomainError> {
    let given = source.required("shape")?;
    let names = SHAPES.each_ref().map(|shape| shape.name);
    let shape = SHAPES.iter().find(|shape| shape.name == given);
    let label = format!("{} {given:?}", source.label("shape"));
    shape.ok_or_else(|| wire_err(label, format!("one of {names:?}")))
}

fn primitive_operation(
    doc: &PartDocument,
    source: SourceArgs<'_>,
    name: &str,
) -> Result<Op, DomainError> {
    let inputs = Inputs {
        doc,
        source,
        position: source.vector("position")?.unwrap_or_default(),
        axis: unit_axis(source)?,
    };
    inputs.operation(name)
}

/// Make a primitive. The position is the center; for a cylinder and a cone it is that of the base.
pub(crate) fn add_primitive(
    doc: &mut PartDocument,
    _: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let source = SourceArgs {
        args,
        kind: KIND_PRIMITIVE,
    };
    let shape = named_shape(source)?;
    source.only(&[shape.args, &["shape", "position", HISTORY]].concat())?;
    let op = primitive_operation(doc, source, shape.name)?;
    if flag_arg(args, HISTORY, KIND_PRIMITIVE)? {
        return finalize_with_refs(doc, KIND_PRIMITIVE, op, SurfacingInputRefs::default());
    }
    let base = base_of(&op).map_err(|cause| wire_err(KIND_PRIMITIVE, cause))?;
    let definition = PartFeatureDefinition::NonParametricBase(Box::new(base));
    Ok((op.default_feature_prefix().to_owned(), definition))
}

/// The surfaces without the sizes that made them. A primitive is a start for the work with the
/// control points, thus it has no history unless the user asks for it (#4405).
fn base_of(op: &Op) -> Result<NonParametricBaseDefinition, String> {
    let body = op.build_body_model()?;
    NonParametricBaseDefinition::new(body, NonParametricBaseOutputType::Surface)
        .map_err(|cause| cause.to_string())
}

fn unit_axis(source: SourceArgs<'_>) -> Result<[f64; 3], DomainError> {
    let axis = source.vector("axis")?.unwrap_or([0.0, 0.0, 1.0]);
    let label = || format!("{} {axis:?}", source.label("axis"));
    vec3::normalize(axis, DIRECTION_TOL).ok_or_else(|| wire_err(label(), "a direction"))
}

struct Inputs<'a> {
    doc: &'a PartDocument,
    source: SourceArgs<'a>,
    position: [f64; 3],
    axis: [f64; 3],
}

impl Inputs<'_> {
    fn length(&self, key: &str) -> Result<f64, DomainError> {
        self.source.length(self.doc, key)
    }

    /// The sweep in degrees; a full turn is absent, and the surface then closes.
    fn sweep(&self) -> Result<Option<f64>, DomainError> {
        let raw = self.source.text("sweep").unwrap_or_default();
        let label = self.source.label("sweep");
        let sweep = eval_angle_expr_rad(self.doc, raw, &label, 360.0)?.to_degrees();
        Ok(Some(sweep).filter(|sweep| *sweep != 360.0))
    }

    /// The two flat ends of a cylinder or a cone.
    fn caps(&self) -> Result<Option<u8>, DomainError> {
        let capped = flag_arg(self.source.args, "capped", self.source.kind)?;
        Ok(capped.then_some(2))
    }

    fn operation(&self, shape: &str) -> Result<Op, DomainError> {
        match shape {
            "plane" => self.plane(),
            "cube" => self.cube(),
            "cylinder" => self.cylinder(),
            "cone" => self.cone(),
            "sphere" => self.sphere(),
            _ => self.torus(),
        }
    }

    fn sphere(&self) -> Result<Op, DomainError> {
        let kind = self.source.choice_or_first("sphereType", &SPHERE_TYPES)?;
        let no_poles = kind == NO_POLES;
        if no_poles {
            // The six patches are a closed shell, thus it has no sweep.
            self.source
                .only(&["shape", "position", "sphereType", "radius", HISTORY])?;
        }
        Ok(Op::PrimitiveSphere {
            center: self.position,
            radius: self.length("radius")?,
            degree: None,
            spans: None,
            sweep: self.sweep()?,
            no_poles,
        })
    }

    fn plane(&self) -> Result<Op, DomainError> {
        let (u_axis, v_axis) = plane_sides(self.axis);
        let (width, height) = (self.length("width")?, self.length("depth")?);
        let half = |axis: usize| 0.5 * (width * u_axis[axis] + height * v_axis[axis]);
        Ok(Op::PrimitivePlane {
            origin: [0, 1, 2].map(|axis| self.position[axis] - half(axis)),
            u_axis,
            v_axis,
            width,
            height,
            degree: FLAT_DEGREE,
            spans: ONE_SPAN,
        })
    }

    fn cube(&self) -> Result<Op, DomainError> {
        let (size_x, size_y) = (self.length("width")?, self.length("depth")?);
        let size_z = self.length("height")?;
        let sizes = [size_x, size_y, size_z];
        Ok(Op::PrimitiveCube {
            origin: [0, 1, 2].map(|axis| self.position[axis] - 0.5 * sizes[axis]),
            size_x,
            size_y,
            size_z,
            degree: FLAT_DEGREE,
            spans: ONE_SPAN,
        })
    }

    fn cylinder(&self) -> Result<Op, DomainError> {
        Ok(Op::PrimitiveCylinder {
            origin: self.position,
            axis: self.axis,
            radius: self.length("radius")?,
            height: self.length("height")?,
            degree: None,
            spans: None,
            sweep: self.sweep()?,
            caps: self.caps()?,
        })
    }

    fn cone(&self) -> Result<Op, DomainError> {
        Ok(Op::PrimitiveCone {
            origin: self.position,
            axis: self.axis,
            bottom_radius: self.length("radius")?,
            top_radius: self.length("secondRadius")?,
            height: self.length("height")?,
            degree: None,
            spans: None,
            sweep: self.sweep()?,
            caps: self.caps()?,
        })
    }

    fn torus(&self) -> Result<Op, DomainError> {
        Ok(Op::PrimitiveTorus {
            center: self.position,
            axis: self.axis,
            major_radius: self.length("majorRadius")?,
            minor_radius: self.length("minorRadius")?,
            degree: None,
            spans: None,
            sweep: self.sweep()?,
        })
    }
}

/// The directions of the width and the depth: the width is along X when the normal permits it.
fn plane_sides(normal: [f64; 3]) -> ([f64; 3], [f64; 3]) {
    let along = |side: [f64; 3]| {
        let height = vec3::dot(side, normal);
        let flat = [0, 1, 2].map(|axis| side[axis] - height * normal[axis]);
        vec3::normalize(flat, DIRECTION_TOL)
    };
    let width = along([1.0, 0.0, 0.0]).or_else(|| along([0.0, 1.0, 0.0]));
    let width = width.unwrap_or([0.0, 1.0, 0.0]);
    (width, vec3::cross(normal, width))
}
