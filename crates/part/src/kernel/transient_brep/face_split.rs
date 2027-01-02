// SPDX-License-Identifier: GPL-2.0-only
//! Split faces of a transient body along (u, v) curves and tool-body intersections.
//!
//! Every tool becomes edges that lie on the selected faces before the splitter runs. The splitter
//! then divides faces only: a full tool body as argument would also cut the solid into pieces.
use super::{BrepOperand, TransientBrepRegistry, certify_shape, default_face_keys};
use crate::kernel::body_queries::collect_unique_shapes;
use martensite_tkbo::brep_algo_api::{BRepAlgoAPISection, BRepAlgoAPISplitter};
use martensite_tkbrep::topods::Shape;
use martensite_tkernel::ncollection::List;
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeShape;
use oblikovati_api::wire::BrepSplitFacesResult;

mod naming;
mod uv_edges;

/// One (u, v) polyline on a face, with the key for the sub-face that it bounds.
#[derive(Clone, Debug)]
pub(crate) struct UvSplitCurve {
    pub(crate) points: Vec<[f64; 2]>,
    pub(crate) associative_id: String,
}

/// The faces to split and the tools that split them.
pub(crate) struct FaceSplitSpec {
    /// Faces to split; empty selects each face that a tool body crosses.
    pub(crate) face_keys: Vec<String>,
    pub(crate) uv_curves: Vec<UvSplitCurve>,
    pub(crate) tools: Vec<BrepOperand>,
    /// Keep the key of a split face on its one remaining sub-face without an associative ID.
    pub(crate) keep_parent_keys: bool,
}

/// The edges that one tool puts on the selected faces.
struct Imprint {
    edges: Vec<Shape>,
    associative_id: String,
    /// The sub-face to name is on the left of the edges, or on the right when this is false.
    names_left_side: bool,
}

impl TransientBrepRegistry {
    /// Split faces of `target` and adopt the result under a new handle; the target stays as it is.
    /// Example: `registry.split_faces(&target, &spec)?.split_face_keys`.
    pub(crate) fn split_faces(
        &mut self,
        target: &BrepOperand,
        spec: &FaceSplitSpec,
    ) -> Result<BrepSplitFacesResult, String> {
        let keyed = target.keyed_faces()?;
        let selected = select_faces(&keyed, &spec.face_keys)?;
        let imprints = build_imprints(&selected, spec)?;
        let splitter = run_splitter(&target.shape, &imprints)?;
        let body = single_child(splitter.shape().to_shape())?;
        certify_shape(&body, "split body")?;
        let names = naming::name_split_faces(&splitter, &keyed, &selected, &imprints, spec)?;
        if names.split_keys.is_empty() {
            return Err(no_division_error(&selected));
        }
        naming::require_every_id_used(&imprints, &names.split_keys)?;
        self.adopt_split_body(body, &names)
    }

    fn adopt_split_body(
        &mut self,
        body: Shape,
        names: &naming::SplitFaceNames,
    ) -> Result<BrepSplitFacesResult, String> {
        let keys = keys_in_face_order(&body, &names.faces)?;
        let adopted = self.adopt_with_keys(body, keys)?;
        Ok(BrepSplitFacesResult {
            handle: adopted.handle,
            stats: adopted.stats,
            split_face_keys: Some(names.split_keys.clone()),
        })
    }
}

fn select_faces(
    keyed: &[(Shape, String)],
    face_keys: &[String],
) -> Result<Vec<(Shape, String)>, String> {
    if face_keys.is_empty() {
        return Ok(keyed.to_vec());
    }
    face_keys
        .iter()
        .map(|wanted| find_keyed_face(keyed, wanted))
        .collect()
}

fn find_keyed_face(keyed: &[(Shape, String)], wanted: &str) -> Result<(Shape, String), String> {
    keyed
        .iter()
        .find(|(_, k)| k == wanted)
        .cloned()
        .ok_or_else(|| {
            let known: Vec<&str> = keyed.iter().map(|(_, k)| k.as_str()).collect();
            format!("faceKeys entry {wanted:?}: expected one of {known:?}")
        })
}

