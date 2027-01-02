// SPDX-License-Identifier: GPL-2.0-only
//! Files of certified shapes. STEP and IGES carry the exact B-rep; STL, OBJ, PLY, 3MF, and glTF
//! are tessellated.
use super::{checked_shape::kernel_parallel_enabled, kernel_messages::report_only_warnings};
use exchange_document::{ExchangeDocument, exchange_document};
use martensite_tkbrep::{
    brep::BRepTool,
    topexp::Explorer,
    topods::{self, Shape},
};
use martensite_tkdeiges::{iges_control::IgesControlWriter, igescaf_control::IgesCafControlWriter};
use martensite_tkdestep::{
    de_step::{DeStepParameters, DeStepWriteModeStepSchema, StepControlStepModelType},
    stepcaf_control::STEPCAFControlWriter,
};
use martensite_tkdestl::stl_api::StlApiWriter;
use martensite_tkernel::{
    message::ProgressRange,
    standard::{Failure, Handle},
};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tklcaf::tdoc_std::TDocStdDocument;
use martensite_tkmath::poly::mesh_purpose;
use martensite_tkmesh::brep_mesh::{BRepMeshDiscretRoot, BRepMeshIncrementalMesh};
use martensite_tkxsbase::if_select::IFSelectReturnStatus;

mod exchange_document;
mod mesh_files;
pub(crate) use exchange_document::{ExportModel, ExportPart, ExportPlacement, product_of};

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
    Ply {
        limits: FacetLimits,
    },
    ThreeMf {
        limits: FacetLimits,
    },
    /// `binary` writes a `.glb` container; without it, `.gltf` JSON with an embedded data URI.
    Gltf {
        binary: bool,
        limits: FacetLimits,
    },
}

/// The complete contents of one exported file; the triangle count of an exact format is zero.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EncodedShapes {
    pub bytes: Vec<u8>,
    pub triangle_count: usize,
}

/// Encode `shapes` as one part with the name `product`.
#[cfg(test)]
pub(crate) fn encode_shapes(
    shapes: &[&Shape],
    format: ExportFormat,
    product: &str,
) -> Result<EncodedShapes, String> {
    let part = ExportPart {
        name: product.into(),
        shapes: shapes.to_vec(),
    };
    let model = ExportModel {
        product,
        parts: vec![part],
        placements: Vec::new(),
    };
    encode_model(&model, format)
}

/// Encode a part, or an assembly with the places and the names of its components, as one file.
pub(crate) fn encode_model(
    model: &ExportModel<'_>,
    format: ExportFormat,
) -> Result<EncodedShapes, String> {
    let exchange = exchange_document(model)?;
    let Some(limits) = format.facet_limits() else {
        return encode_exact(&exchange.document, format).map(exact);
    };
    tessellate(&exchange.shape, limits)?;
    let bytes = encode_mesh_format(&exchange, format)?;
    Ok(EncodedShapes {
        bytes,
        triangle_count: triangle_count(&exchange.shape)?,
    })
}

fn encode_mesh_format(
    exchange: &ExchangeDocument,
    format: ExportFormat,
) -> Result<Vec<u8>, String> {
    match format {
        ExportFormat::Obj { .. } => mesh_files::encode_obj(&exchange.document),
        ExportFormat::Ply { .. } => mesh_files::encode_ply(&exchange.document),
        ExportFormat::ThreeMf { .. } => mesh_files::encode_3mf(&exchange.document),
        ExportFormat::Gltf { binary, .. } => mesh_files::encode_gltf(&exchange.document, binary),
        _ => encode_stl(
            &exchange.shape,
            matches!(format, ExportFormat::Stl { ascii: true, .. }),
        ),
    }
}

impl ExportFormat {
    fn facet_limits(self) -> Option<FacetLimits> {
        match self {
            Self::Step { .. } | Self::Iges { .. } => None,
            Self::Stl { limits, .. }
            | Self::Obj { limits }
            | Self::Ply { limits }
            | Self::ThreeMf { limits }
            | Self::Gltf { limits, .. } => Some(limits),
        }
    }
}

