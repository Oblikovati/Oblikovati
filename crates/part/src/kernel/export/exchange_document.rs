// SPDX-License-Identifier: GPL-2.0-only
//! The kernel exchange document of an export: parts with names, and their placements.
use super::super::{import::scale_exchange_shape, overlap::placed};
use martensite_tkbrep::{
    brep::BRepBuilder,
    topods::{Compound, Shape},
};
use martensite_tkernel::{
    standard::{Failure, Handle},
    tcollection::ExtendedString,
};
use martensite_tklcaf::{tdata_std::TDataStdName, tdf::TdfLabel, tdoc_std::TDocStdDocument};
use martensite_tkmath::toploc::Location;
use martensite_tkxcaf::xcaf_doc::{XCAFDocDocumentTool, XCAFDocShapeTool};
use std::collections::BTreeMap;

/// The kernel models in centimetres; exchange files are written in millimetres.
const MILLIMETRES_PER_MODEL_UNIT: f64 = 10.0;
const METRES_PER_MILLIMETRE: f64 = 0.001;
/// The cells of a row-major pose that have a length.
const TRANSLATION_CELLS: [usize; 3] = [3, 7, 11];

/// The bodies of one part document.
pub(crate) struct ExportPart<'a> {
    pub name: String,
    pub shapes: Vec<&'a Shape>,
}

/// One occurrence of `parts[part]`; `path` has the names of its owners and its own name last.
pub(crate) struct ExportPlacement<'a> {
    pub path: &'a [String],
    pub part: usize,
    pub pose: &'a [f64; 16],
}

/// What one file contains. A file of one part has no placement.
pub(crate) struct ExportModel<'a> {
    pub product: &'a str,
    pub parts: Vec<ExportPart<'a>>,
    pub placements: Vec<ExportPlacement<'a>>,
}

pub(super) struct ExchangeDocument {
    pub document: Handle<TDocStdDocument>,
    /// All bodies at their places, in millimetres.
    pub shape: Shape,
}

/// Example: `let written = exchange_document(&model)?; writer.transfer_document(&written.document)`.
pub(super) fn exchange_document(model: &ExportModel<'_>) -> Result<ExchangeDocument, String> {
    let shapes: Result<Vec<_>, _> = model.parts.iter().map(millimetre_shape).collect();
    let shapes = shapes?;
    let text = |cause: Failure| format!("export document: {cause}");
    let document = TDocStdDocument::new(&ExtendedString::new("BinXCAF")).map_err(text)?;
    XCAFDocDocumentTool::set_length_unit(&document, METRES_PER_MILLIMETRE).map_err(text)?;
    let live = document.get().ok_or("export document: expected it open")?;
    let tool = XCAFDocDocumentTool::shape_tool(&live.main().map_err(text)?).map_err(text)?;
    let tool = tool.get().ok_or("export document: expected a shape tool")?;
    let root = match (model.placements.as_slice(), shapes.as_slice()) {
        ([], [only]) => tool.add_shape(only, false, false).map_err(text)?,
        _ => ProductTree::new(tool).map_err(text)?.fill(model, &shapes)?,
    };
    rename(&root, model.product).map_err(text)?;
    let mut shape = Shape::default();
    XCAFDocShapeTool::get_shape(&root, &mut shape).map_err(text)?;
    Ok(ExchangeDocument { document, shape })
}

fn millimetre_shape(part: &ExportPart<'_>) -> Result<Shape, String> {
    scale_exchange_shape(&join_shapes(&part.shapes)?, MILLIMETRES_PER_MODEL_UNIT)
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

fn rename(label: &TdfLabel, name: &str) -> Result<(), Failure> {
    TDataStdName::set(label, &ExtendedString::new(name)).map(drop)
}

/// "Bolt:2" is the second occurrence of the product "Bolt".
pub(crate) fn product_of(occurrence: &str) -> &str {
    let split = occurrence.rsplit_once(':');
    let numbered = split.filter(|(name, number)| !name.is_empty() && number.parse::<u64>().is_ok());
    numbered.map_or(occurrence, |(name, _)| name)
}

struct ProductTree<'a> {
    tool: &'a XCAFDocShapeTool,
    root: TdfLabel,
    /// The label of each subassembly by the names of its owners and its own name.
    groups: BTreeMap<Vec<String>, TdfLabel>,
}

impl<'a> ProductTree<'a> {
    fn new(tool: &'a XCAFDocShapeTool) -> Result<Self, Failure> {
        Ok(Self {
            tool,
            root: tool.new_shape()?,
            groups: BTreeMap::new(),
        })
    }

    fn fill(mut self, model: &ExportModel<'_>, shapes: &[Shape]) -> Result<TdfLabel, String> {
        for placement in &model.placements {
            let part = &model.parts[placement.part];
            let mut pose = *placement.pose;
            for cell in TRANSLATION_CELLS {
                pose[cell] *= MILLIMETRES_PER_MODEL_UNIT;
            }
            let shape = placed(&shapes[placement.part], &pose)?;
            self.place(placement.path, &part.name, &shape)
                .map_err(|cause| format!("export of {:?}: {cause}", placement.path))?;
        }
        let updated = self.tool.update_assemblies();
        updated.map_err(|cause| format!("export assembly: {cause}"))?;
        Ok(self.root)
    }

    /// The tool finds a shape that it has, thus each occurrence of a part refers to one product.
    fn place(&mut self, path: &[String], part: &str, shape: &Shape) -> Result<(), Failure> {
        let (name, owners) = path
            .split_last()
            .map_or(("", path), |(n, o)| (n.as_str(), o));
        let owner = self.group(owners)?;
        let component = self.tool.add_component_shape(&owner, shape, false)?;
        rename(&component, name)?;
        let mut product = TdfLabel::default();
        XCAFDocShapeTool::get_referred_shape(&component, &mut product)?;
        rename(&product, part)
    }

    /// The parts have their places in the frame of the top assembly, thus a subassembly has none.
    fn group(&mut self, path: &[String]) -> Result<TdfLabel, Failure> {
        let Some((name, owners)) = path.split_last() else {
            return Ok(self.root.clone());
        };
        if let Some(known) = self.groups.get(path) {
            return Ok(known.clone());
        }
        let owner = self.group(owners)?;
        let product = self.tool.new_shape()?;
        let component = self
            .tool
            .add_component(&owner, &product, &Location::default())?;
        rename(&component, name)?;
        rename(&product, product_of(name))?;
        self.groups.insert(path.to_vec(), product.clone());
        Ok(product)
    }
}