fn build_imprints(
    selected: &[(Shape, String)],
    spec: &FaceSplitSpec,
) -> Result<Vec<Imprint>, String> {
    if spec.uv_curves.is_empty() && spec.tools.is_empty() {
        return Err("uvCurves and toolBodies are empty: expected at least one split tool".into());
    }
    let mut imprints = build_uv_imprints(selected, &spec.uv_curves)?;
    for (index, tool) in spec.tools.iter().enumerate() {
        imprints.push(imprint_tool(selected, tool, index)?);
    }
    Ok(imprints)
}

fn build_uv_imprints(
    selected: &[(Shape, String)],
    uv_curves: &[UvSplitCurve],
) -> Result<Vec<Imprint>, String> {
    if uv_curves.is_empty() {
        return Ok(Vec::new());
    }
    let [(face, _)] = selected else {
        let n = selected.len();
        return Err(format!(
            "uvCurves address the (u, v) space of one face: expected one faceKeys entry, got {n} selected faces"
        ));
    };
    uv_curves
        .iter()
        .enumerate()
        .map(|(i, c)| imprint_indexed_uv(face, i, c))
        .collect()
}

fn imprint_indexed_uv(face: &Shape, i: usize, c: &UvSplitCurve) -> Result<Imprint, String> {
    uv_edges::imprint_uv_curve(face, c).map_err(|e| format!("uvCurves[{i}]: {e}"))
}

fn imprint_tool(
    selected: &[(Shape, String)],
    tool: &BrepOperand,
    index: usize,
) -> Result<Imprint, String> {
    let mut edges = Vec::new();
    for (face, _) in selected {
        edges.extend(section_face_with_tool(face, &tool.shape, index)?);
    }
    if edges.is_empty() {
        return Err(format!(
            "toolBodies[{index}]: expected a body that crosses a selected face, found no intersection"
        ));
    }
    Ok(Imprint {
        edges,
        associative_id: String::new(),
        names_left_side: true,
    })
}

fn section_face_with_tool(face: &Shape, tool: &Shape, index: usize) -> Result<Vec<Shape>, String> {
    let section = BRepAlgoAPISection::from_shapes(face, tool, None, true)
        .map_err(|c| format!("toolBodies[{index}] section: {c}"))?;
    let shape = section.shape().to_shape();
    collect_unique_shapes(&shape, ShapeEnum::Edge, ShapeEnum::Shape)
}

fn no_division_error(selected: &[(Shape, String)]) -> String {
    let ranges: Vec<String> = selected
        .iter()
        .map(|(face, key)| format!("{key} spans {}", uv_edges::uv_range_label(face)))
        .collect();
    format!(
        "the tools divide no selected face: expected curves that cross a face or close on it ({})",
        ranges.join("; ")
    )
}

fn run_splitter(target: &Shape, imprints: &[Imprint]) -> Result<BRepAlgoAPISplitter, String> {
    let mut arguments = List::default();
    arguments.append(target.clone());
    let mut tools = List::default();
    for edge in imprints.iter().flat_map(|imprint| &imprint.edges) {
        tools.append(edge.clone());
    }
    let mut splitter = BRepAlgoAPISplitter::new();
    splitter.set_arguments(&arguments);
    splitter.set_tools(&tools);
    splitter
        .build()
        .map_err(|cause| format!("split faces: {cause}"))?;
    if !splitter.is_done() || splitter.has_errors() {
        return Err("split faces: the splitter did not complete without errors".into());
    }
    Ok(splitter)
}

/// The splitter wraps its one result body in a compound; return the body itself.
fn single_child(shape: Shape) -> Result<Shape, String> {
    for kind in [ShapeEnum::Solid, ShapeEnum::Shell, ShapeEnum::Face] {
        let children = collect_unique_shapes(&shape, kind, ShapeEnum::Shape)?;
        if let [only] = children.as_slice() {
            return Ok(only.clone());
        }
        if !children.is_empty() {
            break;
        }
    }
    Ok(shape)
}

fn keys_in_face_order(body: &Shape, named: &[(Shape, String)]) -> Result<Vec<String>, String> {
    let faces = collect_unique_shapes(body, ShapeEnum::Face, ShapeEnum::Shape)?;
    let mut keys = default_face_keys(body)?;
    for (index, face) in faces.iter().enumerate() {
        let (_, key) = named
            .iter()
            .find(|(shape, _)| shape.is_same(face))
            .ok_or_else(|| format!("split face {index}: expected a source face in the target"))?;
        keys[index].clone_from(key);
    }
    Ok(keys)
}
