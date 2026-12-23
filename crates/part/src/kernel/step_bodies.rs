// SPDX-License-Identifier: GPL-2.0-only
//! The solids and the free shells of a STEP file, with the names that the file gives them.
use martensite_tkbrep::{topexp::Explorer, topods::Shape};
use martensite_tkdestep::{
    StepEntityBase, step_control::StepControlReader, step_data::StepDataStepModel,
    step_repr::StepReprRepresentationItem, step_shape::StepShapeShellBasedSurfaceModel,
};
use martensite_tkernel::{
    message::ProgressRange,
    standard::{Handle, Transient},
};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkxsbase::{
    if_select::IFSelectReturnStatus, interface::InterfaceModelEntities,
    xs_control::XSControlReaderOps,
};
use std::path::Path;

/// Summary extracted from a STEP file before or during import.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepInspection {
    pub solid_names: Vec<String>,
    /// Shells that bound no solid; each one is a surface.
    pub shell_names: Vec<String>,
}

/// Read a STEP file and name its solids and its free shells.
/// Example: `inspect_step(Path::new("part.step"))?.solid_names`.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "#4308: the parity check decides the command that needs it"
    )
)]
pub fn inspect_step(path: &Path) -> Result<StepInspection, String> {
    let (reader, shape) = read_step(path)?;
    let (solids, shells) = count_bodies(&shape)?;
    let model = reader.step_model().map_err(|cause| cause.to_string())?;
    let model = model.get().ok_or("STEP model: expected a read file")?;
    Ok(StepInspection {
        solid_names: names_or_default(solid_names(model), solids, "Solid"),
        shell_names: names_or_default(shell_names(model), shells, "Srf"),
    })
}

/// Read all roots of a STEP file as one shape with a solid or a shell.
/// Example: `read_step_shape(Path::new("part.step"))?`.
pub(crate) fn read_step_shape(path: &Path) -> Result<Shape, String> {
    read_step(path).map(|(_, shape)| shape)
}

fn read_step(path: &Path) -> Result<(StepControlReader, Shape), String> {
    let path_str = path
        .to_str()
        .ok_or_else(|| format!("STEP path {path:?}: expected valid UTF-8"))?;
    let mut reader =
        StepControlReader::new().map_err(|cause| format!("STEP reader init: {cause}"))?;
    let status = reader
        .read_file(path_str)
        .map_err(|cause| format!("STEP read {path_str:?}: {cause}"))?;
    if status != IFSelectReturnStatus::RetDone {
        return Err(format!("STEP read {path_str:?}: returned {status:?}"));
    }
    reader
        .transfer_roots(&ProgressRange::default())
        .map_err(|cause| format!("STEP transfer {path_str:?}: {cause}"))?;
    let shape = reader.xs_reader().one_shape();
    if shape.is_null() {
        return Err(format!("STEP transfer {path_str:?}: produced no shape"));
    }
    // A part holds bodies. A file of only wires or points once gave a body without a face (#4377).
    if count_bodies(&shape)? == (0, 0) {
        return Err(format!(
            "STEP read {path_str:?}: expected a solid or a surface shell"
        ));
    }
    Ok((reader, shape))
}

/// The solids, and the shells that are not the boundary of a solid.
fn count_bodies(shape: &Shape) -> Result<(usize, usize), String> {
    let count = |kind, avoid| {
        Explorer::new(shape, kind, avoid)
            .map(Iterator::count)
            .map_err(|cause| format!("STEP {kind:?} traversal: {cause}"))
    };
    Ok((
        count(ShapeEnum::Solid, ShapeEnum::Shape)?,
        count(ShapeEnum::Shell, ShapeEnum::Solid)?,
    ))
}

/// The file names help only when each body has one entity; otherwise a name can go to another body.
fn names_or_default(names: Vec<String>, count: usize, default: &str) -> Vec<String> {
    let aligned = names.len() == count;
    let given = |index: usize| names.get(index).filter(|name| aligned && !name.is_empty());
    (0..count)
        .map(|index| {
            given(index)
                .cloned()
                .unwrap_or_else(|| format!("{default}{}", index + 1))
        })
        .collect()
}

fn solid_names(model: &StepDataStepModel) -> Vec<String> {
    entities(model)
        .filter(|entity| entity.is_kind_name("StepShapeManifoldSolidBrep"))
        .map(|entity| item_name(&entity))
        .collect()
}

/// One name for each shell; the model name belongs to its shell only when there is one.
fn shell_names(model: &StepDataStepModel) -> Vec<String> {
    entities(model)
        .flat_map(|entity| {
            let surface = entity.downcast::<StepShapeShellBasedSurfaceModel>();
            let shells = surface
                .get()
                .map_or(0, |surface| surface.nb_sbsm_boundary().unwrap_or(0));
            let name = match shells {
                1 => item_name(&entity),
                _ => String::new(),
            };
            vec![name; usize::try_from(shells).unwrap_or(0)]
        })
        .collect()
}

fn entities(model: &StepDataStepModel) -> impl Iterator<Item = Handle<dyn Transient>> + '_ {
    (1..=model.nb_entities()).filter_map(|number| model.value(number).ok())
}

fn item_name(entity: &Handle<dyn Transient>) -> String {
    let item = entity.cast::<dyn StepEntityBase<StepReprRepresentationItem>>();
    let name = item
        .get()
        .map(|item| item.step_base().name())
        .unwrap_or_default();
    let text = name
        .get()
        .map(|name| String::from_utf8_lossy(name.string().as_bytes()).into_owned());
    text.unwrap_or_default().trim().to_owned()
}
