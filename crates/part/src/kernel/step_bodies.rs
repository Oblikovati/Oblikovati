// SPDX-License-Identifier: GPL-2.0-only
//! The solids and the free shells of a STEP file, with the names that the file gives them.
use super::kernel_messages::report_only_warnings;
use martensite_tkbrep::{
    brep::BRepBuilder,
    topexp::Explorer,
    topods::{Compound, Shape},
};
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
    transfer_brep::TransferBRep, xs_control::XSControlReaderOps,
};

/// One body of an exchange file, with the name that the file gives it.
#[derive(Clone)]
pub(crate) struct ExchangeBody {
    pub(crate) shape: Shape,
    pub(crate) name: Option<String>,
}

/// Read the solids and the free shells of a STEP file, the solids first, in the order of the file.
/// Example: `read_step_bodies("part.step", &std::fs::read("part.step")?)?`.
pub(crate) fn read_step_bodies(name: &str, bytes: &[u8]) -> Result<Vec<ExchangeBody>, String> {
    let (reader, shape) = read_step(name, bytes)?;
    let names = named_shapes(&reader)?;
    let found = separate_bodies(&shape)?;
    let name_of = |body: &Shape| {
        let mut names = names.iter();
        let named = names.find(|(shape, _)| shape.is_partner(body));
        named.map(|(_, name)| name.clone())
    };
    // The faces of a sole body keep the keys that they have as a part of the whole file.
    if let [body] = found.as_slice() {
        let name = name_of(body);
        return Ok(vec![ExchangeBody { shape, name }]);
    }
    let named = found.into_iter().map(|shape| ExchangeBody {
        name: name_of(&shape),
        shape,
    });
    Ok(named.collect())
}

/// Read all roots of a STEP file as one shape with a solid or a shell. The errors show `name`.
fn read_step(name: &str, bytes: &[u8]) -> Result<(StepControlReader, Shape), String> {
    let mut reader = open_step_reader(name, bytes)?;
    reader
        .transfer_roots(&ProgressRange::default())
        .map_err(|c| format!("STEP transfer {name:?}: {c}"))?;
    let shape = reader.xs_reader().one_shape();
    if shape.is_null() {
        return Err(format!("STEP transfer {name:?}: produced no shape"));
    }
    if separate_bodies(&shape)?.is_empty() {
        return Err(format!(
            "STEP read {name:?}: expected a solid or a surface shell"
        ));
    }
    Ok((reader, shape))
}

fn open_step_reader(name: &str, mut bytes: &[u8]) -> Result<StepControlReader, String> {
    report_only_warnings();
    let mut reader = StepControlReader::new().map_err(|c| format!("STEP reader init: {c}"))?;
    let status = reader
        .read_stream(name, &mut bytes)
        .map_err(|c| format!("STEP read {name:?}: {c}"))?;
    if status != IFSelectReturnStatus::RetDone {
        return Err(format!("STEP read {name:?}: returned {status:?}"));
    }
    Ok(reader)
}

/// The solids, then the shells that are not the boundary of a solid. Faces without a shell are one
/// more surface beside them: in a solid, they would make its volume and its faces wrong.
pub(crate) fn separate_bodies(shape: &Shape) -> Result<Vec<Shape>, String> {
    let mut bodies = parts_of(shape, ShapeEnum::Solid, ShapeEnum::Shape)?;
    bodies.extend(parts_of(shape, ShapeEnum::Shell, ShapeEnum::Solid)?);
    let faces = parts_of(shape, ShapeEnum::Face, ShapeEnum::Shell)?;
    if !bodies.is_empty() && !faces.is_empty() {
        bodies.push(compound_of(&faces)?);
    }
    Ok(bodies)
}

fn parts_of(shape: &Shape, kind: ShapeEnum, avoid: ShapeEnum) -> Result<Vec<Shape>, String> {
    let parts = Explorer::new(shape, kind, avoid);
    let parts = parts.map_err(|cause| format!("STEP {kind:?} traversal: {cause}"))?;
    Ok(parts.collect())
}

pub(super) fn compound_of(faces: &[Shape]) -> Result<Shape, String> {
    let builder = BRepBuilder::default();
    let mut compound = Compound::default();
    builder.make_compound(&mut compound);
    for face in faces {
        let added = builder.add(&mut compound, face);
        added.map_err(|cause| format!("STEP loose faces: {cause}"))?;
    }
    Ok(compound.into())
}

/// The result of each named solid and shell of the file. The transfer keeps the entity of a shape,
/// thus a name goes to its own body also when the order of the entities is a different one.
fn named_shapes(reader: &StepControlReader) -> Result<Vec<(Shape, String)>, String> {
    let model = reader.step_model().map_err(|cause| cause.to_string())?;
    let model = model.get().ok_or("STEP model: expected a read file")?;
    let session = reader.xs_reader().ws();
    let transfer = session.get().map(|session| session.transfer_reader());
    let transfer = transfer.as_ref().and_then(|transfer| transfer.get());
    let process = transfer.ok_or("STEP transfer: expected a session with a reader")?;
    let process = process.transient_process();
    let mut named = Vec::new();
    for (item, name) in entities(model).flat_map(|entity| named_items(&entity)) {
        let shape = TransferBRep::shape_result_of(&process, &item);
        let shape = shape.map_err(|cause| format!("STEP body {name:?}: {cause}"))?;
        if !shape.is_null() {
            named.push((shape, name));
        }
    }
    Ok(named)
}

/// The solids and the shells that an entity names.
fn named_items(entity: &Handle<dyn Transient>) -> Vec<(Handle<dyn Transient>, String)> {
    let mut items = shells_of(entity);
    if entity.is_kind_name("StepShapeManifoldSolidBrep") {
        items.push((entity.clone(), item_name(entity)));
    }
    items.retain(|(_, name)| !name.is_empty());
    items
}

/// The shells of a surface model. The name of the model is for its shell only when there is one.
fn shells_of(entity: &Handle<dyn Transient>) -> Vec<(Handle<dyn Transient>, String)> {
    let model = entity.downcast::<StepShapeShellBasedSurfaceModel>();
    let Some(model) = model.get() else {
        return Vec::new();
    };
    let count = model.nb_sbsm_boundary().unwrap_or(0);
    let shells = (1..=count).filter_map(|rank| model.sbsm_boundary_value(rank).ok());
    let shells = shells.map(|shell| match shell.open_shell() {
        open if open.is_some() => open.cast::<dyn Transient>(),
        _ => shell.closed_shell().cast(),
    });
    let own_name = Some(item_name(entity)).filter(|name| count == 1 && !name.is_empty());
    let named = shells.map(|shell| {
        let name = own_name.clone().unwrap_or_else(|| item_name(&shell));
        (shell, name)
    });
    named.collect()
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
