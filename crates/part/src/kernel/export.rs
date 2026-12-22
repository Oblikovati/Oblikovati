// SPDX-License-Identifier: GPL-2.0-only
//! STEP, IGES, STL, and OBJ encoding of certified shapes. STEP and IGES carry the exact B-rep;
//! STL and OBJ are tessellated.
use super::{checked_shape::kernel_parallel_enabled, import::scale_exchange_shape};
use martensite_tkbrep::{
    brep::BRepBuilder,
    topods::{Compound, Shape},
};
use martensite_tkdeiges::iges_control::IgesControlWriter;
use martensite_tkdestep::{
    de_step::{DeStepParameters, DeStepWriteModeStepSchema, StepControlStepModelType},
    step_control::StepControlWriter,
};
use martensite_tkdestl::stl_api::StlApiWriter;
use martensite_tkernel::{message::ProgressRange, standard::Failure};
use martensite_tkmesh::brep_mesh::{BRepMeshDiscretRoot, BRepMeshIncrementalMesh};
use martensite_tkxsbase::if_select::IFSelectReturnStatus;

#[cfg(not(target_arch = "wasm32"))]
mod obj;
#[cfg(target_arch = "wasm32")]
#[path = "export/obj_web.rs"]
mod obj;

/// The kernel models in centimetres; exchange files are written in millimetres.
const MILLIMETRES_PER_MODEL_UNIT: f64 = 10.0;
const BINARY_STL_COUNT: std::ops::Range<usize> = 80..84;

/// The schema of a STEP file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StepSchema {
    Ap203,
    #[default]
    Ap214,
    Ap242,
}

/// The largest distance (mm) and angle (degrees) between a facet and its curved face.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FacetLimits {
    pub chord_mm: f64,
    pub angle_degrees: f64,
}

/// One file format with its translator settings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ExportFormat {
    Step {
        schema: StepSchema,
    },
    /// `solids` writes B-rep solids (IGES 5.3); without it, each face is a trimmed surface.
    Iges {
        solids: bool,
    },
    Stl {
        ascii: bool,
        limits: FacetLimits,
    },
    Obj {
        limits: FacetLimits,
    },
}

/// The complete contents of one exported file; the triangle count of an exact format is zero.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EncodedShapes {
    pub bytes: Vec<u8>,
    pub triangle_count: usize,
}

/// Encode `shapes` as one file; `product` names the STEP product.
pub(crate) fn encode_shapes(
    shapes: &[&Shape],
    format: ExportFormat,
    product: &str,
) -> Result<EncodedShapes, String> {
    let joined = join_shapes(shapes)?;
    let model = scale_exchange_shape(&joined, MILLIMETRES_PER_MODEL_UNIT)?;
    match format {
        ExportFormat::Step { schema } => encode_step(&model, schema, product),
        ExportFormat::Iges { solids } => encode_iges(&model, solids),
        ExportFormat::Stl { ascii, limits } => encode_stl(&model, ascii, limits),
        ExportFormat::Obj { limits } => {
            tessellate(&model, limits)?;
            obj::encode_obj(&model)
        }
    }
}

fn join_shapes(shapes: &[&Shape]) -> Result<Shape, String> {
    if let [single] = shapes {
        return Ok((*single).clone());
    }
    let builder = BRepBuilder::default();
    let mut compound = Compound::default();
    builder.make_compound(&mut compound);
    for shape in shapes {
        builder
            .add(&mut compound, shape)
            .map_err(|cause| format!("export compound: {cause}"))?;
    }
    Ok(compound.into())
}

fn encode_step(shape: &Shape, schema: StepSchema, product: &str) -> Result<EncodedShapes, String> {
    let text = |cause: Failure| format!("STEP export: {cause}");
    let parameters = DeStepParameters {
        write_schema: match schema {
            StepSchema::Ap203 => DeStepWriteModeStepSchema::AP203,
            StepSchema::Ap214 => DeStepWriteModeStepSchema::AP214_IS,
            StepSchema::Ap242 => DeStepWriteModeStepSchema::AP242_DIS,
        },
        write_product_name: product.into(),
        ..DeStepParameters::default()
    };
    let writer = StepControlWriter::new().map_err(text)?;
    let as_is = StepControlStepModelType::AS_IS;
    let status = writer
        .transfer_with(shape, as_is, &parameters, true, &ProgressRange::default())
        .map_err(text)?;
    require_done("transfer", status)?;
    let mut bytes = Vec::new();
    require_done("write", writer.write_stream(&mut bytes).map_err(text)?)?;
    Ok(exact(bytes))
}

fn require_done(step: &str, status: IFSelectReturnStatus) -> Result<(), String> {
    if status == IFSelectReturnStatus::RetDone {
        return Ok(());
    }
    Err(format!(
        "STEP {step} returned {status:?}: expected RetDone for every body"
    ))
}

fn encode_iges(shape: &Shape, solids: bool) -> Result<EncodedShapes, String> {
    let text = |cause: Failure| format!("IGES export: {cause}");
    let mut writer = IgesControlWriter::with_unit(b"MM", i32::from(solids)).map_err(text)?;
    let added = writer.add_shape(shape, &ProgressRange::default());
    let mut bytes = Vec::new();
    if !added.map_err(text)? || !writer.write_stream(&mut bytes, false).map_err(text)? {
        return Err("IGES export: expected at least one entity for the bodies".into());
    }
    Ok(exact(bytes))
}

fn encode_stl(shape: &Shape, ascii: bool, limits: FacetLimits) -> Result<EncodedShapes, String> {
    let text = |cause: Failure| format!("STL export: {cause}");
    tessellate(shape, limits)?;
    let mut writer = StlApiWriter::new();
    *writer.ascii_mode() = ascii;
    let mut bytes = Vec::new();
    if !(writer.write_stream(shape, &mut bytes, &ProgressRange::default())).map_err(text)? {
        return Err("STL export: expected at least one triangle for the bodies".into());
    }
    Ok(EncodedShapes {
        triangle_count: stl_triangle_count(&bytes, ascii)?,
        bytes,
    })
}

/// Store the triangles of each face on `shape`, for the mesh formats.
fn tessellate(shape: &Shape, limits: FacetLimits) -> Result<(), String> {
    let angle = limits.angle_degrees.to_radians();
    let parallel = kernel_parallel_enabled();
    let mesher =
        BRepMeshIncrementalMesh::with_shape(shape, limits.chord_mm, false, angle, parallel)
            .map_err(|cause| format!("export mesh: {cause}"))?;
    if mesher.is_done() && mesher.get_status_flags() == 0 {
        return Ok(());
    }
    Err(format!(
        "export mesh done={}, flags={}: expected each face to have triangles",
        mesher.is_done(),
        mesher.get_status_flags()
    ))
}

fn stl_triangle_count(bytes: &[u8], ascii: bool) -> Result<usize, String> {
    if ascii {
        let needle = b"endfacet";
        return Ok(bytes.windows(needle.len()).filter(|w| w == needle).count());
    }
    let count = bytes
        .get(BINARY_STL_COUNT)
        .and_then(|raw| raw.try_into().ok());
    count
        .map(|raw| u32::from_le_bytes(raw) as usize)
        .ok_or_else(|| {
            format!(
                "STL export: {} bytes, expected an 84-byte header",
                bytes.len()
            )
        })
}

fn exact(bytes: Vec<u8>) -> EncodedShapes {
    EncodedShapes {
        bytes,
        triangle_count: 0,
    }
}