fn encode_exact(
    document: &Handle<TDocStdDocument>,
    format: ExportFormat,
) -> Result<Vec<u8>, String> {
    match format {
        ExportFormat::Step { schema } => encode_step(document, schema),
        _ => encode_iges(
            document,
            matches!(format, ExportFormat::Iges { solids: true }),
        ),
    }
}

fn encode_step(document: &Handle<TDocStdDocument>, schema: StepSchema) -> Result<Vec<u8>, String> {
    report_only_warnings();
    let text = |cause: Failure| format!("STEP export: {cause}");
    let parameters = step_parameters(schema);
    let mut writer = STEPCAFControlWriter::new().map_err(text)?;
    let as_is = StepControlStepModelType::AS_IS;
    let moved = writer.transfer_document_with(
        document,
        &parameters,
        as_is,
        None,
        &ProgressRange::default(),
    );
    if !moved.map_err(text)? {
        return Err("STEP transfer: expected a product for each part".into());
    }
    write_step_bytes(&mut writer)
}

fn step_parameters(schema: StepSchema) -> DeStepParameters {
    DeStepParameters {
        write_schema: match schema {
            StepSchema::Ap203 => DeStepWriteModeStepSchema::AP203,
            StepSchema::Ap214 => DeStepWriteModeStepSchema::AP214_IS,
            StepSchema::Ap242 => DeStepWriteModeStepSchema::AP242_DIS,
        },
        ..DeStepParameters::default()
    }
}

fn write_step_bytes(writer: &mut STEPCAFControlWriter) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    match writer
        .write_stream(&mut bytes)
        .map_err(|cause| format!("STEP export: {cause}"))?
    {
        IFSelectReturnStatus::RetDone => Ok(bytes),
        status => Err(format!("STEP write returned {status:?}: expected RetDone")),
    }
}

fn encode_iges(document: &Handle<TDocStdDocument>, solids: bool) -> Result<Vec<u8>, String> {
    report_only_warnings();
    let text = |cause: Failure| format!("IGES export: {cause}");
    let mut writer = IgesCafControlWriter::new().map_err(text)?;
    *writer.base_mut() = IgesControlWriter::with_unit(b"MM", i32::from(solids)).map_err(text)?;
    let added = writer.transfer_document(document, &ProgressRange::default());
    let mut bytes = Vec::new();
    let is_written = added.map_err(text)?
        && writer
            .base_mut()
            .write_stream(&mut bytes, false)
            .map_err(text)?;
    is_written
        .then_some(bytes)
        .ok_or_else(|| "IGES export: expected at least one entity for the bodies".into())
}

fn encode_stl(shape: &Shape, ascii: bool) -> Result<Vec<u8>, String> {
    let mut writer = StlApiWriter::new();
    *writer.ascii_mode() = ascii;
    let mut bytes = Vec::new();
    let written = writer.write_stream(shape, &mut bytes, &ProgressRange::default());
    match written {
        Ok(true) => Ok(bytes),
        Ok(false) => Err("STL export: expected at least one triangle for the bodies".into()),
        Err(cause) => Err(format!("STL export: {cause}")),
    }
}

/// The triangles of each face at each of its places.
fn triangle_count(shape: &Shape) -> Result<usize, String> {
    let text = |cause: Failure| format!("export triangles: {cause}");
    let mut faces = Explorer::new(shape, ShapeEnum::Face, ShapeEnum::Shape).map_err(text)?;
    let mut total = 0;
    while faces.more() {
        let face = topods::face(faces.current()).map_err(text)?;
        let (mesh, _) = BRepTool::triangulation(&face, mesh_purpose::NONE).map_err(text)?;
        total += mesh.get().map_or(0, |mesh| mesh.nb_triangles() as usize);
        faces.next().map_err(text)?;
    }
    Ok(total)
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

fn exact(bytes: Vec<u8>) -> EncodedShapes {
    EncodedShapes {
        bytes,
        triangle_count: 0,
    }
}
