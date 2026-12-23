// SPDX-License-Identifier: GPL-2.0-only
//! Certified STL inspection and Martensite shape import.
use crate::feature::{
    FeatureId,
    imported_model::{ImportedFileKind, ResolvedImportedModel},
    part::PartFeatureFailure,
};
use crate::kernel::{
    BlendNamedTopology, CertifiedNamedSolidEvaluator, EvaluationFailure, EvaluationFailureKind,
    NamedSolid,
    step_bodies::read_step_shape,
    stl_shape::{read_scaled_stl, read_stl_mesh},
};
use martensite_tkbrep::topods::Shape;
use martensite_tkmath::gp::{Point3, Transform3};
use martensite_tktopalgo::brep_builder_api::{BRepBuilderAPIMakeShape, BRepBuilderAPITransform};
use std::path::Path;

const SCALE_EPSILON: f64 = 1e-12;

/// Summary extracted from an STL file before or during import.
#[derive(Clone, Debug, PartialEq)]
pub struct StlInspection {
    pub solid_name: String,
    pub triangle_count: usize,
    pub bounding_box: [f64; 3],
}

/// Inspect an ASCII or binary STL file via Martensite `RwStl`.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "#4308: the parity check decides the command that needs it"
    )
)]
pub fn inspect_stl(path: &Path) -> Result<StlInspection, String> {
    let path_str = path
        .to_str()
        .ok_or_else(|| format!("STL path {path:?}: expected valid UTF-8"))?;
    let mesh = read_stl_mesh(path)?;
    let Some(triangulation) = mesh.get() else {
        return Err(format!("STL read {path_str:?}: expected non-empty mesh"));
    };
    let nodes = triangulation.nb_nodes();
    let triangles = triangulation.nb_triangles();
    if nodes <= 0 || triangles <= 0 {
        return Err(format!(
            "STL read {path_str:?}: expected triangles (found {triangles})"
        ));
    }
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for idx in 1..=nodes {
        let p = triangulation
            .node(idx)
            .map_err(|cause| format!("STL node {idx}: {cause}"))?;
        let coords = [p.x(), p.y(), p.z()];
        for axis in 0..3 {
            min[axis] = min[axis].min(coords[axis]);
            max[axis] = max[axis].max(coords[axis]);
        }
    }
    let bounding_box = std::array::from_fn(|axis| (max[axis] - min[axis]).max(0.0));
    let solid_name = parse_ascii_stl_name(path).unwrap_or_else(|| {
        path.file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("ImportedSTL")
            .to_owned()
    });
    Ok(StlInspection {
        solid_name,
        triangle_count: usize::try_from(triangles).unwrap_or(0),
        bounding_box,
    })
}

impl CertifiedNamedSolidEvaluator<'_> {
    pub(crate) fn evaluate_named_imported_model(
        &mut self,
        feature: FeatureId,
        input: ResolvedImportedModel,
    ) -> Result<NamedSolid, PartFeatureFailure<EvaluationFailure>> {
        let failure = |kind, msg| {
            crate::kernel::prism::named::solid::eval_helpers::prism_failure_kind(feature, kind, msg)
        };
        let path = Path::new(&input.source_path);
        let shape = match input.file_kind {
            ImportedFileKind::Stl => read_scaled_stl(path, input.unit_scale),
            ImportedFileKind::Step => {
                read_step_shape(path).and_then(|raw| scale_exchange_shape(&raw, input.unit_scale))
            }
        }
        .map_err(|msg| failure(EvaluationFailureKind::InvalidResult, msg))?;
        let topology =
            BlendNamedTopology::from_derived(self.history, self.document, feature, shape, None)
                .map_err(|cause| {
                    failure(
                        EvaluationFailureKind::InvalidReference,
                        format!("import topology: {cause}"),
                    )
                })?;
        Ok(NamedSolid::Derived(Box::new(topology)))
    }
}

/// Scale a copy of `shape` between the model unit and the unit of an exchange file.
pub(super) fn scale_exchange_shape(shape: &Shape, scale: f64) -> Result<Shape, String> {
    if (scale - 1.0).abs() <= SCALE_EPSILON {
        return Ok(shape.clone());
    }
    let mut trsf = Transform3::default();
    trsf.set_scale(Point3::default(), scale)
        .map_err(|cause| cause.to_string())?;
    let mut scaled = BRepBuilderAPITransform::with_shape(shape, trsf, true, false)
        .map_err(|cause| cause.to_string())?;
    Ok(scaled.shape().map_err(|cause| cause.to_string())?.clone())
}

fn parse_ascii_stl_name(path: &Path) -> Option<String> {
    let content = std::fs::read_to_string(path).ok()?;
    let first = content.lines().next()?.trim();
    let rest = first.strip_prefix("solid")?.trim();
    (!rest.is_empty()).then(|| rest.to_owned())
}
